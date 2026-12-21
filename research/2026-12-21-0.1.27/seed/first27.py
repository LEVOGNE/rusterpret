import os
import statistics
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from turn27 import Turn


class First(Turn):
    def measured_new(self, round_index):
        times = []
        for page in range(self.changes):
            name = f"new{round_index}x{page}"
            source = (self.SMALL if page % 2 == 0 else self.large).replace("VALUE", str(page + 2))
            self.call("write", {"file": f"{name}.rs", "content": source})
            began = time.perf_counter()
            answer = self.call("run", {"page": f"/{name}", "arguments": {"x": 3}})
            times.append((time.perf_counter() - began) * 1000)
            if answer["status"] != 200 or answer["headers"].get("X-Rusterpret-Prepared") != "fresh":
                raise SystemExit(f"wrong answer: {answer}")
        raw = os.environ.get("PROBE_RAW")
        if raw:
            with open(raw, "a") as output:
                output.write(f"{self.current}\tnew\t" + " ".join(f"{value:.3f}" for value in times) + "\n")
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
                    self.call("run", {"page": "/small", "arguments": {"x": 3}})
                    median, high, highest = self.measured_new(index)
                    load = Path("/proc/loadavg").read_text().split()[0]
                    print(f"{index + 1}\t{tag}\tnew pages\t{median:.3f}\t{high:.3f}\t{highest:.3f}\t{load}", flush=True)
                finally:
                    server.terminate()
                    server.wait()


First(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5:]).run()
