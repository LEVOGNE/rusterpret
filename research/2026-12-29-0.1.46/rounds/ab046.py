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
    ROOT = Path(os.environ["TMPDIR"]) / "ab046-work"
    SOURCE = Path(sys.argv[1])
    PORT = 29733

    def __init__(self, name, binary):
        self.name, self.binary = name, binary
        self.site = self.ROOT / name
        shutil.rmtree(self.site, ignore_errors=True)
        self.site.mkdir(parents=True)
        shutil.copy(self.SOURCE / "tests/programs/fib.rs", self.site / "fib.rs")
        for file in ("vorgaenge.rs", "records.rs"):
            shutil.copy(self.SOURCE / "examples/vorgaenge" / file, self.site / file)
        self.fib, self.limit, self.records, self.steps = [], [], [], set()

    def asked(self, path):
        connection = http.client.HTTPConnection("127.0.0.1", self.PORT, timeout=120)
        began = time.perf_counter()
        connection.request("GET", path)
        reply = connection.getresponse()
        reply.read()
        taken = (time.perf_counter() - began) * 1000.0
        connection.close()
        return reply.status, taken, reply.getheader("x-rusterpret-steps")

    def warmed(self, path):
        for _ in range(3):
            status, _, steps = self.asked(path)
            if status != 200:
                raise SystemExit(f"{self.name}: {path} answered {status}")
        return steps

    def run(self):
        server = subprocess.Popen(
            [self.binary, "serve", str(self.site), "--port", str(self.PORT)],
            env=dict(os.environ, RUSTERPRET_CACHE=str(self.ROOT / f"cache-{self.name}")),
            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, start_new_session=True)
        try:
            while "http://" not in server.stdout.readline():
                pass
            self.warmed("/fib?x=27")
            self.fib.append(statistics.median(self.asked("/fib?x=27")[1] for _ in range(30)))
            status = self.asked("/fib?x=60")[0]
            self.limit.append(statistics.median(self.asked("/fib?x=60")[1] for _ in range(5)))
            self.stopped = status
            self.steps.add(self.warmed("/vorgaenge?status=offen"))
            self.records.append(statistics.median(self.asked("/vorgaenge?status=offen")[1] for _ in range(300)))
        finally:
            os.killpg(server.pid, signal.SIGTERM)
            server.wait()
            time.sleep(0.3)


class Compared:
    def __init__(self, pairs, rounds):
        self.arms = [Arm(name, binary) for name, binary in pairs]
        self.rounds = rounds

    @staticmethod
    def pressure():
        return Path("/proc/pressure/io").read_text().splitlines()[0]

    def run(self):
        print(f"{time.strftime('%H:%M:%S')} pressure before: {self.pressure()}", flush=True)
        for _ in range(self.rounds):
            for arm in self.arms:
                arm.run()
            print(f"{time.strftime('%H:%M:%S')} round, load {os.getloadavg()[0]:.2f}, {self.pressure()}", flush=True)
        print(f"load {os.getloadavg()[0]:.2f}, {self.rounds} rounds in turn, median of 30 requests fib(27), of 5 requests ended by the step limit and of 300 requests /vorgaenge?status=offen, ms")
        for arm in self.arms:
            print(f"{arm.name}\tfib(27) {min(arm.fib):.3f} to {max(arm.fib):.3f}, median of the rounds {statistics.median(arm.fib):.3f}\tstep limit ({arm.stopped}) {min(arm.limit):.3f} to {max(arm.limit):.3f}, median of the rounds {statistics.median(arm.limit):.3f}\tvorgaenge (steps {','.join(sorted(map(str, arm.steps)))}) {min(arm.records):.3f} to {max(arm.records):.3f}, median of the rounds {statistics.median(arm.records):.3f}")
        print(f"{time.strftime('%H:%M:%S')} pressure after: {self.pressure()}", flush=True)


pairs = [argument.split("=", 1) for argument in sys.argv[3:]]
Compared(pairs, int(sys.argv[2])).run()
