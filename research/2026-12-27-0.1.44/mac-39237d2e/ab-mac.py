"""Adaptation of one-function/ab.py: local fixture, assigned port, raw fib timings."""
import argparse
import csv
import http.client
import json
import os
import shutil
import signal
import socket
import statistics
import subprocess
import time
from pathlib import Path

BASE = Path(os.environ["TMPDIR"]).resolve() / "mac44"
RAW = BASE / "raw"
NAMES = ["control", "small-before-machine", "large-before-workers", "small-before-cli", "large-at-the-end"]
KINDS = ["normal", "loops32", "loops64"]
ENV = {key: value for key, value in os.environ.items() if not key.startswith(("CARGO", "RUST", "DYLD"))}
ENV.update(CARGO_HOME=str(BASE/"cache-http"), RUSTUP_TOOLCHAIN="nightly-2026-11-14")

def free(port):
    with socket.socket() as test:
        test.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        test.bind(("127.0.0.1", port))

class Arm:
    def __init__(self, label, binary, page, port, logdir):
        self.label, self.binary, self.page, self.port, self.logdir = label,binary,page,port,logdir

    def asked(self):
        connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=120)
        began = time.perf_counter()
        try:
            connection.request("GET", "/?x=27")
            reply = connection.getresponse()
            body = reply.read()
            return reply.status, body, (time.perf_counter()-began)*1000
        finally:
            connection.close()

    def run(self, warmups, requests, record):
        address = f"http://127.0.0.1:{self.port}/"
        log = self.logdir / f"{self.label}-server.log"
        free(self.port)
        with log.open("ab", buffering=0) as out:
            offset = log.stat().st_size
            server = subprocess.Popen(
                [str(self.binary), "serve", str(self.page), "--port", str(self.port)],
                env=dict(ENV, RUSTERPRET_CACHE=str(BASE/"http-caches"/self.label)),
                stdout=out, stderr=out, start_new_session=True)
            try:
                deadline = time.monotonic() + 150
                while True:
                    with log.open("rb") as output:
                        output.seek(offset)
                        if address.encode() in output.read():
                            break
                    if server.poll() is not None or time.monotonic() >= deadline:
                        raise RuntimeError(f"{self.label}: startup exit={server.poll()} timeout={time.monotonic() >= deadline}")
                    time.sleep(.025)
                for n in range(-warmups+1, requests+1):
                    status, body, milliseconds = self.asked()
                    record(n, status, body.decode(errors="replace").strip(), milliseconds)
                    if status != 200 or body.strip() != b"196418":
                        raise RuntimeError(f"{self.label}: invalid HTTP status/result {status} {body[:160]!r}")
            finally:
                try:
                    os.killpg(server.pid, signal.SIGTERM)
                except ProcessLookupError:
                    pass
                try:
                    server.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    os.killpg(server.pid, signal.SIGKILL)
                    server.wait()
        time.sleep(.3)

def aggregate_cpu():
    lines = subprocess.check_output(["ps", "-axo", "pgid=,pcpu="], text=True)
    values = [float(cpu) for pgid, cpu in (line.split() for line in lines.splitlines())
              if int(pgid) != os.getpgrp()]
    return round(sum(values), 1), sum(value >= 10 for value in values)

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("task", choices=["product", "benchmark", "smoke"])
    args = parser.parse_args()
    fixture = BASE/"m16-source/tests/programs/fib.rs"
    if args.task == "product":
        root = RAW/"A"
        arms = [(label, BASE/path) for label, path in {
            "build": "target-A/release/rusterpret",
            "locked": "install-locked/bin/rusterpret",
            "unlocked": "install-unlocked/bin/rusterpret"}.items()]
        port = 25561
    else:
        root = RAW/"m16"
        arms = [(f"{kind}-{name}", BASE/"roots"/f"{kind}-{name}"/"bin/rusterpret")
                for name in NAMES for kind in KINDS]
        port = 25560
    if args.task == "smoke":
        arms = arms[:1]
    work = BASE/"sites"
    with (root/f"{args.task}-http.csv").open("w") as data, (root/f"{args.task}-load.csv").open("w") as load:
        samples = csv.writer(data)
        samples.writerow(["direction","round","order","binary","request","http","body","ms"])
        pressure = csv.writer(load)
        pressure.writerow(["direction","round","time_utc","load1","load5","load15","other_pcpu_sum","other_pcpu_ge10"])
        orders = {"forward": arms, "reverse": list(reversed(arms))} if args.task == "benchmark" else {"check": arms}
        count = 15 if args.task == "benchmark" else 1
        for direction, ordered in orders.items():
            for n in range(1,count+1):
                pressure.writerow([direction,n,time.strftime("%FT%TZ", time.gmtime()),*os.getloadavg(),*aggregate_cpu()])
                load.flush()
                for order,(label,binary) in enumerate(ordered, 1):
                    page = work/label/"fib.rs"
                    page.parent.mkdir(parents=True, exist_ok=True)
                    if not page.exists():
                        shutil.copyfile(fixture, page)
                    if args.task == "product":
                        print(label, binary.stat().st_size, subprocess.check_output([binary,"--version"], text=True).strip(), flush=True)
                    arm = Arm(label, binary, page, port, root)
                    def record(index, status, body, elapsed):
                        samples.writerow([direction,n,order,label,index,status,body,f"{elapsed:.6f}"])
                        data.flush()
                    arm.run(3 if args.task == "benchmark" else 0,30 if args.task == "benchmark" else 1,record)
                print(direction,n,"finished",flush=True)
        pressure.writerow(["end",0,time.strftime("%FT%TZ", time.gmtime()),*os.getloadavg(),*aggregate_cpu()])
        free(port)

if __name__ == "__main__":
    main()
