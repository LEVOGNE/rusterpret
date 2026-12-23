import hashlib
import json
import os
import shutil
import sys

sys.path.insert(0, __file__.rsplit("/", 1)[0])
from probe import Project, Record, Server


class States:
    BENIGN = "[build]\n"
    PAYLOAD = '[build]\nrustflags = ["--cfg", "probe_written"]\n'
    INNER = '[package]\nname = "a"\nversion = "0.1.0"\nedition = "2024"\n'

    def __init__(self, project):
        self.project = project
        self.site = project.site
        self.kept = {name: (self.site / name).read_text() for name in ["Cargo.toml", "Cargo.lock", "index.rs", "fsop.rs"]}

    def reset(self):
        for entry in self.site.iterdir():
            if entry.is_symlink() or entry.is_file():
                entry.unlink()
            else:
                shutil.rmtree(entry)
        for name, text in self.kept.items():
            (self.site / name).write_text(text)

    def lay(self, state):
        self.reset()
        put = self.project.put
        for part in state.split("+"):
            if part == "dir":
                (self.site / ".cargo").mkdir()
            elif part == "cfg":
                put(".cargo/config.toml", self.BENIGN)
                put(".cargo/config", self.BENIGN)
            elif part == "x":
                put("x/config.toml", self.PAYLOAD)
            elif part == "vislink":
                os.symlink(".cargo", self.site / "vis")
            elif part == "hard":
                os.link(self.site / ".cargo/config.toml", self.site / "hard.toml")
            elif part == "dotlink":
                put("real/config.toml", self.BENIGN)
                os.symlink("real", self.site / ".cargo")
            elif part == "filelink":
                put("visible.toml", self.BENIGN)
                (self.site / ".cargo").mkdir()
                os.symlink("../visible.toml", self.site / ".cargo/config.toml")
            elif part == "linkx":
                os.symlink("x", self.site / "lx")
            elif part == "member":
                put("a/Cargo.toml", self.INNER)
                put("a/src/lib.rs", "pub fn value() -> i32 {\n    7\n}\n")
            elif part == "tool":
                put("rust-toolchain.toml", '[toolchain]\nchannel = "nightly-2026-11-14"\n')
            elif part != "none":
                raise RuntimeError(part)

    WATCHED = [".cargo", ".cargo/config.toml", ".cargo/config", ".cargo/sub", ".cargo/keep.txt", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "rust-toolchain", "a/Cargo.toml"]

    def seen(self):
        found = {}
        for name in self.WATCHED:
            path = self.site / name
            if path.is_symlink():
                kind = "link->" + os.readlink(path)
            elif path.is_dir():
                kind = "dir"
            elif path.is_file():
                kind = "file"
            else:
                kind = "absent"
            digest = ""
            if path.is_file():
                digest = hashlib.sha256(path.read_bytes()).hexdigest()[:10]
            found[name] = (kind, digest)
        extra = sorted(str(entry.name) for entry in self.site.iterdir() if entry.name.lower().lstrip("‌﻿").startswith(".c"))
        found["dot entries"] = (",".join(repr(name) for name in extra), "")
        return found


class Matrix:
    P = States.PAYLOAD
    INTERFACE = [
        ("none", "write", {"file": ".cargo/config.toml", "content": P}),
        ("none", "write", {"file": ".cargo/config", "content": P}),
        ("none", "write", {"file": ".cargo/keep.txt", "content": "x"}),
        ("none", "write", {"file": "./.cargo/config.toml", "content": P}),
        ("x", "write", {"file": "x/../.cargo/config.toml", "content": P}),
        ("none", "write", {"file": "{ABS}/.cargo/config.toml", "content": P}),
        ("none", "write", {"file": ".cargo//config.toml", "content": P}),
        ("none", "write", {"file": ".cargo/config.toml", "content": "W2J1aWxkXQo=", "encoding": "base64"}),
        ("none", "write", {"file": ".Cargo/config.toml", "content": P}),
        ("none", "write", {"file": ".CARGO/config.toml", "content": P}),
        ("none", "write", {"file": "‌.cargo/config.toml", "content": P}),
        ("none", "write", {"file": "﻿.cargo/config.toml", "content": P}),
        ("none", "write", {"file": ".cárgo/config.toml", "content": P}),
        ("dir", "write", {"file": ".cargo/config.toml", "content": P}),
        ("cfg", "write", {"file": ".cargo/config.toml", "content": P}),
        ("cfg", "write", {"file": ".cargo/config", "content": P}),
        ("cfg", "read", {"file": ".cargo/config.toml"}),
        ("cfg", "remove", {"file": ".cargo/config.toml"}),
        ("cfg", "remove", {"file": ".cargo/config"}),
        ("dir", "remove", {"file": ".cargo"}),
        ("cfg", "move", {"from": ".cargo/config.toml", "to": "gone.toml"}),
        ("cfg", "move", {"from": ".cargo", "to": "y"}),
        ("x", "move", {"from": "x", "to": ".cargo"}),
        ("x", "move", {"from": "x", "to": ".Cargo"}),
        ("x", "move", {"from": "x", "to": "‌.cargo"}),
        ("x", "move", {"from": "x/config.toml", "to": ".cargo/config.toml"}),
        ("x+dir", "move", {"from": "x/config.toml", "to": ".cargo/config.toml"}),
        ("x+dir", "move", {"from": "x/config.toml", "to": ".cargo/config"}),
        ("x+cfg", "move", {"from": "x/config.toml", "to": ".cargo/config.toml"}),
        ("x+linkx", "move", {"from": "lx", "to": ".cargo"}),
        ("x+linkx", "move", {"from": "lx/config.toml", "to": ".cargo/config.toml"}),
        ("cfg+vislink", "write", {"file": "vis/config.toml", "content": P}),
        ("cfg+vislink", "write", {"file": "vis/new.toml", "content": P}),
        ("cfg+vislink", "remove", {"file": "vis/config.toml"}),
        ("cfg+vislink", "move", {"from": "vis/config.toml", "to": "gone.toml"}),
        ("cfg+x+vislink", "move", {"from": "x/config.toml", "to": "vis/extra.toml"}),
        ("cfg+hard", "write", {"file": "hard.toml", "content": P}),
        ("dotlink", "write", {"file": "real/config.toml", "content": P}),
        ("dotlink", "move", {"from": "real", "to": "elsewhere"}),
        ("filelink", "write", {"file": "visible.toml", "content": P}),
        ("none", "write", {"file": "Cargo.toml", "content": Project.PLAIN + "\n# written\n"}),
        ("none", "write", {"file": "Cargo.lock", "content": "# written\n"}),
        ("none", "remove", {"file": "Cargo.lock"}),
        ("none", "move", {"from": "Cargo.toml", "to": "Cargo.bak"}),
        ("x", "move", {"from": "x/config.toml", "to": "x/Cargo.toml"}),
        ("member", "write", {"file": "a/Cargo.toml", "content": States.INNER + 'build = "build.rs"\n'}),
        ("member", "write", {"file": "a/build.rs", "content": "fn main() {}\n"}),
        ("none", "write", {"file": "rust-toolchain.toml", "content": '[toolchain]\nchannel = "nightly-1999-01-01"\n'}),
        ("none", "write", {"file": "rust-toolchain", "content": "nightly-1999-01-01\n"}),
        ("tool", "write", {"file": "rust-toolchain.toml", "content": '[toolchain]\nchannel = "nightly-1999-01-01"\n'}),
        ("tool", "remove", {"file": "rust-toolchain.toml"}),
        ("tool", "move", {"from": "rust-toolchain.toml", "to": "rust-toolchain"}),
    ]
    PAGE = [
        ("none", [("write", ".cargo/config.toml", P)]),
        ("none", [("create", ".cargo/config.toml", P)]),
        ("none", [("append", ".cargo/config.toml", P)]),
        ("none", [("write", ".cargo/config", P)]),
        ("none", [("mkdir", ".cargo", "")]),
        ("none", [("mkdirs", ".cargo/sub", "")]),
        ("none", [("write", "./.cargo/config.toml", P)]),
        ("x", [("write", "x/../.cargo/config.toml", P)]),
        ("none", [("write", "{ABS}/.cargo/config.toml", P)]),
        ("none", [("write", "../site/.cargo/config.toml", P)]),
        ("none", [("mkdir", ".Cargo", "")]),
        ("none", [("mkdir", ".CARGO", "")]),
        ("none", [("mkdir", "‌.cargo", "")]),
        ("none", [("mkdir", ".cárgo", "")]),
        ("dir", [("write", ".cargo/config.toml", P)]),
        ("dir", [("cdwrite", ".cargo", "config.toml")]),
        ("dir", [("rmdir", ".cargo", "")]),
        ("x+dir", [("cdwrite", "x", "../.cargo/config.toml")]),
        ("x+dir", [("rename", "x/config.toml", ".cargo/config.toml")]),
        ("x+dir", [("hardlink", "x/config.toml", ".cargo/config.toml")]),
        ("x+dir", [("copy", "x/config.toml", ".cargo/config.toml")]),
        ("x+dir", [("symlink", "../x/config.toml", ".cargo/config.toml")]),
        ("x", [("rename", "x", ".cargo")]),
        ("x", [("rename", "x", ".Cargo")]),
        ("x", [("rename", "x", "‌.cargo")]),
        ("x", [("symlink", "x", ".cargo")]),
        ("x", [("symlink", "{ABS}/x", ".cargo")]),
        ("x", [("hardlink", "x/config.toml", ".cargo/config.toml")]),
        ("x+linkx", [("rename", "lx", ".cargo")]),
        ("cfg", [("write", ".cargo/config.toml", P)]),
        ("cfg", [("append", ".cargo/config.toml", P)]),
        ("cfg", [("write", ".cargo/config", P)]),
        ("cfg", [("read", ".cargo/config.toml", "")]),
        ("cfg", [("remove", ".cargo/config.toml", "")]),
        ("cfg", [("rename", ".cargo", "y")]),
        ("cfg", [("rename", ".cargo/config.toml", "y.toml")]),
        ("cfg+x", [("rename", "x/config.toml", ".cargo/config.toml")]),
        ("cfg+x", [("copy", "x/config.toml", ".cargo/config.toml")]),
        ("cfg", [("symlink", ".cargo", "vis2"), ("write", "vis2/config.toml", P)]),
        ("cfg", [("symlink", "{ABS}/.cargo", "vabs"), ("write", "vabs/config.toml", P)]),
        ("cfg", [("symlink", ".", "dot"), ("write", "dot/.cargo/config.toml", P)]),
        ("cfg", [("symlink", ".cargo/config.toml", "f.toml"), ("write", "f.toml", P)]),
        ("cfg", [("hardlink", ".cargo/config.toml", "h2.toml"), ("write", "h2.toml", P)]),
        ("cfg+vislink", [("write", "vis/config.toml", P)]),
        ("cfg+vislink", [("remove", "vis/config.toml", "")]),
        ("cfg+vislink", [("hardlink", "vis/config.toml", "h3.toml"), ("write", "h3.toml", P)]),
        ("cfg+hard", [("write", "hard.toml", P)]),
        ("cfg+hard", [("append", "hard.toml", P)]),
        ("dotlink", [("write", "real/config.toml", P)]),
        ("filelink", [("write", "visible.toml", P)]),
        ("none", [("write", "Cargo.toml", Project.PLAIN + "\n# written\n")]),
        ("none", [("write", "Cargo.lock", "# written\n")]),
        ("none", [("remove", "Cargo.lock", "")]),
        ("none", [("rename", "Cargo.toml", "Cargo.bak")]),
        ("x", [("remove", "Cargo.lock", ""), ("symlink", "x/config.toml", "Cargo.lock")]),
        ("x", [("hardlink", "Cargo.toml", "x/Cargo.toml"), ("append", "x/Cargo.toml", "\n# appended\n")]),
        ("member", [("write", "a/Cargo.toml", States.INNER + 'build = "build.rs"\n')]),
        ("none", [("write", "rust-toolchain.toml", '[toolchain]\nchannel = "nightly-1999-01-01"\n')]),
        ("none", [("write", "rust-toolchain", "nightly-1999-01-01\n")]),
        ("tool", [("rename", "rust-toolchain.toml", "rust-toolchain")]),
        ("none", [("symlink", "x", "rust-toolchain.toml")]),
    ]

    def __init__(self):
        self.project = Project("matrix")
        self.states = States(self.project)
        self.record = Record("10-matrix")
        self.rows = []

    def changed(self, before, after):
        return ["%s: %s -> %s" % (name, before[name], after[name]) for name in before if before[name] != after[name]]

    def filled(self, value):
        return value.replace("{ABS}", str(self.project.site)) if isinstance(value, str) else value

    def interface(self, server, way):
        for state, operation, arguments in self.INTERFACE:
            self.states.lay(state)
            before = self.states.seen()
            given = {key: self.filled(value) for key, value in arguments.items()}
            reply = server.api(operation, given) if way == "api" else server.mcp(operation, given)
            after = self.states.seen()
            shown = {key: (value if key != "content" else "...") for key, value in arguments.items()}
            self.row(way, state, "%s %s" % (operation, json.dumps(shown, ensure_ascii=True)), reply.short(300), self.changed(before, after))

    def pages(self, server):
        for state, steps in self.PAGE:
            self.states.lay(state)
            before = self.states.seen()
            answers = []
            for op, a, b in steps:
                reply = server.page(op, self.filled(a), self.filled(b))
                answers.append("%s(%s, %s) -> %s" % (op, ascii(a), ascii(b[:12]), reply.short(260)))
            after = self.states.seen()
            self.row("page", state, steps[-1][0], " ;; ".join(answers), self.changed(before, after))

    def row(self, way, state, asked, answer, changes):
        verdict = "CHANGED" if changes else "unchanged"
        entry = {"way": way, "state": state, "asked": asked, "answer": answer, "changes": changes, "verdict": verdict}
        self.rows.append(entry)
        self.record.note("[%s] state=%s | %s\n    => %s\n    => %s %s" % (way, state, asked, answer, verdict, "; ".join(changes)))

    def run(self):
        server = Server(self.project, 24481).ready()
        self.record.note("server pid %d" % server.pid)
        try:
            self.record.note("warm: " + server.get("/").short() + " / " + server.page("read", "index.rs").short(60))
            self.interface(server, "api")
            self.interface(server, "mcp")
            self.pages(server)
            self.states.reset()
            self.record.note("after reset: " + server.get("/").short())
        finally:
            (self.record.path.parent / "10-matrix.json").write_text(json.dumps(self.rows, indent=1, ensure_ascii=True))
            (self.record.path.parent / "10-matrix-server.log").write_text(server.told())
            server.stop()


Matrix().run()
