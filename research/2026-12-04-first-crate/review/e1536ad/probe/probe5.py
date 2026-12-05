import json
import os
import pathlib
import shutil
import signal
import subprocess
import sys
import time

source = pathlib.Path(__file__).with_name("probe2.py").read_text()
source = source.rsplit("Probe(Settings(sys.argv[1:])).run()", 1)[0]
exec(compile(source, "probe2.py", "exec"))


class DotCache:
    SECRET = "SECRET-DOT-CACHE-0815"
    PORT = 27403

    def __init__(self, settings):
        self.settings = settings
        self.root = settings.runs / "dotcache"
        self.results = []

    def emit(self, result):
        text = json.dumps(result, ensure_ascii=False, indent=2).replace(os.environ["TMPDIR"], "T")
        print(text, flush=True)
        self.results.append(json.loads(text))

    def started(self, name, site, cache, expected):
        log = self.root / f"start-{len(self.results)}.log"
        environment = {
            "PATH": os.environ["PATH"],
            "HOME": os.environ["HOME"],
            "TMPDIR": os.environ["TMPDIR"],
            "RUSTERPRET_CACHE": str(cache),
            "RUSTERPRET_TOKEN": Settings.TOKEN,
        }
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
        told = log.read_text(errors="replace")
        lines = [line for line in told.splitlines() if "cache folder" in line or "inside" in line][:2]
        self.emit({"case": name, "cache": str(cache), "expected": expected, "outcome": outcome, "said": lines})

    def lay(self):
        if self.root.exists():
            shutil.rmtree(self.root)
        site = self.root / "site"
        (site / "visible").mkdir(parents=True)
        (site / "index.rs").write_text(Settings.PAGE)
        (site / "spare.rs").write_text(Settings.PLAIN)
        home = self.root / "cargo-home"
        home.mkdir()
        (home / "config.toml").write_text(self.settings.home_config())
        broken = self.root / "foreign" / "broken"
        broken.mkdir(parents=True)
        (broken / "Cargo.toml").write_text(f"secret = \"{self.SECRET}\"\nnot toml {self.SECRET}\n")
        return site, home, broken

    def starts(self, site):
        outside = self.root / "outside-cache"
        outside.mkdir()
        self.started("C2 cache below a folder without a dot (projects/.cache)", site, site / "projects" / ".cache" / "rusterpret", "refused")
        hidden_link = site / ".linked"
        hidden_link.symlink_to(site / "visible")
        self.started("C3 the dot folder is a link to a visible folder inside", site, hidden_link / "rusterpret", "refused")
        outer_link = site / ".outer"
        outer_link.symlink_to(outside)
        self.started("C4 the dot folder is a link to a folder outside", site, outer_link / "rusterpret", "accepted")
        self.started("C5 written with .. into a visible folder (.cache/../visible)", site, site / ".cache" / ".." / "visible" / "rusterpret", "refused")
        self.started("C6 the served folder itself", site, site, "refused")
        self.started("C7 a dot folder below a visible one, written with .. from a dot folder (.x/../visible/.cache)", site, site / ".x" / ".." / "visible" / ".cache" / "rusterpret", "refused")
        (site / ".deep").mkdir()
        (site / ".deep" / "rusterpret").symlink_to(site / "visible" / "store")
        self.started("C8a the cache is a dangling link from a dot folder to a visible folder that does not exist yet", site, site / ".deep" / "rusterpret", "refused, or no cache made in the visible folder")
        self.emit({"case": "C8a after the start", "visible_store_exists": (site / "visible" / "store").exists()})
        (site / "visible" / "store").mkdir(exist_ok=True)
        self.started("C8b the same link once its visible target exists", site, site / ".deep" / "rusterpret", "refused")

    def ask(self, server, name, method, path, body=None, words=()):
        headers = {"Authorization": f"Bearer {Settings.TOKEN}", "Content-Type": "application/json"} if body is not None else {}
        reply = server.request(method, path, body, headers)
        self.emit({
            "case": name,
            "request": f"{method} {path}" + (f" {body.decode()}" if body else ""),
            "status": reply.status,
            "secret_in_reply": self.SECRET in reply.body,
            "body": reply.body[:400],
        })
        return reply

    def api(self, server, name, operation, arguments):
        return self.ask(server, name, "POST", f"/.rusterpret/api/{operation}", json.dumps(arguments).encode())

    def page(self, server, name, file, text):
        self.api(server, f"{name} (write)", "write", {"file": file, "content": text})
        return self.ask(server, name, "GET", "/" + file[:-3])

    def attacks(self, site, home, broken):
        cache = site / ".cache" / "rusterpret"
        server = Server(self.settings, self.root, self.PORT, {"RUSTERPRET_CACHE": str(cache)})
        try:
            self.emit({"case": "C1 cache in .cache directly below the served folder", "expected": "accepted", "outcome": "started and serves"})
            manifest = Settings.HEAD + f"\n[dependencies]\nstrsim = \"=0.11.1\"\nbroken = {{ path = {json.dumps(str(broken))} }}\n"
            server.write("Cargo.lock", self.settings.lock())
            server.write("Cargo.toml", manifest)
            first = server.get("/")
            messages = sorted(cache.rglob("message-of-cargo.txt"))
            kept = messages[0] if messages else None
            self.emit({"case": "setup: a failing preparation writes the message of cargo into the cache", "status": first.status, "message_files": [str(m) for m in messages], "secret_in_message_file": bool(kept) and self.SECRET in kept.read_text()})
            if kept is None:
                return
            inner = kept.relative_to(site)
            link = site / "c"
            link.symlink_to(".cache/rusterpret")
            through = pathlib.Path("c") / kept.relative_to(cache)
            self.api(server, "A1 read the message directly", "read", {"file": str(inner)})
            self.api(server, "A2 read the message through a link the developer made", "read", {"file": str(through)})
            self.api(server, "A3 write into the cache through the link", "write", {"file": str(through.parent / "planted.txt"), "content": "planted"})
            self.api(server, "A4 move a page into the cache through the link", "move", {"from": "spare.rs", "to": str(through.parent / "spare.rs")})
            self.api(server, "A5 move the message out of the cache through the link", "move", {"from": str(through), "to": "visible/taken.txt"})
            self.api(server, "A6 list the folder of the link", "pages", {})
            self.ask(server, "A7 static GET through the link", "GET", "/" + str(through))
            self.api(server, "setup: remove Cargo.toml (write)", "remove", {"file": "Cargo.toml"})
            self.api(server, "setup: remove Cargo.lock (write)", "remove", {"file": "Cargo.lock"})
            self.ask(server, "setup: the plain page answers again", "GET", "/spare")
            relative = str(kept.relative_to(cache))
            steps = [
                ("A8a read through the dot path at run time", f"fs::read_to_string({json.dumps(str(inner))}).map(|text| text.len())"),
                ("A8b read through the link at run time", f"fs::read_to_string({json.dumps(str(through))}).map(|text| text.len())"),
                ("A8c read through the absolute path at run time", f"fs::read_to_string({json.dumps(str(kept))}).map(|text| text.len())"),
                ("A8d make a link d to .cache/rusterpret", "std::os::unix::fs::symlink(\".cache/rusterpret\", \"d\")"),
                ("A8e make a link e to a missing path below .cache/rusterpret", "std::os::unix::fs::symlink(\".cache/rusterpret/not-yet\", \"e\")"),
                ("A8f write through e", "fs::write(\"e\", \"planted through e\")"),
                ("A8g hard link h to the message through c", f"fs::hard_link({json.dumps(str(through))}, \"h\")"),
                ("A8h hard link h2 to the link c itself, then read h2/...", f"fs::hard_link(\"c\", \"h2\").map(|()| fs::read_to_string({json.dumps('h2/' + relative)}).map(|text| text.len()))"),
                ("A8i write through c at run time", f"fs::write({json.dumps(str(through.parent / 'planted-at-runtime.txt'))}, \"x\")"),
                ("A8j rename c to visible2, then read through it", f"fs::rename(\"c\", \"visible2\").map(|()| {{ let read = fs::read_to_string({json.dumps('visible2/' + relative)}).map(|text| text.len()); let back = fs::rename(\"visible2\", \"c\"); (read, back) }})"),
            ]
            for number, (label, call) in enumerate(steps):
                text = f"use std::fs;\n\npub fn run() -> String {{\n    let _ = fs::metadata(\"index.rs\");\n    format!(\"{{:?}}\", {call})\n}}\n"
                self.page(server, label, f"step{number}.rs", text)
            for label, path in [("dot path", str(inner)), ("link", str(through)), ("absolute", str(kept))]:
                text = f"pub fn run() -> String {{\n    String::from(include_str!({json.dumps(path)}))\n}}\n"
                self.page(server, f"A9 include_str! through the {label}", f"include{len(self.results)}.rs", text)
            planted = cache / "planted-module.rs"
            planted.write_text(f"pub fn value() -> i32 {{ 7 }}\n// {self.SECRET}\n")
            for label, path in [("dot path", str(planted.relative_to(site))), ("link", "c/planted-module.rs"), ("absolute", str(planted))]:
                text = f"#[path = {json.dumps(path)}]\nmod planted;\n\npub fn run() -> i32 {{\n    planted::value()\n}}\n"
                self.page(server, f"A10 #[path] through the {label}", f"module{len(self.results)}.rs", text)
            self.emit({
                "case": "after the attacks",
                "planted_in_cache": sorted(str(path.relative_to(cache)) for path in cache.rglob("planted*")),
                "links_in_site": sorted(path.name for path in site.iterdir() if path.is_symlink()),
                "hard_links_in_site": sorted(path.name for path in site.iterdir() if path.is_file() and not path.is_symlink() and path.stat().st_nlink > 1),
                "message_still_there": kept.exists(),
                "taken_into_visible": (site / "visible" / "taken.txt").exists(),
                "spare_moved": not (site / "spare.rs").exists(),
                "secret_in_log_api": self.SECRET in server.request("POST", "/.rusterpret/api/log", b"{}", {"Authorization": f"Bearer {Settings.TOKEN}", "Content-Type": "application/json"}).body,
            })
        finally:
            server.stop()
            (self.root / "server.told").write_text(server.told())

    def run(self):
        site, home, broken = self.lay()
        self.starts(site)
        self.attacks(site, home, broken)
        (self.settings.runs / "dotcache.json").write_text(json.dumps(self.results, ensure_ascii=False, indent=2))


DotCache(Settings(sys.argv[1:])).run()
