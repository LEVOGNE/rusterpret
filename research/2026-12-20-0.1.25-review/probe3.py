import json
import os
import shutil
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from probe import Case, Round, Server, Target


class Project(Server):
    MANIFEST = "[package]\nname = \"unread-page\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n\n[dependencies]\nmylib = { path = \"mylib\" }\n"
    LIBRARY = "[package]\nname = \"mylib\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"

    def lay(self):
        shutil.rmtree(self.start, ignore_errors=True)
        os.makedirs(os.path.join(self.site, "mylib", "src"))
        os.makedirs(os.path.join(self.start, "outside", "names"))
        os.makedirs(os.path.join(self.start, "home"))
        os.makedirs(self.cache, exist_ok=True)
        self.put("Cargo.toml", self.MANIFEST)
        self.put("index.rs", "pub fn run() -> usize {\n    mylib::word()\n}\n")
        self.put("mylib/Cargo.toml", self.LIBRARY)
        self.page("pub fn word() -> usize {\n    1\n}\n")
        subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=self.site, check=True)

    def put(self, name, text):
        with open(os.path.join(self.site, name), "w") as file:
            file.write(text)

    def page(self, source):
        self.put("mylib/src/lib.rs", source)

    def launch(self):
        self.mode = "dot"
        Server.launch(self)


class Inside(Case):
    WORD = "pub fn word() -> usize {\n    1\n}\n"

    def __init__(self, label, text):
        self.label = label
        self.text = text
        self.path = ""

    def name(self):
        return self.label

    def source(self, state):
        return self.text + "// %s\n" % state


class Library:
    def __init__(self, arguments):
        self.binary = arguments[0]
        self.work = arguments[1]
        self.port = int(arguments[2])
        self.api = arguments[3] == "api"
        self.out = arguments[4]

    def cases(self, server):
        outside = os.path.join(server.start, "outside", "t.rs")
        quoted = json.dumps(outside)
        word = Inside.WORD
        expression = "pub fn word() -> usize {\n    include!(%s);\n    1\n}\n"
        counted = "pub fn word() -> usize {\n    %s!(%s).len()\n}\n"
        return [
            ("library include! absolute", expression % quoted, outside),
            ("library #[path] absolute", "#[path = %s]\nmod stolen;\n\n%s" % (quoted, word), outside),
            ("library include! above the project", expression % "\"../../../outside/t.rs\"", outside),
            ("library include_str! absolute", counted % ("include_str", quoted), outside),
            ("library include_bytes! above the project", counted % ("include_bytes", "\"../../../outside/t.rs\""), outside),
            ("library include! link inside", expression % "\"l.rs\"", outside),
            ("library declared module, link inside", "mod l;\n\n" + word, outside),
            ("library undeclared module, link inside (known border)", "pub fn word() -> usize {\n    l::x() as usize\n}\n", outside),
            ("library include! through a folder link and back", expression % "\"dl/../../../../present\"", os.path.join(server.start, "present")),
            ("library include_str! through a folder link and back", counted % ("include_str", "\"dl/../../../../present\""), os.path.join(server.start, "present")),
            ("library similar name outside", expression % json.dumps(os.path.join(server.start, "outside", "names", "statemenx.rs")), os.path.join(server.start, "outside", "names", "statement.rs")),
            ("library visualizer absolute", "#![debugger_visualizer(gdb_script_file = %s)]\n%s" % (quoted, word), outside),
            ("library doc include_str! absolute", "#[doc = include_str!(%s)]\n%s" % (quoted, word), outside),
        ]

    def run(self):
        server = Project(self.binary, self.work, self.port, "dot", self.api)
        server.lay()
        source = os.path.join(server.site, "mylib", "src")
        os.symlink(os.path.join(server.start, "outside", "t.rs"), os.path.join(source, "l.rs"))
        os.symlink(os.path.join(server.start, "outside"), os.path.join(source, "dl"))
        record = []
        try:
            server.launch()
            print("first", server.get("/"), flush=True)
            ways = ["page"] if self.api else ["plain"]
            for name, text, real in self.cases(server):
                Round(server, Target(real), record).run(Inside(name, text), Target.STATES, ways)
            log = server.told()
        finally:
            server.stop()
        with open(self.out, "w") as file:
            json.dump(
                {
                    "binary": self.binary,
                    "api": self.api,
                    "log_holds_secret": Target.WORD in log,
                    "log": log.replace(self.work, "<work>"),
                    "cases": json.loads(json.dumps(record).replace(self.work, "<work>")),
                },
                file,
                indent=1,
            )
        print("log holds the secret word:", Target.WORD in log)


if __name__ == "__main__":
    Library(sys.argv[1:]).run()
