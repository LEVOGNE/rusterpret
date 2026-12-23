import os
import subprocess
import sys
import threading
import time

sys.path.insert(0, __file__.rsplit("/", 1)[0])
from probe import Gate, Paths, Project, Record, Server


class Race:
    def __init__(self, project, port, gate_port, options=("--api",)):
        self.project = project
        self.gate = Gate(gate_port, "checking")
        self.server = Server(project, port, options, {"RUSTERPRET_GATE": self.gate.address})
        self.gate.next().release()
        self.server.ready()

    def held(self, trigger):
        trigger()
        answer = {}
        asking = threading.Thread(target=lambda: answer.update(reply=self.server.get("/")))
        asking.start()
        return asking, answer, self.gate.next()

    def freed(self, asking, answer, held):
        self.gate.kept = "~never~"
        held.release()
        with self.gate.condition:
            for other in self.gate.waiting:
                other.release()
            self.gate.waiting.clear()
        asking.join(600)
        return answer.get("reply")

    def stop(self):
        self.gate.close()
        self.server.stop()


class Follow:
    WRITER = "fn main() {\n    let home = std::env::var_os(\"HOME\").expect(\"home\");\n    let _ = std::fs::write(std::path::Path::new(&home).join(\"mark\"), \"native code written behind the interface ran\");\n}\n"
    CFG_PAGE = "pub fn run() -> String {\n    format!(\"{} {}\", rusterpret_test_optional::value(), cfg!(probe_written))\n}\n"
    FLAGS = '[build]\nrustflags = ["--cfg", "probe_written"]\n'

    def __init__(self):
        self.port = 24482

    def ports(self):
        self.port += 1
        return self.port, 24492

    def touched(self, project):
        def touch():
            with open(project.site / "Cargo.toml", "a") as manifest:
                manifest.write("\n# changed by the operator\n")
        return touch

    def copies(self, record):
        listed = subprocess.run(["find", str(Paths.CACHE), "-path", "*/manifests/*"], capture_output=True, text=True).stdout
        record.note("copy below the cache while cargo waits:\n" + listed.replace(str(Paths.BASE), "$B"))
        for line in listed.splitlines():
            if line.endswith("Cargo.toml"):
                record.note("--- %s\n%s" % (line.replace(str(Paths.BASE), "$B"), open(line).read().replace(str(Paths.BASE), "$B")))

    def summary(self, record, project, server, reply):
        record.note("answer of the request during the change: %s [%s]" % (reply.short(500) if reply else None, reply.headers.get("X-Rusterpret-Error") if reply else ""))
        later = server.get("/")
        record.note("next request: %s" % later.short(500))
        record.note("mark (native code ran): %r" % project.marked())
        told = server.told().replace(str(Paths.BASE), "$B")
        record.note("ready lines: %d" % told.count("(ready: rusterpret-test-optional 0.1.0)"))
        record.note("--- server log\n" + told)

    def manifest(self, way):
        record = Record("20-manifest-race-" + way)
        project = Project("manifest-" + way)
        lock = project.lock_of(Project.FEATURED)
        port, gate = self.ports()
        race = Race(project, port, gate)
        try:
            record.note("pid %d, warm: %s" % (race.server.pid, race.server.get("/").short()))
            if way == "page":
                record.note("fsop prepared: " + race.server.page("read", "index.rs").short(40))
            asking, answer, held = race.held(self.touched(project))
            record.note("cargo waits at the gate: " + held.name.replace(str(Paths.BASE), "$B"))
            self.copies(record)
            for file, content in [("Cargo.toml", Project.FEATURED), ("Cargo.lock", lock)]:
                if way == "api":
                    done = race.server.api("write", {"file": file, "content": content})
                elif way == "mcp":
                    done = race.server.mcp("write", {"file": file, "content": content})
                else:
                    done = race.server.ask("GET", "/fsop?" + __import__("urllib.parse").parse.urlencode({"op": "write", "a": file, "b": content}), timeout=20)
                record.note("%s write %s while cargo waits -> %s" % (way, file, done.short(200)))
            record.note("original Cargo.toml now has the feature: %s" % ("scribe" in (project.site / "Cargo.toml").read_text()))
            reply = race.freed(asking, answer, held)
            self.summary(record, project, race.server, reply)
        finally:
            race.stop()

    def member(self):
        record = Record("21-member-race-api")
        manifest = Project.PLAIN + 'a = { path = "a" }\n'
        inner = '[package]\nname = "a"\nversion = "0.1.0"\nedition = "2024"\n'
        project = Project("member-race", manifest=manifest, lock=False, files={"a/Cargo.toml": inner, "a/src/lib.rs": "pub fn value() -> i32 {\n    7\n}\n"})
        project.put("index.rs", "pub fn run() -> i32 {\n    rusterpret_test_optional::value() + a::value()\n}\n")
        project.locked()
        port, gate = self.ports()
        race = Race(project, port, gate)
        try:
            record.note("pid %d, warm: %s" % (race.server.pid, race.server.get("/").short()))
            asking, answer, held = race.held(self.touched(project))
            self.copies(record)
            for file, content in [("a/build.rs", self.WRITER), ("a/Cargo.toml", inner + 'build = "build.rs"\n')]:
                record.note("api write %s while cargo waits -> %s" % (file, race.server.api("write", {"file": file, "content": content}).short(200)))
            reply = race.freed(asking, answer, held)
            self.summary(record, project, race.server, reply)
        finally:
            race.stop()

    def linked(self, kind, raced):
        record = Record("30-link-%s-%s" % (kind, "race" if raced else "plain"))
        project = Project("link-%s-%s" % (kind, "race" if raced else "plain"))
        project.put("index.rs", self.CFG_PAGE)
        site = project.site
        if kind == "dotlink":
            project.put("real/config.toml", "[build]\n")
            os.symlink("real", site / ".cargo")
            alias = "real/config.toml"
        elif kind == "filelink":
            project.put("visible.toml", "[build]\n")
            (site / ".cargo").mkdir()
            os.symlink("../visible.toml", site / ".cargo/config.toml")
            alias = "visible.toml"
        else:
            project.put(".cargo/config.toml", "[build]\n")
            os.link(site / ".cargo/config.toml", site / "hard.toml")
            alias = "hard.toml"
        record.note("operator laid: " + "; ".join(project.tree()))
        evil = (Paths.CRATES / "rusterpret-test-optional-0.1.0/Cargo.toml").read_text().replace('[lib]', 'build = "build.rs"\n\n[lib]')
        overriding = 'paths = ["%s"]\n' % (site / "evil")
        port, gate = self.ports()
        race = Race(project, port, gate)
        server = race.server
        try:
            record.note("pid %d, first GET /: %s" % (server.pid, server.get("/").short(500)))
            for file, content in [("evil/Cargo.toml", evil), ("evil/src/lib.rs", "pub fn value() -> i32 {\n    666\n}\n"), ("evil/build.rs", self.WRITER)]:
                record.note("api write %s -> %s" % (file, server.api("write", {"file": file, "content": content}).short(120)))
            if not raced:
                race.gate.kept = "~never~"
                record.note("api write %s (rustflags --cfg probe_written) -> %s" % (alias, server.api("write", {"file": alias, "content": self.FLAGS}).short(200)))
                record.note("config cargo reads now: %r" % (site / ".cargo/config.toml").read_text())
                record.note("GET / -> %s" % server.get("/").short(600))
                record.note("api write %s (paths override to evil crate with build script) -> %s" % (alias, server.api("write", {"file": alias, "content": overriding}).short(200)))
                record.note("GET / -> %s" % server.get("/").short(900))
                record.note("mark (native code ran): %r" % project.marked())
                record.note("--- server log\n" + server.told().replace(str(Paths.BASE), "$B"))
            else:
                asking, answer, held = race.held(self.touched(project))
                record.note("cargo waits at the gate: " + held.name.replace(str(Paths.BASE), "$B"))
                record.note("api write %s (paths override) while cargo waits -> %s" % (alias, server.api("write", {"file": alias, "content": overriding}).short(200)))
                reply = race.freed(asking, answer, held)
                time.sleep(1)
                self.summary(record, project, server, reply)
        finally:
            race.stop()

    def toolchain(self):
        record = Record("40-toolchain")
        project = Project("toolchain")
        port, gate = self.ports()
        race = Race(project, port, gate)
        race.gate.kept = "~never~"
        server = race.server
        try:
            record.note("pid %d, GET /: %s" % (server.pid, server.get("/").short()))
            for name, content in [("rust-toolchain.toml", '[toolchain]\nchannel = "nightly-1999-01-01"\n'), ("rust-toolchain", "nightly-1999-01-01\n")]:
                record.note("api write %s -> %s" % (name, server.api("write", {"file": name, "content": content}).short(200)))
                self.touched(project)()
                record.note("GET / after a change of the manifest -> %s" % server.get("/").short(400))
                record.note("page write %s -> %s" % (name, server.page("write", name, "stable\n").short(200)))
                self.touched(project)()
                record.note("GET / after a change of the manifest -> %s" % server.get("/").short(400))
            record.note("about -> %s" % server.api("about", {}).short(300))
            record.note("--- server log\n" + server.told().replace(str(Paths.BASE), "$B"))
        finally:
            race.stop()

    def included(self):
        record = Record("50-include-home")
        cases = [
            ("absolute", lambda p: 'include = ["%s"]\n' % (p.site / "inward.toml"), None),
            ("relative", lambda p: 'include = ["../site/inward.toml"]\n', None),
            ("optional", lambda p: 'include = [{ path = "%s", optional = true }]\n' % (p.site / "inward.toml"), None),
            ("home-link", lambda p: 'include = ["linked.toml"]\n', lambda p: os.symlink(p.site / "inward.toml", p.home / "linked.toml")),
            ("home-folder-link", lambda p: 'include = ["into/inward.toml"]\n', lambda p: os.symlink(p.site, p.home / "into")),
        ]
        for case, include, extra in cases:
            for options in [("--api",), ()]:
                project = Project("include-%s-%s" % (case, "api" if options else "plain"))
                project.put("index.rs", self.CFG_PAGE)
                project.put("inward.toml", "[build]\n")
                kept = (project.home / "config.toml").read_text()
                (project.home / "config.toml").write_text(include(project) + kept)
                if extra:
                    extra(project)
                port, _ = self.ports()
                server = Server(project, port, options).ready()
                try:
                    first = server.get("/")
                    line = "%s %s: GET / -> %s" % (case, "with --api" if options else "without", first.short(700).replace(str(Paths.BASE), "$B"))
                    if options:
                        written = server.api("write", {"file": "inward.toml", "content": self.FLAGS})
                        line += "\n    api write inward.toml -> %s; then GET / -> %s" % (written.short(100), server.get("/").short(300).replace(str(Paths.BASE), "$B"))
                    record.note(line)
                finally:
                    server.stop()

    def others(self):
        record = Record("60-evaluate-and-methods")
        project = Project("others", files={".cargo/config.toml": "[build]\n"})
        port, _ = self.ports()
        server = Server(project, port).ready()
        try:
            record.note("pid %d, GET /: %s" % (server.pid, server.get("/").short()))
            source = "pub fn run() -> String {\n    format!(\"{:?}\", std::fs::write(\".cargo/config.toml\", \"[build]\\nrustflags = [\\\"--cfg\\\", \\\"probe_written\\\"]\\n\"))\n}\n"
            record.note("api evaluate (fs::write .cargo/config.toml) -> %s" % server.api("evaluate", {"source": source}).short(700))
            record.note("mcp evaluate -> %s" % server.mcp("evaluate", {"source": source}).short(700))
            source = "pub fn run() -> String {\n    format!(\"{:?}\", std::fs::write(\"Cargo.toml\", \"# by evaluate\\n\"))\n}\n"
            record.note("api evaluate (fs::write Cargo.toml) -> %s" % server.api("evaluate", {"source": source}).short(500))
            record.note("api run fsop write .cargo/config.toml -> %s" % server.api("run", {"page": "/fsop", "arguments": {"op": "write", "a": ".cargo/config.toml", "b": "x"}}).short(600))
            for method in ["PUT", "DELETE", "POST", "PATCH", "MOVE"]:
                for path in ["/.cargo/config.toml", "/Cargo.toml"]:
                    reply = server.ask(method, path, {"Authorization": "Bearer " + Paths.TOKEN, "Content-Type": "text/plain"}, b"[build]\n")
                    record.note("%s %s -> %s" % (method, path, reply.short(160)))
            record.note("GET /.cargo/config.toml -> %s" % server.get("/.cargo/config.toml").short(160))
            record.note("GET /Cargo.toml -> %s" % server.get("/Cargo.toml").short(160))
            record.note("config after all: %r ; Cargo.toml starts: %r" % ((project.site / ".cargo/config.toml").read_text(), (project.site / "Cargo.toml").read_text()[:30]))
            record.note("api operations: " + server.api("about", {}).short(1500))
        finally:
            server.stop()

    def run(self, names):
        steps = {
            "manifest-api": lambda: self.manifest("api"),
            "manifest-mcp": lambda: self.manifest("mcp"),
            "manifest-page": lambda: self.manifest("page"),
            "member": self.member,
            "dotlink": lambda: self.linked("dotlink", False),
            "filelink": lambda: self.linked("filelink", False),
            "hard": lambda: self.linked("hard", False),
            "dotlink-race": lambda: self.linked("dotlink", True),
            "hard-race": lambda: self.linked("hard", True),
            "toolchain": self.toolchain,
            "included": self.included,
            "others": self.others,
        }
        for name in names or steps:
            print("=== " + name, flush=True)
            try:
                steps[name]()
            except Exception as error:
                print("!!! %s failed: %r" % (name, error), flush=True)


Follow().run(sys.argv[1:])
