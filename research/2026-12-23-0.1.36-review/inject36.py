import os, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from any30 import Any
from cargo36 import PAGE, LIB, Cases
root, work, port, binary = Path(sys.argv[1]), Path(sys.argv[2]).resolve(), int(sys.argv[3]), sys.argv[4]
names = ['plain', 'quote"d', "apo'st", 'back\\slash', 'new\nline', 'tab\there', 'x"\nbuild.rustflags=["--cfg","two"]\n#', "x'\nbuild.rustflags=['--cfg','two']\n#", 'x", build.rustflags=["--cfg","two"], y="', 'uniä̈​', 'x\\"y', 'ends\\']
for slot, name in enumerate(names):
    for where in ("cache", "site"):
        p = Any(root, work / f"i{slot}{where}"); p.lay()
        Cases.put(p, "index.rs", PAGE); Cases.put(p, "mylib/src/lib.rs", LIB)
        site = p.site
        cache = work / "cache-plain"
        if where == "cache":
            cache = p.work / name / "cache"
        else:
            site = p.work / name / "site"
            site.parent.mkdir(parents=True)
            os.rename(p.site, site)
        env = p.environment(); env["RUSTERPRET_CACHE"] = str(cache)
        log = p.work / "server.txt"
        with open(log, "w") as out:
            server = subprocess.Popen([binary, "serve", ".", "--port", str(port)], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
        try:
            deadline = time.time() + 200
            while "\nhttp://" not in log.read_text() and server.poll() is None and time.time() < deadline:
                time.sleep(0.05)
            if server.poll() is not None:
                got = "no start: " + log.read_text().strip().splitlines()[-1][:150]
            else:
                try:
                    with urllib.request.urlopen(f"http://127.0.0.1:{port}/?x=1", timeout=300) as r:
                        got = r.read().decode()
                except urllib.error.HTTPError as e:
                    got = f"{e.code}: " + " ".join(e.read().decode().split())[:230]
        finally:
            try: os.killpg(server.pid, signal.SIGTERM)
            except ProcessLookupError: pass
            server.wait(30)
        verdict = "ok" if got == "false false false false 2147483647 2" else ("INJECTED" if got.startswith("false true") else "other")
        print(f"{where} folder below {name!r}: {got[:240]!r} [{verdict}]".replace(str(work), "W"))
