import os, sys, time, subprocess, signal, urllib.request, urllib.error
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from lock37 import Lock
root, work, binary, port = sys.argv[1], Path(sys.argv[2]).resolve(), sys.argv[3], int(sys.argv[4])
def tree(pid):
    kids = {}
    for p in Path("/proc").iterdir():
        if p.name.isdigit():
            try:
                stat = (p / "stat").read_text().rsplit(")", 1)[1].split()
                kids.setdefault(int(stat[1]), []).append(int(p.name))
            except OSError: pass
    out, todo = [], [pid]
    while todo:
        q = todo.pop()
        for c in kids.get(q, []):
            try: cmd = [a.decode()[-28:] for a in (Path(f"/proc/{c}/cmdline").read_bytes().split(b"\0")[:-1])]
            except OSError: cmd = []
            out.append((c, q, cmd)); todo.append(c)
    return out
def workers(pid): return sorted(c for c, _, cmd in tree(pid) if "--worker" in cmd)
for slot, (label, flags, how) in enumerate([("plain", [], "direct"), ("--analysis-memory 4096", ["--analysis-memory", "4096"], "direct"), ("--api", ["--api"], "direct"), ("--api --analysis-memory", ["--api", "--analysis-memory", "4096"], "direct"), ("starter ended, server is a child of 1", [], "shell"), ("starter ended, --api --analysis-memory", ["--api", "--analysis-memory", "4096"], "shell")]):
    base = work / f"v{slot}"; L = Lock(root, base, [port], binary); site = L.lay(base)
    env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
    env.update(CARGO_HOME=str(base / "home"), RUSTERPRET_CACHE=str(base / "cache"), RUSTERPRET_TOKEN="t")
    log = base / "server.txt"
    if how == "direct":
        s = subprocess.Popen([binary, "serve", ".", "--port", str(port), *flags], cwd=site, stdout=open(log, "w"), stderr=subprocess.STDOUT, env=env, start_new_session=True); pid = s.pid
    else:
        sh = subprocess.Popen(["sh", "-c", f'"{binary}" serve . --port {port} {" ".join(flags)} > "{log}" 2>&1 & echo $! > "{base}/pid"'], cwd=site, env=env, start_new_session=True); sh.wait()
        time.sleep(0.3); pid = int((base / "pid").read_text())
    dl = time.time() + 200
    while "\nhttp://" not in log.read_text() and time.time() < dl: time.sleep(0.05)
    ppid = int(Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()[1])
    seen = []
    for n in range(4):
        with open(site / "index.rs", "w") as f: f.write(f"pub fn run() -> i32 {{\n    b::f() + {n}\n}}\n")
        out = []; L.get(port, out); time.sleep(1.2); seen.append((out[0][:40], workers(pid)))
    time.sleep(4)
    idle = workers(pid)
    print(f"{label}: server {pid} parent {ppid}; tree {[(c, q, cmd[1:]) for c, q, cmd in tree(pid)]}\n   answers and analysis processes: {seen}; after 4 s of rest: {idle}; log tail: {log.read_text()[-200:]!r}", flush=True)
    w = workers(pid); t = time.time(); os.kill(pid, signal.SIGKILL)
    if how == "direct": s.wait()
    while any(os.path.exists(f"/proc/{p}") for p in w) and time.time() - t < 30: time.sleep(0.02)
    print(f"   after KILL of the server: analysis processes gone after {time.time()-t:.2f}s, left {[p for p in w if os.path.exists(f'/proc/{p}')]}", flush=True)
    for p in w:
        if os.path.exists(f"/proc/{p}"): os.kill(p, signal.SIGKILL)
