import os
import subprocess
import sys
import time
from pathlib import Path


class ArenaMemory:
    ROOT = Path(os.environ["TMPDIR"])
    BINARY = ROOT / "pub046/inst-line/bin/rusterpret"
    TREE = ROOT / "arms47"
    PORT = "29731"
    BLOCKS = "25"
    MARKS = "/srv/az5-runner/projekte/.messmarken"

    def __init__(self, out, settings):
        self.out, self.settings = Path(out), settings

    def environment(self, arenas):
        environment = dict(os.environ, RUSTERPRET_MEASURE_MARKS=self.MARKS)
        environment.pop("MALLOC_ARENA_MAX", None)
        if arenas != "none":
            environment["MALLOC_ARENA_MAX"] = arenas
        return environment

    def pressure(self):
        return Path("/proc/pressure/io").read_text().splitlines()[0]

    def one(self, turn, arenas):
        name = f"arenas-{arenas}-{turn}-0.1.46"
        results = self.out / name
        results.mkdir(parents=True, exist_ok=True)
        began, before = time.strftime("%H:%M:%S"), self.pressure()
        with (results / "stdout.txt").open("w") as out:
            code = subprocess.run(
                ["uv", "run", "--no-project", "measure.py", str(results), str(self.BINARY), self.PORT, "long",
                 "--newer", str(self.BINARY), "--blocks", self.BLOCKS, "--older-blocks", "0"],
                cwd=self.TREE, stdout=out, stderr=subprocess.STDOUT, env=self.environment(arenas)).returncode
        with (self.out / "runs.tsv").open("a") as log:
            log.write(f"{name}\t{began} to {time.strftime('%H:%M:%S')}\texit {code}\tload {os.getloadavg()[0]:.2f}\t{before}\t{self.pressure()}\n")

    def all(self):
        for turn, arenas in enumerate(self.settings, 1):
            self.one(turn, arenas)


ArenaMemory(sys.argv[1], sys.argv[2:]).all()
