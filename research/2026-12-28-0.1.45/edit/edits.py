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
    PORT = 29734
    EDITS = 100

    def __init__(self, work, name, binary, programs):
        self.name, self.binary, self.programs = name, binary, programs
        self.site = Path(work) / name
        self.cache = Path(work) / f"cache-{name}"
        self.medians = {program: [] for program in programs}

    def asked(self, path):
        connection = http.client.HTTPConnection("127.0.0.1", self.PORT, timeout=900)
        began = time.perf_counter()
        connection.request("GET", path)
        reply = connection.getresponse()
        reply.read()
        taken = (time.perf_counter() - began) * 1000.0
        prepared = reply.getheader("x-rusterpret-prepared")
        connection.close()
        return reply.status, prepared, taken

    def round(self):
        shutil.rmtree(self.site, ignore_errors=True)
        self.site.mkdir(parents=True)
        page = self.site / "page.rs"
        first = next(iter(self.programs.values()))
        page.write_text(first)
        log = self.site.parent / f"{self.name}.log"
        with log.open("w") as out:
            server = subprocess.Popen(
                [self.binary, "serve", str(page), "--port", str(self.PORT)],
                env=dict(os.environ, RUSTERPRET_CACHE=str(self.cache)),
                stdout=out, stderr=subprocess.STDOUT, start_new_session=True)
        try:
            while "http://" not in log.read_text():
                time.sleep(0.05)
            for program, text in self.programs.items():
                variant = f"{text}\n"
                page.write_text(variant)
                if self.asked("/?x=7")[0] != 200:
                    raise SystemExit(f"{self.name}: {program} did not answer 200")
                taken = []
                for edit in range(self.EDITS):
                    page.write_text(text if edit % 2 == 0 else variant)
                    status, prepared, ms = self.asked("/?x=7")
                    if (status, prepared) != (200, "fresh"):
                        raise SystemExit(f"{self.name}: {program} answered {status} {prepared}")
                    taken.append(ms)
                self.medians[program].append(statistics.median(taken))
        finally:
            os.killpg(server.pid, signal.SIGTERM)
            server.wait()
            time.sleep(0.3)


class Compared:
    def __init__(self, work, rounds, programs, pairs):
        self.arms = [Arm(work, name, binary, programs) for name, binary in pairs]
        self.rounds, self.programs = rounds, programs

    def run(self):
        print(f"load {os.getloadavg()[0]:.2f}, {self.rounds} rounds in turn, median of {Arm.EDITS} requests after an edit, ms", flush=True)
        for _ in range(self.rounds):
            for arm in self.arms:
                arm.round()
        for program in self.programs:
            for arm in self.arms:
                values = arm.medians[program]
                print(f"{program}\t{arm.name}\t{min(values):.3f} to {max(values):.3f}, median of the rounds {statistics.median(values):.3f}")
        print(f"load {os.getloadavg()[0]:.2f} at the end", flush=True)


root = Path(sys.argv[1])
programs = {name: (root / "tests/programs" / f"{name}.rs").read_text() for name in ("doubled", "scope", "abstractions")}
pairs = [argument.split("=", 1) for argument in sys.argv[4:]]
Compared(sys.argv[2], int(sys.argv[3]), programs, pairs).run()
