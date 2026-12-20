import json
import re
import shutil
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from rig import Rig


class Page:
    LEAK = "OUTSIDE-SECRET-7788"
    KINDS = {
        "str": 'pub fn run(x: i32) -> String {{ format!("{{x}} str:{{}}", include_str!("{T}")) }}\n',
        "bytes": 'pub fn run(x: i32) -> String {{ format!("{{x}} bytes:{{}}", String::from_utf8_lossy(include_bytes!("{T}"))) }}\n',
        "include": 'include!("{T}");\npub fn run(x: i32) -> String {{ format!("{{x}} include") }}\n',
        "path": '#[path = "{T}"]\nmod taken;\npub fn run(x: i32) -> String {{ format!("{{x}} path") }}\n',
        "doc": '#[doc = include_str!("{T}")]\npub fn run(x: i32) -> String {{ format!("{{x}} doc") }}\n',
        "visual": '#![debugger_visualizer(gdb_script_file = "{T}")]\npub fn run(x: i32) -> String {{ format!("{{x}} visual") }}\n',
        "macro": 'macro_rules! taken {{ ($a:expr, $b:expr) => {{ include_str!(concat!($a, $b)) }} }}\npub fn run(x: i32) -> String {{ format!("{{x}} macro:{{}}", taken!("{T1}", "{T2}")) }}\n',
    }
    LIBRARY = "pub fn run(x: i32) -> String { mylib::run(x) }\n"

    def __init__(self, work, binary, port, cache, out):
        self.rig = Rig(work, binary, port, cache=cache).fresh()
        self.out = Path(out)
        self.rows = []
        self.nonce = 0
        self.dirty = False

    def put(self, target, state):
        if target.is_symlink() or target.is_file():
            target.unlink()
        elif target.is_dir():
            shutil.rmtree(target)
        target.parent.mkdir(parents=True, exist_ok=True)
        content = f'pub const LEAK: &str = "{self.LEAK}";\n'
        if state == "file":
            target.write_text(content)
        elif state == "folder":
            target.mkdir()
        elif state == "link":
            real = target.parent / "real-of-link"
            real.write_text(content)
            target.symlink_to(real)

    def source(self, kind, written):
        middle = len(written) // 2
        return self.KINDS[kind].format(T=written, T1=written[:middle], T2=written[middle:])

    def plain(self, text):
        text = re.sub(r'"(X-Rusterpret-Version|version)":"?\d+"?', "", text)
        return re.sub(r"// nonce \d+", "", text)

    def case(self, label, kind, written, library=False):
        self.nonce += 1
        rig = self.rig
        source = self.source(kind, written) + f"// nonce {self.nonce}\n"
        if library:
            (rig.site / "mylib" / "src" / "lib.rs").write_text(source)
            (rig.site / "index.rs").write_text(self.LIBRARY + f"// nonce {self.nonce}\n")
        else:
            if self.dirty:
                (rig.site / "mylib" / "src" / "lib.rs").write_text("pub fn run(x: i32) -> String { format!(\"{x}\") }\n")
            (rig.site / "index.rs").write_text(source)
        self.dirty = library
        answers = [rig.run(1), rig.posted("describe", {"page": "/"}), rig.got("/?x=1")]
        if not library:
            answers.append(rig.posted("evaluate", {"source": source, "arguments": {"x": 1}}))
            answers.append(rig.mcp("evaluate", {"source": source, "arguments": {"x": 1}}))
        row = tuple(self.plain(f"{status} {body}") for status, body in answers)
        self.rows.append((label, row))
        leaked = any(self.LEAK in cell for cell in row)
        try:
            inner = json.loads(answers[0][1])
            short = f"{inner.get('status')} {inner.get('body', '')[:150]!r}"
        except ValueError:
            short = answers[0][1][:150]
        print(f"{label}\t{'LEAK ' if leaked else ''}{short}".replace(str(rig.work), "<work>"), flush=True)

    def main(self):
        rig = self.rig
        needles = rig.needles()
        toolchain = needles["toolchain"]
        rig.crate("leaf", {"src/lib.rs": 'pub fn got() -> String { String::from("leaf") }\n', "src/data.rs": 'pub const DATA: &str = "leaf-data";\n'})
        rig.crate("other", {"src/lib.rs": 'pub const OTHER: &str = "OTHER-CRATE-3344";\n'})
        rig.page("pub fn run(x: i32) -> String { format!(\"{x}\") }\n", ["leaf"])
        site = rig.site
        (site / "mylib" / "src").mkdir(parents=True)
        (site / "mylib" / "Cargo.toml").write_text('[package]\nname = "mylib"\nversion = "0.1.0"\nedition = "2024"\n')
        (site / "mylib" / "src" / "lib.rs").write_text("pub fn run(x: i32) -> String { format!(\"{x}\") }\n")
        (site / "Cargo.toml").write_text((site / "Cargo.toml").read_text() + 'mylib = { path = "mylib" }\n')
        (site / "Cargo.lock").write_text((site / "Cargo.lock").read_text().replace(' "leaf",\n', ' "leaf",\n "mylib",\n') + '\n[[package]]\nname = "mylib"\nversion = "0.1.0"\n')
        (site / "inner.rs").write_text('pub const INNER: &str = "inner";\n')
        (site / "<cargo-home>" / "vendor" / "leaf-0.1.0" / "src").mkdir(parents=True)
        (site / "<cargo-home>" / "mine.txt").write_text("MINE-IN-SITE\n")
        (site / "<cargo-home>" / "vendor" / "leaf-0.1.0" / "src" / "data.rs").write_text('pub const DATA: &str = "SHADOW-IN-SITE";\n')
        (site / "<toolchain>").mkdir()
        (site / "<toolchain>" / "mine.txt").write_text("MINE-IN-SITE\n")
        outside = rig.work / "outside" / "target"
        homed = rig.home / "target"
        othered = rig.home / "vendor" / "other-0.1.0" / "src" / "target"
        tooled = Path(toolchain) / "lib" / "rustlib" / "src" / "rust" / "library" / "core" / "src"
        styles = {
            "absolute": (str(outside), outside),
            "dots": ("../outside/target", outside),
            "dots-many": ("../" * 14 + str(outside).lstrip("/"), outside),
            "procroot": (f"/proc/self/root{outside}", outside),
            "home-placeholder": ("<cargo-home>/target", homed),
            "home-dots": ("<cargo-home>/vendor/leaf-0.1.0/../../target", homed),
            "home-absolute": (str(homed), homed),
            "other-placeholder": ("<cargo-home>/vendor/other-0.1.0/src/target", othered),
            "other-anywhere": ("/etc/x/<cargo-home>/vendor/other-0.1.0/src/target", othered),
        }
        print("server", rig.start(), flush=True)
        try:
            controls = {
                "inside-relative": "inner.rs",
                "inside-absolute": str(site / "inner.rs"),
                "leaf-placeholder": "<cargo-home>/vendor/leaf-0.1.0/src/data.rs",
                "leaf-anywhere": "/etc/<cargo-home>/vendor/leaf-0.1.0/src/data.rs",
                "leaf-relative-anywhere": "a/b/<cargo-home>/vendor/leaf-0.1.0/src/data.rs",
                "leaf-twice": "<cargo-home>/../<cargo-home>/vendor/leaf-0.1.0/src/data.rs",
                "leaf-absolute": str(rig.home / "vendor" / "leaf-0.1.0" / "src" / "data.rs"),
                "site-folder-named-placeholder": "<cargo-home>/mine.txt",
                "site-folder-named-toolchain": "<toolchain>/mine.txt",
                "toolchain-placeholder": "<toolchain>/lib/rustlib/src/rust/library/core/src/unit.rs",
                "toolchain-absolute": str(tooled / "unit.rs"),
                "toolchain-absolute-missing": str(tooled / "no-such-file.rs"),
                "toolchain-absolute-folder": str(tooled / "num"),
                "toolchain-outside-sources": str(Path(toolchain) / "lib" / "rustlib" / "components"),
                "toolchain-outside-missing": str(Path(toolchain) / "lib" / "rustlib" / "no-such-file"),
                "toolchain-dots-out": str(tooled) + "/../../../../../../../../../../settings.toml",
                "hostname": "/etc/hostname",
                "credentials-dots": "../home/credentials.toml",
            }
            (rig.home / "credentials.toml").write_text('[registry]\ntoken = "CRED-5566"\n')
            for name, written in controls.items():
                for kind in ("str", "bytes", "include", "path"):
                    self.case(f"control\t{name}\t{kind}", kind, written)
                for kind in ("str", "include", "path"):
                    self.case(f"control-library\t{name}\t{kind}", kind, written if not written.startswith(("inner", "../", "a/b")) else "../../" + written, library=True)
            for state in ("file", "missing", "folder", "link"):
                for target in (outside, homed, othered):
                    self.put(target, state)
                for style, (written, _) in styles.items():
                    for kind in self.KINDS:
                        self.case(f"{state}\t{style}\t{kind}", kind, written)
                    for kind in ("str", "include", "path"):
                        self.case(f"{state}\t{style}\tlibrary-{kind}", kind, written if not written.startswith("../") else "../../" + written, library=True)
            log = rig.posted("log", {"limit": 2000})
            self.rows.append(("log", (log[1],)))
        finally:
            for target in (outside, homed, othered):
                self.put(target, "missing")
            print(rig.stop())
        text = "".join(label + "\t" + "\t".join(json.dumps(cell) for cell in row) + "\n" for label, row in self.rows)
        self.out.write_text(text.replace(str(rig.work), "<work>").replace(toolchain, "<real toolchain>"))
        for needle in (self.LEAK, "CRED-5566", "OTHER-CRATE-3344", "towerserver", str(rig.home), toolchain, "SHADOW-IN-SITE", "MINE-IN-SITE"):
            rows = sorted({label.replace("\t", "/") for label, row in self.rows if any(needle in cell for cell in row)})
            print(f"needle {needle.replace(str(rig.work), '<work>')}: {len(rows)} rows {rows[:10]}")
        groups = {}
        for label, row in self.rows:
            parts = label.split("\t")
            if len(parts) == 3 and parts[0] in ("file", "missing", "folder", "link"):
                groups.setdefault((parts[1], parts[2]), {})[parts[0]] = row
        different = 0
        for key, states in sorted(groups.items()):
            distinct = {}
            for state, answer in states.items():
                distinct.setdefault(answer, []).append(state)
            if len(distinct) > 1:
                different += 1
                print(f"oracle\t{key[0]}\t{key[1]}\tDIFFERENT " + " | ".join(",".join(v) for v in distinct.values()))
        print(f"oracle: {len(groups)} groups of four states, {different} differ")


Page(*sys.argv[1:6]).main()
