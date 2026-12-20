import json
import re
import os
import shutil
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from rig import Rig


class Reads:
    LEAK = "OUTSIDE-SECRET-7788"
    KINDS = {
        "str": 'pub fn got() -> String {{ format!("str:{{}}", include_str!("{T}")) }}\n',
        "bytes": 'pub fn got() -> String {{ format!("bytes:{{}}", String::from_utf8_lossy(include_bytes!("{T}"))) }}\n',
        "include": 'include!("{T}");\npub fn got() -> String {{ String::from("include") }}\n',
        "path": '#[path = "{T}"]\nmod taken;\npub fn got() -> String {{ String::from("path") }}\n',
        "doc": '#[doc = include_str!("{T}")]\npub fn got() -> String {{ String::from("doc") }}\n',
        "visual": '#![debugger_visualizer(gdb_script_file = "{T}")]\npub fn got() -> String {{ String::from("visual") }}\n',
        "macro": 'macro_rules! taken {{ ($a:expr, $b:expr) => {{ include_str!(concat!($a, $b)) }} }}\npub fn got() -> String {{ format!("macro:{{}}", taken!("{T1}", "{T2}")) }}\n',
        "manifest": 'pub fn got() -> String {{ format!("manifest:{{}}", include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/{T}"))) }}\n',
    }
    PAGE = "pub fn run(x: i32) -> String {\n    format!(\"{x}:{}\", atk::got())\n}\n"

    def __init__(self, work, binary, port, cache, out):
        self.rig = Rig(work, binary, port, cache=cache).fresh()
        self.work = self.rig.work
        self.out = Path(out)
        self.outside = self.work / "outside"
        self.target = self.outside / "target"
        self.nonce = 0
        self.rows = []

    def styles(self):
        crate = self.rig.home / "vendor" / "atk-0.1.0"
        return {
            "absolute": (str(self.target), None),
            "dots": ("../../../../outside/target", None),
            "link": ("link", ("src/link", self.target)),
            "folderlink": ("out/target", ("src/out", self.outside)),
            "placeholder": ("<cargo-home>/vendor/atk-0.1.0/../../../outside/target", None),
            "procroot": (f"/proc/self/root{self.target}", None),
            "manifest": ("../../../outside/target", None),
        }

    def state(self, name):
        if self.target.is_symlink() or self.target.is_file():
            self.target.unlink()
        elif self.target.is_dir():
            shutil.rmtree(self.target)
        self.outside.mkdir(exist_ok=True)
        content = f'pub const LEAK: &str = "{self.LEAK}";\n'
        if name == "file":
            self.target.write_text(content)
        elif name == "folder":
            self.target.mkdir()
        elif name == "link":
            (self.outside / "real").write_text(content)
            self.target.symlink_to(self.outside / "real")

    def source(self, kind, written):
        middle = len(written) // 2
        return self.KINDS[kind].format(T=written, T1=written[:middle], T2=written[middle:])

    def case(self, label, kind, written, link=None, extra=None):
        self.nonce += 1
        name = f"atk{self.nonce}"
        written = written.replace("atk-0.1.0", f"{name}-0.1.0")
        files = {"src/lib.rs": self.source(kind, written), "src/inner.rs": 'pub const INNER: &str = "inner";\n'}
        files.update(extra or {})
        crate = self.rig.crate(name, files)
        if link:
            os.symlink(link[1], crate / link[0])
        self.rig.page(self.PAGE.replace("atk::", f"{name}::"), [name])
        status, body = self.rig.run(1)
        described = self.rig.posted("describe", {"page": "/"})
        plain = lambda text: re.sub(r"atk\d+", "atk", re.sub(r'"(X-Rusterpret-Version|version)":"?\d+"?', "", text))
        self.rows.append((label, status, plain(body), described[0], plain(described[1])))
        leaked = self.LEAK in body or self.LEAK in described[1]
        try:
            inner = json.loads(body)
            short = f"{inner.get('status')} {inner.get('body', '')[:230]!r}"
        except ValueError:
            short = body[:200]
        print(f"{label}\t{status}\t{'LEAK ' if leaked else ''}{short}", flush=True)

    def main(self):
        self.state("file")
        self.rig.crate("other", {"src/lib.rs": 'pub const OTHER: &str = "OTHER-CRATE-3344";\n'})
        (self.rig.home / "credentials.toml").write_text('[registry]\ntoken = "CRED-5566"\n')
        self.rig.crate("atk0", {"src/lib.rs": 'pub fn got() -> String { String::from("first") }\n'})
        self.rig.page(self.PAGE.replace("atk::", "atk0::"), ["atk0"])
        pid = self.rig.start()
        print("server", pid, flush=True)
        try:
            self.case("control-first", "str", "inner.rs")
            for kind in self.KINDS:
                if kind != "manifest":
                    self.case(f"control\t{kind}", kind, "inner.rs")
            self.case("control\tmanifest", "manifest", "src/inner.rs")
            for state in ("file", "missing", "folder", "link"):
                self.state(state)
                for style, (written, link) in self.styles().items():
                    for kind in self.KINDS:
                        if (kind == "manifest") != (style == "manifest"):
                            continue
                        self.case(f"{state}\t{style}\t{kind}", kind, written, link)
            self.state("file")
            fixed = {
                "cmdline": "/proc/self/cmdline",
                "environ-self": "/proc/self/environ",
                "environ-server": f"/proc/{pid}/environ",
                "hostname": "/etc/hostname",
                "credentials": "../../../credentials.toml",
                "credentials-placeholder": "<cargo-home>/credentials.toml",
                "cwd": "/proc/self/cwd/Cargo.toml",
                "stdin": "/dev/stdin",
                "other-crate": "../../other-0.1.0/src/lib.rs",
                "other-placeholder": "<cargo-home>/vendor/other-0.1.0/src/lib.rs",
                "site": "../../../../site/index.rs",
                "site-absolute": str(self.rig.site / "index.rs"),
                "own-absolute": str(self.rig.home / "vendor" / "atk-0.1.0" / "src" / "inner.rs"),
                "own-placeholder": "<cargo-home>/vendor/atk-0.1.0/src/inner.rs",
                "own-dotfile": "../.cargo-checksum.json",
            }
            for name, written in fixed.items():
                for kind in ("str", "bytes", "include", "path", "visual"):
                    self.case(f"fixed\t{name}\t{kind}", kind, written)
            log = self.rig.posted("log", {})
            self.rows.append(("log", log[0], log[1], 0, ""))
        finally:
            print(self.rig.stop())
        self.out.write_text("".join("\t".join(json.dumps(cell) if isinstance(cell, str) and index > 0 else str(cell) for index, cell in enumerate(row)) + "\n" for row in self.rows))
        texts = {"answers": self.out.read_text(), "server": self.rig.log.read_text()}
        for needle in (self.LEAK, "CRED-5566", "OTHER-CRATE-3344"):
            for where, text in texts.items():
                rows = [row.split("\t")[0:3] for row in text.splitlines() if needle in row]
                print(f"needle {needle} in {where}: {len(rows)} rows {rows[:12]}")
        print("\n".join(self.rig.searched(texts)) or "no path or secret found")
        self.oracle()

    def oracle(self):
        groups = {}
        for label, status, body, dstatus, described in self.rows:
            parts = label.split("\t")
            if len(parts) == 3 and parts[0] in ("file", "missing", "folder", "link"):
                groups.setdefault((parts[1], parts[2]), {})[parts[0]] = (status, body, dstatus, described)
        for key, states in sorted(groups.items()):
            distinct = {}
            for state, answer in states.items():
                distinct.setdefault(answer, []).append(state)
            verdict = "same" if len(distinct) == 1 else "DIFFERENT " + " | ".join(",".join(v) for v in distinct.values())
            print(f"oracle\t{key[0]}\t{key[1]}\t{verdict}")


Reads(*sys.argv[1:6]).main()
