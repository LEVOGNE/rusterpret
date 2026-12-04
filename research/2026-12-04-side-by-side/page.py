import http.client
import os
import pathlib
import signal
import statistics
import subprocess
import sys
import time


class Bench:
    PAGE = open(os.environ["PAGE"]).read()
    WARM = 20
    COUNT = int(os.environ.get("COUNT", "40"))

    def __init__(self, work, port, rounds, binaries):
        self.work = pathlib.Path(work)
        self.port = port
        self.rounds = rounds
        self.binaries = binaries
        self.site = self.work / "site"
        self.site.mkdir(parents=True, exist_ok=True)
        (self.site / "index.rs").write_text(self.PAGE)
        self.servers = []

    def start(self):
        for index, binary in enumerate(self.binaries):
            port = self.port + index
            log = open(self.work / f"server-{index}.log", "w")
            environment = dict(os.environ, RUSTERPRET_CACHE=str(self.work / "cache"))
            process = subprocess.Popen(
                [binary, "serve", str(self.site), "--port", str(port)],
                stdout=log,
                stderr=log,
                env=environment,
                preexec_fn=lambda: signal.signal(signal.SIGINT, signal.SIG_DFL),
            )
            self.servers.append((process, port))
        for process, port in self.servers:
            for _ in range(600):
                try:
                    self.ask(port, 5)
                    break
                except OSError:
                    time.sleep(0.1)

    def ask(self, port, x):
        connection = http.client.HTTPConnection("127.0.0.1", port, timeout=30)
        connection.request("GET", f"/?x={x}")
        response = connection.getresponse()
        body = response.read()
        connection.close()
        return response.status, body

    def run(self):
        for process, port in self.servers:
            for _ in range(self.WARM):
                self.ask(port, int(os.environ["X"]))
        medians = {index: [] for index in range(len(self.servers))}
        for _ in range(self.rounds):
            for index, (process, port) in enumerate(self.servers):
                times = []
                for _ in range(self.COUNT):
                    start = time.perf_counter()
                    status, body = self.ask(port, int(os.environ["X"]))
                    times.append((time.perf_counter() - start) * 1000)
                    assert status == 200, (status, body)
                medians[index].append(statistics.median(times))
        print(f"{os.environ['PAGE']} with x={os.environ['X']} over HTTP, {self.WARM} requests of warming, then {self.rounds} rounds of {self.COUNT} requests per program in turn, median of each round in ms")
        for index, binary in enumerate(self.binaries):
            print(f"{binary}: {' '.join(f'{median:.3f}' for median in medians[index])}")

    def stop(self):
        for process, port in self.servers:
            process.send_signal(signal.SIGINT)
            process.wait()


bench = Bench(sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4:])
bench.start()
try:
    bench.run()
finally:
    bench.stop()
