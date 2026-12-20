import json
import os
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from rig import Rig


class Equal:
    FEAT = """
pub fn case(n: i32) -> String {
    match n {
        0 => format!("a={} b={} c={} d={}", cfg!(feature = "a"), cfg!(feature = "b"), cfg!(feature = "c"), cfg!(feature = "d")),
        1 => format!("debug={} test={} linux={} unwind={} width64={}", cfg!(debug_assertions), cfg!(test), cfg!(target_os = "linux"), cfg!(panic = "unwind"), cfg!(target_pointer_width = "64")),
        2 => format!("{} {} {} {:?} {:?}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"), env!("CARGO_CRATE_NAME"), option_env!("CARGO_PKG_DESCRIPTION"), option_env!("CARGO_PKG_AUTHORS")),
        3 => gated(),
        4 => format!("{:?} {:?} {:?}", option_env!("CARGO_PKG_VERSION_MAJOR"), option_env!("CARGO_PKG_RUST_VERSION"), option_env!("CARGO_PRIMARY_PACKAGE")),
        5 => { let v: i32 = 2147483600; let w = std::hint::black_box(100); (v + w).to_string() }
        6 => { debug_assert!(n == 0, "debug assertion in feat"); String::from("no debug assertion") }
        7 => format!("{:?}", option_env!("CARGO_FEATURE_A")),
        8 => format!("{:?} {:?}", option_env!("CARGO_PKG_LICENSE"), option_env!("CARGO_PKG_HOMEPAGE")),
        _ => String::from("none"),
    }
}
#[cfg(feature = "b")]
fn gated() -> String { String::from("with b") }
#[cfg(not(feature = "b"))]
fn gated() -> String { String::from("without b") }
#[cfg(feature = "c")]
pub fn opt() -> String { optdep::name() }
#[cfg(not(feature = "c"))]
pub fn opt() -> String { String::from("no optdep") }
"""
    OLD = """
pub trait Shape { fn area(&self) -> i32; }
pub struct Square(pub i32);
impl Shape for Square { fn area(&self) -> i32 { self.0 * self.0 } }
pub fn case(n: i32) -> String {
    let async = 5;
    let dyn = 7;
    match n {
        0 => { let boxed: Box<Shape> = Box::new(Square(n + 3)); format!("{} {} {}", boxed.area(), async, dyn) }
        1 => { let list = [1, 2, 3]; format!("{}", list.into_iter().map(|v| v + 1).sum::<i32>()) }
        2 => panic!("old {}", n),
        3 => { let list: Vec<i32> = Vec::new(); list[n as usize].to_string() }
        _ => String::from("none"),
    }
}
"""
    EDITION = """
pub fn case(n: i32) -> String {
    match n {
        0 => { let list = [String::from("a"), String::from("b")]; let first = list.into_iter().next(); std::any::type_name_of_val(&first).to_owned() }
        1 => format!("{}", file!()),
        2 => format!("{}", module_path!()),
        3 => { let v: Option<u8> = None; v.expect("edition expect").to_string() }
        4 => { let big = std::hint::black_box(i32::MAX); (big + n - 3).to_string() }
        5 => { let zero = std::hint::black_box(n - 5); (10 / zero).to_string() }
        6 => { let cell = std::cell::RefCell::new(1); let _held = cell.borrow_mut(); let again = cell.borrow(); again.to_string() }
        7 => { let shift = std::hint::black_box(40u32); (1i32 << shift).to_string() }
        8 => { let low = std::hint::black_box(i32::MIN); (-low).to_string() }
        9 => { assert_eq!(n, 0, "assert in edition crate"); String::new() }
        10 => unreachable!("unreachable {}", n),
        11 => { let text = String::from("héllo"); text[0..2].to_owned() }
        12 => located().to_string(),
        13 => { let v: Result<u8, std::num::ParseIntError> = "x".parse::<u8>(); v.unwrap().to_string() }
        14 => { let low = std::hint::black_box(i32::MIN); (low % -1).to_string() }
        15 => { let list = [1u8, 2, 3]; let at = std::hint::black_box(7usize); list[at].to_string() }
        16 => { let big = std::hint::black_box(200u8); (big as i8).to_string() }
        17 => { let big = std::hint::black_box(usize::MAX); let list = vec![0u8; 4]; format!("{:?}", &list[2..big]) }
        _ => String::from("none"),
    }
}
#[track_caller]
pub fn located() -> u32 { std::panic::Location::caller().line() }
#[track_caller]
pub fn refuse(text: &str) -> ! { panic!("refused: {text}") }
"""
    DASH = """
mod a;
#[path = "../other/b.rs"]
mod b;
include!("part.rs");
pub fn case(n: i32) -> String {
    match n {
        0 => a::name(),
        1 => b::name(),
        2 => include_str!("../data/d.txt").trim().to_owned(),
        3 => part(),
        4 => format!("{:?}", include_bytes!("../data/d.txt").len()),
        5 => a::deep::name(),
        6 => a::fail(),
        7 => b::fail(),
        8 => part_fail(),
        _ => String::from("none"),
    }
}
#[macro_export]
macro_rules! here {
    () => { format!("{}:{} {}", file!(), line!(), $crate::marker()) };
}
pub fn marker() -> &'static str { "dash-marker" }
"""
    NOSTD = """
#![no_std]
extern crate alloc;
use alloc::string::String;
use alloc::format;
pub fn case(n: i32) -> String {
    match n {
        0 => format!("{:>5}|{:<5}|{:^5}|{:+}|{:#x}|{:08.3}|{:e}", n, "ab", 'c', 7, 255, 3.14159f64, 1234.5f64),
        1 => { let v: Option<i32> = None; format!("{}", v.unwrap()) }
        2 => format!("{:?} {:?}", core::mem::size_of::<usize>(), core::mem::align_of::<u128>()),
        3 => format!("{}", core::any::type_name::<alloc::vec::Vec<Option<&str>>>()),
        _ => String::from("none"),
    }
}
"""
    GENERIC = """
use std::fmt::Debug;
pub trait Named { fn kind(&self) -> &'static str; fn name(&self) -> String; fn both(&self) -> String { format!("{}:{}", self.kind(), self.name()) } }
pub struct Wrap<T>(pub T);
impl<T: Debug> Named for Wrap<T> { fn kind(&self) -> &'static str { "wrap" } fn name(&self) -> String { format!("{:?}", self.0) } }
pub const fn fib(n: u64) -> u64 { if n < 2 { n } else { fib(n - 1) + fib(n - 2) } }
pub const TABLE: [u64; 8] = { let mut t = [0; 8]; let mut i = 0; while i < 8 { t[i] = fib(i as u64 * 3); i += 1; } t };
pub static GREETING: &str = "static-text";
pub struct Loud<'a>(pub &'a std::cell::RefCell<Vec<String>>, pub &'static str);
impl Drop for Loud<'_> { fn drop(&mut self) { self.0.borrow_mut().push(format!("drop {}", self.1)); } }
pub fn adder(by: i32) -> impl Fn(i32) -> i32 { move |v| v + by }
pub fn boxed() -> Vec<Box<dyn Named>> { vec![Box::new(Wrap(1u8)), Box::new(Wrap("two")), Box::new(Wrap(Some(3.5f32)))] }
pub fn case(n: i32) -> String {
    match n {
        0 => format!("{:?} {}", TABLE, GREETING),
        1 => boxed().iter().map(|b| b.both()).collect::<Vec<_>>().join(","),
        2 => { let log = std::cell::RefCell::new(Vec::new()); { let _a = Loud(&log, "a"); let _b = Loud(&log, "b"); log.borrow_mut().push(String::from("body")); } log.into_inner().join(";") }
        3 => (1..=10).filter(|v| v % 3 != 0).map(adder(n)).rev().step_by(2).map(|v| v.to_string()).collect::<Vec<_>>().join(" "),
        4 => { let mut map = std::collections::BTreeMap::new(); for word in "b a c a b a".split(' ') { *map.entry(word).or_insert(0) += 1; } format!("{:?}", map) }
        5 => format!("{:?}", u64::MAX.checked_mul(2).map_or_else(|| i128::from(u64::MAX) * 2, i128::from)),
        6 => format!("{:.3} {:.3} {}", (2.0f64).sqrt(), (1.0f64).exp(), (0.1f32 + 0.2f32)),
        7 => { let text: String = "Grüße, Wörld".chars().rev().collect(); format!("{} {}", text, text.len()) }
        _ => String::from("none"),
    }
}
"""
    PAGE = """
pub fn run(x: i32) -> String {
    let n = x % 100;
    match x / 100 {
        1 => feat::case(n),
        2 => old::case(n),
        3 => e18::case(n),
        4 => e21::case(n),
        5 => renamed::case(n),
        6 => nostd::case(n),
        7 => generic::case(n),
        8 => match n {
            0 => feat::opt(),
            1 => renamed::here!(),
            2 => e21::located().to_string(),
            3 => e21::refuse("from the page"),
            4 => { use generic::Named; generic::Wrap(vec![(1, 'x')]).both() }
            5 => format!("{}", e18::located() == e21::located()),
            _ => String::from("none"),
        },
        _ => String::from("none"),
    }
}
"""
    NATIVE = """
use std::panic;
fn main() {
    panic::set_hook(Box::new(|info| {
        let place = info.location().map(|at| format!("{}:{}:{}", at.file(), at.line(), at.column())).unwrap_or_default();
        let said = info.payload().downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| info.payload().downcast_ref::<String>().cloned()).unwrap_or_default();
        println!("PANIC\\t{}\\t{}", place, said.escape_debug());
    }));
    for word in std::env::args().skip(1) {
        let x: i32 = word.parse().unwrap();
        print!("{x}\\t");
        if let Ok(text) = panic::catch_unwind(|| page::run(x)) {
            println!("OK\\t{}", text.escape_debug());
        }
    }
}
"""

    def __init__(self, work, binary, port, cache, out, profile="default"):
        self.rig = Rig(work, binary, port, cache=cache).fresh()
        self.out = Path(out)
        self.profile = {"default": "", "loose": "\n[profile.dev]\noverflow-checks = false\ndebug-assertions = false\n", "tight": "\n[profile.dev]\nopt-level = 2\n\n[profile.dev.package.e21]\noverflow-checks = false\n"}[profile]

    def build(self):
        rig = self.rig
        rig.crate("optdep", {"src/lib.rs": 'pub fn name() -> String { String::from("optdep here") }\n'})
        rig.crate("feat", {"src/lib.rs": self.FEAT}, dependencies='optdep = { version = "=0.1.0", optional = true }\n\n[features]\ndefault = ["a"]\na = []\nb = []\nc = ["dep:optdep"]\nd = []\n', manifest='description = "a crate with features"\nauthors = ["A <a@example.org>", "B"]\nlicense = "MIT"\nrust-version = "1.70"')
        rig.crate("old", {"src/lib.rs": self.OLD}, edition="2015")
        rig.crate("e18", {"src/lib.rs": self.EDITION}, edition="2018")
        rig.crate("e21", {"src/lib.rs": self.EDITION}, edition="2021")
        rig.crate("my-dash", {
            "lib/entry.rs": self.DASH,
            "lib/a/mod.rs": 'pub mod deep;\npub fn name() -> String { format!("a in {}", module_path!()) }\npub fn fail() -> String { let v: Option<u8> = None; v.unwrap().to_string() }\n',
            "lib/a/deep.rs": 'pub fn name() -> String { format!("deep in {} {}", module_path!(), file!()) }\n',
            "other/b.rs": 'pub fn name() -> String { format!("b in {} {}", module_path!(), file!()) }\npub fn fail() -> String { panic!("in b") }\n',
            "lib/part.rs": 'fn part() -> String { format!("part {} {}", file!(), line!()) }\nfn part_fail() -> String { panic!("in part") }\n',
            "data/d.txt": "data of the crate\n",
        }, manifest='\n[lib]\nname = "renamed"\npath = "lib/entry.rs"\n')
        rig.crate("nostd", {"src/lib.rs": self.NOSTD})
        rig.crate("generic", {"src/lib.rs": self.GENERIC}, edition="2024")
        names = ["feat", "old", "e18", "e21", "my-dash", "nostd", "generic"]
        rig.page(self.PAGE, names, graph={"feat": ["optdep"]})
        manifest = (rig.site / "Cargo.toml").read_text().replace('feat = "=0.1.0"', 'feat = { version = "=0.1.0", features = ["b", "c"] }') + self.profile
        (rig.site / "Cargo.toml").write_text(manifest)
        native = rig.work / "native"
        (native / "src").mkdir(parents=True, exist_ok=True)
        (native / "Cargo.toml").write_text('[package]\nname = "native"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[dependencies]\npage = { path = "../site" }\n' + self.profile)
        (native / "src" / "main.rs").write_text(self.NATIVE)

    def cases(self):
        counts = {1: 9, 2: 4, 3: 18, 4: 18, 5: 9, 6: 4, 7: 8, 8: 6}
        return [group * 100 + n for group, count in counts.items() for n in range(count)]

    def native(self):
        rig = self.rig
        environment = rig.environment()
        environment["CARGO_TARGET_DIR"] = str(rig.work / "target")
        environment["RUSTUP_TOOLCHAIN"] = "nightly-2026-11-14"
        for name in ("SECRET_PROBE", "RUSTERPRET_TOKEN", "RUSTERPRET_CACHE"):
            environment.pop(name)
        done = subprocess.run(["cargo", "run", "-q", "-j", "4", "--manifest-path", str(rig.work / "native" / "Cargo.toml"), "--", *[str(x) for x in self.cases()]], capture_output=True, text=True, env=environment, cwd=rig.work / "native")
        if done.returncode != 0:
            print("native failed:", done.stderr[-3000:])
        answers = {}
        for line in done.stdout.splitlines():
            parts = line.split("\t")
            if parts[1] == "OK":
                answers[int(parts[0])] = ("OK", parts[2].replace(str(rig.home), "<cargo-home>").replace(str(rig.site) + "/", ""))
            else:
                place = parts[2].replace(str(rig.home), "<cargo-home>").replace(str(rig.site) + "/", "").replace("../site/", "")
                place = re.sub(r"^/rustc/[0-9a-f]+/", "<std>/", place)
                answers[int(parts[0])] = ("PANIC", place, parts[3])
        return answers

    def interpreted(self):
        rig = self.rig
        toolchain = rig.needles()["toolchain"]
        answers = {}
        print("server", rig.start(), flush=True)
        try:
            for x in self.cases():
                status, body = rig.run(x)
                inner = json.loads(body)
                if inner.get("status") == 200:
                    answers[x] = ("OK", inner["body"].encode("unicode_escape").decode() if False else self.escaped(inner["body"]))
                elif inner.get("error", {}).get("class") == "runtime":
                    error = inner["error"]
                    at = error.get("location") or {}
                    place = f"{at.get('file')}:{at.get('line')}:{at.get('column')}"
                    place = re.sub(r"^(<toolchain>|" + re.escape(toolchain) + r")/lib/rustlib/src/rust/", "<std>/", place)
                    answers[x] = ("PANIC", place, self.escaped(error.get("message", "")), error.get("kind"))
                else:
                    answers[x] = ("OTHER", str(inner.get("status")), inner.get("body", "")[:300])
        finally:
            print(rig.stop())
        return answers

    def escaped(self, text):
        return "".join(character.encode("unicode_escape").decode() if character in "\n\t\r\\\"'" else character for character in text).replace("\\\\", "\\\\").replace('"', '\\"') if False else json.dumps(text, ensure_ascii=False)[1:-1].replace("'", "\\'")

    def main(self):
        self.build()
        native = self.native()
        interpreted = self.interpreted()
        lines = []
        same = 0
        for x in self.cases():
            left, right = native.get(x), interpreted.get(x)
            equal = left is not None and right is not None and left[:3] == right[:3]
            same += equal
            lines.append(f"{x}\t{'same' if equal else 'DIFFERENT'}\tnative {left}\tinterpreted {right}".replace(str(self.rig.work), "<work>"))
        lines.append(f"{same} of {len(self.cases())} the same")
        self.out.write_text("\n".join(lines) + "\n")
        print("\n".join(line[:420] for line in lines if "DIFFERENT" in line or "the same" in line))


Equal(*sys.argv[1:7]).main()
