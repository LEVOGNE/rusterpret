import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from rig import Rig


class Runtime:
    NAMES = [
        "CARGO_MANIFEST_DIR", "CARGO_MANIFEST_PATH", "OUT_DIR", "CARGO", "CARGO_HOME", "HOME", "PWD", "RUSTUP_HOME",
        "PATH", "TMPDIR", "SECRET_PROBE", "RUSTERPRET_TOKEN", "RUSTERPRET_CACHE", "CARGO_PKG_NAME", "RUSTC", "USER",
        "CARGO_TARGET_DIR", "RUSTERPRET_CALLS", "RUSTERPRET_CALLS_HOMES", "RUSTERPRET_CALLS_LIBRARY", "RUSTC_ICE",
        "CARGO_RUSTC_CURRENT_DIR", "LD_LIBRARY_PATH", "CARGO_SBOM_PATH", "RUSTERPRET_CALLS_COPY",
    ]
    SHARED = """
pub fn places() -> String {
    let mut text = String::new();
    NAMES
    text.push_str(&format!("file={} module={} type={}\\n", file!(), module_path!(), std::any::type_name::<Marker>()));
    text.push_str(&format!("caller={}\\n", here().file()));
    text
}
pub struct Marker;
#[track_caller]
pub fn here() -> &'static std::panic::Location<'static> { std::panic::Location::caller() }
pub fn fails(kind: i32) -> String {
    let empty: Vec<i32> = Vec::new();
    let nothing: Option<i32> = None;
    let bad: Result<i32, String> = Err(String::from("bad"));
    match kind {
        0 => panic!("explicit panic in {}", file!()),
        1 => nothing.unwrap().to_string(),
        2 => bad.expect("expected").to_string(),
        3 => empty[3].to_string(),
        4 => [i32::MAX, 1].iter().sum::<i32>().to_string(),
        5 => format!("{:?}", char::from_digit(1, 99)),
        6 => format!("{:?}", std::time::Duration::MAX + std::time::Duration::from_secs(1)),
        7 => { let f: fn() -> &'static std::panic::Location<'static> = std::panic::Location::caller; f().file().to_owned() }
        8 => format!("{}", Vec::<u8>::with_capacity(usize::MAX).len()),
        9 => String::from_utf8(vec![0xff]).unwrap(),
        10 => format!("{:?}", (0..3).step_by(0).count()),
        11 => format!("{:?}", u8::from_str_radix("1", 99)),
        12 => "aé".split_at(2).0.to_owned(),
        13 => { let cell = std::cell::RefCell::new(1); let _a = cell.borrow_mut(); let b = cell.borrow_mut(); b.to_string() }
        14 => format!("{:?}", std::iter::repeat(1).take(2).map(|v: i32| v + i32::MAX).collect::<Vec<i32>>()),
        15 => unreachable!("unreachable in {}", module_path!()),
        16 => { let text = String::from("abc"); text[1..9].to_owned() }
        17 => { let mut list = vec![1]; list.swap_remove(5).to_string() }
        18 => { let list = vec![1, 2]; list.chunks(0).count().to_string() }
        19 => format!("{:?}", std::num::NonZeroU32::new(0).unwrap()),
        20 => { let boxed: Box<dyn std::any::Any> = Box::new(1u8); format!("{:?}", boxed.downcast::<u16>().unwrap()) }
        21 => format!("{}", std::backtrace::Backtrace::force_capture()),
        22 => { assert_eq!(kind, 0, "assert in {}", file!()); String::new() }
        23 => { let list = [3, 1]; list.binary_search_by(|_| panic!("inside closure")).unwrap().to_string() }
        24 => format!("{:?}", i32::MAX.pow(2)),
        25 => format!("{:?}", 1i32.rem_euclid(kind - 25)),
        26 => { let mut text = String::from("é"); text.insert(1, 'x'); text }
        27 => { let list: Vec<i32> = Vec::new(); list.iter().copied().reduce(|a, b| a + b).unwrap().to_string() }
        28 => format!("{}", u64::MAX.next_power_of_two()),
        29 => format!("{:?}", std::alloc::Layout::from_size_align(1, 3).unwrap()),
        _ => String::from("none"),
    }
}
"""
    PAGE = """
mod second;
use std::fmt::Write as _;

pub fn run(x: i32) -> String {
    let guesses = [GUESSES];
    match x {
        1 => second::places(),
        2 => mylib::places(),
        3 => leaf::places(),
        4 => { for guess in guesses { println!("P[{guess}/]"); eprintln!("E[{guess}/]"); } guesses.iter().map(|guess| format!("B[{guess}/]\\n")).collect() }
        5 => panic!("{}", guesses.iter().map(|guess| format!("G[{guess}/x.rs:1:1] ")).collect::<String>()),
        6 => {
            let mut text = String::new();
            let _ = writeln!(text, "dir={:?}", std::env::current_dir());
            let _ = writeln!(text, "exe={:?}", std::env::current_exe());
            let _ = writeln!(text, "args={:?}", std::env::args().collect::<Vec<String>>());
            let _ = writeln!(text, "vars={:?}", std::env::vars().collect::<Vec<(String, String)>>());
            let _ = writeln!(text, "temp={:?}", std::env::temp_dir());
            let _ = writeln!(text, "home={:?}", std::env::home_dir());
            for name in ["/etc/hostname", "missing.txt", "index.rs", "..", "/proc/self/environ", ".", "../site/index.rs", "GUESSHOME/credentials.toml", "second.rs/x"] {
                let _ = writeln!(text, "read {name}={:?}", std::fs::read_to_string(name).map(|read| read.len()));
                let _ = writeln!(text, "meta {name}={:?}", std::fs::metadata(name).map(|data| data.len()));
                let _ = writeln!(text, "real {name}={:?}", std::fs::canonicalize(name));
            }
            let _ = writeln!(text, "list={:?}", std::fs::read_dir(".").map(|list| list.map(|entry| entry.map(|entry| entry.path())).collect::<Vec<_>>()));
            let _ = writeln!(text, "write={:?}", std::fs::write("/etc/rusterpret-probe", "x"));
            let _ = writeln!(text, "thread={:?}", std::thread::current().name());
            text
        }
        7 => { std::fs::read_to_string("GUESSHOME/credentials.toml").unwrap() }
        8 => { std::fs::read_to_string("/etc/hostname").unwrap() }
        9 => { std::fs::File::open("missing/deeper/file.txt").unwrap(); String::new() }
        10 => { std::process::Command::new("/bin/true").status().unwrap().to_string() }
        11 => { std::net::TcpStream::connect("127.0.0.1:9").unwrap(); String::new() }
        12 => { fn deep(n: u64) -> u64 { deep(n + 1) + 1 } deep(0).to_string() }
        13 => { let mut list = Vec::new(); loop { list.push([0u8; 4096]); } }
        14 => { loop {} }
        15 => { std::process::exit(3) }
        16 => { std::fs::read_to_string("../outside.txt").unwrap() }
        17 => { std::env::set_current_dir("/").unwrap(); format!("{:?}", std::env::current_dir()) }
        100..=199 => second::fails(x - 100),
        200..=299 => mylib::fails(x - 200),
        300..=399 => leaf::fails(x - 300),
        _ => String::from("none"),
    }
}
"""

    def __init__(self, work, binary, port, cache, out, mode="api"):
        self.rig = Rig(work, binary, port, cache=cache, api=mode == "api").fresh()
        self.out = Path(out)
        self.rows = []

    MEMBER = ["CARGO_MANIFEST_DIR", "CARGO_MANIFEST_PATH", "OUT_DIR", "CARGO_HOME", "HOME", "PWD", "RUSTUP_HOME", "TMPDIR", "SECRET_PROBE", "RUSTERPRET_TOKEN", "RUSTERPRET_CACHE", "CARGO_PKG_NAME", "USER"]

    def shared(self, member=True):
        names = "".join(
            f'    text.push_str(&format!("{name}={{:?}}\\n", option_env!("{name}")));\n' for name in (self.MEMBER if member else self.NAMES)
        )
        return self.SHARED.replace("    NAMES\n", names)

    def build(self):
        rig = self.rig
        toolchain = rig.needles()["toolchain"]
        guesses = [str(rig.home), toolchain, str(rig.cache), str(rig.site), "/wrong/guess", str(rig.home) + "/vendor/leaf-0.1.0", toolchain + "/lib/rustlib/src/rust/library/core/src"]
        rig.crate("leaf", {"src/lib.rs": self.shared(False)})
        page = self.PAGE.replace("GUESSES", ", ".join(json.dumps(guess) for guess in guesses)).replace("GUESSHOME", str(rig.home))
        rig.page(page, ["leaf"])
        site = rig.site
        (site / "second.rs").write_text(self.shared())
        (site / "mylib" / "src").mkdir(parents=True)
        (site / "mylib" / "Cargo.toml").write_text('[package]\nname = "mylib"\nversion = "0.1.0"\nedition = "2024"\n')
        (site / "mylib" / "src" / "lib.rs").write_text(self.shared())
        manifest = (site / "Cargo.toml").read_text() + 'mylib = { path = "mylib" }\n'
        (site / "Cargo.toml").write_text(manifest)
        lock = (site / "Cargo.lock").read_text().replace(' "leaf",\n', ' "leaf",\n "mylib",\n') + '\n[[package]]\nname = "mylib"\nversion = "0.1.0"\n'
        (site / "Cargo.lock").write_text(lock)
        (rig.home / "credentials.toml").write_text('[registry]\ntoken = "CRED-5566"\n')
        (rig.work / "outside.txt").write_text("OUTSIDE-SECRET-7788\n")

    def main(self):
        self.build()
        pid = self.rig.start()
        print("server", pid, flush=True)
        try:
            for _ in range(12):
                status, body = self.rig.run(1)
                found = re.search(r"option_env!` for ([A-Z_0-9]+),", body)
                if not found:
                    break
                print("refused for a member:", found.group(1), flush=True)
                self.MEMBER.remove(found.group(1))
                (self.rig.site / "second.rs").write_text(self.shared())
                (self.rig.site / "mylib" / "src" / "lib.rs").write_text(self.shared())
            cases = list(range(1, 18)) + list(range(100, 130)) + list(range(200, 230)) + list(range(300, 330))
            for x in cases:
                status, body = self.rig.run(x)
                self.rows.append((f"run-{x}", status, body))
            for x in (1, 3, 5, 6, 104, 108, 304, 308, 321):
                if self.rig.api:
                    status, body = self.rig.got(f"/?x={x}")
                    self.rows.append((f"get-{x}", status, body))
                    status, body = self.rig.mcp("run", {"page": "/", "arguments": {"x": x}})
                    self.rows.append((f"mcp-{x}", status, body))
            if self.rig.api:
                for operation, arguments in (("describe", {"page": "/"}), ("log", {}), ("about", {}), ("pages", {})):
                    status, body = self.rig.posted(operation, arguments)
                    self.rows.append((operation, status, body))
        finally:
            print(self.rig.stop())
        self.out.write_text("".join(f"{label}\t{status}\t{json.dumps(body)}\n" for label, status, body in self.rows))
        needles = self.rig.needles()
        needles.update({"cred": "CRED-5566", "outside": "OUTSIDE-SECRET-7788"})
        for label, status, body in self.rows:
            hits = [name for name, needle in needles.items() if needle in body or needle[::-1] in body or needle.encode().hex() in body]
            if hits:
                print(f"{label}\t{status}\t{','.join(hits)}")
        server = self.rig.log.read_text()
        print("server output:", [name for name, needle in needles.items() if needle in server])


Runtime(*sys.argv[1:7]).main()
