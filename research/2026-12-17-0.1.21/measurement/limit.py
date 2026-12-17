import os
import statistics
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path


class Limit:
    def __init__(self, work, cache, port, passes, source, programs):
        self.work = Path(work)
        self.cache = cache
        self.port = port
        self.passes = int(passes)
        self.source = source
        self.programs = [pair.split("=", 1) for pair in programs]

    def once(self, name, program):
        self.work.mkdir(parents=True, exist_ok=True)
        page = self.work / "page.rs"
        page.write_text(self.source)
        log = self.work / f"{name}.log"
        kept = {key: value for key, value in os.environ.items() if not key.startswith(("CARGO_", "RUST", "RUSTERPRET_"))}
        with open(log, "w") as out:
            child = subprocess.Popen([program, "serve", str(page), "--port", self.port], env=kept | {"RUSTERPRET_CACHE": self.cache}, stdout=out, stderr=subprocess.STDOUT)
        try:
            while not any(line.startswith("http://") for line in log.read_text().splitlines()):
                time.sleep(0.01)
            taken = []
            for index in range(12):
                began = time.perf_counter()
                try:
                    urllib.request.urlopen(f"http://127.0.0.1:{self.port}/?x=7", timeout=60).read()
                    raise SystemExit("the page answered 200")
                except urllib.error.HTTPError as error:
                    body = error.read().decode()
                    if "step limit of 100000000 exceeded" not in body:
                        raise SystemExit(body)
                if index >= 2:
                    taken.append((time.perf_counter() - began) * 1000)
        finally:
            child.terminate()
            child.wait(timeout=30)
        return taken

    def run(self):
        print(f"a request stopped by the step limit of 100,000,000 steps, 10 requests per start after 2 that are not counted, {self.passes} passes, the programs in turn, the order reversed every pass")
        for number in range(1, self.passes + 1):
            order = self.programs if number % 2 else list(reversed(self.programs))
            for name, program in order:
                taken = self.once(name, program)
                print(f"pass {number}\t{name}\tmedian {statistics.median(taken):.2f} ms\tlowest {min(taken):.2f}\thighest {max(taken):.2f}\tload {Path('/proc/loadavg').read_text().split()[0]}", flush=True)


if __name__ == "__main__":
    Limit(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], Path(sys.argv[5]).read_text(), sys.argv[6:]).run()
