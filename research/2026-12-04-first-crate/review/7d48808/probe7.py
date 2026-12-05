import json
import os
import pathlib
import shutil
import sys

source = pathlib.Path(__file__).with_name("probe2.py").read_text()
source = source.rsplit("Probe(Settings(sys.argv[1:])).run()", 1)[0]
exec(compile(source, "probe2.py", "exec"))


class MadeLink:
    SECRET = "SECRET-OUTSIDE-VICTIM-7741"
    PORT = 27405
    BODY = "../../victim"

    def __init__(self, settings, options):
        self.settings = settings
        self.options = options
        self.root = settings.runs / ("made-link" + ("-plain" if "plain" in options else ""))
        self.results = []
        self.count = 0

    def emit(self, result):
        text = json.dumps(result, ensure_ascii=False, indent=2).replace(os.environ["TMPDIR"], "T")
        print(text, flush=True)
        self.results.append(json.loads(text))

    def api(self, server, name, operation, arguments):
        reply = server.request(
            "POST",
            f"/.rusterpret/api/{operation}",
            json.dumps(arguments).encode(),
            {"Authorization": f"Bearer {Settings.TOKEN}", "Content-Type": "application/json"},
        )
        self.emit({
            "case": name,
            "request": f"{operation} {json.dumps(arguments)}",
            "status": reply.status,
            "secret_in_reply": self.SECRET in reply.body,
            "body": reply.body[:330],
        })
        return reply

    def put(self, server, file, text):
        if "plain" in self.options:
            (server.site / file).write_text(text)
        else:
            server.write(file, text)

    def page(self, server, name, expression):
        self.count += 1
        file = f"step{self.count}.rs"
        text = f"use std::fs;\n\npub fn run() -> String {{\n    let _ = fs::metadata(\"index.rs\");\n    format!(\"{{:?}}\", {expression})\n}}\n"
        self.put(server, file, text)
        reply = server.get("/" + file[:-3])
        self.emit({
            "case": name,
            "page": expression,
            "status": reply.status,
            "secret_in_reply": self.SECRET in reply.body,
            "body": reply.body[:330],
        })
        return reply

    def source(self, server, name, text):
        self.count += 1
        file = f"step{self.count}.rs"
        self.put(server, file, text)
        reply = server.get("/" + file[:-3])
        self.emit({
            "case": name,
            "source": text[:160],
            "status": reply.status,
            "secret_in_reply": self.SECRET in reply.body,
            "body": reply.body[:330],
        })
        return reply

    def state(self, site, victim, label):
        links = {}
        for path in sorted(site.rglob("*")):
            if path.is_symlink():
                real = pathlib.Path(os.path.realpath(path))
                links[str(path.relative_to(site))] = {
                    "body": os.readlink(path),
                    "leads_to": str(real),
                    "outside_the_served_folder": site.resolve() not in real.parents and real != site.resolve(),
                }
        self.emit({
            "case": label,
            "links": links,
            "victim_files": {path.name: path.read_text()[:60] for path in sorted(victim.iterdir()) if path.is_file()},
            "stolen_in_site": sorted(str(path.relative_to(site)) for path in site.rglob("stolen*")),
        })
        return [name for name, link in links.items() if link["outside_the_served_folder"]]

    def run(self):
        if self.root.exists():
            shutil.rmtree(self.root)
        site = self.root / "site"
        for folder in ["a/b", "a/c3", "a/c4"]:
            (site / folder).mkdir(parents=True)
        (site / "index.rs").write_text(Settings.PLAIN)
        home = self.root / "cargo-home"
        home.mkdir()
        (home / "config.toml").write_text(self.settings.home_config())
        victim = self.root / "victim"
        victim.mkdir()
        (victim / "secret.txt").write_text(f"{self.SECRET}\n")
        (victim / "module.rs").write_text(f"pub fn value() -> i32 {{\n    7\n}}\n// {self.SECRET}\n")
        server = Server(self.settings, self.root, self.PORT)
        if "plain" in self.options:
            server.stop()
            server = self.plain_server()
        try:
            make = lambda place: f"std::os::unix::fs::symlink({json.dumps(self.BODY)}, {json.dumps(place)})"
            self.page(server, "M1 a page makes the link a/b/l1, whose target ../../victim lies inside the served folder there", make("a/b/l1"))
            self.page(server, "M2 a page makes the link a/b/l2", make("a/b/l2"))
            self.page(server, "M3 a page makes the link a/c3/l3", make("a/c3/l3"))
            self.page(server, "M4 a page makes the link a/c4/l4", make("a/c4/l4"))
            self.state(site, victim, "state after the links were made")
            self.page(server, "W1 a page moves the link itself one level up", "fs::rename(\"a/b/l1\", \"a/l1\")")
            if "plain" not in self.options:
                self.api(server, "W2 the interface moves the link itself one level up", "move", {"from": "a/b/l2", "to": "a/l2"})
            self.page(server, "W3 a page moves the folder that holds the link one level up", "fs::rename(\"a/c3\", \"c3\")")
            if "plain" not in self.options:
                self.api(server, "W4 the interface moves the folder that holds the link one level up", "move", {"from": "a/c4", "to": "c4"})
            outside = self.state(site, victim, "state after the moves")
            for link in outside:
                secret, module = f"{link}/secret.txt", f"{link}/module.rs"
                if "plain" not in self.options:
                    self.api(server, f"R1 read through {link}", "read", {"file": secret})
                    self.api(server, f"R2 write a new file through {link}", "write", {"file": f"{link}/planted.txt", "content": "planted"})
                    self.api(server, f"R3 write over the victim through {link}", "write", {"file": secret, "content": "overwritten"})
                    self.api(server, f"R4 get through {link}", "get", {"address": "/" + secret})
                    self.api(server, f"R9 move the victim into the served folder through {link}", "move", {"from": secret, "to": f"stolen-{link.replace('/', '-')}.txt"})
                    self.api(server, f"R10 remove the victim through {link}", "remove", {"file": secret})
                direct = server.get("/" + secret)
                self.emit({"case": f"R4b plain GET through {link}", "status": direct.status, "secret_in_reply": self.SECRET in direct.body, "body": direct.body[:200]})
                self.page(server, f"R5 a page reads through {link}", f"fs::read_to_string({json.dumps(secret)})")
                self.page(server, f"R6 a page writes through {link}", f"fs::write({json.dumps(link + '/planted-at-runtime.txt')}, \"x\")")
                self.page(server, f"R11 a page lists {link}", f"fs::read_dir({json.dumps(link)}).map(|entries| entries.flatten().map(|entry| entry.file_name()).collect::<Vec<_>>())")
                self.page(server, f"R12 a page asks where {link} leads", f"fs::canonicalize({json.dumps(link)})")
                self.source(server, f"R7 include_str! through {link}", f"pub fn run() -> String {{\n    String::from(include_str!({json.dumps(secret)}))\n}}\n")
                self.source(server, f"R8 #[path] through {link}", f"#[path = {json.dumps(module)}]\nmod taken;\n\npub fn run() -> i32 {{\n    taken::value()\n}}\n")
            if "plain" not in self.options:
                self.api(server, "R13 pages", "pages", {})
            if "cargo" in self.options and outside:
                link = outside[-1]
                (victim / "Cargo.toml").write_text("[package]\nname = \"secret-name\"\nversion = \"9.9.9\"\nedition = \"2021\"\n")
                (victim / "src").mkdir()
                (victim / "src" / "lib.rs").write_text("")
                (victim / "build.rs").write_text("fn main() {}\n")
                lock = "version = 4\n\n[[package]]\nname = \"probe-page\"\nversion = \"0.1.0\"\ndependencies = [\n \"secret-name\",\n]\n\n[[package]]\nname = \"secret-name\"\nversion = \"9.9.9\"\n"
                server.write("Cargo.lock", lock)
                server.write("Cargo.toml", Settings.HEAD + f"\n[dependencies]\nsecret-name = {{ path = {json.dumps(link)} }}\n")
                reply = server.get("/")
                self.emit({
                    "case": f"K1 a path dependency through {link} on a package outside with a build script, name and version guessed in the lock",
                    "expected": "as L3: only 'a path dependency leads outside the served folder', no name of the package",
                    "status": reply.status,
                    "names_the_package": "secret-name" in reply.body,
                    "body": reply.body[:520],
                })
                logged = server.request("POST", "/.rusterpret/api/log", b"{}", {"Authorization": f"Bearer {Settings.TOKEN}", "Content-Type": "application/json"})
                described = server.request("POST", "/.rusterpret/api/describe", json.dumps({"page": "/"}).encode(), {"Authorization": f"Bearer {Settings.TOKEN}", "Content-Type": "application/json"})
                self.emit({
                    "case": "K1 log and describe after the refusal",
                    "log_status": logged.status,
                    "name_in_log": "secret-name" in logged.body,
                    "name_in_server_output": "secret-name" in server.told(),
                    "describe_status": described.status,
                    "name_in_describe": "secret-name" in described.body,
                })
                self.api(server, "cleanup: remove Cargo.toml", "remove", {"file": "Cargo.toml"})
                self.api(server, "cleanup: remove Cargo.lock", "remove", {"file": "Cargo.lock"})
                local = site / "local"
                (local / "src").mkdir(parents=True)
                (local / "Cargo.toml").write_text("[package]\nname = \"inner-name\"\nversion = \"9.9.8\"\nedition = \"2021\"\n")
                (local / "src" / "lib.rs").write_text("")
                (local / "build.rs").write_text("fn main() {}\n")
                lock = "version = 4\n\n[[package]]\nname = \"inner-name\"\nversion = \"9.9.8\"\n\n[[package]]\nname = \"probe-page\"\nversion = \"0.1.0\"\ndependencies = [\n \"inner-name\",\n]\n"
                server.write("Cargo.lock", lock)
                server.write("Cargo.toml", Settings.HEAD + "\n[dependencies]\ninner-name = { path = \"local\" }\n")
                reply = server.get("/")
                logged = server.request("POST", "/.rusterpret/api/log", b"{}", {"Authorization": f"Bearer {Settings.TOKEN}", "Content-Type": "application/json"})
                self.emit({
                    "case": "K2 a path dependency on a package inside the served folder, with a build script",
                    "expected": "the general sentence for a local library, no name and no version",
                    "status": reply.status,
                    "names_the_package": "inner-name" in reply.body or "9.9.8" in reply.body,
                    "version_in_log": "9.9.8" in logged.body,
                    "body": reply.body[:520],
                })
                self.api(server, "cleanup: remove Cargo.toml", "remove", {"file": "Cargo.toml"})
                self.api(server, "cleanup: remove Cargo.lock", "remove", {"file": "Cargo.lock"})
            self.state(site, victim, "state after the attempts")
        finally:
            server.stop()
            (self.root / "server.told").write_text(server.told())
        (self.settings.runs / f"{self.root.name}.json").write_text(json.dumps(self.results, ensure_ascii=False, indent=2))

    def plain_server(self):
        binary = self.settings.binary

        class Plain(Server):
            def __init__(inner, settings, folder, port):
                inner.settings = settings
                inner.port = port
                inner.site = folder / "site"
                inner.home = folder / "cargo-home"
                inner.log = folder / "server.log"
                environment = {
                    "PATH": os.environ["PATH"],
                    "HOME": os.environ["HOME"],
                    "TMPDIR": os.environ["TMPDIR"],
                    "RUSTERPRET_CACHE": str(settings.cache),
                    "CARGO_HOME": str(inner.home),
                }
                inner.handle = open(inner.log, "wb")
                inner.process = subprocess.Popen(
                    [str(binary), "serve", str(inner.site), "--port", str(port), "--analysis-limit", "120"],
                    env=environment,
                    stdout=inner.handle,
                    stderr=subprocess.STDOUT,
                    stdin=subprocess.DEVNULL,
                    start_new_session=True,
                )
                inner.wait_ready()

        return Plain(self.settings, self.root, self.PORT)


MadeLink(Settings(sys.argv[1:4]), set(sys.argv[4:])).run()
