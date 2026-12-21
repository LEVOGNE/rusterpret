import os, signal, statistics, subprocess, sys, time, urllib.request
from pathlib import Path


class Relative:
    def __init__(self, work, binary, port, rounds):
        self.work, self.binary, self.port, self.rounds = Path(work), binary, port, rounds
        self.site = self.work / "site"

    def run(self):
        (self.site / "parts").mkdir(parents=True)
        for n in range(80):
            (self.site / f"parts/m{n}.rs").write_text(f"pub fn v() -> i32 {{\n    {n}\n}}\n")
        mods = "".join(f'#[path = "parts/m{n}.rs"]\nmod m{n};\n' for n in range(80))
        body = " + ".join(f"m{n}::v()" for n in range(80))
        page = lambda k: f"{mods}\npub fn run(x: i32) -> i32 {{\n    {body} + x * {k}\n}}\n"
        (self.site / "index.rs").write_text(page(1))
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        env.update(RUSTERPRET_CACHE=os.environ["PROBE_CACHE"], RUSTERPRET_TOKEN="t")
        log = self.work / "server.txt"
        with open(log, "w") as out:
            server = subprocess.Popen([self.binary, "serve", ".", "--port", str(self.port), "--api"], cwd=self.site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
        try:
            while "\nhttp://" not in log.read_text() and "\napi http://" not in log.read_text():
                time.sleep(0.05)
            urllib.request.urlopen(f"http://127.0.0.1:{self.port}/?x=1", timeout=60).read()
            for k in range(self.rounds):
                (self.site / "index.rs").write_text(page(2 + k % 2))
                urllib.request.urlopen(f"http://127.0.0.1:{self.port}/?x=1", timeout=60).read()
        finally:
            os.killpg(server.pid, signal.SIGTERM)
            server.wait(30)
        ms = sorted(int(l.split(" in ")[1].split(" ms")[0]) for l in log.read_text().splitlines() if l.startswith("prepared index.rs"))[1:]
        print(f"{Path(self.binary).name}: 80 relative modules, preparation after a save median {statistics.median(ms)} ms, p95 {ms[int(len(ms) * 0.95) - 1]} ms, n {len(ms)}")


Relative(sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])).run()
