import os, sys, shutil, subprocess, time, urllib.request, re, pathlib, signal
binary, name, port = sys.argv[1], sys.argv[2], sys.argv[3]
root = pathlib.Path(os.environ["TMPDIR"]) / "cost"
wt = pathlib.Path(os.environ["TMPDIR"]) / "wtm37"
src = wt / "research/2026-12-04-first-crate/project"
folder, home = root / f"e-{name}", root / f"eh-{name}"
cache = wt / "target/tmp/cache"
for place in (folder, home):
    if place.exists():
        shutil.rmtree(place)
for file in ("Cargo.toml", "Cargo.lock", "index.rs", "src/main.rs"):
    target = folder / file
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text((src / file).read_text())
(folder / "Cargo.toml").write_text((src / "Cargo.toml").read_text() + 'a = { path = "a" }\n')
(folder / "a/src").mkdir(parents=True)
(folder / "a/Cargo.toml").write_text('[package]\nname = "a"\nversion = "0.1.0"\nedition = "2024"\n')
(folder / "a/src/lib.rs").write_text("pub fn value() -> i32 {\n    1\n}\n")
(folder / "index.rs").write_text('pub fn run() -> i32 {\n    a::value() + strsim::hamming("ab", "ab").unwrap() as i32\n}\n')
lock = (folder / "Cargo.lock").read_text().replace(' "strsim",\n', ' "a",\n "strsim",\n')
(folder / "Cargo.lock").write_text(lock + '\n[[package]]\nname = "a"\nversion = "0.1.0"\n')
home.mkdir()
(home / "config.toml").write_text(f'[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "{wt}/tests/crates"\n')
env = dict(os.environ, CARGO_HOME=str(home), RUSTERPRET_CACHE=str(cache))
trace = root / f"etrace-{name}.txt"
command = ["strace", "-f", "-v", "-s", "20000", "-e", "trace=execve", "-o", str(trace), binary, "serve", str(folder), "--port", port]
server = subprocess.Popen(command, env=env, cwd=wt, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, start_new_session=True)
log = open(root / f"elog-{name}.txt", "w")
for line in server.stdout:
    log.write(line); log.flush()
    if "http://" in line:
        break
import threading
threading.Thread(target=lambda: [log.write(l) or log.flush() for l in server.stdout], daemon=True).start()
print(urllib.request.urlopen(f"http://127.0.0.1:{port}/").read(), flush=True)
os.killpg(server.pid, signal.SIGTERM)
time.sleep(1)
try:
    os.killpg(server.pid, signal.SIGKILL)
except ProcessLookupError:
    pass
sys.stdout.flush()
os._exit(0)
