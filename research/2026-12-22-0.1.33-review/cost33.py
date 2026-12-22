import os, signal, statistics, subprocess, sys, time, urllib.request
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from name33 import Names

work, port = Path(sys.argv[1]).resolve(), int(sys.argv[2])
page = Names.BODY.replace("EXTRA", "") + Names.MAIN
for tag, binary in [pair.split("=", 1) for pair in sys.argv[3:]]:
    firsts, saves = [], []
    for start in range(6):
        site = work / f"{tag}-{start}/site"
        (site / "src").mkdir(parents=True)
        (site / "Cargo.toml").write_text('[package]\nname = "cost"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n')
        (site / "src/main.rs").write_text(page)
        (site / "src/lib.rs").write_text("pub fn nothing() {}\n")
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        env["RUSTERPRET_CACHE"] = str(work / f"cache-{tag}")
        log = site.parent / "server.txt"
        with open(log, "w") as out:
            server = subprocess.Popen([binary, "serve", ".", "--port", str(port)], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
        try:
            while "http://" not in log.read_text():
                time.sleep(0.05)
            get = lambda: urllib.request.urlopen(f"http://127.0.0.1:{port}/src/main?x=1", timeout=120).read()
            get()
            for step in range(15):
                (site / "src/main.rs").write_text(page.replace("{x}", "{x} " + str(step)))
                get()
        finally:
            os.killpg(server.pid, signal.SIGTERM)
            server.wait(30)
        lines = [l for l in log.read_text().splitlines() if l.startswith("prepared src/main.rs")]
        ms = [int(l.split(" in ")[1].split(" ms")[0]) for l in lines]
        if start:
            firsts.append((ms[0], lines[0].split("(ready, ")[1]))
            saves += ms[1:]
    print(f"{tag}: first preparation after a start (5 starts, the cache warm): {sorted(f[0] for f in firsts)} ms, {firsts[0][1]}; after a save median {statistics.median(saves)} ms, p95 {sorted(saves)[int(len(saves) * 0.95) - 1]} ms, n {len(saves)}")
