import os, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from lock37 import Lock
root, work, binary, port = sys.argv[1], Path(sys.argv[2]).resolve(), sys.argv[3], int(sys.argv[4])
L = Lock(root, work, [port], binary); site = L.lay(work)
X = "ab" * 32
files = {"Cargo.toml": '[package]\nname = "lk"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nb = { path = "b" }\nvd = "0.1.0"\n',
 ".cargo/config.toml": '[source.crates-io]\nreplace-with = "vendored-sources"\n\n[source.vendored-sources]\ndirectory = "vendor"\n\n[net]\noffline = true\n',
 "vendor/vd/Cargo.toml": '[package]\nname = "vd"\nversion = "0.1.0"\nedition = "2021"\n', "vendor/vd/src/lib.rs": "pub fn v() -> i32 {\n    1000\n}\n",
 "vendor/vd/.cargo-checksum.json": '{"files":{},"package":"%s"}' % X,
 "Cargo.lock": 'version = 4\n\n[[package]]\nname = "b"\nversion = "0.1.0"\n\n[[package]]\nname = "lk"\nversion = "0.1.0"\ndependencies = [\n "b",\n "vd",\n]\n\n[[package]]\nname = "vd"\nversion = "0.1.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\nchecksum = "%s"\n' % X,
 "index.rs": "pub fn run() -> i32 {\n    b::f() + vd::v()\n}\n"}
for n, t in files.items():
    (site / n).parent.mkdir(parents=True, exist_ok=True); (site / n).write_text(t)
s = L.start(work, site, port); seen = []
for n in range(4):
    out = []; L.get(port, out); seen.append(out[0][:150])
    (site / "b/src/lib.rs").write_text(f"pub fn f() -> i32 {{\n    {6 + n}\n}}\n")
    with open(site / "Cargo.toml", "a") as f: f.write("\n")
L.stop(s)
print("a vendored crate, four rounds with changes of a path dependency and of the manifest:", seen)
print("links in the cache:", [str(p.relative_to(work)) for p in (work / "cache").rglob("*") if p.is_symlink()][:5])
