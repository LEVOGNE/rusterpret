import http.client
import os
import pathlib
import signal
import statistics
import subprocess
import sys
import time


class First:
    def __init__(self, work, port, rounds, page, pause, binaries):
        self.work = pathlib.Path(work)
        self.port = port
        self.rounds = rounds
        self.pause = pause
        self.binaries = binaries
        self.cold = os.environ.get("COLD") == "1"
        self.site = self.work / "site"
        self.site.mkdir(parents=True, exist_ok=True)
        (self.site / "index.rs").write_text(open(page).read())
        self.log = self.work / "server.log"

    def drop(self):
        os.sync()
        for root, _, names in os.walk(self.work / "cache"):
            for name in names:
                handle = os.open(os.path.join(root, name), os.O_RDONLY)
                os.posix_fadvise(handle, 0, 0, os.POSIX_FADV_DONTNEED)
                os.close(handle)

    def once(self, binary):
        if self.cold:
            self.drop()
        environment = dict(os.environ, RUSTERPRET_CACHE=str(self.work / "cache"))
        process = subprocess.Popen(
            [binary, "serve", str(self.site), "--port", str(self.port)],
            stdout=self.log.open("w"),
            stderr=subprocess.STDOUT,
            env=environment,
            preexec_fn=lambda: signal.signal(signal.SIGINT, signal.SIG_DFL),
        )
        while "http://" not in self.log.read_text():
            time.sleep(0.01)
        time.sleep(self.pause)
        started = time.perf_counter()
        connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=60)
        connection.request("GET", "/?x=39")
        response = connection.getresponse()
        response.read()
        elapsed = (time.perf_counter() - started) * 1000
        process.send_signal(signal.SIGINT)
        process.wait()
        assert response.status == 200
        return elapsed

    def run(self):
        results = {binary: [] for binary in self.binaries}
        for _ in range(self.rounds):
            for binary in self.binaries:
                results[binary].append(self.once(binary))
        print(f"first request of a fresh server, {self.pause} s after the address, cache dropped before every start: {self.cold}, {self.rounds} rounds in turn, ms")
        for binary, values in results.items():
            print(f"{binary}: median {statistics.median(values):.2f} lowest {min(values):.2f} highest {max(values):.2f}")


First(sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4], float(sys.argv[5]), sys.argv[6:]).run()
