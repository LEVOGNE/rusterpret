import http.client
import json
import os
import shutil
import statistics
import subprocess
import sys
import time
from pathlib import Path


class Failing:
    CALLS = 2000
    DEEP = "fn down(x: u64) -> u64 {\n    if x == 0 {\n        return 0;\n    }\n    1 + down(x + 1)\n}\n\npub fn run(x: u64) -> u64 {\n    down(x)\n}\n"
    FINE = "fn double(x: i32) -> i32 {\n    x * 2\n}\n\npub fn run(x: i32) -> i32 {\n    double(x)\n}\n"

    def __init__(self, work, port):
        self.work = Path(work)
        self.port = port
        self.site = self.work / "site"

    @staticmethod
    def chained():
        source = "pub fn run(x: i32) -> i32 {\n    f0(x)\n}\n"
        for index in range(100):
            body = "x + i32::MAX" if index == 99 else f"f{index + 1}(x)"
            source += f"\nfn f{index}(x: i32) -> i32 {{\n    {body}\n}}\n"
        return source

    def lay(self):
        shutil.rmtree(self.site, ignore_errors=True)
        self.site.mkdir(parents=True)
        (self.site / "fine.rs").write_text(self.FINE)
        (self.site / "short.rs").write_text(self.FINE.replace("x * 2", "x + i32::MAX"))
        (self.site / "chained.rs").write_text(self.chained())
        (self.site / "deep.rs").write_text(self.DEEP)

    def serve(self, binary, name):
        environment = {key: value for key, value in os.environ.items() if not key.startswith("RUSTERPRET_")}
        environment["RUSTERPRET_CACHE"] = str(self.work / f"cache-{name}")
        log = self.work / f"server-{name}.log"
        with log.open("w") as sink:
            server = subprocess.Popen(
                [binary, "serve", str(self.site), "--port", str(self.port), "--api"],
                stdout=sink,
                stderr=subprocess.DEVNULL,
                env=environment,
            )
        token = ""
        while not token:
            if server.poll() is not None:
                raise RuntimeError(f"{binary} ended before it printed its token")
            for line in log.read_text(errors="replace").splitlines():
                if " token " in line:
                    token = line.rsplit(" token ", 1)[1].strip()
            time.sleep(0.05)
        return server, token

    def asked(self, method, path, body, token):
        connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=120)
        headers = {}
        if token:
            headers = {"Authorization": f"Bearer {token}", "Content-Type": "application/json"}
        started = time.perf_counter()
        connection.request(method, path, body=body, headers=headers)
        response = connection.getresponse()
        data = response.read()
        taken = time.perf_counter() - started
        connection.close()
        return response.status, data, taken

    def timed(self, way, page, token, calls):
        if way == "browser":
            call = ("GET", f"/{page}?x=1", None, "")
        else:
            arguments = json.dumps({"page": f"/{page}", "arguments": {"x": 1}})
            call = ("POST", "/.rusterpret/api/run", arguments, token)
        status, data, _ = self.asked(*call)
        times = []
        started = time.perf_counter()
        for _ in range(calls):
            again, _, taken = self.asked(*call)
            if again != status:
                raise RuntimeError(f"{way} {page}: status {again} after {status}")
            times.append(taken * 1000)
        whole = time.perf_counter() - started
        times.sort()
        inner = status
        chain = "-"
        if way == "api":
            answer = json.loads(data)
            inner = answer["status"]
            error = answer.get("error")
            chain = "-" if error is None else f"{len(error['trace'])}+{error['omitted']}"
        return (way, page, inner, len(data), chain, calls, statistics.median(times), times[int(len(times) * 0.95) - 1], calls / whole)

    def measured(self, binary, name):
        server, token = self.serve(binary, name)
        rows = []
        try:
            for page, calls in (("fine", self.CALLS), ("short", self.CALLS), ("chained", self.CALLS), ("deep", 200)):
                for way in ("browser", "api"):
                    rows.append(self.timed(way, page, token, calls))
        finally:
            server.terminate()
            server.wait()
        return rows

    @classmethod
    def main(cls):
        work, port, runs = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
        programs = [argument.split("=", 1) for argument in sys.argv[4:]]
        failing = cls(work, port)
        failing.lay()
        print("run\tprogram\tway\tpage\tstatus\tbytes\tchain\tcalls\tmedian ms\tp95 ms\trequests per second\tload", flush=True)
        for run in range(1, runs + 1):
            for name, binary in programs:
                for row in failing.measured(binary, name):
                    way, page, status, size, chain, calls, median, high, rate = row
                    print(f"{run}\t{name}\t{way}\t{page}\t{status}\t{size}\t{chain}\t{calls}\t{median:.3f}\t{high:.3f}\t{rate:.0f}\t{os.getloadavg()[0]:.2f}", flush=True)


Failing.main()
