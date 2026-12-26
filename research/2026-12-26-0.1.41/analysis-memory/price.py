import os
import statistics
import subprocess
import sys
import time
import urllib.request
from pathlib import Path


class Price:
    PORT = 29738

    def __init__(self, binary, site, cache):
        self.binary, self.site, self.cache = binary, site, cache

    def once(self, options):
        began = time.perf_counter()
        server = subprocess.Popen([self.binary, "serve", str(self.site), "--port", str(self.PORT), *options],
                                  env=dict(os.environ, RUSTERPRET_CACHE=str(self.cache)),
                                  stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        try:
            while "http://" not in server.stdout.readline():
                pass
            body = urllib.request.urlopen(f"http://127.0.0.1:{self.PORT}/ok?x=4", timeout=60).read()
            taken = (time.perf_counter() - began) * 1000.0
            if body != b"8":
                raise SystemExit(f"answer {body!r}")
            return taken
        finally:
            server.kill()
            server.wait()
            time.sleep(0.2)

    def run(self, rounds):
        plain, bounded = [], []
        self.once([])
        for _ in range(rounds):
            plain.append(self.once([]))
            bounded.append(self.once(["--analysis-memory", "4096"]))
        for name, taken in (("without the option", plain), ("with --analysis-memory 4096", bounded)):
            print(f"{name}: start of the server until the first answer of a page, {rounds} starts in turn, ms: median {statistics.median(taken):.2f}, lowest {min(taken):.2f}, highest {max(taken):.2f}")


Price(sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])).run(20)
