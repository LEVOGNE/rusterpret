import os
import shutil
import threading
import subprocess
import sys
import time
from pathlib import Path


class LongRuns:
    ROOT = Path(os.environ["TMPDIR"])
    PROGRAMS = {
        "0.1.42": ROOT / "pub042/inst-line/bin/rusterpret",
        "0.1.43": ROOT / "pub043/inst-line/bin/rusterpret",
        "0.1.44": ROOT / "pub044/inst-line/bin/rusterpret",
    }

    def __init__(self, out):
        self.out = Path(out)

    def one(self, name, version, blocks):
        results = self.out / name
        results.mkdir(parents=True, exist_ok=True)
        binary = str(self.PROGRAMS[version])
        began = time.strftime("%H:%M:%S")
        with (results / "stdout.txt").open("w") as out:
            code = subprocess.run(
                ["uv", "run", "--no-project", "measure.py", str(results), binary, "29731", "long",
                 "--newer", binary, "--blocks", str(blocks), "--older-blocks", "0"],
                cwd=self.ROOT / "wtm43", stdout=out, stderr=subprocess.STDOUT,
                env=dict(os.environ, RUSTERPRET_MEASURE_MARKS="/srv/az5-runner/projekte/.messmarken")).returncode
        line = f"{name}\t{version}\t{blocks} blocks\t{began} to {time.strftime('%H:%M:%S')}\texit {code}\tload {os.getloadavg()[0]:.2f}\n"
        with (self.out / "runs.tsv").open("a") as log:
            log.write(line)

    def beside(self, name):
        time.sleep(45)
        target = self.ROOT / "m1-beside-target"
        shutil.rmtree(target, ignore_errors=True)
        began = time.strftime("%H:%M:%S")
        code = subprocess.run(["cargo", "test", "--release", "--locked", "--no-run"], cwd=self.ROOT / "wtm43", capture_output=True,
                              env=dict(os.environ, CARGO_TARGET_DIR=str(target))).returncode
        with (self.out / "beside.tsv").open("a") as log:
            log.write(f"{name}\tcargo test --release --locked --no-run from an empty target folder\t{began} to {time.strftime('%H:%M:%S')}\texit {code}\n")

    def all(self):
        if self.part == "rounds":
            for round in (1, 2, 3):
                for version in self.PROGRAMS:
                    self.one(f"run-{round}-{version}", version, 5)
        elif self.part == "probe":
            for round, loaded in ((1, False), (2, True), (3, False), (4, True), (5, False)):
                for version in self.PROGRAMS:
                    name = f"{'loaded' if loaded else 'quiet'}-{round}-{version}"
                    beside = threading.Thread(target=self.beside, args=(name,)) if loaded else None
                    if beside:
                        beside.start()
                    self.one(name, version, 5)
                    if beside:
                        beside.join()
        elif self.part == "arenas":
            for arenas in sys.argv[3:]:
                os.environ["MALLOC_ARENA_MAX"] = arenas
                self.one(f"arenas-{arenas}-{time.strftime(chr(37)+chr(72)+chr(37)+chr(77))}-0.1.44", "0.1.44", 25)
        elif self.part == "half":
            self.one("half-million-0.1.44", "0.1.44", 125)
        elif self.part == "longs":
            for version in ("0.1.43", "0.1.42", "0.1.44"):
                self.one(f"long-again-{version}", version, 25)
        else:
            self.one("long-0.1.44", "0.1.44", 25)
        (self.out / f"done-{self.part}.txt").write_text(time.strftime("%H:%M:%S\n"))


runs = LongRuns(sys.argv[1])
runs.part = sys.argv[2]
runs.all()
