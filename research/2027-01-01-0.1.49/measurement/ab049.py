import hashlib
import http.client
import json
import os
import random
import shutil
import signal
import statistics
import subprocess
import sys
import time
from pathlib import Path


class Arm:
    PORT = 29733

    def __init__(self, source, work, name, binary):
        self.name = name
        program, self.site, self.cache = (Path(work) / kind / name for kind in "psc")
        program.mkdir(parents=True)
        self.site.mkdir(parents=True)
        self.binary = program / "rusterpret"
        shutil.copy(binary, self.binary)
        self.origin = binary
        shutil.copy(Path(source) / "tests/programs/fib.rs", self.site / "fib.rs")
        for file in ("vorgaenge.rs", "records.rs"):
            shutil.copy(Path(source) / "examples/vorgaenge" / file, self.site / file)
        self.fib, self.limit, self.records, self.steps, self.stopped = [], [], [], set(), None

    def described(self):
        data = self.binary.read_bytes()
        return f"{self.name}\t{len(data)} bytes\tsha256 {hashlib.sha256(data).hexdigest()[:16]}\t{self.origin}"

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
            [str(self.binary), "serve", str(self.site), "--port", str(self.PORT)],
            env=dict(os.environ, RUSTERPRET_CACHE=str(self.cache)),
            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, start_new_session=True)
        try:
            while "http://" not in server.stdout.readline():
                pass
            self.warmed("/fib?x=27")
            self.fib.append(statistics.median(self.asked("/fib?x=27")[1] for _ in range(30)))
            self.stopped = self.asked("/fib?x=60")[0]
            self.limit.append(statistics.median(self.asked("/fib?x=60")[1] for _ in range(5)))
            self.steps.add(self.warmed("/vorgaenge?status=offen"))
            self.records.append(statistics.median(self.asked("/vorgaenge?status=offen")[1] for _ in range(300)))
        finally:
            os.killpg(server.pid, signal.SIGTERM)
            server.wait()
            time.sleep(0.3)

    def cleared(self):
        self.fib, self.limit, self.records = [], [], []


class Compared:
    def __init__(self, source, work, rounds, seed, pairs):
        shutil.rmtree(work, ignore_errors=True)
        self.arms = [Arm(source, work, name, binary) for name, binary in pairs]
        self.rounds, self.order, self.seed = rounds, random.Random(seed), seed

    @staticmethod
    def pressure():
        return Path("/proc/pressure/io").read_text().splitlines()[0]

    def run(self):
        print(f"{time.strftime('%H:%M:%S')} seed {self.seed}, {self.rounds} rounds in a drawn order, folders made anew, paths of the same length; pressure before: {self.pressure()}", flush=True)
        for arm in self.arms:
            print(arm.described(), flush=True)
            arm.run()
            arm.cleared()
        print(f"{time.strftime('%H:%M:%S')} one round that does not count is through, load {os.getloadavg()[0]:.2f}", flush=True)
        for _ in range(self.rounds):
            arms = list(self.arms)
            self.order.shuffle(arms)
            for arm in arms:
                arm.run()
            print(f"{time.strftime('%H:%M:%S')} round, order {' '.join(arm.name for arm in arms)}, fib(27) {' '.join(format(arm.fib[-1], '.2f') for arm in arms)}, load {os.getloadavg()[0]:.2f}, {self.pressure()}", flush=True)
        print(f"load {os.getloadavg()[0]:.2f}; median of 30 requests fib(27), of 5 requests ended by the step limit and of 300 requests /vorgaenge?status=offen per round, ms, less is better")
        for arm in self.arms:
            print(f"{arm.name}\tfib(27) {min(arm.fib):.3f} to {max(arm.fib):.3f}, median of the rounds {statistics.median(arm.fib):.3f}\tstep limit ({arm.stopped}) {min(arm.limit):.3f} to {max(arm.limit):.3f}, median of the rounds {statistics.median(arm.limit):.3f}\tvorgaenge (steps {','.join(sorted(map(str, arm.steps)))}) {min(arm.records):.3f} to {max(arm.records):.3f}, median of the rounds {statistics.median(arm.records):.3f}")
        print(json.dumps({arm.name: {"fib": arm.fib, "limit": arm.limit, "records": arm.records} for arm in self.arms}))
        print(f"{time.strftime('%H:%M:%S')} pressure after: {self.pressure()}", flush=True)


pairs = [argument.split("=", 1) for argument in sys.argv[5:]]
Compared(sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), pairs).run()
