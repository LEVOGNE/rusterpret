import json
import os
import shutil
import statistics
import subprocess
import sys
import time
from pathlib import Path


class Piped:
    def __init__(self, binary, folder, cache):
        environment = dict(os.environ, RUSTERPRET_CACHE=str(cache))
        self.process = subprocess.Popen(
            [binary, "mcp", str(folder)], env=environment, stdin=subprocess.PIPE,
            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        self.count = 0

    def run(self, page, arguments):
        self.count += 1
        message = {"jsonrpc": "2.0", "id": self.count, "method": "tools/call",
                   "params": {"name": "run", "arguments": {"page": page, "arguments": arguments}}}
        began = time.perf_counter()
        self.process.stdin.write(json.dumps(message) + "\n")
        self.process.stdin.flush()
        answer = json.loads(self.process.stdout.readline())
        taken = (time.perf_counter() - began) * 1000.0
        result = answer["result"]
        if result["isError"]:
            raise RuntimeError(result["content"][0]["text"])
        return taken, result["structuredContent"]["body"]

    def stop(self):
        self.process.stdin.close()
        self.process.wait(30)


class Comparison:
    PAGES = (("small", "examples/calculator.rs", {}), ("large", "tests/programs/abstractions.rs", {"x": 7}))

    def __init__(self, root, programs, folder, cache, out, rounds, block):
        self.root, self.programs, self.folder = Path(root), programs, Path(folder)
        self.cache, self.out, self.rounds, self.block = cache, Path(out), rounds, block

    def site(self):
        if self.folder.exists():
            shutil.rmtree(self.folder)
        self.folder.mkdir(parents=True)
        for name, source, _ in self.PAGES:
            (self.folder / f"{name}.rs").write_text((self.root / source).read_text())

    def run(self):
        self.site()
        piped = {label: Piped(binary, self.folder, self.cache) for label, binary in self.programs.items()}
        samples = {(label, name): [] for label in piped for name, _, _ in self.PAGES}
        load = os.getloadavg()[0]
        try:
            for name, _, arguments in self.PAGES:
                bodies = {label: each.run(f"/{name}", arguments)[1] for label, each in piped.items()}
                if len(set(bodies.values())) != 1:
                    raise RuntimeError(f"/{name} answers differently: {bodies}")
                for each in piped.values():
                    for _ in range(200):
                        each.run(f"/{name}", arguments)
            with self.out.with_suffix(".raw.tsv").open("w") as raw:
                raw.write("round\tprogram\tpage\tms\n")
                for round_number in range(self.rounds):
                    order = list(piped.items())
                    if round_number % 2:
                        order.reverse()
                    for label, each in order:
                        for name, _, arguments in self.PAGES:
                            for _ in range(self.block):
                                taken, _ = each.run(f"/{name}", arguments)
                                samples[(label, name)].append(taken)
                                raw.write(f"{round_number}\t{label}\t/{name}\t{taken:.4f}\n")
        finally:
            for each in piped.values():
                each.stop()
        lines = [f"{self.rounds} rounds of {self.block} calls per program and page, the programs in turn, "
                 f"load before {load:.2f}, after {os.getloadavg()[0]:.2f}",
                 "| page | program | calls | median ms | p95 ms |", "| --- | --- | ---: | ---: | ---: |"]
        for name, _, _ in self.PAGES:
            for label in piped:
                ordered = sorted(samples[(label, name)])
                p95 = ordered[round((len(ordered) - 1) * 0.95)]
                lines.append(f"| /{name} | {label} | {len(ordered)} | {statistics.median(ordered):.4f} | {p95:.4f} |")
        text = "\n".join(lines) + "\n"
        self.out.write_text(text)
        print(text)


class Main:
    @staticmethod
    def run():
        root, older, newer, folder, cache, out, rounds, block = sys.argv[1:9]
        Comparison(root, {"0.1.7": older, "0.1.8": newer}, folder, cache, out, int(rounds), int(block)).run()


Main.run()
