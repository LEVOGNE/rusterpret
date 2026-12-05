import os
import shutil
import signal
import subprocess
import sys
import time
import urllib.request
from pathlib import Path


class Race:
    def __init__(self, program, work, servers, rounds, whole):
        self.program = program
        self.work = Path(work)
        self.servers = servers
        self.rounds = rounds
        self.whole = whole

    def round(self, index):
        root = self.work / f"round-{index}"
        if root.exists():
            shutil.rmtree(root)
        site = root / "site"
        site.mkdir(parents=True)
        (site / "index.rs").write_text("pub fn run() -> i32 {\n    1\n}\n")
        cache = root / "cache"
        environment = {
            "PATH": os.environ["PATH"],
            "HOME": os.environ["HOME"],
            "TMPDIR": os.environ.get("TMPDIR", "/tmp"),
            "RUSTERPRET_CACHE": str(cache),
            "RUSTERPRET_TOKEN": "start-race-token",
        }
        started = []
        for number in range(self.servers):
            log = (root / f"server-{number}.err").open("wb")
            started.append((
                subprocess.Popen(
                    [self.program, "serve", str(site), "--port", "0", "--api"],
                    env=environment,
                    stdin=subprocess.DEVNULL,
                    stdout=(root / f"server-{number}.out").open("wb"),
                    stderr=log,
                    start_new_session=True,
                ),
                root / f"server-{number}.err",
            ))
        time.sleep(0.5)
        if self.whole:
            self.answered(root, started)
        refused = []
        for process, log in started:
            if process.poll() is None:
                try:
                    os.killpg(process.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                process.wait()
            else:
                refused.append((process.returncode, log.read_text(errors="replace").strip()))
        shutil.rmtree(root, ignore_errors=True)
        return refused

    def answered(self, root, started):
        began = time.monotonic()
        waiting = set(range(len(started)))
        while waiting and time.monotonic() - began < 300:
            for number in sorted(waiting):
                process, _ = started[number]
                if process.poll() is not None:
                    waiting.discard(number)
                    continue
                told = (root / f"server-{number}.out").read_text(errors="replace")
                found = [line for line in told.splitlines() if line.startswith("http://")]
                if not found:
                    continue
                body = urllib.request.urlopen(found[0], timeout=120).read()
                if body != b"1":
                    raise SystemExit(f"server {number} answered {body!r}")
                waiting.discard(number)
            time.sleep(0.2)
        if waiting:
            raise SystemExit(f"{len(waiting)} servers printed no address within 300 s")
        self.took = time.monotonic() - began

    def run(self):
        kind = "each waited for until every server answered a request with 1" if self.whole else "each looked at for half a second and then stopped"
        print(f"{self.rounds} rounds, each {self.servers} servers of {self.program} started at once with --api and a cache folder that does not exist yet, {kind}")
        hit = 0
        for index in range(1, self.rounds + 1):
            refused = self.round(index)
            if self.whole:
                print(f"round {index}: {self.servers - len(refused)} of {self.servers} servers answered 1, the last after {self.took:.1f} s")
            if refused:
                hit += 1
                code, said = refused[0]
                print(f"round {index}: {len(refused)} of {self.servers} ended at once, exit {code}: {said[:260]}")
        print(f"{hit} of {self.rounds} rounds had a server that ended at the start")


Race(sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), len(sys.argv) > 5 and sys.argv[5] == "whole").run()
