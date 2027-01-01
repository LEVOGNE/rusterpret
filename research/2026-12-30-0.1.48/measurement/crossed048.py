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
        self.values = {measure: [] for measure in self.MEASURES}
        self.seats = {measure: [] for measure in self.MEASURES}
        self.seat = 0

    @property
    def cache(self):
        return self.work / f"cache-{self.seat}"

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
        self.seats[kind].append(self.seat)

    def fresh(self, kind):
        site = self.work / f"site-{self.seat}-{kind}"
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


class Crossed:
    SQUARES = 8

    def __init__(self, root, work, seed, pairs):
        self.work = Path(work)
        self.work.mkdir(parents=True)
        self.arms = [Arm(root, work, name, binary) for name, binary in pairs]
        self.drawn = random.Random(seed)
        self.seed = seed

    @staticmethod
    def pressure():
        return Path("/proc/pressure/io").read_text().splitlines()[0]

    def square(self):
        count = len(self.arms)
        rows, columns = list(range(count)), list(range(count))
        self.drawn.shuffle(rows)
        self.drawn.shuffle(columns)
        return [[(row + column) % count for column in columns] for row in rows]

    def played(self, seats):
        placed = list(zip(self.arms, seats))
        self.drawn.shuffle(placed)
        for arm, seat in placed:
            arm.seat = seat
            arm.round()
        return " ".join(f"{arm.name}@{seat}" for arm, seat in placed)

    def run(self):
        print(f"{time.strftime('%H:%M:%S')} load {os.getloadavg()[0]:.2f}, seed {self.seed}, {self.SQUARES} Latin squares of {len(self.arms)} programs and {len(self.arms)} seats (a cache folder and the folders of the pages), median of {Arm.EDITS} requests after an edit ({Arm.CRATE_EDITS} for the crate), ms, less is better, {self.pressure()}", flush=True)
        for seats in self.square():
            self.played(seats)
        for arm in self.arms:
            arm.values = {measure: [] for measure in Arm.MEASURES}
            arm.seats = {measure: [] for measure in Arm.MEASURES}
        print(f"{time.strftime('%H:%M:%S')} one square that does not count is through: every program has prepared its library in every seat", flush=True)
        rounds = [seats for _ in range(self.SQUARES) for seats in self.square()]
        self.drawn.shuffle(rounds)
        for seats in rounds:
            print(f"{time.strftime('%H:%M:%S')} round, order {self.played(seats)}, load {os.getloadavg()[0]:.2f}, {self.pressure()}", flush=True)
        for measure in Arm.MEASURES:
            for arm in self.arms:
                values = arm.values[measure]
                print(f"{measure}\t{arm.name}\t{min(values):.3f} to {max(values):.3f}, median of the rounds {statistics.median(values):.3f}")
            for seat in range(len(self.arms)):
                values = [value for arm in self.arms for value, sat in zip(arm.values[measure], arm.seats[measure]) if sat == seat]
                print(f"{measure}\tseat {seat}\t{min(values):.3f} to {max(values):.3f}, median of {len(values)} rounds of all programs {statistics.median(values):.3f}")
        print(json.dumps({arm.name: {"values": arm.values, "seats": arm.seats} for arm in self.arms}))
        print(f"{time.strftime('%H:%M:%S')} load {os.getloadavg()[0]:.2f} at the end", flush=True)


pairs = [argument.split("=", 1) for argument in sys.argv[4:]]
Crossed(sys.argv[1], sys.argv[2], int(sys.argv[3]), pairs).run()
