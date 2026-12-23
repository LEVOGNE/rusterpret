import subprocess
import sys

sys.path.insert(0, __file__.rsplit("/", 1)[0])
from probe import Paths, Project, Record, Server


class Member:
    MANIFEST = Project.PLAIN + 'a = { path = "a" }\n'
    INNER = '[package]\nname = "a"\nversion = "0.1.0"\nedition = "2024"\n'

    def run(self):
        record = Record("01-member-layout")
        project = Project("member", manifest=self.MANIFEST, lock=False, files={"a/Cargo.toml": self.INNER, "a/src/lib.rs": "pub fn value() -> i32 {\n    7\n}\n"})
        project.put("index.rs", "pub fn run() -> i32 {\n    rusterpret_test_optional::value() + a::value()\n}\n")
        project.locked()
        server = Server(project, 24480).ready()
        try:
            record.note("GET / -> " + server.get("/").short())
            listed = subprocess.run(["find", str(Paths.CACHE), "-path", "*manifests*"], capture_output=True, text=True).stdout
            record.note(listed)
            for line in listed.splitlines():
                if line.endswith(".toml") or line.endswith(".lock"):
                    record.note("=== " + line + "\n" + open(line).read())
            record.note(server.told())
        finally:
            server.stop()


Member().run()
