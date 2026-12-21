import json
import os
import statistics
import subprocess
import sys
import time
import urllib.request
from pathlib import Path


class Growth:
    TOKEN = "memory-token"
    SMALL = "pub fn run(x: i32) -> i32 {\n    let base = VALUE;\n    let doubled = base * 2;\n    let shifted = doubled + x;\n    let kept = shifted - x;\n    kept / 2\n}\n"

    def __init__(self, work, port, kind, preparations, block, programs):
        self.work = Path(work).resolve()
        self.port = int(port)
        self.kind = kind
        self.preparations = int(preparations)
        self.block = int(block)
        self.programs = [pair.split("=", 1) for pair in programs]
        self.large = "".join(f"fn step{index}(x: i64) -> i64 {{\n    let grown = x * {index + 3} + {index};\n    grown % 1000003\n}}\n\n" for index in range(46)) + "pub fn run(x: i64) -> i64 {\n    let mut value = x + VALUE;\n" + "".join(f"    value = step{index}(value);\n" for index in range(46)) + "    value\n}\n"

    def pages(self):
        if self.kind == "one":
            return [("small", self.SMALL)]
        if self.kind == "two":
            return [("small", self.SMALL), ("large", self.large)]
        return [(f"page{index}", self.large if index % 2 else self.SMALL) for index in range(24)]

    def plain_run(self, name, site):
        with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/{name}?x=3", timeout=120) as reply:
            reply.read()
            return {"status": reply.status, "headers": {"X-Rusterpret-Prepared": reply.headers.get("X-Rusterpret-Prepared")}}

    def call(self, operation, given):
        request = urllib.request.Request(
            f"http://127.0.0.1:{self.port}/.rusterpret/api/{operation}",
            data=json.dumps(given).encode(),
            headers={"Authorization": f"Bearer {self.TOKEN}", "Content-Type": "application/json"},
        )
        with urllib.request.urlopen(request, timeout=120) as reply:
            return json.loads(reply.read())

    @staticmethod
    def children(pid):
        found = []
        for task in Path(f"/proc/{pid}/task").iterdir():
            try:
                found.extend(int(child) for child in (task / "children").read_text().split())
            except OSError:
                pass
        return found

    def workers(self, server):
        found = []
        for child in self.children(server.pid):
            try:
                if b"--worker" in Path(f"/proc/{child}/cmdline").read_bytes():
                    found.append(child)
            except OSError:
                pass
        return found

    @staticmethod
    def held(pid):
        values = {}
        for line in Path(f"/proc/{pid}/status").read_text().splitlines():
            name, _, rest = line.partition(":")
            if name in ("VmRSS", "RssAnon", "VmHWM"):
                values[name] = int(rest.split()[0]) / 1024
        return values

    @staticmethod
    def arenas(pid):
        count = 0
        for line in Path(f"/proc/{pid}/maps").read_text().splitlines():
            parts = line.split()
            start = int(parts[0].split("-")[0], 16)
            if len(parts) == 5 and parts[1] == "rw-p" and start % (64 << 20) == 0:
                count += 1
        threads = len(list(Path(f"/proc/{pid}/task").iterdir()))
        return count, threads

    def served(self, tag, program):
        site = self.work / f"site-{tag}-{self.kind}"
        site.mkdir(parents=True, exist_ok=True)
        for name, source in self.pages():
            (site / f"{name}.rs").write_text(source.replace("VALUE", "1"))
        log = self.work / f"server-{tag}-{self.kind}.txt"
        environment = {name: value for name, value in os.environ.items() if not name.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        environment.update(RUSTERPRET_CACHE=str(self.work / f"cache-{tag}"), RUSTERPRET_TOKEN=self.TOKEN)
        extra = os.environ.get("PROBE_ENV", "")
        environment.update(pair.split("=", 1) for pair in extra.split(",") if pair)
        self.site = site
        flags = [] if os.environ.get("PROBE_PLAIN") else ["--api"]
        with open(log, "w") as output:
            server = subprocess.Popen([program, "serve", ".", "--port", str(self.port), *flags], cwd=site, stdout=output, stderr=subprocess.STDOUT, env=environment)
        while "\nhttp://" not in log.read_text() and server.poll() is None:
            time.sleep(0.05)
        return server

    def run(self):
        print("program\tkind\tpreparations\tworkers\tworker RSS MiB\tworker anon MiB\tworker peak MiB\tserver RSS MiB\tserver anon MiB\tserver arenas\tserver threads\tmedian ms\tp95 ms\thighest ms\tload", flush=True)
        for tag, program in self.programs:
            server = self.served(tag, program)
            try:
                pages = self.pages()
                plain = bool(os.environ.get("PROBE_PLAIN"))
                for name, _ in pages:
                    if plain:
                        self.plain_run(name, self.site)
                    else:
                        self.call("run", {"page": f"/{name}", "arguments": {"x": 3}})
                times = []
                for number in range(1, self.preparations + 1):
                    name, source = pages[number % len(pages)]
                    if plain:
                        (self.site / f"{name}.rs").write_text(source.replace("VALUE", str(number + 1)))
                        began = time.perf_counter()
                        answer = self.plain_run(name, self.site)
                    else:
                        self.call("write", {"file": f"{name}.rs", "content": source.replace("VALUE", str(number + 1))})
                        began = time.perf_counter()
                        answer = self.call("run", {"page": f"/{name}", "arguments": {"x": 3}})
                    times.append((time.perf_counter() - began) * 1000)
                    if answer["status"] != 200 or answer["headers"].get("X-Rusterpret-Prepared") != "fresh":
                        raise SystemExit(f"wrong answer: {answer}")
                    if number % self.block == 0:
                        own = {"VmRSS": 0, "RssAnon": 0, "VmHWM": 0}
                        workers = self.workers(server)
                        for worker in workers:
                            for key, value in self.held(worker).items():
                                own[key] += value
                        worker = ",".join(map(str, workers))
                        whole = self.held(server.pid)
                        times.sort()
                        load = Path("/proc/loadavg").read_text().split()[0]
                        print(f"{tag}\t{self.kind}\t{number}\t{worker}\t{own.get('VmRSS', 0):.1f}\t{own.get('RssAnon', 0):.1f}\t{own.get('VmHWM', 0):.1f}\t{whole['VmRSS']:.1f}\t{whole['RssAnon']:.1f}\t{self.arenas(server.pid)[0]}\t{self.arenas(server.pid)[1]}\t{statistics.median(times):.3f}\t{times[int(len(times) * 0.95) - 1]:.3f}\t{times[-1]:.3f}\t{load}", flush=True)
                        times = []
            finally:
                server.terminate()
                server.wait()


Growth(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5], sys.argv[6:]).run()
