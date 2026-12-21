import os
import statistics
import subprocess
import sys
import time
import urllib.request
from pathlib import Path


class Timing:
    PAGE = 'pub fn run(x: i32) -> String {\n    let mut kept: Vec<i32> = (0..x).collect();\n    kept.sort_by(|a, b| b.cmp(a));\n    format!("{:?} {}", kept, rusterpret_test_faulty::third(&[1, 2, x]))\n}\n'
    MANIFEST = '[package]\nname = "timed"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nrusterpret-test-faulty = "=0.1.0"\n'

    def __init__(self, root, work, binary, port, rounds):
        self.root, self.work, self.binary, self.port, self.rounds = Path(root), Path(work), binary, port, rounds
        self.site, self.home = self.work / "site", self.work / "home"

    def lay(self):
        import json
        import shutil
        for name, text in {"Cargo.toml": self.MANIFEST, "index.rs": self.PAGE, "src/main.rs": "fn main() {}\n"}.items():
            (self.site / name).parent.mkdir(parents=True, exist_ok=True)
            (self.site / name).write_text(text)
        vendor = self.home / "vendor/rusterpret-test-faulty-0.1.0"
        shutil.copytree(self.root / "tests/crates/rusterpret-test-faulty-0.1.0", vendor)
        sums = vendor / ".cargo-checksum.json"
        if sums.exists():
            sums.write_text(json.dumps({"files": {}, "package": json.loads(sums.read_text())["package"]}))
        (self.home / "config.toml").write_text(f'[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "{self.home / "vendor"}"\n')
        environment = self.environment()
        subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=self.site, env=environment, check=True, capture_output=True)

    def environment(self):
        environment = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        environment.update(CARGO_HOME=str(self.home), RUSTERPRET_CACHE=str(self.work / "cache"))
        return environment

    def get(self):
        begun = time.perf_counter()
        with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/?x=9", timeout=60) as reply:
            reply.read()
        return (time.perf_counter() - begun) * 1000

    @staticmethod
    def shown(values):
        values = sorted(values)
        return f"median {statistics.median(values):.2f} ms, p95 {values[int(len(values) * 0.95) - 1]:.2f} ms, n {len(values)}"

    def run(self):
        self.lay()
        log = self.work / "server.txt"
        with open(log, "w") as output:
            server = subprocess.Popen([self.binary, "serve", ".", "--port", str(self.port)], cwd=self.site, stdout=output, stderr=subprocess.STDOUT, env=self.environment(), start_new_session=True)
        try:
            while "\nhttp://" not in log.read_text():
                time.sleep(0.05)
            for _ in range(20):
                self.get()
            unchanged = [self.get() for _ in range(self.rounds * 5)]
            saved = []
            for step in range(self.rounds):
                (self.site / "index.rs").write_text(self.PAGE.replace("(0..x)", f"(0..x + {step % 2})"))
                saved.append(self.get())
        finally:
            import signal
            os.killpg(server.pid, signal.SIGTERM)
            server.wait(30)
        prepared = [int(line.split(" in ")[1].split(" ms")[0]) for line in log.read_text().splitlines() if line.startswith("prepared index.rs")][1:]
        kept = sorted({line.split("(ready, ")[1].split(" library")[0] for line in log.read_text().splitlines() if line.startswith("prepared index.rs")})
        print(f"{Path(self.binary).name}: unchanged {self.shown(unchanged)}; save and request {self.shown(saved)}; preparation median {statistics.median(prepared)} ms; kept {kept}")


Timing(sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5])).run()
