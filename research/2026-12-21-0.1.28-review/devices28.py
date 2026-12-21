import os
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path


class Devices:
    TARGETS = {"console": "/dev/console", "kmsg": "/dev/kmsg", "tty": "/dev/tty", "null": "/dev/null", "full": "/dev/full", "bus": "/run/dbus/system_bus_socket"}

    def __init__(self, work, binary, port, api):
        self.work, self.binary, self.port, self.api = Path(work), binary, port, api
        self.site = self.work / "site"

    def get(self, page):
        begun = time.perf_counter()
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/{page}", timeout=40) as reply:
                status, body = reply.status, reply.read().decode()
        except urllib.error.HTTPError as error:
            status, body = error.code, error.read().decode()
        except Exception as error:
            status, body = 0, str(error)
        return status, body, round(time.perf_counter() - begun, 2)

    def run(self):
        self.site.mkdir(parents=True)
        for name, target in self.TARGETS.items():
            (self.site / f"d_{name}").symlink_to(target)
            (self.site / f"i_{name}.rs").write_text(f'pub fn run() -> usize {{\n    include_str!("d_{name}").len()\n}}\n')
            (self.site / f"m_{name}.rs").write_text(f'#[path = "d_{name}"]\nmod inner;\n\npub fn run() -> i32 {{\n    1\n}}\n')
        os.mkfifo(self.site / "closed")
        os.chmod(self.site / "closed", 0)
        (self.site / "i_closed.rs").write_text('pub fn run() -> usize {\n    include_str!("closed").len()\n}\n')
        (self.site / "shut.txt").write_text("x")
        os.chmod(self.site / "shut.txt", 0)
        (self.site / "i_shut.rs").write_text('pub fn run() -> usize {\n    include_str!("shut.txt").len()\n}\n')
        environment = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        environment.update(RUSTERPRET_CACHE=str(self.work.parent / "devcache"), RUSTERPRET_TOKEN="t")
        log = self.work / "server.txt"
        options = ["--analysis-limit", "10"] + (["--api"] if self.api else [])
        with open(log, "w") as output:
            server = subprocess.Popen([self.binary, "serve", ".", "--port", str(self.port), *options], cwd=self.site, stdout=output, stderr=subprocess.STDOUT, env=environment, start_new_session=True)
        try:
            while "\nhttp://" not in log.read_text() and "\napi http://" not in log.read_text():
                time.sleep(0.05)
            pages = [f"i_{name}" for name in self.TARGETS] + ["i_closed", "i_shut"] + [f"m_{name}" for name in self.TARGETS]
            for page in pages:
                status, body, seconds = self.get(page)
                print(f"{'api' if self.api else 'plain'} | {page}: {status} in {seconds} s: {body[:170]!r}")
        finally:
            import signal
            os.killpg(server.pid, signal.SIGTERM)
            server.wait(30)
            os.chmod(self.site / "shut.txt", 0o600)


Devices(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4] == "api").run()
