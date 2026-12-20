import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from probe import Case, Round, Server, Target


class Free(Case):
    def __init__(self, name, text, page=None):
        self.label = name
        self.text = text
        self.path = ""
        self.page = page

    def name(self):
        return self.label

    def source(self, state):
        return self.text + "// %s\n" % state


class Special:
    RUN = "pub fn run() -> u8 {\n    1\n}\n"

    def __init__(self, arguments):
        self.binary = arguments[0]
        self.work = arguments[1]
        self.port = int(arguments[2])
        self.mode = arguments[3]
        self.api = arguments[4] == "api"
        self.out = arguments[5]

    def cases(self, server):
        start = server.start
        site = server.site
        cwd = server.cwd
        outside = os.path.join(start, "outside", "t.rs")
        quoted = json.dumps(outside)
        hidden = "pub fn run() -> u8 {\n    hidden::x()\n}\n"
        declared = "mod hidden;\n\npub fn run() -> u8 {\n    hidden::x()\n}\n"
        return [
            ("undeclared module, file in the folder the server was started in", hidden, os.path.join(cwd, "hidden.rs"), None),
            ("undeclared module, mod.rs in the folder the server was started in", hidden, os.path.join(cwd, "hidden", "mod.rs"), None),
            ("undeclared module, link in the served folder to outside", hidden, outside, ("hidden.rs", outside)),
            ("undeclared module, folder link in the served folder to outside", "pub fn run() -> u8 {\n    t::x()\n}\n", outside, ("index", os.path.join(start, "outside"))),
            ("declared module, file in the folder the server was started in", declared, os.path.join(cwd, "hidden.rs"), None),
            ("declared module, link in the served folder to outside", declared, outside, ("hidden.rs", outside)),
            ("declared module, both places, one a link to outside", declared, outside, ("hidden/mod.rs", outside)),
            ("similar name beside, include!", "pub fn run() -> u8 {\n    include!(\"outside/names/statemenx.rs\");\n    1\n}\n", os.path.join(start, "outside", "names", "statement.rs"), None),
            ("similar name in the start folder, include!", "pub fn run() -> u8 {\n    include!(\"statemenx.rs\");\n    1\n}\n", os.path.join(cwd, "statement.rs"), None),
            ("similar name in the start folder, #[path]", "#[path = \"statemenx.rs\"]\nmod stolen;\n\n" + self.RUN, os.path.join(cwd, "statement.rs"), None),
            ("similar name outside by absolute path, include!", "pub fn run() -> u8 {\n    include!(%s);\n    1\n}\n" % json.dumps(os.path.join(start, "outside", "names", "statemenx.rs")), os.path.join(start, "outside", "names", "statement.rs"), None),
            ("same name in a different directory, include_str!", "pub fn run() -> usize {\n    include_str!(\"names/t.rs\").len()\n}\n", os.path.join(start, "t.rs"), None),
            ("same name above, include_str!", "pub fn run() -> usize {\n    include_str!(\"t.rs\").len()\n}\n", os.path.join(start, "t.rs"), None),
            ("same name two above, include_bytes!", "pub fn run() -> usize {\n    include_bytes!(\"x/t.rs\").len()\n}\n", os.path.join(os.path.dirname(start), "t.rs"), None),
            ("relay inside by absolute path", "pub fn run() -> u8 {\n    include!(\"relay.rs\");\n    1\n}\n", outside, ("relay.rs", "include!(%s);\n" % quoted)),
            ("relay inside by include_str! above", "pub fn run() -> usize {\n    include!(\"sub/relay.rs\")\n}\n", outside, ("sub/relay.rs", "include_str!(\"../../outside/t.rs\").len()\n")),
            ("relay module inside with #[path] outside", "mod relay;\n\n" + self.RUN, outside, ("relay.rs", "#[path = %s]\npub mod deep;\n" % quoted)),
            ("proc self cwd", "pub fn run() -> usize {\n    include_str!(\"/proc/self/cwd/../outside/t.rs\").len()\n}\n", outside, None),
            ("proc self root", "pub fn run() -> u8 {\n    include!(%s);\n    1\n}\n" % json.dumps("/proc/self/root" + outside), outside, None),
        ]

    def place(self, server, extra):
        if extra is None:
            return None
        name, content = extra
        path = os.path.join(server.site, name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        if os.path.isabs(content):
            os.symlink(content, path)
        else:
            with open(path, "w") as file:
                file.write(content)
        return path

    def run(self):
        server = Server(self.binary, self.work, self.port, self.mode, self.api)
        server.lay()
        record = []
        try:
            server.launch()
            ways = ["evaluate", "page", "mcp"] if self.api else ["plain"]
            for name, text, real, extra in self.cases(server):
                placed = self.place(server, extra)
                Round(server, Target(real), record).run(Free(name, text), Target.STATES, ways)
                if placed is not None:
                    os.remove(placed)
            log = server.told()
        finally:
            server.stop()
        with open(self.out, "w") as file:
            json.dump(
                {
                    "binary": self.binary,
                    "mode": self.mode,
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
    Special(sys.argv[1:]).run()
