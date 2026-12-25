import http.client
import os
import shutil
import signal
import statistics
import subprocess
import sys
import threading
import time
from pathlib import Path


class Arm:
    ROOT = Path(os.environ["TMPDIR"]) / "ab2-work"
    PROGRAMS = Path("/srv/az5-runner/projekte/rusterpret/tests/programs")
    PAGES = (("integers", "/integers?x=39", 200), ("shapes", "/shapes?x=39", 400), ("doubled", "/doubled?x=7", 2000), ("math", "/math?x=39", 200))
    PORT = 29733

    def __init__(self, name, binary):
        self.name, self.binary = name, binary
        self.site = self.ROOT / name
        self.site.mkdir(parents=True, exist_ok=True)
        for name, _, _ in self.PAGES:
            (self.site / f"{name}.rs").write_text((self.PROGRAMS / f"{name}.rs").read_text())
        self.taken = {name: [] for name, _, _ in self.PAGES}

    def asked(self, path):
        connection = http.client.HTTPConnection("127.0.0.1", self.PORT, timeout=120)
        began = time.perf_counter()
        connection.request("GET", path)
        reply = connection.getresponse()
        reply.read()
        taken = (time.perf_counter() - began) * 1000.0
        connection.close()
        return reply.status, taken

    def run(self):
        server = subprocess.Popen(
            [self.binary, "serve", str(self.site), "--port", str(self.PORT)],
            env=dict(os.environ, RUSTERPRET_CACHE=str(self.ROOT / f"cache-{self.name}")),
            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, start_new_session=True)
        try:
            while "http://" not in server.stdout.readline():
                pass
            threading.Thread(target=lambda: [None for _ in server.stdout], daemon=True).start()
            for name, path, count in self.PAGES:
                for _ in range(5):
                    status, _ = self.asked(path)
                    if status != 200:
                        raise SystemExit(f"{self.name}: {path} answered {status}")
                self.taken[name].append(statistics.median(self.asked(path)[1] for _ in range(count)))
        finally:
            os.killpg(server.pid, signal.SIGTERM)
            server.wait()
            time.sleep(0.3)


class Compared:
    def __init__(self, pairs, rounds):
        self.arms = [Arm(name, binary) for name, binary in pairs]
        self.rounds = rounds

    def run(self):
        for _ in range(self.rounds):
            for arm in self.arms:
                arm.run()
        print(f"load {os.getloadavg()[0]:.2f}, {self.rounds} rounds in turn, per round the median of the requests of a page, ms: lowest to highest, and the median of the rounds")
        for arm in self.arms:
            print(arm.name + "".join(f"\t{name} {min(v):.3f} to {max(v):.3f}, {statistics.median(v):.3f}" for name, v in arm.taken.items()))

pairs = [argument.split("=", 1) for argument in sys.argv[2:]]
Compared(pairs, int(sys.argv[1])).run()
