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
    SHORT = 8
    LONG = 56

    def __init__(self, work, name, binary, text, lengths):
        self.name = name
        self.text = text
        self.work = Path(work)
        program, site, cache = (self.folder(kind, name, length) for kind, length in zip("psc", lengths))
        program.mkdir(parents=True)
        site.mkdir(parents=True)
        self.binary = program / "rusterpret"
        shutil.copy(binary, self.binary)
        self.page = site / "page.rs"
        self.page.write_text(text)
        self.cache = cache
        self.rounds = []

    def folder(self, kind, name, length):
        return self.work / kind / name.ljust(length, "x")

    def asked(self):
        connection = http.client.HTTPConnection("127.0.0.1", self.PORT, timeout=900)
        began = time.perf_counter()
        connection.request("GET", "/?x=7")
        reply = connection.getresponse()
        reply.read()
        taken = (time.perf_counter() - began) * 1000.0
        prepared = reply.getheader("x-rusterpret-prepared")
        connection.close()
        return reply.status, prepared, taken

    def processor(self, pid):
        fields = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
        core = int(fields[36])
        frequency = Path(f"/sys/devices/system/cpu/cpu{core}/cpufreq/scaling_cur_freq")
        return core, int(frequency.read_text()) if frequency.exists() else None

    def round(self, position):
        log = self.work / f"{self.name}.log"
        with log.open("w") as out:
            server = subprocess.Popen(
                [str(self.binary), "serve", str(self.page), "--port", str(self.PORT)],
                env=dict(os.environ, RUSTERPRET_CACHE=str(self.cache)),
                stdout=out, stderr=subprocess.STDOUT, start_new_session=True)
        try:
            while "http://" not in log.read_text():
                if server.poll() is not None:
                    raise SystemExit(f"{self.name}: the server ended: {log.read_text()[-400:]}")
                time.sleep(0.05)
            variant = f"{self.text}\n"
            self.page.write_text(variant)
            if self.asked()[0] != 200:
                raise SystemExit(f"{self.name}: no 200")
            taken = []
            began = time.time()
            for edit in range(self.EDITS):
                self.page.write_text(self.text if edit % 2 == 0 else variant)
                status, prepared, ms = self.asked()
                if (status, prepared) != (200, "fresh"):
                    raise SystemExit(f"{self.name}: answered {status} {prepared}")
                taken.append(round(ms, 3))
            core, frequency = self.processor(server.pid)
            self.rounds.append({"arm": self.name, "began": round(began, 3), "position": position, "load": os.getloadavg()[0], "core": core, "khz": frequency, "ms": taken})
        finally:
            os.killpg(server.pid, signal.SIGTERM)
            server.wait()
            time.sleep(0.3)


class Varied:
    ARMS = (("base", (Arm.SHORT, Arm.SHORT, Arm.SHORT)), ("twin", (Arm.SHORT, Arm.SHORT, Arm.SHORT)), ("prog", (Arm.LONG, Arm.SHORT, Arm.SHORT)), ("site", (Arm.SHORT, Arm.LONG, Arm.SHORT)), ("cach", (Arm.SHORT, Arm.SHORT, Arm.LONG)))

    def __init__(self, binary, page, work, rounds, seed, out):
        text = Path(page).read_text()
        self.arms = [Arm(work, name, binary, text, lengths) for name, lengths in self.ARMS]
        self.rounds, self.order, self.out = rounds, random.Random(seed), Path(out)

    @staticmethod
    def pressure():
        return Path("/proc/pressure/io").read_text().splitlines()[0]

    def run(self):
        print(f"{time.strftime('%H:%M:%S')} load {os.getloadavg()[0]:.2f}, {self.rounds} rounds in a drawn order, {Arm.EDITS} requests after an edit each, ms, {self.pressure()}", flush=True)
        for arm in self.arms:
            arm.round(-1)
            arm.rounds = []
        print(f"{time.strftime('%H:%M:%S')} one round that does not count is through", flush=True)
        with self.out.open("w") as out:
            for _ in range(self.rounds):
                arms = list(self.arms)
                self.order.shuffle(arms)
                for position, arm in enumerate(arms):
                    arm.round(position)
                    out.write(json.dumps(arm.rounds[-1]) + "\n")
                    out.flush()
                print(f"{time.strftime('%H:%M:%S')} round, order {' '.join(arm.name for arm in arms)}, medians {' '.join(format(statistics.median(arm.rounds[-1]['ms']), '.2f') for arm in arms)}, load {os.getloadavg()[0]:.2f}, {self.pressure()}", flush=True)
        for arm in self.arms:
            medians = [statistics.median(entry["ms"]) for entry in arm.rounds]
            print(f"{arm.name}\t{min(medians):.3f} to {max(medians):.3f} ms, median of the medians of the rounds {statistics.median(medians):.3f} ms (less is better)")
        print(f"{time.strftime('%H:%M:%S')} load {os.getloadavg()[0]:.2f} at the end", flush=True)


Varied(sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5]), sys.argv[6]).run()
