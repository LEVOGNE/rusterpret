import os
import socket
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path


class Edges:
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

    def page(self, name, inner):
        (self.site / f"{name}.rs").write_text(f'#[path = "{inner}"]\nmod inner;\n\npub fn run() -> i32 {{\n    1\n}}\n')

    def run(self):
        site = self.site
        (site / "sub").mkdir(parents=True)
        os.mkfifo(site / "pipe")
        listener = socket.socket(socket.AF_UNIX)
        listener.bind(str(site / "sock"))
        (site / "l2").symlink_to("pipe")
        (site / "l1").symlink_to("l2")
        (site / "dangling").symlink_to("nothing-there")
        (site / "closed").mkdir()
        (site / "closed/inner.rs").write_text("pub fn f() {}\n")
        os.mkfifo(site / "shut-pipe")
        os.chmod(site / "shut-pipe", 0)
        (site / "shut.rs").write_text("pub fn f() {}\n")
        os.chmod(site / "shut.rs", 0)
        (site / "fine.rs").write_text("pub fn f() -> i32 { 3 }\n" + "// padding\n" * 50000)
        os.chmod(site / "closed", 0)
        cases = {"chain": "l1", "dangling": "dangling", "updot": "sub/../pipe", "sock_mod": "sock", "closed_dir": "closed/inner.rs", "shut_pipe": "shut-pipe", "shut_file": "shut.rs", "full_mod": "/dev/full", "zero_mod": "/dev/zero", "tty_mod": "/dev/tty", "console_mod": "/dev/console", "fine_mod": "fine.rs"}
        for name, inner in cases.items():
            self.page(name, inner)
        (site / "fine_bytes.rs").write_text('pub fn run() -> usize {\n    include_bytes!("fine.rs").len()\n}\n')
        (site / "pipe_bytes.rs").write_text('pub fn run() -> usize {\n    include_bytes!("l1").len()\n}\n')
        environment = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        environment.update(RUSTERPRET_CACHE=str(self.work.parent / "edgecache"), RUSTERPRET_TOKEN="t")
        log = self.work / "server.txt"
        options = ["--analysis-limit", "6"] + (["--api"] if self.api else [])
        with open(log, "w") as output:
            server = subprocess.Popen([self.binary, "serve", ".", "--port", str(self.port), *options], cwd=site, stdout=output, stderr=subprocess.STDOUT, env=environment, start_new_session=True)
        try:
            while "\nhttp://" not in log.read_text() and "\napi http://" not in log.read_text():
                time.sleep(0.05)
            for name in [*cases, "fine_bytes", "pipe_bytes", "chain", "sock_mod"]:
                status, body, seconds = self.get(name)
                print(f"{'api' if self.api else 'plain'} | {name}: {status} in {seconds} s: {body[:170]!r}")
        finally:
            import signal
            os.killpg(server.pid, signal.SIGTERM)
            server.wait(30)
            listener.close()
            os.chmod(site / "closed", 0o700)
            os.chmod(site / "shut.rs", 0o600)


Edges(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4] == "api").run()
