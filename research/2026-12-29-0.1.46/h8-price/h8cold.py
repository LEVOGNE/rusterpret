import os
import shutil
import signal
import subprocess
import sys
import time
import urllib.request
from pathlib import Path


class Cold:
    ROOT = Path(os.environ["TMPDIR"]) / "h8cold-work"
    PORT = 29736

    def __init__(self, name, binary, options):
        self.name, self.binary, self.options = name, binary, options
        self.taken = []

    def run(self):
        site = self.ROOT / "site"
        cache = self.ROOT / "cache"
        shutil.rmtree(self.ROOT, ignore_errors=True)
        site.mkdir(parents=True)
        (site / "index.rs").write_text("pub fn run() -> String {\n    format!(\"{}\", 6 * 7)\n}\n")
        began = time.perf_counter()
        server = subprocess.Popen(
            [self.binary, "serve", str(site), "--port", str(self.PORT), *self.options],
            env=dict(os.environ, RUSTERPRET_CACHE=str(cache)),
            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, start_new_session=True)
        try:
            while "http://" not in server.stdout.readline():
                pass
            with urllib.request.urlopen(f"http://127.0.0.1:{self.PORT}/", timeout=900) as answer:
                body = answer.read().decode()
            if body != "42":
                raise SystemExit(f"{self.name}: {body!r}")
            self.taken.append(time.perf_counter() - began)
        finally:
            os.killpg(server.pid, signal.SIGTERM)
            server.wait()
            time.sleep(0.5)


def pressure():
    return Path("/proc/pressure/io").read_text().splitlines()[0]


arms = []
for argument in sys.argv[2:]:
    name, binary, *options = argument.split(",")
    arms.append(Cold(name, binary, options))
for round in range(int(sys.argv[1])):
    for arm in arms:
        arm.run()
        print(f"{time.strftime('%H:%M:%S')} {arm.name} {arm.taken[-1]:.2f} s, load {os.getloadavg()[0]:.2f}, {pressure()}", flush=True)
for arm in arms:
    print(f"{arm.name}\tfirst start with an empty cache folder until the answer 42: {', '.join(f'{value:.2f}' for value in arm.taken)} s")
