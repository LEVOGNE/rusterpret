import os, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from name33 import Names

root, work, port, binary, api = Path(sys.argv[1]), Path(sys.argv[2]).resolve(), int(sys.argv[3]), sys.argv[4], sys.argv[5] == "api"
site = work / "site"
page = Names.BODY.replace("EXTRA", "") + Names.MAIN
lib = Names.BODY.replace("EXTRA", "")
files = {
    "Cargo.toml": '[package]\nname = "top"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[dependencies]\na-mem = { path = "a-mem" }\nb-mem = { path = "b-mem" }\n\n[workspace]\nmembers = ["a-mem", "b-mem"]\n',
    "src/main.rs": page, "src/bin/tool.rs": page, "src/lib.rs": lib,
    "a-mem/Cargo.toml": '[package]\nname = "a-mem"\nversion = "0.1.0"\nedition = "2024"\n',
    "a-mem/src/main.rs": page, "a-mem/src/bin/tool.rs": page, "a-mem/src/lib.rs": lib,
    "b-mem/Cargo.toml": '[package]\nname = "b-mem"\nversion = "0.1.0"\nedition = "2024"\nautobins = false\n\n[lib]\nname = "bee"\n\n[[bin]]\nname = "named-bin"\npath = "src/chosen.rs"\n',
    "b-mem/src/main.rs": page, "b-mem/src/bin/tool.rs": page, "b-mem/src/lib.rs": lib, "b-mem/src/chosen.rs": page,
    "rust-toolchain.toml": (root / "rust-toolchain.toml").read_text(),
}
for name, text in files.items():
    (site / name).parent.mkdir(parents=True, exist_ok=True)
    (site / name).write_text(text)
env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS", "RUST_BACKTRACE"))}
env.update(RUSTERPRET_CACHE=str(work / "cache"), RUSTERPRET_TOKEN="t", CARGO_TARGET_DIR=str(work / "native"))
subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=site, env=env, capture_output=True)
def native(package, binary):
    done = subprocess.run(["cargo", "run", "-q", "--offline", "-p", package, "--bin", binary], cwd=site, env=env, capture_output=True, text=True)
    return done.stdout.strip() if done.returncode == 0 else "native: no such target"
cases = [("src/main", "top", "top"), ("src/bin/tool", "top", "tool"), ("src/lib", None, "top::inner::Local top 1"),
         ("a-mem/src/main", "a-mem", "a-mem"), ("a-mem/src/bin/tool", "a-mem", "tool"), ("a-mem/src/lib", None, "a_mem::inner::Local a_mem 1"),
         ("b-mem/src/chosen", "b-mem", "named-bin"), ("b-mem/src/lib", None, "bee::inner::Local bee 1"),
         ("b-mem/src/main", None, "rusterpret_source::inner::Local rusterpret_source 1"), ("b-mem/src/bin/tool", None, "rusterpret_source::inner::Local rusterpret_source 1")]
log = work / "server.txt"
with open(log, "w") as out:
    server = subprocess.Popen([binary, "serve", ".", "--port", str(port), *(["--api"] if api else [])], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
wrong = 0
try:
    while "http://" not in log.read_text():
        if server.poll() is not None:
            raise SystemExit(log.read_text()[-600:])
        time.sleep(0.05)
    for page_name, package, target in cases:
        want = native(package, target) if package else target
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{port}/{page_name}?x=1", timeout=300) as reply:
                got = (reply.status, reply.read().decode())
        except urllib.error.HTTPError as error:
            got = (error.code, error.read().decode()[:260])
        same = got == (200, want)
        wrong += not same
        print(f"{page_name}: here {got} | {'cargo run' if package else 'expected'} {want!r} | {'same' if same else 'DIFFERENT'}{' PATH' if api and '/srv/' in got[1] else ''}")
finally:
    os.killpg(server.pid, signal.SIGTERM)
    server.wait(30)
print("wrong:", wrong)
