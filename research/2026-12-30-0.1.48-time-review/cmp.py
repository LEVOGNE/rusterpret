import os, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path
work, port = Path(sys.argv[1]).resolve(), int(sys.argv[2])
reqs = [f"/threads?n={n}" for n in [0,1,2,3,4,5,6,7,8,10,11,12,13,15,16,17,18,19,20,21,22,23,25,26,31,34,37,39,40,41,42,44,45,27,28,29,30]] + [f"/lim?n={n}" for n in [1,2,3,4,8,9,10,11,13]] + ["/tls?x=3", "/calculator", "/calculator?x=3"]
out = {}
for tag, binary in [a.split("=") for a in sys.argv[3:]]:
    env = {k: v for k, v in os.environ.items() if not k.startswith("RUSTERPRET_")}; env["RUSTERPRET_CACHE"] = str(work / f"cache-{tag}")
    log = work / f"server-{tag}.txt"
    s = subprocess.Popen([binary, "serve", ".", "--port", str(port)], cwd=work / "site", stdout=open(log, "w"), stderr=subprocess.STDOUT, env=env, start_new_session=True)
    while "\nhttp://" not in log.read_text(): time.sleep(0.05)
    for q in reqs:
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{port}{q}", timeout=120) as r: got = (r.status, r.headers.get("X-Rusterpret-Steps"), r.read()[:200])
        except urllib.error.HTTPError as e:
            import re
            got = (e.code, e.headers.get("X-Rusterpret-Error-Kind"), re.sub(rb"\(\d+\)", b"", e.read())[:160])
        out.setdefault(q, {})[tag] = got
    os.killpg(s.pid, signal.SIGTERM); s.wait(30)
a, b = [x.split("=")[0] for x in sys.argv[3:]]
diff = [(q, v) for q, v in out.items() if v[a] != v[b]]
print(f"{len(out)} requests; differing in status, steps or body: {len(diff)}")
for q, v in diff: print("  ", q, "|", v[a][:2], v[a][2][:90], "|", v[b][:2], v[b][2][:90])
