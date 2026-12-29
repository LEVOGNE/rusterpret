import os, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path
work, port = Path(sys.argv[1]).resolve(), int(sys.argv[2])
out = {}
pages = sorted(p.stem for p in (work / "site").glob("*.rs"))
for tag, binary in [a.split("=") for a in sys.argv[3:]]:
    env = {k: v for k, v in os.environ.items() if not k.startswith("RUSTERPRET_")}; env["RUSTERPRET_CACHE"] = str(work / f"cache-{tag}")
    log = work / f"server-{tag}.txt"
    s = subprocess.Popen([binary, "serve", ".", "--port", str(port)], cwd=work / "site", stdout=open(log, "w"), stderr=subprocess.STDOUT, env=env, start_new_session=True)
    while "\nhttp://" not in log.read_text(): time.sleep(0.05)
    for p in pages:
        for q in ("", "?x=3", "?n=5", "?x=3"):
            try:
                with urllib.request.urlopen(f"http://127.0.0.1:{port}/{'' if p == 'index' else p}{q}", timeout=120) as r: got = (r.status, r.headers.get("X-Rusterpret-Steps"), r.read())
            except urllib.error.HTTPError as e: got = (e.code, e.headers.get("X-Rusterpret-Steps"), e.read()[:300])
            except Exception as e: got = ("none", None, repr(e)[:60].encode())
            out.setdefault((p, q), {})[tag] = got
    os.killpg(s.pid, signal.SIGTERM); s.wait(30)
    printed = [l for l in log.read_text().splitlines() if l.startswith("dropped")]
    out[("log", tag)] = printed
tags = [a.split("=")[0] for a in sys.argv[3:]]
diff = [(k, v) for k, v in out.items() if k[0] != "log" and v[tags[0]] != v[tags[1]]]
print(f"{len([k for k in out if k[0] != 'log'])} requests on {len(pages)} pages; differing in status, steps or body: {len(diff)}")
for k, v in diff[:8]: print("  ", k, v[tags[0]][:2], v[tags[1]][:2], v[tags[0]][2][:80], v[tags[1]][2][:80])
print("tls:", out[("tls", "?x=3")][tags[1]]); print("printed by destructors:", out[("log", tags[0])] == out[("log", tags[1])], len(out[("log", tags[1])]))
