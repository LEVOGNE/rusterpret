import http.client
import os
import re
import shutil
import signal
import statistics
import subprocess
import sys
import threading
import time
from pathlib import Path


class Arm:
    ROOT = Path(os.environ["TMPDIR"]) / "crate046-work"
    SOURCE = Path(sys.argv[1])
    PROJECT = SOURCE / "research/2026-12-04-first-crate/project"
    VENDORED = SOURCE / "tests/crates"
    FILES = ("Cargo.toml", "Cargo.lock", "index.rs", "src/main.rs")
    PORT = 29736

    def __init__(self, name, binary):
        self.name, self.binary = name, binary
        self.template = self.ROOT / f"template-{name}"
        self.cache = self.ROOT / f"cache-{name}"
        self.site = self.ROOT / f"project-{name}"
        self.home = self.ROOT / f"home-{name}"
        self.started, self.prepared, self.first = [], [], []

    def serve(self, site, cache, environment):
        began = time.perf_counter()
        server = subprocess.Popen(
            [self.binary, "serve", str(site), "--port", str(self.PORT)],
            env=dict(environment, RUSTERPRET_CACHE=str(cache)),
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, start_new_session=True)
        told = []
        while True:
            line = server.stdout.readline()
            if not line:
                raise SystemExit(f"{self.name}: the server ended before its address: {told}")
            told.append(line)
            if "http://" in line:
                break
        threading.Thread(target=server.stdout.read, daemon=True).start()
        return server, (time.perf_counter() - began) * 1000.0, told

    @staticmethod
    def stop(server):
        os.killpg(server.pid, signal.SIGTERM)
        server.wait()
        time.sleep(0.3)

    def prepare(self):
        shutil.rmtree(self.template, ignore_errors=True)
        empty = self.ROOT / f"empty-{self.name}"
        shutil.rmtree(empty, ignore_errors=True)
        empty.mkdir(parents=True)
        (empty / "index.rs").write_text("pub fn run() -> i32 { 42 }\n")
        server, taken, _ = self.serve(empty, self.template, os.environ)
        self.stop(server)
        print(f"{self.name}: template prepared in {taken / 1000.0:.1f} s", flush=True)

    def fresh(self):
        for place in (self.cache, self.site, self.home):
            shutil.rmtree(place, ignore_errors=True)
        self.cache.mkdir(parents=True)
        for entry in self.template.iterdir():
            target = self.cache / entry.name
            if entry.is_dir():
                target.mkdir()
                for inner in entry.iterdir():
                    if inner.name == "library":
                        subprocess.run(["cp", "-al", str(inner), str(target / inner.name)], check=True)
                    elif inner.is_dir():
                        shutil.copytree(inner, target / inner.name, symlinks=True)
                    else:
                        shutil.copy2(inner, target / inner.name)
            else:
                shutil.copy2(entry, target)
        for file in self.FILES:
            destination = self.site / file
            destination.parent.mkdir(parents=True, exist_ok=True)
            destination.write_text((self.PROJECT / file).read_text())
        self.home.mkdir(parents=True)
        (self.home / "config.toml").write_text(
            f'[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "{self.VENDORED}"\n')

    def asked(self):
        connection = http.client.HTTPConnection("127.0.0.1", self.PORT, timeout=600)
        began = time.perf_counter()
        connection.request("GET", "/")
        reply = connection.getresponse()
        body = reply.read()
        taken = (time.perf_counter() - began) * 1000.0
        connection.close()
        if reply.status != 200 or body != b"1":
            raise SystemExit(f"{self.name}: answered {reply.status} {body!r}")
        return taken

    def run(self, counted):
        self.fresh()
        server, taken, told = self.serve(self.site, self.cache, dict(os.environ, CARGO_HOME=str(self.home)))
        try:
            found = [float(m.group(1)) for line in told for m in [re.search(r"prepared the dependencies of .* in (\d+) ms \(ready", line)] if m]
            if not found:
                raise SystemExit(f"{self.name}: no preparation of the dependencies before the address: {told}")
            first = self.asked()
        finally:
            self.stop(server)
        if counted:
            self.started.append(taken)
            self.prepared.append(found[0])
            self.first.append(first)


class Compared:
    def __init__(self, arms, rounds):
        self.arms, self.rounds = arms, rounds

    @staticmethod
    def pressure():
        return Path("/proc/pressure/io").read_text().splitlines()[0]

    @staticmethod
    def stamped(folder):
        return sorted((str(path.relative_to(folder)), path.stat().st_mtime_ns, path.stat().st_size) for path in folder.rglob("*") if path.is_file())

    def run(self):
        for arm in self.arms:
            arm.prepare()
        before = {arm.name: self.stamped(arm.template / next(arm.template.iterdir()).name / "library") for arm in self.arms}
        print(f"{time.strftime('%H:%M:%S')} pressure before: {self.pressure()}", flush=True)
        for arm in self.arms:
            arm.run(False)
        for _ in range(self.rounds):
            for arm in self.arms:
                arm.run(True)
            print(f"{time.strftime('%H:%M:%S')} round, load {os.getloadavg()[0]:.2f}, {self.pressure()}", flush=True)
        for arm in self.arms:
            after = self.stamped(arm.template / next(arm.template.iterdir()).name / "library")
            print(f"{arm.name}: the library of the template unchanged: {after == before[arm.name]}")
        print(f"{self.rounds} rounds in turn after one round to warm up; per round a fresh cache folder with the standard library of the template linked, a fresh project and CARGO_HOME; the start until the address is printed, the preparation of the dependencies as logged, the first request, ms")
        for arm in self.arms:
            print(f"{arm.name}\tstart {min(arm.started):.1f} to {max(arm.started):.1f}, median {statistics.median(arm.started):.1f}\tdependencies {min(arm.prepared):.0f} to {max(arm.prepared):.0f}, median {statistics.median(arm.prepared):.1f}\tfirst request {min(arm.first):.1f} to {max(arm.first):.1f}, median {statistics.median(arm.first):.1f}")
        print(f"{time.strftime('%H:%M:%S')} pressure after: {self.pressure()}", flush=True)


arms = [Arm(*argument.split("=", 1)) for argument in sys.argv[3:]]
Compared(arms, int(sys.argv[2])).run()
