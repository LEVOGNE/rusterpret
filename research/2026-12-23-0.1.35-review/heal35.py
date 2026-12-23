import os, shutil, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path
work, port, binary = Path(sys.argv[1]).resolve(), int(sys.argv[2]), sys.argv[3]
for api in (False, True):
    base = work / ("api" if api else "plain")
    site = base / "site"; site.mkdir(parents=True)
    (site / "index.rs").write_text("pub fn run(x: i32) -> String {\n    format!(\"{:?}\", vec![x; 2])\n}\n")
    env = {k: v for k, v in os.environ.items() if not k.startswith("RUSTERPRET_")}
    env.update(RUSTERPRET_CACHE=str(base / "cache"), RUSTERPRET_TOKEN="t")
    log = base / "server.txt"
    with open(log, "w") as out:
        server = subprocess.Popen([binary, "serve", ".", "--port", str(port), *(["--api"] if api else [])], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
    def get(x):
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{port}/?x={x}", timeout=300) as r:
                return r.status, r.read().decode()
        except urllib.error.HTTPError as e:
            return e.code, e.read().decode()[:200]
    try:
        while "http://" not in log.read_text():
            time.sleep(0.05)
        print("before", get(1))
        folder = next(p for p in (base / "cache").iterdir() if p.name.startswith("0.1.35"))
        listed = subprocess.run([binary, "cache"], env=env, capture_output=True, text=True).stdout.replace(str(base), "B")
        print("cache lists:", listed.strip().replace("\n", " | ")[:300])
        shutil.rmtree(folder)
        (site / "index.rs").write_text("pub fn run(x: i32) -> String {\n    format!(\"{:?}\", vec![x; 3])\n}\n")
        began = time.time()
        print("after the folder of the library was removed and the page saved:", get(2), round(time.time() - began, 1), "s")
        print("again:", get(3))
        print("output:", [l[:150] for l in log.read_text().splitlines() if l.startswith("rusterpret:")][-4:])
    finally:
        os.killpg(server.pid, signal.SIGTERM); server.wait(30)
