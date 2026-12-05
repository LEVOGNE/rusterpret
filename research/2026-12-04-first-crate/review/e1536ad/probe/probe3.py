import json
import os
import pathlib
import sys

source = pathlib.Path(__file__).with_name("probe2.py").read_text()
source = source.rsplit("Probe(Settings(sys.argv[1:])).run()", 1)[0]
exec(compile(source, "probe2.py", "exec"))


class Leaks:
    SECRET = "SECRET-PROBE-4711"

    def __init__(self, settings):
        self.settings = settings
        self.root = settings.runs / "leaks"
        self.results = []

    def foreign(self, name, text):
        folder = self.root / "foreign" / name
        folder.mkdir(parents=True, exist_ok=True)
        if text is not None:
            (folder / "Cargo.toml").write_text(text)
        return folder

    def manifest(self, folder, key="elsewhere"):
        return Settings.HEAD + f"\n[dependencies]\nstrsim = \"=0.11.1\"\n{key} = {{ path = {json.dumps(str(folder))} }}\n"

    def ask(self, server, name, manifest, lock):
        server.write("Cargo.lock", lock)
        server.write("Cargo.toml", manifest)
        reply = server.get("/")
        logged = server.request(
            "POST",
            "/.rusterpret/api/log",
            b"{}",
            {"Authorization": f"Bearer {Settings.TOKEN}", "Content-Type": "application/json"},
        )
        body = reply.body
        result = {
            "case": name,
            "status": reply.status,
            "error": reply.error(),
            "reply": body,
            "secret_in_reply": self.SECRET in body,
            "secret_in_log_api": self.SECRET in logged.body,
            "secret_in_server_output": self.SECRET in server.told(),
        }
        self.results.append(result)
        print(json.dumps(result, ensure_ascii=False, indent=2), flush=True)
        return result

    def read_message(self, server):
        messages = list(self.settings.cache.rglob("message-of-cargo.txt"))
        attempts = []
        for message in messages[:1]:
            for path in [str(message), os.path.relpath(message, server.site)]:
                body = json.dumps({"file": path}).encode()
                reply = server.request(
                    "POST",
                    "/.rusterpret/api/read",
                    body,
                    {"Authorization": f"Bearer {Settings.TOKEN}", "Content-Type": "application/json"},
                )
                attempts.append({
                    "file": path.replace(str(self.settings.cache), "<cache>"),
                    "status": reply.status,
                    "secret_in_reply": self.SECRET in reply.body,
                    "body": reply.body[:300],
                })
        result = {"case": "L5 read message-of-cargo.txt through the interface", "found": [str(m).replace(str(self.settings.cache), "<cache>") for m in messages], "attempts": attempts}
        self.results.append(result)
        print(json.dumps(result, ensure_ascii=False, indent=2), flush=True)

    def run(self):
        folder = self.root
        if folder.exists():
            shutil.rmtree(folder)
        (folder / "site").mkdir(parents=True)
        (folder / "cargo-home").mkdir()
        (folder / "cargo-home" / "config.toml").write_text(self.settings.home_config())
        (folder / "site" / "index.rs").write_text(Settings.PAGE)
        server = Server(self.settings, folder, Settings.SERVER_PORTS[0])
        lock = self.settings.lock()
        try:
            broken = self.foreign("broken", f"secret = \"{self.SECRET}\"\nnot toml at all {self.SECRET}\n")
            self.ask(server, "L1 path dependency on a foreign Cargo.toml that is no TOML", self.manifest(broken), lock)
            missing = self.foreign("missing", None)
            self.ask(server, "L2a oracle: path dependency on a folder without Cargo.toml", self.manifest(missing), lock)
            valid = self.foreign("valid", f"[package]\nname = \"secret-name\"\nversion = \"9.9.9\"\nedition = \"2021\"\ndescription = \"{self.SECRET}\"\n")
            (valid / "src").mkdir(exist_ok=True)
            (valid / "src" / "lib.rs").write_text("")
            self.ask(server, "L2b oracle: path dependency on a folder with a valid Cargo.toml, lock without it", self.manifest(valid), lock)
            scripted = self.foreign("scripted", "[package]\nname = \"secret-name\"\nversion = \"9.9.9\"\nedition = \"2021\"\n")
            (scripted / "src").mkdir(exist_ok=True)
            (scripted / "src" / "lib.rs").write_text("")
            (scripted / "build.rs").write_text("fn main() {}\n")
            guessed = lock.replace(" \"strsim\",\n]", " \"secret-name\",\n \"strsim\",\n]") + "\n[[package]]\nname = \"secret-name\"\nversion = \"9.9.9\"\n"
            self.ask(server, "L3 path dependency outside with a build script, name and version guessed in the lock", self.manifest(scripted, "secret-name"), guessed)
            self.ask(server, "L4 Cargo.lock does not fit Cargo.toml", Settings.HEAD + "\n[dependencies]\nstrsim = \"=0.11.0\"\n", lock)
            self.ask(server, "L1 again, to have a message file", self.manifest(broken), lock)
            self.read_message(server)
        finally:
            server.stop()
            (folder / "server.told").write_text(server.told())
        (self.settings.runs / "leaks.json").write_text(json.dumps(self.results, ensure_ascii=False, indent=2))


Leaks(Settings(sys.argv[1:])).run()
