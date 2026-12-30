import os, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path
work, port, binary, page, cases = Path(sys.argv[1]).resolve(), int(sys.argv[2]), sys.argv[3], sys.argv[4], [int(c) for c in sys.argv[5].split(",")]
site = work / "site"
env = {k: v for k, v in os.environ.items() if not k.startswith("RUSTERPRET_")}
env["RUSTERPRET_CACHE"] = str(work / "cache")
log = work / f"server-{page}.txt"
server = subprocess.Popen([binary, "serve", ".", "--port", str(port)], cwd=site, stdout=open(log, "w"), stderr=subprocess.STDOUT, env=env, start_new_session=True)
while "\nhttp://" not in log.read_text():
    if server.poll() is not None: raise SystemExit(log.read_text())
    time.sleep(0.05)
native_bin = work / ("native" if page == "" else f"native-{page}")
tally = {"same": 0, "named": 0, "OTHER": 0}
try:
    for n in cases:
        try:
            d = subprocess.run([str(native_bin), str(n)], capture_output=True, text=True, timeout=20, stdin=subprocess.DEVNULL); native = d.stdout if d.returncode == 0 else f"exit {d.returncode} {d.stdout}"
        except subprocess.TimeoutExpired: native = "HANGS"
        st = time.time()
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{port}/{page}?n={n}", timeout=180) as r: served, steps = r.read().decode(), r.headers.get("X-Rusterpret-Steps")
        except urllib.error.HTTPError as e:
            body = " ".join(e.read().decode().split()); steps = None
            served = f"{e.code} {e.headers.get('X-Rusterpret-Error-Kind')}: " + (body.split("runtime error in ")[1] if "runtime error in " in body else body)[:230]
        except Exception as e: served, steps = f"NO ANSWER {e!r}"[:100], None
        took = time.time() - st
        kind = "same" if served == native or (native == "PANIC" and served.startswith("500 panic")) else ("named" if served[:3] in ("500", "501") else "OTHER")
        tally[kind] += 1
        print(f"{kind:5} {n}: native `{native[:150]}` | served `{served[:260]}` | {took:.1f} s, steps {steps}", flush=True)
    time.sleep(0.3)
    print("server alive:", server.poll() is None, "| rss KiB:", [l.split()[1] for l in open(f"/proc/{server.pid}/status") if l.startswith("VmRSS")])
finally:
    os.killpg(server.pid, signal.SIGTERM); server.wait(30)
print(tally)
