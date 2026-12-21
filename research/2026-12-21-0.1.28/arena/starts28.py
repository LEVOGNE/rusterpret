import os
import shutil
import statistics
import subprocess
import sys
import time
import urllib.request
from pathlib import Path


class Starts:
    PAGE = "pub fn run(x: i32) -> i32 {\n    let kept = vec![x; 4];\n    kept.iter().sum()\n}\n"

    def __init__(self, work, port, rounds, starts, unchanged, programs):
        self.work, self.port = Path(work).resolve(), int(port)
        self.rounds, self.starts, self.unchanged = int(rounds), int(starts), int(unchanged)
        self.programs = [pair.split("=", 1) for pair in programs]

    def get(self):
        began = time.perf_counter()
        with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/page?x=3", timeout=120) as reply:
            body = reply.read()
            if reply.status != 200 or body != b"12":
                raise SystemExit(f"wrong answer {reply.status} {body!r}")
        return (time.perf_counter() - began) * 1000

    def served(self, tag):
        site = self.work / f"site-{tag}"
        site.mkdir(parents=True, exist_ok=True)
        (site / "page.rs").write_text(self.PAGE)
        environment = {name: value for name, value in os.environ.items() if not name.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        environment["RUSTERPRET_CACHE"] = str(self.work / f"cache-{tag}")
        log = self.work / f"server-{tag}.txt"
        return site, environment, log

    def once(self, tag, program):
        site, environment, log = self.served(tag)
        with open(log, "w") as output:
            server = subprocess.Popen([program, "serve", ".", "--port", str(self.port)], cwd=site, stdout=output, stderr=subprocess.STDOUT, env=environment)
        try:
            while "\nhttp://" not in log.read_text() and server.poll() is None:
                time.sleep(0.01)
            first = self.get()
            later = [self.get() for _ in range(self.unchanged)]
            return first, later
        finally:
            server.terminate()
            server.wait()

    @staticmethod
    def line(values):
        values = sorted(values)
        return f"{len(values)}\t{statistics.median(values):.3f}\t{values[int(len(values) * 0.95) - 1]:.3f}\t{values[-1]:.3f}"

    def run(self):
        for tag, program in self.programs:
            self.once(tag, program)
        print("round\tprogram\tmeasure\trequests\tmedian ms\tp95 ms\thighest ms\tload", flush=True)
        for index in range(self.rounds):
            order = self.programs if index % 2 == 0 else self.programs[::-1]
            for tag, program in order:
                firsts, laters = [], []
                for _ in range(self.starts):
                    first, later = self.once(tag, program)
                    firsts.append(first)
                    laters.extend(later)
                load = Path("/proc/loadavg").read_text().split()[0]
                print(f"{index + 1}\t{tag}\tfirst request after the start\t{self.line(firsts)}\t{load}", flush=True)
                print(f"{index + 1}\t{tag}\tunchanged request\t{self.line(laters)}\t{load}", flush=True)


Starts(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5], sys.argv[6:]).run()
