import json, os, signal, socket, subprocess, sys, threading, time, urllib.request, urllib.error
from pathlib import Path
work, port, binary = Path(sys.argv[1]).resolve(), int(sys.argv[2]), sys.argv[3]
site = work / "site"
(site / "other.rs").write_text("pub fn run() -> i32 {\n    41 + 1\n}\n")
(site / "nap.rs").write_text("pub fn run(ms: u64) -> String {\n    std::thread::sleep(std::time::Duration::from_millis(ms));\n    format!(\"napped {ms}\")\n}\n")
def start(opts=(), tag="s"):
    env = {k: v for k, v in os.environ.items() if not k.startswith("RUSTERPRET_")}; env.update(RUSTERPRET_CACHE=str(work / "cache"), RUSTERPRET_TOKEN="t")
    log = work / f"srv-{tag}.txt"
    s = subprocess.Popen([binary, "serve", ".", "--port", str(port), *opts], cwd=site, stdout=open(log, "w"), stderr=subprocess.STDOUT, env=env, start_new_session=True)
    while "\nhttp://" not in log.read_text(): time.sleep(0.05)
    return s
def get(path, out=None, timeout=60):
    st = time.time()
    try:
        with urllib.request.urlopen(f"http://127.0.0.1:{port}{path}", timeout=timeout) as r: got = f"{r.status} {r.read().decode()[:40]}"
    except urllib.error.HTTPError as e: got = f"{e.code} {e.headers.get('X-Rusterpret-Error-Kind')}"
    except Exception as e: got = f"none {type(e).__name__}"
    res = (got, round(time.time() - st, 1))
    if out is not None: out.append(res)
    return res
def status(pid, key):
    return [l.split()[1] for l in open(f"/proc/{pid}/status") if l.startswith(key)][0]
s = start()
get("/nap?ms=1"); get("/other")
# 1. another page beside a sleeper
out = []; t = threading.Thread(target=get, args=("/nap?ms=6000", out)); t.start(); time.sleep(0.5)
beside = [get("/other"), get("/nap?ms=10"), get("/other")]; t.join()
print("beside a 6 s sleeper:", beside, "| the sleeper:", out)
# 2. many sleepers at once
for count in (50, 300):
    out = []; ts = [threading.Thread(target=get, args=("/nap?ms=5000", out, 90)) for _ in range(count)]
    st = time.time()
    for t in ts: t.start()
    time.sleep(2.5); mid = get("/other"); th, rss = status(s.pid, "Threads"), status(s.pid, "VmRSS")
    for t in ts: t.join()
    kinds = {}
    for got, took in out: kinds[got] = kinds.get(got, 0) + 1
    print(f"{count} sleepers of 5 s at once: answers {kinds}; slowest {max(t for _, t in out)} s, all done after {time.time() - st:.1f} s; another page meanwhile {mid}; threads {th}, rss {rss} KiB; afterwards rss {status(s.pid, 'VmRSS')} KiB, {get('/other')}")
# 3. the client leaves
c = socket.create_connection(("127.0.0.1", port)); c.sendall(b"GET /nap?ms=8000 HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n"); time.sleep(0.5); c.close()
print("after a client left a sleeping request:", get("/other"), "threads", status(s.pid, "Threads"))
time.sleep(9); print("   9 s later: threads", status(s.pid, "Threads"), get("/other"))
# 4. SIGTERM during a sleep
out = []; t = threading.Thread(target=get, args=("/nap?ms=9000", out)); t.start(); time.sleep(1)
st = time.time(); os.killpg(s.pid, signal.SIGTERM); s.wait(30); t.join()
print(f"SIGTERM during a sleep: server gone after {time.time() - st:.1f} s, exit {s.returncode}; the request: {out}")
# 5. behind the interface
s = start(["--api"], "api")
def api(op, given):
    st = time.time(); r = urllib.request.Request(f"http://127.0.0.1:{port}/.rusterpret/api/{op}", data=json.dumps(given).encode(), headers={"Authorization": "Bearer t", "Content-Type": "application/json"})
    try: j = json.loads(urllib.request.urlopen(r, timeout=60).read()); return f"{j.get('status')} {' '.join(str(j.get('body')).split())[:110]}", round(time.time() - st, 1)
    except urllib.error.HTTPError as e: return f"{e.code} {e.read().decode()[:150]}", round(time.time() - st, 1)
src = lambda ms: f"pub fn run() -> String {{\n    std::thread::sleep(std::time::Duration::from_millis({ms}));\n    String::from(\"evaluated\")\n}}\n"
print("--api run 2 s:", api("run", {"page": "/nap", "arguments": {"ms": 2000}}), "| run 11 s:", api("run", {"page": "/nap", "arguments": {"ms": 11000}}))
print("--api evaluate 2 s:", api("evaluate", {"source": src(2000)}), "| evaluate 11 s:", api("evaluate", {"source": src(11000)}), "| evaluate 6 s twice:", api("evaluate", {"source": src(6000)}), api("evaluate", {"source": src(6000)}))
os.killpg(s.pid, signal.SIGTERM); s.wait(30)
