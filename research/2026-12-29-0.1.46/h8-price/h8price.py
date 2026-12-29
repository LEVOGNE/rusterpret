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
    ROOT = Path(os.environ["TMPDIR"]) / "h8price-work"
    PROJECT = Path(sys.argv[1]) / "research/2026-12-04-first-crate/project"
    PORT = 29735
    EDITS = 10

    def __init__(self, name, binary, options):
        self.name, self.binary, self.options = name, binary, options
        self.site = self.ROOT / name
        self.cache = self.ROOT / f"cache-{name}"
        self.first, self.edited = [], []

    def asked(self):
        connection = http.client.HTTPConnection("127.0.0.1", self.PORT, timeout=600)
        began = time.perf_counter()
        connection.request("GET", "/")
        reply = connection.getresponse()
        reply.read()
        taken = (time.perf_counter() - began) * 1000.0
        connection.close()
        if reply.status != 200:
            raise SystemExit(f"{self.name}: answered {reply.status}")
        return taken

    def run(self, counted):
        shutil.rmtree(self.site, ignore_errors=True)
        shutil.copytree(self.PROJECT, self.site)
        manifest = self.site / "Cargo.toml"
        text = manifest.read_text()
        server = subprocess.Popen(
            [self.binary, "serve", str(self.site), "--port", str(self.PORT), *self.options],
            env=dict(os.environ, RUSTERPRET_CACHE=str(self.cache)),
            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, start_new_session=True)
        try:
            while "http://" not in server.stdout.readline():
                pass
            first = self.asked()
            taken = []
            for edit in range(self.EDITS):
                manifest.write_text(f"{text}\n# {edit}\n")
                taken.append(self.asked())
            if counted:
                self.first.append(first)
                self.edited.append(statistics.median(taken))
        finally:
            os.killpg(server.pid, signal.SIGTERM)
            server.wait()
            time.sleep(0.3)


class Compared:
    def __init__(self, arms, rounds):
        self.arms, self.rounds = arms, rounds

    @staticmethod
    def pressure():
        return Path("/proc/pressure/io").read_text().splitlines()[0]

    def run(self):
        print(f"{time.strftime('%H:%M:%S')} pressure before: {self.pressure()}", flush=True)
        for arm in self.arms:
            arm.run(False)
        for _ in range(self.rounds):
            for arm in self.arms:
                arm.run(True)
            print(f"{time.strftime('%H:%M:%S')} round, load {os.getloadavg()[0]:.2f}, {self.pressure()}", flush=True)
        print(f"{self.rounds} rounds in turn after one round to warm up; per round the first request after the start of a server on a project with a crate, and the median of {Arm.EDITS} requests after an edit of its Cargo.toml, ms")
        for arm in self.arms:
            print(f"{arm.name}\tfirst {min(arm.first):.1f} to {max(arm.first):.1f}, median {statistics.median(arm.first):.1f}\tafter an edit of the manifest {min(arm.edited):.1f} to {max(arm.edited):.1f}, median {statistics.median(arm.edited):.1f}")
        print(f"{time.strftime('%H:%M:%S')} pressure after: {self.pressure()}", flush=True)


arms = []
for argument in sys.argv[3:]:
    name, binary, *options = argument.split(",")
    arms.append(Arm(name, binary, options))
Compared(arms, int(sys.argv[2])).run()
