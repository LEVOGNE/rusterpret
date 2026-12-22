import os, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from name33 import Names

root, work, port, binary = Path(sys.argv[1]), Path(sys.argv[2]).resolve(), int(sys.argv[3]), sys.argv[4]
site = work / "site"
page = Names.BODY.replace("EXTRA", "")
files = {
    "Cargo.toml": '[package]\nname = "my-pack"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n',
    "src/lib.rs": "pub mod foo;\n" + page,
    "src/foo.rs": page,
    "src/bin/deep/er/main.rs": page + Names.MAIN,
    "src/bin/libfoo.rs": 'fn main() {\n    println!("{}", my_pack::foo::run(1));\n}\n',
    "tests/t.rs": page,
    "benches/b.rs": page,
    "rust-toolchain.toml": (root / "rust-toolchain.toml").read_text(),
}
files.update({f"src/bin/p{n:02}.rs": page + Names.MAIN for n in range(24)})
for name, text in files.items():
    (site / name).parent.mkdir(parents=True, exist_ok=True)
    (site / name).write_text(text)
env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS", "RUST_BACKTRACE"))}
env.update(RUSTERPRET_CACHE=str(work / "cache"), RUSTERPRET_TOKEN="t", CARGO_TARGET_DIR=str(work / "native"))
native = subprocess.run(["cargo", "run", "-q", "--offline", "--bin", "libfoo"], cwd=site, env=env, capture_output=True, text=True).stdout.strip()
log = work / "server.txt"
with open(log, "w") as out:
    server = subprocess.Popen([binary, "serve", ".", "--port", str(port)], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
def get(page, x=1):
    try:
        with urllib.request.urlopen(f"http://127.0.0.1:{port}/{page}?x={x}", timeout=300) as reply:
            return reply.status, reply.read().decode()
    except urllib.error.HTTPError as error:
        return error.code, error.read().decode()[:200]
try:
    while "http://" not in log.read_text():
        time.sleep(0.05)
    print("module of the library src/foo.rs: native", repr(native), "| here", get("src/foo"))
    for name in ("src/lib", "src/bin/deep/er/main", "tests/t", "benches/b"):
        print(name, get(name))
    wrong = 0
    for round_ in range(3):
        for n in list(range(24)) + list(range(23, -1, -1)):
            status, body = get(f"src/bin/p{n:02}", n)
            wrong += (status, body) != (200, f"p{n:02}::inner::Local p{n:02} {n}")
        lib = get("src/lib", 5)
        wrong += lib != (200, "my_pack::inner::Local my_pack 5")
        (site / f"src/bin/p{round_:02}.rs").write_text(page.replace('{x}"', '{x} changed"') + Names.MAIN)
        status, body = get(f"src/bin/p{round_:02}", 9)
        wrong += (status, body) != (200, f"p{round_:02}::inner::Local p{round_:02} 9 changed")
    text = log.read_text()
    kept = sorted(set(l.split("(ready, ")[1].split(" library")[0] for l in text.splitlines() if l.startswith("prepared src/bin/p")))
    print(f"24 pages with their own names, three rounds forwards and backwards with a save each: wrong {wrong}; kept library functions seen: {kept}; 'did not fit' {text.count('did not fit')}")
finally:
    os.killpg(server.pid, signal.SIGTERM)
    server.wait(30)
