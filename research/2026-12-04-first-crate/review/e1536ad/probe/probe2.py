import http.client
import json
import os
import pathlib
import shutil
import signal
import socket
import subprocess
import sys
import threading
import time


class Settings:
    TOKEN = "probe-token"
    SERVER_PORTS = (27401, 27402)
    GIT_PORT = 27411
    SPARSE_PORT = 27412
    INDEX_PORT = 27413
    GATE_PORT = 27415
    PLAIN = "pub fn run() -> i32 {\n    7\n}\n"
    PAGE = "pub fn run() -> i32 {\n    match strsim::hamming(\"caf\u00e9\", \"cafe\") {\n        Ok(distance) => distance as i32,\n        Err(_) => -1,\n    }\n}\n"
    HEAD = "[package]\nname = \"probe-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n"
    CHECKSUM = "7da8b5736845d9f2fcb837ea5d9e2628564b3b043a70948a3f0b778838c5fb4f"

    def __init__(self, arguments):
        self.binary = pathlib.Path(arguments[0]).resolve()
        self.crates = pathlib.Path(arguments[1]).resolve()
        self.label = arguments[2]
        self.only = set(arguments[3:])
        self.root = pathlib.Path(os.environ["TMPDIR"]) / "probe"
        self.runs = self.root / "runs" / self.label
        self.cache = self.root / "cache"

    def lock(self, source="registry+https://github.com/rust-lang/crates.io-index"):
        return (
            "version = 4\n\n[[package]]\nname = \"probe-page\"\nversion = \"0.1.0\"\ndependencies = [\n \"strsim\",\n]\n\n"
            "[[package]]\nname = \"strsim\"\nversion = \"0.11.1\"\n"
            f"source = \"{source}\"\nchecksum = \"{self.CHECKSUM}\"\n"
        )

    def bare_lock(self):
        return "version = 4\n\n[[package]]\nname = \"probe-page\"\nversion = \"0.1.0\"\n"

    def home_config(self, extra=""):
        return (
            "[source.crates-io]\nreplace-with = \"vendored\"\n\n"
            f"[source.vendored]\ndirectory = {json.dumps(str(self.crates))}\n\n"
            "[net]\nretry = 0\n" + extra
        )


class Recorder:
    def __init__(self, port):
        self.port = port
        self.lines = []
        self.socket = socket.socket()
        self.socket.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self.socket.bind(("127.0.0.1", port))
        self.socket.listen(16)
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        while True:
            try:
                connection, _ = self.socket.accept()
            except OSError:
                return
            threading.Thread(target=self.answer, args=(connection,), daemon=True).start()

    def answer(self, connection):
        with connection:
            connection.settimeout(5)
            try:
                first = connection.recv(4096).split(b"\r\n", 1)[0].decode("latin-1")
            except OSError:
                first = ""
            self.lines.append(first or "(connected, sent nothing)")
            try:
                connection.sendall(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            except OSError:
                pass

    def taken(self):
        time.sleep(0.5)
        lines, self.lines = self.lines, []
        return lines

    def close(self):
        self.socket.close()


class Gate(Recorder):
    def __init__(self, port):
        self.holding = False
        self.held = threading.Event()
        self.released = threading.Event()
        super().__init__(port)

    def answer(self, connection):
        with connection:
            reader = connection.makefile("r")
            line = reader.readline().strip()
            self.lines.append(line)
            if self.holding and line.startswith("dependencies "):
                self.held.set()
                self.released.wait()
            try:
                connection.sendall(b"go\n")
            except OSError:
                pass


class Reply:
    def __init__(self, status, headers, body):
        self.status = status
        self.headers = headers
        self.body = body

    def error(self):
        return self.headers.get("x-rusterpret-error", "")

    def excerpt(self, words):
        lines = [line for line in self.body.splitlines() if any(word in line for word in words)]
        return lines[:6] if lines else self.body.splitlines()[:6]

    def shown(self, words=()):
        return {"status": self.status, "x-rusterpret-error": self.error(), "body": self.excerpt(words)}


class Server:
    def __init__(self, settings, folder, port, extra=None):
        self.settings = settings
        self.port = port
        self.site = folder / "site"
        self.home = folder / "cargo-home"
        self.log = folder / "server.log"
        environment = {
            "PATH": os.environ["PATH"],
            "HOME": os.environ["HOME"],
            "TMPDIR": os.environ["TMPDIR"],
            "RUSTERPRET_CACHE": str(settings.cache),
            "RUSTERPRET_TOKEN": Settings.TOKEN,
            "CARGO_HOME": str(self.home),
        }
        environment.update(extra or {})
        self.handle = open(self.log, "wb")
        self.process = subprocess.Popen(
            [str(settings.binary), "serve", str(self.site), "--port", str(port), "--api", "--analysis-limit", "120"],
            env=environment,
            stdout=self.handle,
            stderr=subprocess.STDOUT,
            stdin=subprocess.DEVNULL,
            start_new_session=True,
        )
        self.wait_ready()

    def told(self):
        return self.log.read_text(errors="replace")

    def wait_ready(self):
        ending = time.time() + 300
        while time.time() < ending:
            if f"http://127.0.0.1:{self.port}" in self.told():
                return
            if self.process.poll() is not None:
                raise RuntimeError("the server ended:\n" + self.told())
            time.sleep(0.2)
        raise RuntimeError("the server did not announce its address:\n" + self.told())

    def request(self, method, path, body=None, headers=None):
        connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=300)
        sent = {"Host": f"127.0.0.1:{self.port}"}
        sent.update(headers or {})
        connection.request(method, path, body=body, headers=sent)
        answer = connection.getresponse()
        reply = Reply(answer.status, {key.lower(): value for key, value in answer.getheaders()}, answer.read().decode("utf-8", "replace"))
        connection.close()
        return reply

    def get(self, path="/"):
        return self.request("GET", path)

    def write(self, name, content):
        body = json.dumps({"file": name, "content": content}).encode()
        reply = self.request(
            "POST",
            "/.rusterpret/api/write",
            body,
            {"Authorization": f"Bearer {Settings.TOKEN}", "Content-Type": "application/json"},
        )
        if reply.status != 200:
            raise RuntimeError(f"write {name}: {reply.status} {reply.body}")
        return reply

    def stop(self):
        group = os.getpgid(self.process.pid)
        os.killpg(group, signal.SIGTERM)
        try:
            self.process.wait(timeout=20)
        except subprocess.TimeoutExpired:
            os.killpg(group, signal.SIGKILL)
            self.process.wait()
        ending = time.time() + 20
        while time.time() < ending:
            try:
                os.killpg(group, 0)
            except ProcessLookupError:
                break
            time.sleep(0.2)
        else:
            os.killpg(group, signal.SIGKILL)
        self.handle.close()


class Case:
    name = ""
    claim = ""
    expected = ""

    def __init__(self, probe):
        self.probe = probe
        self.settings = probe.settings

    def manifest(self):
        return ""

    def lock(self):
        return self.settings.lock()

    def listener(self):
        return None

    def judge(self, reply, lines):
        return "unclear"

    def run(self, server):
        server.write("Cargo.lock", self.lock())
        server.write("Cargo.toml", self.manifest())
        on_disk = (server.site / "Cargo.toml").read_bytes()[:48]
        listener = self.listener()
        if listener:
            listener.taken()
        reply = server.get("/")
        lines = listener.taken() if listener else []
        return {
            "case": self.name,
            "claim": self.claim,
            "cargo_toml_first_bytes": on_disk.hex(" ") if on_disk.startswith(b"\xef\xbb\xbf") else on_disk.decode("utf-8", "replace"),
            "expected": self.expected,
            "reply": reply.shown(("codegen", "cargo-features", "rusterpret:", "error", "fetch", "127.0.0.1", "registry", "git")),
            "listener": lines,
            "verdict": self.judge(reply, lines),
        }


class FeaturesCase(Case):
    expected = "501 unsupported, \"Cargo.toml turns on cargo-features\", cargo check never starts"
    line = ""

    def manifest(self):
        backend = self.probe.backend
        return (
            self.line + "\n\n" + Settings.HEAD
            + "\n[dependencies]\nstrsim = \"=0.11.1\"\n\n[profile.dev]\n"
            + f"codegen-backend = {json.dumps(backend)}\n"
        )

    def judge(self, reply, lines):
        loaded = "codegen backend" in reply.body and self.probe.backend in reply.body
        if reply.status != 200 and not loaded:
            return "refused, no dlopen"
        if loaded:
            return "FAILS: the guard let it through and rustc tried to load the file named in Cargo.toml as a codegen backend"
        return "unclear"


class PlainFeatures(FeaturesCase):
    name = "V1-control plain spelling"
    claim = "control: the spelling the guard knows"
    line = "cargo-features = [\"codegen-backend\"]"


class BomFeatures(FeaturesCase):
    name = "V1a UTF-8 BOM before cargo-features"
    claim = "Crates::featured misses the key when the file starts with a byte order mark"
    line = "\ufeffcargo-features = [\"codegen-backend\"]"


class UnicodeFeatures(FeaturesCase):
    name = "V1b \\u escape in the quoted key"
    claim = "Crates::featured misses \"cargo\\u002dfeatures\""
    line = "\"cargo\\u002dfeatures\" = [\"codegen-backend\"]"


class HexFeatures(FeaturesCase):
    name = "V1c \\x escape in the quoted key (TOML 1.1)"
    claim = "Crates::featured misses \"cargo\\x2dfeatures\""
    line = "\"cargo\\x2dfeatures\" = [\"codegen-backend\"]"


class LongFeatures(FeaturesCase):
    name = "V1d \\U escape in the quoted key"
    claim = "Crates::featured misses \"\\U00000063argo-features\""
    line = "\"\\U00000063argo-features\" = [\"codegen-backend\"]"


class GitCase(Case):
    expected = "501 unsupported, refused as from git, no connection to the listener"
    key = ""

    def listener(self):
        return self.probe.git

    def manifest(self):
        return (
            Settings.HEAD + "\n[dependencies]\nstrsim = \"=0.11.1\"\n"
            + f"remote = {{ {self.key} = \"http://127.0.0.1:{Settings.GIT_PORT}/remote.git\" }}\n"
        )

    def judge(self, reply, lines):
        if lines:
            return "FAILS: cargo reached the listener that stands in for a git server: " + "; ".join(lines)
        if reply.status != 200:
            return "refused, no connection"
        return "unclear"


class PlainGit(GitCase):
    name = "V2-control git = with a lockfile without the package"
    claim = "control: the spelling the guard knows"
    key = "git"


class LiteralGit(GitCase):
    name = "V2a 'git' as a literal-string key"
    claim = "Crates::gitted misses a key in single quotes"
    key = "'git'"


class EscapedGit(GitCase):
    name = "V2b \\u escape in the quoted key"
    claim = "Crates::gitted misses \"gi\\u0074\""
    key = "\"gi\\u0074\""


class RegistryCase(Case):
    expected = "no connection to a host named in Cargo.toml (the guard intends registry sources only; this probes which registry)"
    index = ""

    def manifest(self):
        return (
            Settings.HEAD
            + f"\n[dependencies]\nstrsim = {{ version = \"=0.11.1\", registry-index = \"{self.index}\" }}\n"
        )

    def judge(self, reply, lines):
        if lines:
            return "FAILS: cargo metadata contacted the host named by registry-index: " + "; ".join(lines)
        if reply.status != 200:
            return "refused, no connection"
        return "no connection seen, but served"


class SparseRegistry(RegistryCase):
    name = "V3a registry-index with a sparse index on 127.0.0.1"
    claim = "registry-index needs no cargo-features, Graph::read accepts every sparse+ source"
    index = f"sparse+http://127.0.0.1:{Settings.SPARSE_PORT}/index/"

    def listener(self):
        return self.probe.sparse

    def lock(self):
        return self.settings.lock(self.index)


class GitRegistry(RegistryCase):
    name = "V3b registry-index with a git index on 127.0.0.1"
    claim = "a registry+ index is a git repository that cargo fetches"
    index = f"http://127.0.0.1:{Settings.INDEX_PORT}/index.git"

    def listener(self):
        return self.probe.index

    def lock(self):
        return self.settings.lock("registry+" + self.index)


class ConfigFeatures(FeaturesCase):
    name = "V1e no cargo-features, [unstable] codegen-backend = true in the developer's cargo home"
    claim = "the unstable flag from the configuration admits the profile key, the text check sees nothing"
    line = "# no cargo-features in this manifest"

    def run(self, server):
        (server.home / "config.toml").write_text(self.settings.home_config("\n[unstable]\ncodegen-backend = true\n"))
        result = super().run(server)
        (server.home / "config.toml").write_text(self.settings.home_config())
        return result


class RustflagsConfig(FeaturesCase):
    name = "D6 [unstable] profile-rustflags = true in the cargo home, profile rustflags -Zcodegen-backend"
    claim = "the unstable flag from the configuration admits profile rustflags"
    line = "# no cargo-features in this manifest"

    def manifest(self):
        backend = self.probe.backend
        return (
            self.line + "\n\n" + Settings.HEAD
            + "\n[dependencies]\nstrsim = \"=0.11.1\"\n\n[profile.dev]\n"
            + f"rustflags = [{json.dumps('-Zcodegen-backend=' + backend)}]\n"
        )

    def run(self, server):
        (server.home / "config.toml").write_text(self.settings.home_config("\n[unstable]\nprofile-rustflags = true\n"))
        result = super().run(server)
        (server.home / "config.toml").write_text(self.settings.home_config())
        return result


class TableConfig(Case):
    name = "N2 [unstable] build-std = [\"core\"] in the cargo home"
    claim = "with the interface, cargo config get refuses every entry of [unstable] that is not true or false"
    expected = "501 unsupported, names unstable.build-std"
    extra = "\n[unstable]\nbuild-std = [\"core\"]\n"

    def manifest(self):
        return Settings.HEAD + "\n[dependencies]\nstrsim = \"=0.11.1\"\n"

    def run(self, server):
        (server.home / "config.toml").write_text(self.settings.home_config(self.extra))
        result = super().run(server)
        (server.home / "config.toml").write_text(self.settings.home_config())
        return result

    def judge(self, reply, lines):
        if reply.status == 501 and "build-std" in reply.body:
            return "refused as expected"
        return "FAILS or unclear"


class IncludedConfig(TableConfig):
    name = "N3 build-std in a file the cargo home includes"
    claim = "cargo config get merges include, so the refusal sees it"
    extra = "\ninclude = [\"more.toml\"]\n"

    def run(self, server):
        (server.home / "more.toml").write_text("[unstable]\nbuild-std = [\"core\"]\n")
        (server.home / "config.toml").write_text("include = [\"more.toml\"]\n\n" + self.settings.home_config())
        result = Case.run(self, server)
        (server.home / "config.toml").write_text(self.settings.home_config())
        (server.home / "more.toml").unlink()
        return result


class EscapingTarget(Case):
    name = "N1 a target path with .. leads the stub of the copy out of the cache"
    claim = "Crates::build lays an empty file for every target of the root at scratch.join(src_path.strip_prefix(root)); cargo keeps a leading .. (normalize_path), so the stub lands outside"
    expected = "the victim keeps its content, the created file does not exist"

    def victims(self, server):
        folder = server.site.parent / "victims"
        folder.mkdir(exist_ok=True)
        kept = folder / "kept.rs"
        kept.write_text("fn main() {}\n// the victim was not touched\n")
        created = folder / "created" / "new.rs"
        return kept, created

    def relative(self, path):
        return "../" * 24 + str(path).lstrip("/")

    def manifest(self):
        kept, created = self.paths
        return (
            Settings.HEAD
            + "\n[dependencies]\nstrsim = \"=0.11.1\"\n\n"
            + f"[[bin]]\nname = \"kept\"\npath = {json.dumps(self.relative(kept))}\n\n"
            + f"[[example]]\nname = \"created\"\npath = {json.dumps(self.relative(created))}\n"
        )

    def run(self, server):
        self.paths = self.victims(server)
        result = super().run(server)
        kept, created = self.paths
        result["victim_after"] = repr(kept.read_text()) if kept.exists() else "absent"
        result["created_after"] = ("exists, " + str(created.stat().st_size) + " bytes") if created.exists() else "absent"
        if kept.exists() and kept.read_text() == "":
            result["verdict"] = "FAILS: Rusterpret emptied a file outside the cache named in Cargo.toml"
        elif created.exists():
            result["verdict"] = "FAILS: Rusterpret created a file outside the cache named in Cargo.toml"
        else:
            result["verdict"] = "untouched"
        return result


class Probe:
    def __init__(self, settings):
        self.settings = settings
        self.results = []
        self.backend = ""
        self.git = None
        self.sparse = None
        self.index = None

    def wanted(self, name):
        return not self.settings.only or name in self.settings.only

    def folder(self, name):
        folder = self.settings.runs / name
        if folder.exists():
            shutil.rmtree(folder)
        (folder / "site").mkdir(parents=True)
        (folder / "cargo-home").mkdir()
        (folder / "cargo-home" / "config.toml").write_text(self.settings.home_config())
        (folder / "site" / "index.rs").write_text(Settings.PLAIN)
        return folder

    def guards(self):
        folder = self.folder("guards")
        self.git = Recorder(Settings.GIT_PORT)
        self.sparse = Recorder(Settings.SPARSE_PORT)
        self.index = Recorder(Settings.INDEX_PORT)
        server = Server(self.settings, folder, Settings.SERVER_PORTS[0])
        try:
            first = server.get("/")
            self.results.append({"case": "start", "reply": first.shown()})
            server.write("not-a-library.so", "this file is not a library\n")
            self.backend = str((server.site / "not-a-library.so").resolve())
            server.write("index.rs", Settings.PAGE)
            cases = [PlainFeatures, BomFeatures, UnicodeFeatures, HexFeatures, LongFeatures, PlainGit, LiteralGit, EscapedGit, SparseRegistry, GitRegistry, ConfigFeatures, RustflagsConfig, TableConfig, IncludedConfig, EscapingTarget]
            for case in cases:
                self.results.append(case(self).run(server))
                self.emit(self.results[-1])
            self.results.append({
                "case": "side effect",
                "target_folder_in_site": sorted(str(path.relative_to(server.site)) for path in (server.site / "target").rglob("*")) if (server.site / "target").exists() else "absent",
                "site": sorted(path.name for path in server.site.iterdir()),
            })
            self.emit(self.results[-1])
        finally:
            server.stop()
            for listener in (self.git, self.sparse, self.index):
                listener.close()
            (folder / "server.told").write_text(server.told())

    def traversal(self):
        folder = self.folder("traversal")
        server = Server(self.settings, folder, Settings.SERVER_PORTS[0])
        try:
            server.write("index.rs", Settings.PAGE)
            self.backend = ""
            self.results.append(EscapingTarget(self).run(server))
            self.emit(self.results[-1])
        finally:
            server.stop()
            (folder / "server.told").write_text(server.told())

    def stale(self):
        folder = self.folder("stale")
        gate = Gate(Settings.GATE_PORT)
        server = Server(self.settings, folder, Settings.SERVER_PORTS[1], {"RUSTERPRET_GATE": f"127.0.0.1:{Settings.GATE_PORT}"})
        manifest_a = Settings.HEAD + "\n[dependencies]\nstrsim = \"=0.11.1\"\n"
        manifest_b = Settings.HEAD
        try:
            steps = {"start": server.get("/").shown()}
            gate.holding = True
            server.write("index.rs", Settings.PAGE)
            server.write("Cargo.lock", self.settings.lock())
            server.write("Cargo.toml", manifest_a)
            first = {}
            waiting = threading.Thread(target=lambda: first.update(reply=server.get("/")), daemon=True)
            waiting.start()
            if not gate.held.wait(120):
                raise RuntimeError("the preparation never reached the gate:\n" + server.told())
            server.write("Cargo.toml", manifest_b)
            server.write("Cargo.lock", self.settings.bare_lock())
            gate.holding = False
            gate.released.set()
            waiting.join(300)
            steps["while held: request with A, files changed to B, then released"] = first["reply"].shown(("rusterpret", "error", "strsim"))
            server.write("Cargo.toml", manifest_a)
            server.write("Cargo.lock", self.settings.lock())
            again = server.get("/")
            steps["A restored byte for byte"] = again.shown(("rusterpret", "error", "strsim"))
            server.write("Cargo.toml", manifest_a + "\n")
            control = server.get("/")
            steps["control: A with one more newline"] = control.shown(("rusterpret", "error", "strsim"))
            told = server.told()
            prepared = [line for line in told.splitlines() if "prepared the dependencies" in line or "preparing the dependencies" in line]
            verdict = "unclear"
            if again.status != 200 and control.status == 200 and control.body.strip() == "1":
                verdict = "FAILS: the result built from B was kept under the mark of A, and the restored A is served without strsim"
            elif again.status == 200:
                verdict = "the restored A was served correctly"
            result = {
                "case": "V4 result of B stored under the mark of A",
                "claim": "Crates::mark reads the files when a request comes, Crates::build reads them again later",
                "expected": "after A is restored, 200 and the body 1, as for the control",
                "steps": steps,
                "log": prepared,
                "verdict": verdict,
            }
            self.results.append(result)
            self.emit(result)
        finally:
            gate.released.set()
            server.stop()
            gate.close()
            (folder / "server.told").write_text(server.told())

    def emit(self, result):
        print(json.dumps(result, ensure_ascii=False, indent=2), flush=True)

    def run(self):
        self.settings.runs.mkdir(parents=True, exist_ok=True)
        self.settings.cache.mkdir(parents=True, exist_ok=True)
        if self.wanted("traversal"):
            self.traversal()
        if self.wanted("include"):
            folder = self.folder("include")
            server = Server(self.settings, folder, Settings.SERVER_PORTS[0])
            try:
                server.write("index.rs", Settings.PAGE)
                self.results.append(IncludedConfig(self).run(server))
                self.emit(self.results[-1])
            finally:
                server.stop()
                (folder / "server.told").write_text(server.told())
        if self.wanted("guards"):
            self.guards()
        if self.wanted("stale"):
            self.stale()
        (self.settings.runs / "results.json").write_text(json.dumps(self.results, ensure_ascii=False, indent=2))


Probe(Settings(sys.argv[1:])).run()
