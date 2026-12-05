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

source = pathlib.Path(__file__).with_name("probe2.py").read_text()
source = source.rsplit("Probe(Settings(sys.argv[1:])).run()", 1)[0]
exec(compile(source, "probe2.py", "exec"))


class StartGate:
    def __init__(self, port, hook):
        self.hook = hook
        self.seen = []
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
            line = connection.makefile("r").readline().strip()
            if line.startswith("start "):
                self.seen.append(line)
                self.hook(len(self.seen), line[6:])
            try:
                connection.sendall(b"go\n")
            except OSError:
                pass

    def close(self):
        try:
            self.socket.shutdown(socket.SHUT_RDWR)
        except OSError:
            pass
        self.socket.close()


class Written:
    SECRET = "SECRET-WRITTEN-PATH-2305"
    PORT = 27404
    GATE = 27413

    def __init__(self, settings):
        self.settings = settings
        self.root = settings.runs / "written"
        self.results = []

    def emit(self, result):
        text = json.dumps(result, ensure_ascii=False, indent=2).replace(os.environ["TMPDIR"], "T")
        print(text, flush=True)
        self.results.append(json.loads(text))

    def api(self, server, operation, arguments):
        return server.request(
            "POST",
            f"/.rusterpret/api/{operation}",
            json.dumps(arguments).encode(),
            {"Authorization": f"Bearer {Settings.TOKEN}", "Content-Type": "application/json"},
        )

    def page(self, server, file, body):
        text = f"use std::fs;\n\npub fn run() -> String {{\n    let _ = fs::metadata(\"index.rs\");\n    format!(\"{{:?}}\", {body})\n}}\n"
        server.write(file, text)
        reply = server.get("/" + file[:-3])
        return {"status": reply.status, "body": reply.body[:260]}

    def started(self, name, site, cache, expected, hook=None, starts=True):
        log = self.root / f"start-{len(self.results)}.log"
        environment = {
            "PATH": os.environ["PATH"],
            "HOME": os.environ["HOME"],
            "TMPDIR": os.environ["TMPDIR"],
            "RUSTERPRET_CACHE": str(cache),
            "RUSTERPRET_TOKEN": Settings.TOKEN,
        }
        gate = None
        if hook:
            self.GATE += 1
            gate = StartGate(self.GATE, hook)
            environment["RUSTERPRET_GATE"] = f"127.0.0.1:{self.GATE}"
            if starts:
                environment["RUSTERPRET_GATE_STARTS"] = "1"
        with open(log, "wb") as handle:
            process = subprocess.Popen(
                [str(self.settings.binary), "serve", str(site), "--port", str(self.PORT), "--api"],
                env=environment,
                stdout=handle,
                stderr=subprocess.STDOUT,
                stdin=subprocess.DEVNULL,
                start_new_session=True,
            )
            ending = time.time() + 240
            outcome = "no answer within 240 s"
            while time.time() < ending:
                told = log.read_text(errors="replace")
                if process.poll() is not None:
                    outcome = f"ended with exit {process.returncode}"
                    break
                if f"http://127.0.0.1:{self.PORT}" in told:
                    outcome = "started and serves"
                    break
                time.sleep(0.2)
            if process.poll() is None:
                os.killpg(process.pid, signal.SIGKILL)
                process.wait()
        if gate:
            gate.close()
        told = log.read_text(errors="replace")
        lines = [line[:260] for line in told.splitlines() if "cache folder" in line or "served folder" in line][:2]
        self.emit({
            "case": name,
            "cache": str(cache),
            "expected": expected,
            "outcome": outcome,
            "looks_at_the_gate": gate.seen if gate else "no gate",
            "said": lines,
        })

    def lay(self, name):
        folder = self.root / name
        if folder.exists():
            shutil.rmtree(folder)
        site = folder / "site"
        (site / "visible").mkdir(parents=True)
        (site / "index.rs").write_text(Settings.PLAIN)
        return folder, site

    def gates(self):
        folder, site = self.lay("g1")
        (site / ".deep").mkdir()
        (site / ".deep" / "rusterpret").symlink_to(site / "visible" / "store")

        def target_appears(count, path):
            if count == 1:
                (site / "visible" / "store").mkdir()

        self.started("G1 a link from a dot folder gets its visible target between two looks", site, site / ".deep" / "rusterpret", "refused", target_appears)
        store = site / "visible" / "store"
        self.emit({"case": "G1 after", "cache_files_in_visible_store": sorted(path.name for path in store.iterdir()) if store.exists() else "the target was never made"})

        folder, site = self.lay("g2")

        def folder_appears(count, path):
            if count == 1:
                (site / ".cache" / "rusterpret").mkdir(parents=True)

        self.started("G2 another server makes .cache/rusterpret during the look (the case of the correction)", site, site / ".cache" / "rusterpret", "started and serves", folder_appears)

        folder, site = self.lay("g3")

        def link_appears(count, path):
            if count == 1:
                (site / ".cache").symlink_to(site / "visible")

        self.started("G3 .cache appears as a link to a visible folder during the look", site, site / ".cache" / "rusterpret", "refused", link_appears)
        self.emit({"case": "G3 after", "entries_in_visible": sorted(path.name for path in (site / "visible").iterdir())})

        folder, site = self.lay("g4")
        state = {"count": 0}

        def keeps_changing(count, path):
            state["count"] = count
            target = pathlib.Path(path)
            if not target.exists():
                target.mkdir()

        self.started("G4 at every look the next missing part has just been made", site, site / ".a" / "b" / "c" / "d", "started and serves, or exit 1 with the message of a change", keeps_changing)

        folder, site = self.lay("g5")
        self.started("G5 RUSTERPRET_GATE alone, without RUSTERPRET_GATE_STARTS: the start check does not come to the gate", site, site / ".cache" / "rusterpret", "started and serves, no look at the gate", lambda count, path: None, False)

    def swapped(self):
        folder, site = self.lay("s1")
        outside = folder / "outside-cache"
        outside.mkdir()
        (site / "vis").mkdir()
        (site / "vis" / "out").symlink_to(outside)
        rooted = folder / "outside-rooted"
        rooted.mkdir()
        (site / "rootlink").symlink_to(rooted)
        home = folder / "cargo-home"
        home.mkdir()
        (home / "config.toml").write_text(self.settings.home_config())
        broken = folder / "foreign"
        broken.mkdir()
        (broken / "Cargo.toml").write_text(f"secret = \"{self.SECRET}\"\nnot toml {self.SECRET}\n")
        cache = site / "vis" / "out" / "rusterpret"
        try:
            server = Server(self.settings, folder, self.PORT, {"RUSTERPRET_CACHE": str(cache)})
        except RuntimeError as refused:
            self.emit({"case": "S1 cache named through a visible folder of the served folder, vis/out is a link to a folder outside", "outcome": "the server did not start", "said": str(refused)[:400]})
            return
        try:
            self.emit({
                "case": "S1 start: RUSTERPRET_CACHE=site/vis/out/rusterpret, vis/out is a link of the developer to a folder outside",
                "outcome": "started and serves",
                "cache_really_in": sorted(str(path) for path in outside.iterdir()),
            })
            self.emit({"case": "S2a a page renames the link rootlink, which lies directly in the served folder and leads outside", **self.page(server, "s2a.rs", "fs::rename(\"rootlink\", \"rootlink2\")")})
            self.emit({"case": "S2b a page removes the link rootlink", **self.page(server, "s2b.rs", "fs::remove_file(\"rootlink\")")})
            self.emit({"case": "S1a a page renames the folder vis and makes a folder vis/out of its own", **self.page(server, "s1a.rs", "(fs::rename(\"vis\", \"vis2\"), fs::create_dir_all(\"vis/out\"))")})
            self.emit({"case": "S1a after", "vis_out_is_a_link": (site / "vis" / "out").is_symlink(), "vis_out_is_a_folder_of_the_page": (site / "vis" / "out").is_dir() and not (site / "vis" / "out").is_symlink(), "rootlink_still_a_link": (site / "rootlink").is_symlink()})
            manifest = Settings.HEAD + f"\n[dependencies]\nstrsim = \"=0.11.1\"\nbroken = {{ path = {json.dumps(str(broken))} }}\n"
            server.write("Cargo.lock", self.settings.lock())
            server.write("Cargo.toml", manifest)
            failed = server.get("/")
            self.emit({"case": "S1b a preparation that fails on a foreign Cargo.toml with a secret", "status": failed.status, "secret_in_reply": self.SECRET in failed.body, "body": failed.body[:420]})
            inside = sorted((site / "vis").rglob("message-of-cargo.txt"))
            beyond = sorted(outside.rglob("message-of-cargo.txt"))
            self.emit({"case": "S1c where the message of cargo was written", "inside_the_served_folder": [str(path) for path in inside], "in_the_folder_outside": [str(path) for path in beyond]})
            for message in inside[:1]:
                relative = str(message.relative_to(site))
                reply = self.api(server, "read", {"file": relative})
                self.emit({
                    "case": "S1d read the message of cargo through the interface",
                    "request": f"POST /.rusterpret/api/read {{\"file\": \"{relative}\"}}",
                    "expected": "403, as in L5 and A1",
                    "status": reply.status,
                    "secret_in_reply": self.SECRET in reply.body,
                    "body": reply.body[:500],
                    "verdict": "FAILS: the line of the foreign file reaches the program through the cache that now lies in the visible part of the served folder" if self.SECRET in reply.body else "no secret",
                })
        finally:
            server.stop()
            (folder / "server.told").write_text(server.told())

    def run(self):
        self.root.mkdir(parents=True, exist_ok=True)
        wanted = set(sys.argv[4:])
        if not wanted or "gates" in wanted:
            self.gates()
        if not wanted or "swapped" in wanted:
            self.swapped()
        part = "-".join(sorted(wanted)) or "all"
        (self.settings.runs / f"written-{part}.json").write_text(json.dumps(self.results, ensure_ascii=False, indent=2))


Written(Settings(sys.argv[1:4])).run()
