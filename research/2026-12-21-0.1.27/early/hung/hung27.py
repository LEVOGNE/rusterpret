import os
import socket
import statistics
import subprocess
import sys
import threading
import time
import urllib.request
from pathlib import Path


class Gate(threading.Thread):
    def __init__(self):
        super().__init__(daemon=True)
        self.listener = socket.socket()
        self.listener.bind(("127.0.0.1", 0))
        self.listener.listen()
        self.address = "127.0.0.1:%d" % self.listener.getsockname()[1]
        self.held = []

    def run(self):
        while True:
            connection, _ = self.listener.accept()
            line = connection.makefile().readline()
            if line.startswith("answered") and not self.held:
                self.held.append(connection)
            else:
                connection.sendall(b"go\n")
                connection.close()


class Hung:
    PAGE = "pub fn run(x: i32) -> i32 {\n    x * VALUE\n}\n"

    def __init__(self, work, port, rounds, program):
        self.work, self.port, self.rounds, self.program = Path(work).resolve(), int(port), int(rounds), program

    def get(self, path):
        began = time.perf_counter()
        with urllib.request.urlopen(f"http://127.0.0.1:{self.port}{path}", timeout=120) as reply:
            body = reply.read().decode()
            return reply.status, body, (time.perf_counter() - began) * 1000

    def once(self, index):
        gate = Gate()
        gate.start()
        site = self.work / f"site-{index}"
        site.mkdir(parents=True, exist_ok=True)
        (site / "a.rs").write_text(self.PAGE.replace("VALUE", "2"))
        (site / "b.rs").write_text(self.PAGE.replace("VALUE", "3"))
        log = self.work / f"server-{index}.txt"
        environment = {name: value for name, value in os.environ.items() if not name.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        environment.update(RUSTERPRET_CACHE=str(self.work / "cache"), RUSTERPRET_GATE=gate.address, RUSTERPRET_GATE_ANSWERS="1")
        with open(log, "w") as output:
            server = subprocess.Popen([self.program, "serve", ".", "--port", str(self.port)], cwd=site, stdout=output, stderr=subprocess.STDOUT, env=environment)
        try:
            while "\nhttp://" not in log.read_text() and server.poll() is None:
                time.sleep(0.05)
            first = self.get("/a?x=5")
            gate.held and None
            second = self.get("/b?x=5")
            third = self.get("/a?x=5")
            named = "did not finish the teardown" in log.read_text()
            return first, second, third, named
        finally:
            server.terminate()
            server.wait()
            for connection in gate.held:
                connection.close()

    def run(self):
        print("run\tfirst a ms\tnext page b ms\tb status\tb body\tthen a ms\tlog names the teardown\tload", flush=True)
        times = []
        for index in range(self.rounds):
            first, second, third, named = self.once(index)
            times.append(second[2])
            load = Path("/proc/loadavg").read_text().split()[0]
            print(f"{index + 1}\t{first[2]:.1f}\t{second[2]:.1f}\t{second[0]}\t{second[1]}\t{third[2]:.1f}\t{named}\t{load}", flush=True)
        times.sort()
        print(f"next page after a hanging teardown: median {statistics.median(times):.1f} ms, lowest {times[0]:.1f}, highest {times[-1]:.1f}, {len(times)} runs")


Hung(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]).run()
