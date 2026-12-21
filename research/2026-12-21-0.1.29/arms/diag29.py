import json, os, statistics, subprocess, sys, time, urllib.request
from pathlib import Path


class Diag:
    TOKEN = "diag-token"
    PAGE = "pub fn run(x: i32) -> i32 {\n    let v: Option<i32> = Some(x + VALUE);\n    v.map(|a| a + 1).unwrap_or(\"no\")\n}\n"

    def __init__(self, work, port, rounds, changes, programs):
        self.work, self.port, self.rounds, self.changes = Path(work).resolve(), int(port), int(rounds), int(changes)
        self.programs = [pair.split("=", 1) for pair in programs]

    def call(self, operation, given):
        request = urllib.request.Request(f"http://127.0.0.1:{self.port}/.rusterpret/api/{operation}", data=json.dumps(given).encode(), headers={"Authorization": f"Bearer {self.TOKEN}", "Content-Type": "application/json"})
        with urllib.request.urlopen(request, timeout=120) as reply:
            return json.loads(reply.read())

    def run(self):
        print("round\tprogram\tmode\tmedian ms\tp95 ms\thighest ms\tload", flush=True)
        for index in range(self.rounds):
            order = self.programs if index % 2 == 0 else self.programs[::-1]
            for tag, program in order:
                site = self.work / f"site-{tag}"
                site.mkdir(parents=True, exist_ok=True)
                (site / "typed.rs").write_text(self.PAGE.replace("VALUE", "1"))
                environment = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
                environment.update(RUSTERPRET_CACHE=str(self.work / f"cache-{tag}"), RUSTERPRET_TOKEN=self.TOKEN)
                log = self.work / f"server-{tag}.txt"
                with open(log, "w") as output:
                    server = subprocess.Popen([program, "serve", ".", "--port", str(self.port), "--api"], cwd=site, stdout=output, stderr=subprocess.STDOUT, env=environment)
                try:
                    while "\nhttp://" not in log.read_text() and server.poll() is None:
                        time.sleep(0.05)
                    self.call("run", {"page": "/typed", "arguments": {"x": 3}})
                    times = []
                    for change in range(self.changes):
                        self.call("write", {"file": "typed.rs", "content": self.PAGE.replace("VALUE", str(change + 2))})
                        began = time.perf_counter()
                        answer = self.call("run", {"page": "/typed", "arguments": {"x": 3}})
                        times.append((time.perf_counter() - began) * 1000)
                        if answer["status"] != 500 or "unwrap_or(self, default: T)" not in answer["body"]:
                            raise SystemExit(f"wrong answer: {answer}")
                    times.sort()
                    load = Path("/proc/loadavg").read_text().split()[0]
                    print(f"{index + 1}\t{tag}\tinterface\t{statistics.median(times):.3f}\t{times[int(len(times) * 0.95) - 1]:.3f}\t{times[-1]:.3f}\t{load}", flush=True)
                finally:
                    server.terminate()
                    server.wait()


Diag(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5:]).run()
