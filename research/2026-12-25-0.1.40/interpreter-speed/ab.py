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
    ROOT = Path(os.environ["TMPDIR"]) / "ab-work"
    FIB = Path("/srv/az5-runner/projekte/rusterpret/tests/programs/fib.rs").read_text()
    PORT = 29733

    def __init__(self, name, binary):
        self.name, self.binary = name, binary
        self.site = self.ROOT / name
        self.site.mkdir(parents=True, exist_ok=True)
        (self.site / "fib.rs").write_text(self.FIB)
        self.fib, self.limit = [], []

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
            [self.binary, "serve", str(self.site / "fib.rs"), "--port", str(self.PORT)],
            env=dict(os.environ, RUSTERPRET_CACHE=str(self.ROOT / f"cache-{self.name}")),
            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, start_new_session=True)
        try:
            while "http://" not in server.stdout.readline():
                pass
            for _ in range(3):
                status, _ = self.asked("/?x=27")
                if status != 200:
                    raise SystemExit(f"{self.name}: fib answered {status}")
            self.fib.append(statistics.median(self.asked("/?x=27")[1] for _ in range(30)))
            status, _ = self.asked("/?x=60")
            self.limit.append(statistics.median(self.asked("/?x=60")[1] for _ in range(5)))
            self.stopped = status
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
        print(f"load {os.getloadavg()[0]:.2f}, {self.rounds} rounds in turn, median of 30 requests fib(27) and of 5 requests ended by the step limit, ms")
        for arm in self.arms:
            print(f"{arm.name}\tfib(27) {min(arm.fib):.3f} to {max(arm.fib):.3f}, median of the rounds {statistics.median(arm.fib):.3f}\tstep limit ({arm.stopped}) {min(arm.limit):.3f} to {max(arm.limit):.3f}, median of the rounds {statistics.median(arm.limit):.3f}")


pairs = [argument.split("=", 1) for argument in sys.argv[2:]]
Compared(pairs, int(sys.argv[1])).run()
