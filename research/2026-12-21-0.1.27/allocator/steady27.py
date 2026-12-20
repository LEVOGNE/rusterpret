import os
import statistics
import subprocess
import sys
import time
import urllib.request
from pathlib import Path


class Steady:
    SMALL = "pub fn run(x: i32) -> i32 {\n    let base = 1;\n    let doubled = base * 2;\n    let shifted = doubled + x;\n    let kept = shifted - x;\n    kept / 2\n}\n"
    WORK = "pub fn run(x: u64) -> String {\n    let mut words: Vec<String> = Vec::new();\n    for index in 0..400u64 {\n        words.push(format!(\"w{}\", (index * 7 + x) % 97));\n    }\n    words.sort();\n    words.dedup();\n    let joined = words.join(\",\");\n    format!(\"{} {}\", words.len(), joined.len())\n}\n"

    def __init__(self, work, port, rounds, calls, programs):
        self.work, self.port, self.rounds, self.calls = Path(work).resolve(), int(port), int(rounds), int(calls)
        self.programs = [pair.split("=", 1) for pair in programs]

    def get(self, path):
        with urllib.request.urlopen(f"http://127.0.0.1:{self.port}{path}", timeout=120) as reply:
            return reply.status, reply.read()

    def served(self, tag, program):
        site = self.work / f"site-{tag}"
        site.mkdir(parents=True, exist_ok=True)
        (site / "small.rs").write_text(self.SMALL)
        (site / "work.rs").write_text(self.WORK)
        log = self.work / f"server-{tag}.txt"
        environment = {name: value for name, value in os.environ.items() if not name.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        environment["RUSTERPRET_CACHE"] = str(self.work / f"cache-{tag}")
        began = time.perf_counter()
        with open(log, "w") as output:
            server = subprocess.Popen([program, "serve", ".", "--port", str(self.port)], cwd=site, stdout=output, stderr=subprocess.STDOUT, env=environment)
        while "\nhttp://" not in log.read_text() and server.poll() is None:
            time.sleep(0.002)
        return server, (time.perf_counter() - began) * 1000

    def timed(self, path):
        began = time.perf_counter()
        status, _ = self.get(path)
        if status != 200:
            raise SystemExit(f"{path}: {status}")
        return (time.perf_counter() - began) * 1000

    def run(self):
        for tag, program in self.programs:
            server, _ = self.served(tag, program)
            self.get("/small?x=3")
            server.terminate()
            server.wait()
        print("round\tprogram\twhat\tmedian ms\tp95 ms\thighest ms\tload", flush=True)
        for index in range(self.rounds):
            for tag, program in self.programs if index % 2 == 0 else self.programs[::-1]:
                server, started = self.served(tag, program)
                try:
                    first = self.timed("/small?x=3")
                    second = self.timed("/work?x=3")
                    load = Path("/proc/loadavg").read_text().split()[0]
                    print(f"{index + 1}\t{tag}\tstart until the address\t{started:.3f}\t\t\t{load}", flush=True)
                    print(f"{index + 1}\t{tag}\tfirst request, small\t{first:.3f}\t\t\t{load}", flush=True)
                    print(f"{index + 1}\t{tag}\tfirst request, work\t{second:.3f}\t\t\t{load}", flush=True)
                    for page in ("small", "work"):
                        times = sorted(self.timed(f"/{page}?x=3") for _ in range(self.calls))
                        print(f"{index + 1}\t{tag}\tunchanged, {page}\t{statistics.median(times):.3f}\t{times[int(len(times) * 0.95) - 1]:.3f}\t{times[-1]:.3f}\t{load}", flush=True)
                finally:
                    server.terminate()
                    server.wait()


Steady(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5:]).run()
