import os, signal, subprocess, sys, time, urllib.request
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from any30 import Any
from cargo36 import PAGE, LIB, Cases
root, work, port = Path(sys.argv[1]), Path(sys.argv[2]).resolve(), int(sys.argv[3])
for tag, binary in [x.split("=", 1) for x in sys.argv[4:]]:
    for api in (False, True):
        p = Any(root, work / f"{tag}-{api}"); p.lay()
        Cases.put(p, "index.rs", PAGE); Cases.put(p, "mylib/src/lib.rs", LIB); Cases.put(p, ".cargo/config.toml", '[build]\nrustflags = ["--cfg", "one"]\n')
        env = p.environment(); env["RUSTERPRET_CACHE"] = str(work / f"cache-{tag}")
        log = p.work / "server.txt"
        with open(log, "w") as out:
            server = subprocess.Popen([binary, "serve", ".", "--port", str(port), *(["--api"] if api else [])], cwd=p.site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
        try:
            while "\nhttp://" not in log.read_text():
                time.sleep(0.05)
            get = lambda: urllib.request.urlopen(f"http://127.0.0.1:{port}/?x=1", timeout=300).read().decode()
            first = get()
            for n in range(6):
                get()
            for n in range(6):
                Cases.put(p, "index.rs", PAGE.replace("mylib::next(x))", f"mylib::next(x) + {n})"))
                get()
            for n in range(3):
                Cases.put(p, "mylib/src/lib.rs", LIB.replace("start + 1", f"start + {n + 2}"))
                get()
            os.utime(p.site / ".cargo/config.toml")
            get()
            text = log.read_text()
            print(f"{tag} {'api' if api else 'plain'}: first {first!r}; 'prepared the dependencies' lines: {text.count('prepared the dependencies of')}; pages prepared: {sum(1 for l in text.splitlines() if l.startswith('prepared index.rs'))}")
        finally:
            os.killpg(server.pid, signal.SIGTERM); server.wait(30)
