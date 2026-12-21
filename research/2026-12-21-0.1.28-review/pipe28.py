import os
import socket
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path


class Pipes:
    PAGES = {
        "text": 'pub fn run() -> usize {\n    include_str!("pipe").len()\n}\n',
        "bytes": 'pub fn run() -> usize {\n    include_bytes!("pipe").len()\n}\n',
        "pathed": '#[path = "pipe"]\nmod inner;\n\npub fn run() -> i32 {\n    1\n}\n',
        "linked": 'mod link;\n\npub fn run() -> i32 {\n    link::value()\n}\n',
        "device": 'pub fn run() -> usize {\n    include_bytes!("/dev/zero").len()\n}\n',
        "socketed": 'pub fn run() -> usize {\n    include_str!("sock").len()\n}\n',
        "beside": 'pub fn run() -> i32 {\n    41\n}\n',
        "swapped": 'pub fn run() -> usize {\n    include_str!("data.txt").len()\n}\n',
        "big": 'pub fn run() -> usize {\n    include_bytes!("big.bin").len()\n}\n',
    }

    def __init__(self, work, binary, port, api, limit):
        self.work, self.binary, self.port, self.api, self.limit = Path(work), binary, port, api, limit
        self.site = self.work / "site"

    def get(self, page):
        begun = time.perf_counter()
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/{page}", timeout=self.limit + 20) as reply:
                status, body = reply.status, reply.read().decode()
        except urllib.error.HTTPError as error:
            status, body = error.code, error.read().decode()
        except Exception as error:
            status, body = 0, f"no answer: {error}"
        return status, body, round(time.perf_counter() - begun, 2)

    def run(self):
        self.site.mkdir(parents=True)
        for name, text in self.PAGES.items():
            (self.site / f"{name}.rs").write_text(text)
        os.mkfifo(self.site / "pipe")
        (self.site / "link.rs").symlink_to("pipe")
        listener = socket.socket(socket.AF_UNIX)
        listener.bind(str(self.site / "sock"))
        (self.site / "data.txt").write_text("four")
        (self.site / "big.bin").write_bytes(os.urandom(3 * 1024 * 1024))
        environment = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        environment.update(RUSTERPRET_CACHE=str(self.work / "cache"), RUSTERPRET_TOKEN="t")
        log = self.work / "server.txt"
        options = ["--analysis-limit", str(self.limit)] + (["--api"] if self.api else [])
        with open(log, "w") as output:
            server = subprocess.Popen([self.binary, "serve", ".", "--port", str(self.port), *options], cwd=self.site, stdout=output, stderr=subprocess.STDOUT, env=environment, start_new_session=True)
        rows = []
        try:
            while "\nhttp://" not in log.read_text() and "\napi http://" not in log.read_text():
                time.sleep(0.05)
            for page in ["text", "text", "bytes", "pathed", "linked", "device", "socketed", "beside", "swapped", "big"]:
                rows.append((page, *self.get(page)))
            (self.site / "data.txt").unlink()
            os.mkfifo(self.site / "data.txt")
            rows.append(("swapped, data.txt now a pipe", *self.get("swapped")))
            rows.append(("swapped, asked again", *self.get("swapped")))
            rows.append(("beside, after the swap", *self.get("beside")))
            (self.site / "data.txt").unlink()
            (self.site / "data.txt").write_text("seven!!")
            rows.append(("swapped, a file again", *self.get("swapped")))
        finally:
            import signal
            os.killpg(server.pid, signal.SIGTERM)
            server.wait(30)
            listener.close()
        tag = f"{Path(self.binary).name} {'api' if self.api else 'plain'}"
        for page, status, body, seconds in rows:
            print(f"{tag} | {page}: {status} in {seconds} s: {body[:260]!r}")


Pipes(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4] == "api", int(sys.argv[5])).run()
