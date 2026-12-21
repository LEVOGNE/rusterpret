import json
import os
import statistics
import subprocess
import sys
import time
import urllib.request
from pathlib import Path


class Turn:
    TOKEN = "turn-token"
    SMALL = "pub fn run(x: i32) -> i32 {\n    let base = VALUE;\n    let doubled = base * 2;\n    let shifted = doubled + x;\n    let kept = shifted - x;\n    kept / 2\n}\n"

    def __init__(self, work, port, rounds, changes, programs):
        self.work = Path(work).resolve()
        self.port = int(port)
        self.rounds = int(rounds)
        self.changes = int(changes)
        self.programs = [pair.split("=", 1) for pair in programs]
        self.large = "".join(f"fn step{index}(x: i64) -> i64 {{\n    let grown = x * {index + 3} + {index};\n    grown % 1000003\n}}\n\n" for index in range(46)) + "pub fn run(x: i64) -> i64 {\n    let mut value = x + VALUE;\n" + "".join(f"    value = step{index}(value);\n" for index in range(46)) + "    value\n}\n"

    def call(self, operation, given):
        request = urllib.request.Request(
            f"http://127.0.0.1:{self.port}/.rusterpret/api/{operation}",
            data=json.dumps(given).encode(),
            headers={"Authorization": f"Bearer {self.TOKEN}", "Content-Type": "application/json"},
        )
        with urllib.request.urlopen(request, timeout=120) as reply:
            return json.loads(reply.read())

    def served(self, tag, program):
        site = self.work / f"site-{tag}"
        site.mkdir(parents=True, exist_ok=True)
        (site / "small.rs").write_text(self.SMALL.replace("VALUE", "1"))
        (site / "large.rs").write_text(self.large.replace("VALUE", "1"))
        log = self.work / f"server-{tag}.txt"
        environment = {name: value for name, value in os.environ.items() if not name.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        environment.update(RUSTERPRET_CACHE=str(self.work / f"cache-{tag}"), RUSTERPRET_TOKEN=self.TOKEN)
        with open(log, "w") as output:
            server = subprocess.Popen([program, "serve", ".", "--port", str(self.port), "--api"], cwd=site, stdout=output, stderr=subprocess.STDOUT, env=environment)
        deadline = time.time() + 600
        while "\nhttp://" not in log.read_text() and server.poll() is None and time.time() < deadline:
            time.sleep(0.05)
        return server

    def measured(self, page, source):
        times = []
        pause = float(os.environ.get("PROBE_PAUSE", "0"))
        for change in range(self.changes):
            if pause:
                time.sleep(pause)
            self.call("write", {"file": f"{page}.rs", "content": source.replace("VALUE", str(change + 2))})
            began = time.perf_counter()
            answer = self.call("run", {"page": f"/{page}", "arguments": {"x": 3}})
            times.append((time.perf_counter() - began) * 1000)
            if answer["status"] != 200 or answer["headers"].get("X-Rusterpret-Prepared") != "fresh":
                raise SystemExit(f"wrong answer: {answer}")
        raw = os.environ.get("PROBE_RAW")
        if raw:
            with open(raw, "a") as output:
                output.write(f"{self.current}\t{page}\t" + " ".join(f"{value:.3f}" for value in times) + "\n")
        times.sort()
        return statistics.median(times), times[int(len(times) * 0.95) - 1], times[-1]

    def run(self):
        for tag, program in self.programs:
            server = self.served(tag, program)
            self.call("run", {"page": "/small", "arguments": {"x": 3}})
            server.terminate()
            server.wait()
        print("round\tprogram\tpage\tmedian ms\tp95 ms\thighest ms\tload", flush=True)
        for index in range(self.rounds):
            order = self.programs if index % 2 == 0 else self.programs[::-1]
            for tag, program in order:
                self.current = tag
                server = self.served(tag, program)
                try:
                    for page, source in (("small", self.SMALL), ("large", self.large)):
                        self.call("run", {"page": f"/{page}", "arguments": {"x": 3}})
                        median, high, highest = self.measured(page, source)
                        load = Path("/proc/loadavg").read_text().split()[0]
                        print(f"{index + 1}\t{tag}\t{page}\t{median:.3f}\t{high:.3f}\t{highest:.3f}\t{load}", flush=True)
                finally:
                    server.terminate()
                    server.wait()

    @classmethod
    def main(cls):
        cls(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5:]).run()


if __name__ == "__main__":
    Turn.main()
