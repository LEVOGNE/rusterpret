import os
import shutil
import socket
import statistics
import subprocess
import sys
import time
from pathlib import Path


class Site:
    def __init__(self, folder):
        self.folder = Path(folder)

    def build(self):
        if self.folder.exists():
            shutil.rmtree(self.folder)
        big = self.folder / "big"
        big.mkdir(parents=True)
        (self.folder / "index.rs").write_text("pub fn run() -> i32 {\n    6 * 7\n}\n")
        (self.folder / "style.css").write_text("body { margin: 0 }\n")
        (self.folder / "deep/er/still").mkdir(parents=True)
        (self.folder / "deep/er/still/page.rs").write_text("pub fn run() -> i32 {\n    5\n}\n")
        for index in range(1000):
            (big / f"file{index:04}.txt").write_text("x\n")
        (big / "page.rs").write_text("pub fn run() -> i32 {\n    9\n}\n")
        root = Path(os.environ["ROOT"]) / "examples/ablage"
        for name in ("vorgaenge.rs", "speicher.rs"):
            (self.folder / name).write_text((root / name).read_text())
        os.symlink("style.css", self.folder / "linked.css")
        os.symlink("big", self.folder / "via")


class Server:
    def __init__(self, binary, folder, port, cache, log):
        self.port = port
        self.output = open(log, "w")
        environment = dict(os.environ, RUSTERPRET_CACHE=str(cache))
        self.process = subprocess.Popen(
            ["env", "--default-signal=INT", binary, "serve", str(folder), "--port", str(port)],
            stdout=self.output, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, env=environment)
        deadline = time.time() + 300
        while f"127.0.0.1:{port}/" not in Path(log).read_text():
            if self.process.poll() is not None or time.time() > deadline:
                raise SystemExit(Path(log).read_text()[-2000:])
            time.sleep(0.2)

    def ask(self, path):
        began = time.perf_counter()
        with socket.create_connection(("127.0.0.1", self.port)) as connection:
            connection.sendall(f"GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n".encode())
            data = b""
            while chunk := connection.recv(65536):
                data += chunk
        taken = (time.perf_counter() - began) * 1000.0
        return taken, data.split(b" ", 2)[1].decode(), data.split(b"\r\n\r\n", 1)[1]

    def stop(self):
        self.process.send_signal(2)
        self.process.wait(30)
        self.output.close()


class Cost:
    ADDRESSES = ["/", "/style.css", "/linked.css", "/deep/er/still/page", "/big/page", "/via/page", "/vorgaenge"]

    def __init__(self, older, newer, folder, ports, cache, out, rounds):
        self.binaries = {"0.1.7": older, "candidate": newer}
        self.folder, self.ports, self.cache, self.out, self.rounds = folder, ports, cache, Path(out), rounds

    def run(self):
        Site(self.folder).build()
        servers = {label: Server(binary, self.folder, port, self.cache, self.out.with_suffix(f".{label}.log"))
                   for (label, binary), port in zip(self.binaries.items(), self.ports)}
        samples = {(label, address): [] for label in servers for address in self.ADDRESSES}
        try:
            for label, server in servers.items():
                for address in self.ADDRESSES:
                    _, status, body = server.ask(address)
                    print(f"{label} {address} {status} {body[:20]!r}")
                    for _ in range(50):
                        server.ask(address)
            with self.out.with_suffix(".raw.tsv").open("w") as raw:
                raw.write("round\tprogram\taddress\tms\tstatus\n")
                for round_number in range(self.rounds):
                    for address in self.ADDRESSES:
                        order = list(servers.items())
                        if round_number % 2:
                            order.reverse()
                        for label, server in order:
                            taken, status, _ = server.ask(address)
                            samples[(label, address)].append(taken)
                            raw.write(f"{round_number}\t{label}\t{address}\t{taken:.4f}\t{status}\n")
        finally:
            for server in servers.values():
                server.stop()
        lines = [f"rounds {self.rounds}, each a new connection, the two programs in turn, load before {self.load_before}",
                 "| address | program | median ms | p95 ms |", "| --- | --- | ---: | ---: |"]
        for address in self.ADDRESSES:
            for label in servers:
                ordered = sorted(samples[(label, address)])
                p95 = ordered[round((len(ordered) - 1) * 0.95)]
                lines.append(f"| {address} | {label} | {statistics.median(ordered):.4f} | {p95:.4f} |")
        lines.append(f"load after {os.getloadavg()[0]:.2f}")
        text = "\n".join(lines) + "\n"
        self.out.write_text(text)
        print(text)


class Main:
    @staticmethod
    def run():
        older, newer, folder, first, cache, out, rounds = sys.argv[1:8]
        cost = Cost(older, newer, folder, (int(first), int(first) + 1), cache, out, int(rounds))
        cost.load_before = f"{os.getloadavg()[0]:.2f}"
        cost.run()


Main.run()
