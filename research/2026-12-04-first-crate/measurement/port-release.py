import os
import socket
import sys
import time
from pathlib import Path

sys.dont_write_bytecode = True
CHECKOUT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(CHECKOUT))
import measure


class Release:
    def __init__(self, port, project, home):
        self.port = port
        self.project = project
        self.home = home

    def bound(self):
        probe = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        probe.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        try:
            probe.bind(("127.0.0.1", self.port))
            return False
        except OSError:
            return True
        finally:
            probe.close()

    def listening(self):
        found = set()
        for line in Path("/proc/net/tcp").read_text().splitlines()[1:]:
            fields = line.split()
            if fields[1].endswith(f":{self.port:04X}") and fields[3] == "0A":
                found.add(fields[9])
        return found

    def holders(self, inodes):
        held = []
        for entry in Path("/proc").iterdir():
            if not entry.name.isdigit():
                continue
            try:
                for descriptor in (entry / "fd").iterdir():
                    target = os.readlink(descriptor)
                    if target.startswith("socket:[") and target[8:-1] in inodes:
                        held.append(entry.name)
            except OSError:
                continue
        return held

    def run(self, rounds):
        environment = dict(os.environ, CARGO_HOME=str(self.home))
        print(f"{rounds} starts of {measure.Measurement.NEWER} on {self.project} at port {self.port}, each killed and waited for right after it printed its address")
        bound = 0
        for index in range(1, rounds + 1):
            server = measure.Server(measure.Measurement.NEWER, self.project, self.port, measure.Measurement.CACHE, environment)
            pid = server.process.pid
            server.close()
            if not self.bound():
                continue
            bound += 1
            inodes = self.listening()
            holders = self.holders(inodes)
            begun = time.perf_counter()
            while self.bound():
                time.sleep(0.0005)
            print(f"start {index}: the port was still bound after the kill of {pid} and its wait; listening sockets {sorted(inodes)}, held by processes {holders}; free after {(time.perf_counter() - begun) * 1000:.1f} ms more")
        print(f"{bound} of {rounds} starts left the port bound after the wait")


Release(int(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])).run(int(sys.argv[4]))
