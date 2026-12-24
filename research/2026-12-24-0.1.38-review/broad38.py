import json, shutil, subprocess, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import inst38
V = 'pub fn v(x: u8) -> usize {\n    let mut v: Vec<u8> = Vec::new();\n    v.push(std::hint::black_box(x));\n    v.extend_from_slice(&[1, 2]);\n    v.len()\n}\n'
class Broad(inst38.Inst):
    def lay(self, base, profile):
        site, home = base / "site", base / "home"
        calls = inst38.CALLS
        main = "fn main() {\n    std::panic::set_hook(Box::new(|_| {}));\n    for n in 0..%d {\n        match std::panic::catch_unwind(|| page::run(n)) {\n            Ok(value) => println!(\"{value}\"),\n            Err(_) => println!(\"panic\"),\n        }\n    }\n}\n" % len(calls)
        arms = "".join(f"        {n} => {call},\n" for n, call in enumerate(calls))
        page = "use std::hint::black_box;\n\npub fn run(n: i32) -> String {\n    let value: i64 = match n {\n" + arms + "        _ => 0,\n    };\n    value.to_string()\n}\n"
        head = '[package]\nname = "page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nl = { path = "l" }\nrusterpret-test-faulty = "=0.1.0"\nstrsim = "=0.11.1"\n'
        files = {"Cargo.toml": head + profile, "index.rs": page, "src/main.rs": main, "rust-toolchain.toml": (self.root / "rust-toolchain.toml").read_text(),
                 "l/Cargo.toml": '[package]\nname = "l"\nversion = "0.1.0"\nedition = "2024"\n', "l/src/lib.rs": V + 'pub fn words(text: &str) -> usize {\n    let parts: Vec<String> = text.split(\' \').map(str::to_owned).collect();\n    parts.iter().map(|part| part.chars().count()).max().unwrap_or(0)\n}\n'}
        for name, text in files.items():
            (site / name).parent.mkdir(parents=True, exist_ok=True)
            (site / name).write_text(text)
        for crate in ("rusterpret-test-faulty-0.1.0", "strsim-0.11.1"):
            vendor = home / "vendor" / crate
            shutil.copytree(self.root / "tests/crates" / crate, vendor)
            sums = vendor / ".cargo-checksum.json"
            if sums.exists():
                sums.write_text(json.dumps({"files": {}, "package": json.loads(sums.read_text())["package"]}))
        source = home / "vendor/rusterpret-test-faulty-0.1.0/src/lib.rs"
        source.write_text(source.read_text() + V)
        (home / "config.toml").write_text(f'[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "{home / "vendor"}"\n')
        done = subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=site, env=self.environment(base), capture_output=True, text=True)
        if done.returncode: print(done.stderr[-300:])
        return site
    def cases(self):
        off = {"overflow-checks": "false"}
        return {"reg off": self.profile(reg=off), "strsim off": self.profile(strsim=off), "l off": self.profile(l=off), "all deps off": self.profile(star=off), "uniform": ""}
sets = {
    "only the libraries use Vec<u8>": ["l::v(1) as i64", "rusterpret_test_faulty::v(1) as i64"],
    "the page uses Vec<u8> too": ["l::v(1) as i64", "rusterpret_test_faulty::v(1) as i64", "{ let mut v: Vec<u8> = Vec::new(); v.push(black_box(1)); v.len() as i64 }"],
    "strsim, a library with strings and the page with strings": ["strsim::levenshtein(\"kitten\", black_box(\"sitting\")) as i64", "l::words(black_box(\"a bb ccc\")) as i64", "{ let s: String = black_box(\"abc\").chars().rev().collect(); s.len() as i64 }", "{ let v: Vec<char> = black_box(\"abc\").chars().collect(); v.len() as i64 }", "(strsim::jaro(\"a\", black_box(\"b\")) * 100.0) as i64"],
}
for slot, (label, calls) in enumerate(sets.items()):
    inst38.CALLS[:] = calls
    print("==", label, flush=True)
    Broad(sys.argv[1], Path(sys.argv[2]) / f"b{slot}", int(sys.argv[3]), sys.argv[4]).run([])
