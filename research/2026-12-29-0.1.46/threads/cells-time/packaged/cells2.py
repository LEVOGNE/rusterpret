import http.client
import os
import shutil
import signal
import statistics
import subprocess
import sys
import time
from pathlib import Path


class Arm:
    ROOT = Path(os.environ["TMPDIR"]) / "cells2-work"
    PORT = 29737
    PAGES = {
        "printed.rs": "pub fn run(x: i32) -> i32 {\n    for i in 0..x {\n        println!(\"line {i}\");\n    }\n    x\n}\n",
        "fib.rs": "fn fib(n: u64) -> u64 {\n    if n < 2 { n } else { fib(n - 1) + fib(n - 2) }\n}\n\npub fn run(x: u64) -> u64 {\n    fib(x)\n}\n",
        "formatted.rs": "pub fn run(x: i32) -> usize {\n    let mut total = 0usize;\n    for i in 0..x {\n        total += format!(\"line {i}\").len();\n    }\n    total\n}\n",
        "counted.rs": "pub fn run(x: i32) -> i32 {\n    let mut total = 0i32;\n    for i in 0..x {\n        total = total.wrapping_add(i.wrapping_mul(3) ^ 5);\n    }\n    total\n}\n",
    }
    ASKED = {"printed": "/printed?x=1000", "fib": "/fib?x=24", "formatted": "/formatted?x=1000"}

    def __init__(self, name, binary):
        self.name, self.binary = name, binary
        self.site = self.ROOT / name
        shutil.rmtree(self.site, ignore_errors=True)
        self.site.mkdir(parents=True)
        for file, text in self.PAGES.items():
            (self.site / file).write_text(text)
        self.values = {page: [] for page in self.ASKED}
        self.steps = {page: set() for page in self.ASKED}

    def asked(self, path):
        connection = http.client.HTTPConnection("127.0.0.1", self.PORT, timeout=120)
        began = time.perf_counter()
        connection.request("GET", path)
        reply = connection.getresponse()
        reply.read()
        taken = (time.perf_counter() - began) * 1000.0
        connection.close()
        if reply.status != 200:
            raise SystemExit(f"{self.name}: {path} answered {reply.status}")
        return taken, reply.getheader("x-rusterpret-steps")

    def run(self):
        written = self.ROOT / f"{self.name}.log"
        log = written.open("w")
        server = subprocess.Popen(
            [self.binary, "serve", str(self.site), "--port", str(self.PORT)],
            env=dict(os.environ, RUSTERPRET_CACHE=str(self.ROOT / f"cache-{self.name}")),
            stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
        try:
            while "http://" not in written.read_text():
                time.sleep(0.05)
            for page, path in self.ASKED.items():
                for _ in range(3):
                    self.steps[page].add(self.asked(path)[1])
                self.values[page].append(statistics.median(self.asked(path)[0] for _ in range(30)))
        finally:
            os.killpg(server.pid, signal.SIGTERM)
            server.wait()
            log.close()
            time.sleep(0.3)


def pressure():
    return Path("/proc/pressure/io").read_text().splitlines()[0]


arms = [Arm(*argument.split("=", 1)) for argument in sys.argv[2:]]
rounds = int(sys.argv[1])
print(f"{time.strftime('%H:%M:%S')} pressure before: {pressure()}", flush=True)
for _ in range(rounds):
    for arm in arms:
        arm.run()
    print(f"{time.strftime('%H:%M:%S')} round, load {os.getloadavg()[0]:.2f}, {pressure()}", flush=True)
print(f"{rounds} rounds in turn, median of 30 requests after 3 to warm up, a page that prints 1,000 lines with println!, fib(24) and a page that formats 1,000 lines without printing, ms")
for arm in arms:
    for page, values in arm.values.items():
        print(f"{arm.name}\t{page} (steps {','.join(sorted(map(str, arm.steps[page])))})\t{min(values):.3f} to {max(values):.3f}, median of the rounds {statistics.median(values):.3f}")
print(f"{time.strftime('%H:%M:%S')} pressure after: {pressure()}", flush=True)
