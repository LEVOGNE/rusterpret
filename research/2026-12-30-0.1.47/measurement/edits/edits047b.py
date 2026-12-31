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
    PORT = 29734
    EDITS = 100
    CRATE_EDITS = 20
    SIZES = ("doubled", "scope", "abstractions")
    MEASURES = SIZES + ("module", "crate")

    def __init__(self, root, work, name, binary):
        self.root, self.work, self.name, self.binary = Path(root), Path(work), name, binary
        self.cache = self.work / f"cache-{name}"
        self.values = {measure: [] for measure in self.MEASURES}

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

    def served(self, target, kind, work):
        log = self.work / f"{self.name}-{kind}.log"
        with log.open("w") as out:
            server = subprocess.Popen(
                [self.binary, "serve", str(target), "--port", str(self.PORT)],
                env=dict(os.environ, RUSTERPRET_CACHE=str(self.cache)),
                stdout=out, stderr=subprocess.STDOUT, start_new_session=True)
        try:
            while "http://" not in log.read_text():
                if server.poll() is not None:
                    raise SystemExit(f"{self.name}: the server of {kind} ended: {log.read_text()[-400:]}")
                time.sleep(0.05)
            work()
        finally:
            os.killpg(server.pid, signal.SIGTERM)
            server.wait()
            time.sleep(0.3)

    def edited(self, file, text, path, edits, kind):
        variant = f"{text}\n"
        file.write_text(variant)
        if self.asked(path)[0] != 200:
            raise SystemExit(f"{self.name}: {kind} did not answer 200")
        taken = []
        for edit in range(edits):
            file.write_text(text if edit % 2 == 0 else variant)
            status, prepared, ms = self.asked(path)
            if (status, prepared) != (200, "fresh"):
                raise SystemExit(f"{self.name}: {kind} answered {status} {prepared}")
            taken.append(ms)
        self.values[kind].append(statistics.median(taken))

    def fresh(self, kind):
        site = self.work / f"site-{kind}"
        shutil.rmtree(site, ignore_errors=True)
        return site

    def sizes(self):
        site = self.fresh("sizes")
        site.mkdir(parents=True)
        page = site / "page.rs"
        texts = {name: (self.root / "tests/programs" / f"{name}.rs").read_text() for name in self.SIZES}
        page.write_text(texts[self.SIZES[0]])

        def work():
            for name, text in texts.items():
                self.edited(page, text, "/?x=7", self.EDITS, name)

        self.served(page, "sizes", work)

    def module(self):
        site = self.fresh("module")
        site.mkdir(parents=True)
        for file in ("vorgaenge.rs", "records.rs"):
            shutil.copy(self.root / "examples/vorgaenge" / file, site / file)
        records = site / "records.rs"
        text = records.read_text()
        self.served(site, "module", lambda: self.edited(records, text, "/vorgaenge?status=offen", self.EDITS, "module"))

    def crate(self):
        site = self.fresh("crate")
        shutil.copytree(self.root / "research/2026-12-04-first-crate/project", site)
        index = site / "index.rs"
        text = index.read_text()
        self.served(site, "crate", lambda: self.edited(index, text, "/", self.CRATE_EDITS, "crate"))

    def round(self):
        self.sizes()
        self.module()
        self.crate()


class Compared:
    def __init__(self, root, work, rounds, pairs):
        self.work = Path(work)
        self.work.mkdir(parents=True, exist_ok=True)
        self.arms = [Arm(root, work, name, binary) for name, binary in pairs]
        self.rounds = rounds

    @staticmethod
    def pressure():
        return Path("/proc/pressure/io").read_text().splitlines()[0]

    def run(self):
        print(f"{time.strftime('%H:%M:%S')} load {os.getloadavg()[0]:.2f}, {self.rounds} rounds in turn, median of {Arm.EDITS} requests after an edit ({Arm.CRATE_EDITS} for the crate), ms, {self.pressure()}", flush=True)
        for arm in self.arms:
            arm.round()
            arm.values = {measure: [] for measure in Arm.MEASURES}
        print(f"{time.strftime('%H:%M:%S')} one round that does not count is through", flush=True)
        order = random.Random(int(sys.argv[4]))
        for _ in range(self.rounds):
            arms = list(self.arms)
            order.shuffle(arms)
            for arm in arms:
                arm.round()
            print(f"{time.strftime('%H:%M:%S')} round, order {' '.join(arm.name for arm in arms)}, load {os.getloadavg()[0]:.2f}, {self.pressure()}", flush=True)
        for measure in Arm.MEASURES:
            for arm in self.arms:
                values = arm.values[measure]
                print(f"{measure}\t{arm.name}\t{min(values):.3f} to {max(values):.3f}, median of the rounds {statistics.median(values):.3f}")
        print(json.dumps({arm.name: arm.values for arm in self.arms}))
        print(f"{time.strftime('%H:%M:%S')} load {os.getloadavg()[0]:.2f} at the end", flush=True)


pairs = [argument.split("=", 1) for argument in sys.argv[5:]]
Compared(sys.argv[1], sys.argv[2], int(sys.argv[3]), pairs).run()
