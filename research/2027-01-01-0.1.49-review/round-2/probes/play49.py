import json, os, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path
binary, work, port = sys.argv[1], Path(sys.argv[2]).resolve(), int(sys.argv[3])
work.mkdir(parents=True, exist_ok=True); (work / "tmp").mkdir(exist_ok=True)
env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
env.update(RUSTERPRET_CACHE=str(work / "cache"), TMPDIR=str(work / "tmp"))
log = work / "log.txt"
p = subprocess.Popen([binary, "playground", "--port", str(port), "--preview-port", str(port + 1)], cwd=work, stdout=open(log, "w"), stderr=subprocess.STDOUT, env=env, start_new_session=True)
dl = time.time() + 240
while "http://" not in log.read_text() and time.time() < dl and p.poll() is None: time.sleep(0.1)
def ask(method, url, token="", body=None):
    r = urllib.request.Request(url, data=(body or "").encode() if method == "POST" else None, method=method, headers={"Content-Type": "application/json", **({"Authorization": "Bearer " + token} if token else {})})
    try:
        with urllib.request.urlopen(r, timeout=200) as a: return a.status, a.read().decode()
    except urllib.error.HTTPError as e: return e.code, e.read().decode()
def descendants(pid):
    kids = {}
    for q in Path("/proc").iterdir():
        if q.name.isdigit():
            try: kids.setdefault(int((q / "stat").read_text().rsplit(")", 1)[1].split()[1]), []).append(int(q.name))
            except OSError: pass
    out, todo = [], [pid]
    while todo:
        for c in kids.get(todo.pop(), []):
            try: cmd = [a.decode()[-24:] for a in Path(f"/proc/{c}/cmdline").read_bytes().split(b"\0")[:-1]][1:4]
            except OSError: cmd = []
            out.append((c, cmd)); todo.append(c)
    return out
base = f"http://127.0.0.1:{port}"
s, b = ask("POST", base + "/.rusterpret/playground/session"); print("session:", s, b[:160].replace(str(work), "W"))
v = json.loads(b); token = v["session"]; preview = v["preview"]
print("page:", ask("GET", preview)[1][:60].replace("\n", " "))
print("write of a page:", ask("POST", base + "/.rusterpret/api/write", token, json.dumps({"file": "index.rs", "content": "pub fn run() -> i32 {\n    41 + 1\n}\n"}))[1][:80], "->", ask("GET", preview))
print("write of a Cargo.toml:", ask("POST", base + "/.rusterpret/api/write", token, json.dumps({"file": "Cargo.toml", "content": "[package]\nname = \"p\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"}))[1][:200], "->", ask("GET", preview)[1][:230])
d = descendants(p.pid); print("processes below the playground:", d)
print("crates folders in the cache:", [str(x.relative_to(work)) for x in (work / "cache").rglob("crates")], "| calls:", len(list((work / "cache").rglob("calls"))))
t = time.time(); os.kill(p.pid, signal.SIGKILL); p.wait()
pids = [c for c, _ in d]
while any(os.path.exists(f"/proc/{q}") for q in pids) and time.time() - t < 40: time.sleep(0.02)
left = [q for q in pids if os.path.exists(f"/proc/{q}")]
print(f"after KILL of the playground: all gone after {time.time()-t:.2f}s, left {left}")
for q in left: os.kill(q, signal.SIGKILL)
