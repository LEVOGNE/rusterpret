import fcntl, os, signal, subprocess, sys, time, urllib.request
from pathlib import Path
sys.path.insert(0, ".")
from prune35 import Prune
work, port = Path(sys.argv[1]).resolve(), int(sys.argv[2])
for tag, binary in [x.split("=", 1) for x in sys.argv[3:]]:
    for api in (False, True):
        base = work / f"{tag}-{'api' if api else 'plain'}"
        site = base / "site"; site.mkdir(parents=True)
        (site / "index.rs").write_text("pub fn run(x: i32) -> i32 {\n    x + 1\n}\n")
        cache = base / "cache"; cache.mkdir()
        for name in ("0.1.30-2-old", "0.1.36-2-new"):
            Prune.shelf(cache, name, files=3)
        env = {k: v for k, v in os.environ.items() if not k.startswith("RUSTERPRET_")}
        env.update(RUSTERPRET_CACHE=str(cache), RUSTERPRET_TOKEN="t")
        log = base / "server.txt"
        with open(log, "w") as out:
            server = subprocess.Popen([binary, "serve", ".", "--port", str(port), *(["--api"] if api else [])], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
        try:
            held_before = None
            while "http://" not in log.read_text():
                if held_before is None:
                    for folder in cache.glob("0.1.35-*"):
                        if (folder / "in-use").exists() and not (folder / "ready").exists():
                            try:
                                with open(folder / "in-use") as f:
                                    fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
                                held_before = False
                            except BlockingIOError:
                                held_before = True
                time.sleep(0.02)
            body = urllib.request.urlopen(f"http://127.0.0.1:{port}/?x=1", timeout=120).read().decode()
            time.sleep(0.5)
            lines = [l for l in log.read_text().splitlines() if l.startswith(("rusterpret", "http://", "api http"))]
            kinds = ["address" if l.startswith(("http://", "api http")) else "other versions" if "other versions" in l else "serving" if "serving" in l else "preparing" if "preparing" in l else l[:40] for l in lines]
            listed = subprocess.run([binary, "cache", "prune", "--dry-run"], env=env, capture_output=True, text=True).stdout
            own = [l for l in listed.splitlines() if "0.1.35" in l]
            print(f"{tag} {'api' if api else 'plain'}: answer {body}; order {kinds}; in-use held while preparing: {held_before}; {[l.replace(str(base), 'B')[:150] for l in lines if 'other versions' in l]}")
        finally:
            os.killpg(server.pid, signal.SIGTERM); server.wait(30)
