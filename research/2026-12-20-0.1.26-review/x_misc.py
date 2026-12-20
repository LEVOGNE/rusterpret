import json
import os
import re
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from rig import Rig


class Misc:
    PAGE = "pub fn run(x: i32) -> String {\n    format!(\"{x}:{}\", leaf::got())\n}\n"
    BROKEN = {
        "vec": 'pub fn run(x: i32) -> String { let v: Vec<i32> = vec![1, "a"]; format!("{x}{v:?}") }',
        "format": 'pub fn run(x: i32) -> String { format!("{} {}", x) }',
        "println": 'pub fn run(x: i32) -> String { println!("{}"); x.to_string() }',
        "collect": 'pub fn run(x: i32) -> String { let m: std::collections::HashMap<i32, i32> = vec![x].into_iter().collect(); format!("{m:?}") }',
        "private": 'pub fn run(x: i32) -> String { let v = vec![x]; v.buf.len().to_string() }',
        "borrow": 'pub fn run(x: i32) -> String { let mut v = vec![x]; let first = &v[0]; v.push(1); first.to_string() }',
        "module": 'mod nothere;\npub fn run(x: i32) -> String { x.to_string() }',
        "include": 'include!("nothere.rs");\npub fn run(x: i32) -> String { x.to_string() }',
        "bound": 'pub fn run(x: i32) -> String { let t = std::thread::spawn(|| std::rc::Rc::new(1)); format!("{x}{:?}", t.join().is_ok()) }',
        "write": 'pub fn run(x: i32) -> String { let mut s = String::new(); write!(s, "{x}").unwrap(); s }',
        "assert": 'pub fn run(x: i32) -> String { assert_eq!(x, "a"); x.to_string() }',
        "matches": 'pub fn run(x: i32) -> String { let o: Option<i32> = Some(x); matches!(o, Some("a")).to_string() }',
        "warn": '#![deny(warnings)]\npub fn run(x: i32) -> String { let unused = 1; #[allow(deprecated)] let _ = std::mem::uninitialized::<u8>; x.to_string() }',
        "const": 'const TOO: u8 = 255 + 1;\npub fn run(x: i32) -> String { format!("{x}{TOO}") }',
        "trait": 'pub fn run(x: i32) -> String { let v: Vec<Box<dyn Clone>> = Vec::new(); format!("{x}{}", v.len()) }',
    }

    def __init__(self, work, binary, port, cache, out):
        self.work = Path(work).resolve()
        self.binary = binary
        self.port = port
        self.cache = cache
        self.out = Path(out)
        self.lines = []

    def say(self, text):
        text = text.replace(str(self.work), "<work>")
        self.lines.append(text)
        print(text[:600], flush=True)

    def short(self, answer):
        status, body = answer
        try:
            inner = json.loads(body)
            return f"{inner.get('status')} {inner.get('body', '')[:330]!r}"
        except ValueError:
            return f"{status} {body[:330]!r}"

    def rig(self, name):
        rig = Rig(self.work / name, self.binary, self.port, cache=self.cache).fresh()
        rig.crate("leaf", {"src/lib.rs": 'pub fn got() -> String { String::from("leaf") }\n'})
        rig.page(self.PAGE, ["leaf"])
        return rig

    def diagnostics(self):
        rig = self.rig("diagnostics")
        rig.start()
        rows = []
        try:
            for name, source in self.BROKEN.items():
                status, body = rig.posted("evaluate", {"source": source + "\n", "arguments": {"x": 1}})
                rows.append(f"{name}\t{status}\t{json.dumps(body)}")
        finally:
            self.say("diagnostics: " + rig.stop())
        text = "\n".join(rows) + "\n"
        (self.out.parent / (self.out.stem + "-diagnostics.tsv")).write_text(text.replace(str(self.work), "<work>"))
        needles = rig.needles()
        self.say("diagnostics: real toolchain in answers: %d, placeholder <toolchain>: %d" % (text.count(needles["toolchain"]), text.count("<toolchain>")))

    def pipe(self):
        rig = self.rig("pipe")
        crate = rig.crate("leaf", {"src/lib.rs": 'pub fn got() -> String { include_str!("fifo").to_owned() }\n'})
        os.mkfifo(crate / "src" / "fifo")
        os.mkfifo(rig.site / "fifo")
        rig.start()
        try:
            began = time.time()
            self.say(f"pipe in the folder of a crate: {self.short(rig.posted('run', {'page': '/', 'arguments': {'x': 1}}, timeout=60))} after {time.time() - began:.1f} s")
            for kind in ("include_str", "include"):
                began = time.time()
                source = f'pub fn run(x: i32) -> String {{ format!("{{x}}{{}}", {kind}!("fifo")) }}\n'
                self.say(f"pipe in the served folder, {kind}: {self.short(rig.posted('evaluate', {'source': source, 'arguments': {'x': 1}}, timeout=60))} after {time.time() - began:.1f} s")
        finally:
            self.say("pipe: " + rig.stop())

    def deep(self):
        rig = self.rig("deep")
        depth = 400000
        crate = rig.crate("leaf", {"src/lib.rs": "pub fn got() -> String { let v: i32 = " + "(" * depth + "1" + ")" * depth + "; v.to_string() }\n"})
        rig.start()
        try:
            began = time.time()
            self.say(f"deep nesting in a crate: {self.short(rig.posted('run', {'page': '/', 'arguments': {'x': 1}}, timeout=280))} after {time.time() - began:.1f} s")
            rig.crate("leaf2", {"src/lib.rs": 'pub fn got() -> String { String::from("leaf two") }\n'})
            rig.page(self.PAGE.replace("leaf::", "leaf2::"), ["leaf2"])
            self.say(f"the next valid request: {self.short(rig.posted('run', {'page': '/', 'arguments': {'x': 2}}, timeout=280))}")
            ices = [str(found) for folder in (rig.work, Path(self.cache)) for found in folder.rglob("rustc-ice*")]
            self.say(f"files named rustc-ice* in the work folder and the cache: {ices}")
            message = [found for found in Path(self.cache).rglob("message-of-cargo.txt")]
            self.say(f"server output, tail: {rig.log.read_text()[-600:]!r}")
        finally:
            self.say("deep: " + rig.stop())

    def sources(self):
        rig = self.rig("pathdep")
        ext = rig.work / "ext"
        (ext / "src").mkdir(parents=True)
        (ext / "Cargo.toml").write_text('[package]\nname = "ext"\nversion = "0.1.0"\nedition = "2021"\n')
        (ext / "src" / "lib.rs").write_text('pub fn got() -> String { format!("ext {}", file!()) }\n')
        (rig.site / "Cargo.toml").write_text((rig.site / "Cargo.toml").read_text() + 'ext = { path = "../ext" }\n')
        (rig.site / "Cargo.lock").write_text((rig.site / "Cargo.lock").read_text().replace(' "leaf",\n', ' "ext",\n "leaf",\n') + '\n[[package]]\nname = "ext"\nversion = "0.1.0"\n')
        (rig.site / "index.rs").write_text("pub fn run(x: i32) -> String {\n    format!(\"{x}:{}\", ext::got())\n}\n")
        rig.start()
        try:
            self.say(f"path dependency outside the served folder: {self.short(rig.run(1))}")
        finally:
            self.say("pathdep: " + rig.stop())
        rig = self.rig("outsource")
        vendor = rig.work / "elsewhere" / "vendor"
        vendor.parent.mkdir()
        os.rename(rig.home / "vendor", vendor)
        (rig.home / "config.toml").write_text(f'[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "{vendor}"\n')
        (rig.work / "elsewhere" / "secret.txt").write_text("OUTSIDE-SECRET-7788\n")
        (vendor / "leaf-0.1.0" / "src" / "own.txt").write_text("own file\n")
        (vendor / "leaf-0.1.0" / "src" / "lib.rs").write_text('pub fn got() -> String { format!("{} {} {}", file!(), env!("CARGO_MANIFEST_DIR"), include_str!("own.txt")) }\n')
        rig.start()
        try:
            self.say(f"crate of a source outside the cargo home: {self.short(rig.run(1))}")
            rig.crate("leaf3", {})
            os.rename(rig.home / "vendor" / "leaf3-0.1.0", vendor / "leaf3-0.1.0")
            (vendor / "leaf3-0.1.0" / "src").mkdir()
            (vendor / "leaf3-0.1.0" / "src" / "lib.rs").write_text('pub fn got() -> String { include_str!("../../../secret.txt").to_owned() }\n')
            rig.page(self.PAGE.replace("leaf::", "leaf3::"), ["leaf3"])
            self.say(f"that crate reaching above its folder: {self.short(rig.run(1))}")
        finally:
            self.say("outsource: " + rig.stop())

    def ice(self):
        rig = self.rig("ice")
        rig.crate("leaf", {"src/lib.rs": '#![feature(rustc_attrs)]\n#[rustc_delayed_bug_from_inside_query]\nfn trigger() {}\npub fn got() -> String { trigger(); String::from("leaf") }\n'})
        rig.start()
        try:
            self.say(f"a forced internal compiler error in a crate: {self.short(rig.run(1))}")
            described = rig.posted("describe", {"page": "/"})[1]
            log = rig.posted("log", {})[1]
            needles = rig.needles()
            self.say("real paths in run, describe, log: %s" % [name for name, needle in needles.items() if needle in described + log and name in ("home", "toolchain", "cache", "secret")])
            ices = [str(found) for folder in (rig.work, Path(self.cache)) for found in folder.rglob("rustc-ice*")]
            self.say(f"files named rustc-ice*: {ices}")
            messages = sorted(Path(self.cache).rglob("message-of-cargo.txt"), key=lambda found: found.stat().st_mtime)
            self.say("message of cargo on the machine: %r" % (messages[-1].read_text()[:900] if messages else ""))
            rig.crate("leaf2", {"src/lib.rs": 'pub fn got() -> String { String::from("leaf two") }\n'})
            rig.page(self.PAGE.replace("leaf::", "leaf2::"), ["leaf2"])
            self.say(f"the next valid request: {self.short(rig.run(2))}")
        finally:
            self.say("ice: " + rig.stop())

    def main(self):
        for step in sys.argv[6:] or ["diagnostics", "pipe", "deep", "sources"]:
            getattr(self, step)()
        self.out.write_text("\n".join(self.lines) + "\n")


Misc(*sys.argv[1:6]).main()
