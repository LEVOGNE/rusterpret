import os
import subprocess
import sys
import threading
import time
import urllib.request
from pathlib import Path


class Long:
    PAGE = "pub fn run(x: i64) -> i64 {\n    let mut kept = vec![x; 8];\n    kept.push(VALUE);\n    kept.iter().sum::<i64>() + PAGE\n}\n"

    def __init__(self, work, port, total, block, programs):
        self.work, self.port, self.total, self.block = Path(work).resolve(), int(port), int(total), int(block)
        self.programs = [pair.split("=", 1) for pair in programs]
        self.done = 0
        self.lock = threading.Lock()

    def source(self, index, number):
        page = os.environ.get("PROBE_PAGE")
        if page:
            return f"{Path(page).read_text()}\n// {number}\n"
        return self.PAGE.replace("VALUE", str(number)).replace("PAGE", str(index))

    def anonymous(self, pid):
        for line in Path(f"/proc/{pid}/status").read_text().splitlines():
            if line.startswith("RssAnon:"):
                return int(line.split()[1]) / 1024
        return 0.0

    def workers(self, pid):
        found = []
        for task in Path(f"/proc/{pid}/task").iterdir():
            try:
                found += [int(child) for child in (task / "children").read_text().split()]
            except OSError:
                pass
        return sorted(child for child in found if b"--worker" in Path(f"/proc/{child}/cmdline").read_bytes())

    def client(self, site, index):
        while True:
            with self.lock:
                if self.done >= self.total:
                    return
                self.done += 1
                number = self.done
            (site / f"p{index}.rs").write_text(self.source(index, number))
            with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/p{index}?x=7", timeout=120) as reply:
                if reply.status != 200 or reply.headers.get("X-Rusterpret-Prepared") != "fresh":
                    raise SystemExit(f"wrong answer {reply.status}")
                reply.read()

    def once(self, round_index, tag, program):
        site = self.work / f"site-{tag}-{round_index}"
        site.mkdir(parents=True, exist_ok=True)
        for index in range(4):
            (site / f"p{index}.rs").write_text(self.source(index, 0))
        environment = {name: value for name, value in os.environ.items() if not name.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        environment["RUSTERPRET_CACHE"] = str(self.work / f"cache-{tag}")
        log = self.work / f"server-{tag}-{round_index}.txt"
        with open(log, "w") as output:
            server = subprocess.Popen([program, "serve", ".", "--port", str(self.port)], cwd=site, stdout=output, stderr=subprocess.STDOUT, env=environment)
        try:
            while "\nhttp://" not in log.read_text() and server.poll() is None:
                time.sleep(0.05)
            self.done = 0
            threads = [threading.Thread(target=self.client, args=(site, index)) for index in range(4)]
            for thread in threads:
                thread.start()
            mark = self.block
            while any(thread.is_alive() for thread in threads):
                time.sleep(0.2)
                if self.done >= mark:
                    each = [self.anonymous(pid) for pid in self.workers(server.pid)]
                    load = Path("/proc/loadavg").read_text().split()[0]
                    print(f"{round_index}\t{tag}\t{mark}\t{len(each)}\t{' / '.join(f'{value:.1f}' for value in each)}\t{sum(each):.1f}\t{self.anonymous(server.pid):.1f}\t{load}", flush=True)
                    mark += self.block
            for thread in threads:
                thread.join()
        finally:
            server.terminate()
            server.wait()

    def run(self):
        print("round\tprogram\tpreparations\tprocesses\tanonymous MiB of each\tsum\tserver anonymous MiB\tload", flush=True)
        for round_index in range(1, int(os.environ.get("PROBE_ROUNDS", "2")) + 1):
            order = self.programs if round_index % 2 else self.programs[::-1]
            for tag, program in order:
                self.once(round_index, tag, program)


Long(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5:]).run()
