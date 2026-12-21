import os, shutil, subprocess, sys, time, urllib.request
from pathlib import Path


class Starts:
    PAGE = "pub fn run(x: i32) -> i32 {\n    x + 1\n}\n"

    def __init__(self, work, port, rounds, programs):
        self.work, self.port, self.rounds = Path(work).resolve(), int(port), int(rounds)
        self.programs = [pair.split("=", 1) for pair in programs]

    def started(self, program, cache, api):
        site = self.work / "site"
        site.mkdir(parents=True, exist_ok=True)
        (site / "index.rs").write_text(self.PAGE)
        environment = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        environment.update(RUSTERPRET_CACHE=str(cache), RUSTERPRET_TOKEN="t")
        log = self.work / "server.txt"
        began = time.perf_counter()
        with open(log, "w") as output:
            server = subprocess.Popen([program, "serve", ".", "--port", str(self.port), *(["--api"] if api else [])], cwd=site, stdout=output, stderr=subprocess.STDOUT, env=environment)
        while "\nhttp://" not in log.read_text() and server.poll() is None:
            time.sleep(0.01)
        ready = time.perf_counter() - began
        with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/?x=1", timeout=120) as reply:
            assert reply.read() == b"2"
        first = time.perf_counter() - began
        server.terminate()
        server.wait()
        return ready, first

    @staticmethod
    def size(cache):
        return sum(f.stat().st_size for f in Path(cache).rglob("*") if f.is_file() and not f.is_symlink())

    def run(self):
        print("round\tprogram\tcase\tuntil the address s\tuntil the first answer s\tcache bytes after\tload", flush=True)
        for index in range(self.rounds):
            order = self.programs if index % 2 == 0 else self.programs[::-1]
            for tag, program in order:
                for first_mode in (False, True):
                    cache = self.work / f"cache-{tag}-{index}-{int(first_mode)}"
                    if cache.exists():
                        shutil.rmtree(cache)
                    for step, api in (("first", first_mode), ("second", not first_mode), ("again", not first_mode)):
                        ready, first = self.started(program, cache, api)
                        load = Path("/proc/loadavg").read_text().split()[0]
                        mode = "interface" if api else "plain"
                        print(f"{index + 1}\t{tag}\t{step} start, {mode}\t{ready:.2f}\t{first:.2f}\t{self.size(cache)}\t{load}", flush=True)
                    shutil.rmtree(cache)
            update = self.work / f"cache-update-{index}"
            if update.exists():
                shutil.rmtree(update)
            older = self.programs[0][1]
            for api in (False, True):
                self.started(older, update, api)
            for api in (False, True):
                ready, first = self.started(self.programs[1][1], update, api)
                load = Path("/proc/loadavg").read_text().split()[0]
                mode = "interface" if api else "plain"
                print(f"{index + 1}\t{self.programs[1][0]}\tafter an update from {self.programs[0][0]}, {mode}\t{ready:.2f}\t{first:.2f}\t{self.size(update)}\t{load}", flush=True)
            shutil.rmtree(update)


Starts(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]).run()
