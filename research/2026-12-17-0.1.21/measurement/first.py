import os
import shutil
import statistics
import subprocess
import sys
import time
from pathlib import Path


class First:
    def __init__(self, work, origin, crates, cache, port, rounds, programs):
        self.work = Path(work)
        self.origin = Path(origin)
        self.crates = crates
        self.cache = Path(cache)
        self.port = port
        self.rounds = int(rounds)
        self.programs = [pair.split("=", 1) for pair in programs]

    def once(self, name, program, round_number):
        version = subprocess.run([program, "--version"], capture_output=True, text=True).stdout.split()[-1]
        cache = self.work / f"cache-{name}-{round_number}"
        cache.mkdir(parents=True)
        for kept in self.cache.glob(f"{version}-*"):
            target = cache / kept.name
            target.mkdir()
            for part in kept.iterdir():
                if part.name != "crates":
                    subprocess.run(["cp", "-al", str(part), str(target / part.name)], check=True)
        site = self.work / f"site-{name}-{round_number}"
        shutil.copytree(self.origin, site)
        home = self.work / f"cargo-home-{name}-{round_number}"
        home.mkdir()
        (home / "config.toml").write_text(f'[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "{self.crates}"\n')
        kept = {key: value for key, value in os.environ.items() if not key.startswith(("CARGO_", "RUST", "RUSTERPRET_"))}
        log = self.work / f"{name}-{round_number}.log"
        began = time.perf_counter()
        with open(log, "w") as out:
            child = subprocess.Popen([program, "serve", "--port", str(self.port)], cwd=site, env=kept | {"CARGO_HOME": str(home), "RUSTERPRET_CACHE": str(cache)}, stdout=out, stderr=subprocess.STDOUT)
        try:
            while not any(line.startswith("http://") for line in log.read_text().splitlines()):
                if child.poll() is not None:
                    raise SystemExit(log.read_text())
                time.sleep(0.002)
            taken = (time.perf_counter() - began) * 1000
        finally:
            child.terminate()
            child.wait(timeout=30)
        if "preparing the standard library" in log.read_text():
            raise SystemExit(f"{name} prepared the standard library, so the cache was not taken over")
        return taken

    def run(self):
        if self.work.exists():
            shutil.rmtree(self.work)
        values = {name: [] for name, _ in self.programs}
        for round_number in range(1, self.rounds + 1):
            order = self.programs if round_number % 2 else list(reversed(self.programs))
            for name, program in order:
                values[name].append(self.once(name, program, round_number))
        print(f"the first start on the project of the first crate with a cache folder that holds the prepared standard library and nothing of the project, and a cargo home of its own that holds only the configuration of the directory source, {self.rounds} rounds in turn, load at the end {Path('/proc/loadavg').read_text().split()[0]}")
        for name, found in values.items():
            print(f"{name}\tmedian {statistics.median(found):.2f} ms\tlowest {min(found):.2f}\thighest {max(found):.2f}\t" + " ".join(f"{value:.0f}" for value in found))


if __name__ == "__main__":
    First(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5], sys.argv[6], sys.argv[7:]).run()
