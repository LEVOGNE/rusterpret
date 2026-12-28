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
    PORT = 29735

    def __init__(self, work, name, binary, text):
        self.name, self.binary, self.text = name, binary, text
        self.site = Path(work) / name
        self.cache = Path(work) / f"cache-{name}"
        self.first, self.edited = [], []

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

    def round(self, counted):
        shutil.rmtree(self.site, ignore_errors=True)
        self.site.mkdir(parents=True)
        page = self.site / "page.rs"
        page.write_text(self.text)
        log = self.site.parent / f"{self.name}.log"
        with log.open("w") as out:
            server = subprocess.Popen(
                [self.binary, "serve", str(page), "--port", str(self.PORT)],
                env=dict(os.environ, RUSTERPRET_CACHE=str(self.cache)),
                stdout=out, stderr=subprocess.STDOUT, start_new_session=True)
        try:
            while "http://" not in log.read_text():
                time.sleep(0.05)
            status, prepared, first = self.asked("/?x=7")
            if status != 200:
                raise SystemExit(f"{self.name}: first request answered {status} {prepared}")
            page.write_text(f"{self.text}\n")
            status, prepared, edited = self.asked("/?x=7")
            if (status, prepared) != (200, "fresh"):
                raise SystemExit(f"{self.name}: first edit answered {status} {prepared}")
            if counted:
                self.first.append(first)
                self.edited.append(edited)
        finally:
            os.killpg(server.pid, signal.SIGTERM)
            server.wait()
            time.sleep(0.3)


class Compared:
    def __init__(self, work, rounds, text, pairs):
        self.arms = [Arm(work, name, binary, text) for name, binary in pairs]
        self.rounds = rounds

    def run(self):
        print(f"load {os.getloadavg()[0]:.2f}, one warming round, then {self.rounds} rounds in turn, each a new server on a cache with the library prepared, ms", flush=True)
        for arm in self.arms:
            arm.round(False)
        for _ in range(self.rounds):
            for arm in self.arms:
                arm.round(True)
        for arm in self.arms:
            print(f"{arm.name}\tfirst request {min(arm.first):.3f} to {max(arm.first):.3f}, median {statistics.median(arm.first):.3f}\tfirst edit {min(arm.edited):.3f} to {max(arm.edited):.3f}, median {statistics.median(arm.edited):.3f}")
        print(f"load {os.getloadavg()[0]:.2f} at the end", flush=True)


text = (Path(sys.argv[1]) / "tests/programs/doubled.rs").read_text()
pairs = [argument.split("=", 1) for argument in sys.argv[4:]]
Compared(sys.argv[2], int(sys.argv[3]), text, pairs).run()
