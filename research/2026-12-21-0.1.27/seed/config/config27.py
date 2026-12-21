import os
import socket
import subprocess
import sys
import threading
import time
import urllib.error
import urllib.request
from pathlib import Path


class Probe:
    def __init__(self, work, port, program):
        self.work, self.port, self.program = Path(work).resolve(), int(port), program
        self.listener = socket.socket()
        self.listener.bind(("127.0.0.1", 0))
        self.listener.listen()
        self.address = "127.0.0.1:%d" % self.listener.getsockname()[1]
        self.contacts = 0
        threading.Thread(target=self.count, daemon=True).start()

    def count(self):
        while True:
            connection, _ = self.listener.accept()
            self.contacts += 1
            connection.sendall(b"go\n")
            connection.close()

    def case(self, name, stand_in, config, api):
        folder = self.work / f"{name}-{'api' if api else 'plain'}"
        site, tools = folder / "site", folder / "tools"
        (site / ".cargo").mkdir(parents=True, exist_ok=True)
        (site / "src").mkdir(exist_ok=True)
        tools.mkdir(exist_ok=True)
        (site / "Cargo.toml").write_text('[package]\nname = "probed"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n')
        (site / "index.rs").write_text("pub fn run() -> i32 {\n    7\n}\n")
        (site / "src" / "main.rs").write_text("fn main() {}\n")
        (site / "rust-toolchain.toml").write_text(Path(sys.argv[4]).read_text())
        (site / ".cargo" / "config.toml").write_text(config.replace("@ADDRESS@", self.address))
        real = subprocess.run(["rustup", "which", "cargo"], capture_output=True, text=True, cwd=site).stdout.strip()
        environment = {key: value for key, value in os.environ.items() if not key.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        if stand_in:
            script = tools / "cargo"
            script.write_text(f'#!/bin/sh\nfor word in "$@"; do if [ "$word" = config ]; then {stand_in}; fi; done\nexec "{real}" "$@"\n')
            script.chmod(0o755)
            environment["PATH"] = f"{tools}:{environment['PATH']}"
        environment.update(RUSTERPRET_CACHE=str(self.work / "cache"), RUSTERPRET_TOKEN="probe-token")
        log = folder / "server.txt"
        before = self.contacts
        with open(log, "w") as output:
            server = subprocess.Popen([self.program, "serve", ".", "--port", str(self.port), "--cargo-limit", "3", *(["--api"] if api else [])], cwd=site, stdout=output, stderr=subprocess.STDOUT, env=environment)
        try:
            deadline = time.time() + 120
            while "\nhttp://" not in log.read_text() and server.poll() is None and time.time() < deadline:
                time.sleep(0.05)
            began = time.perf_counter()
            try:
                with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/", timeout=120) as reply:
                    status, body = reply.status, reply.read().decode()
            except urllib.error.HTTPError as error:
                status, body = error.code, error.read().decode(errors="replace")
            took = time.perf_counter() - began
        finally:
            server.terminate()
            server.wait()
        time.sleep(0.3)
        first = body.strip().splitlines()[0][:150] if body.strip() else ""
        text = log.read_text()
        print(f"{name}\t{'--api' if api else 'plain'}\t{status}\t{took:.2f} s\tgate contacts {self.contacts - before}\tready {'(ready' in text}\t{first}", flush=True)

    def run(self):
        named = '[env]\nRUSTERPRET_GATE = "@ADDRESS@"\nRUSTERPRET_GATE_READS = "1"\n'
        forced = '[env]\nRUSTERPRET_GATE = { value = "@ADDRESS@", force = true }\nRUSTERPRET_GATE_READS = { value = "1", force = true }\n'
        warm = self.work / "warm"
        warm.mkdir(parents=True, exist_ok=True)
        (warm / "index.rs").write_text("pub fn run() -> i32 {\n    1\n}\n")
        environment = {key: value for key, value in os.environ.items() if not key.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        environment["RUSTERPRET_CACHE"] = str(self.work / "cache")
        log = self.work / "warm.txt"
        with open(log, "w") as output:
            server = subprocess.Popen([self.program, "serve", ".", "--port", str(self.port)], cwd=warm, stdout=output, stderr=subprocess.STDOUT, env=environment)
        while "\nhttp://" not in log.read_text() and server.poll() is None:
            time.sleep(0.1)
        server.terminate()
        server.wait()
        print("case\tmode\tstatus\ttime\tgate\tdependencies ready\tfirst line of the answer")
        for api in (False, True):
            self.case("control-no-env", None, "", api)
            self.case("named", None, named, api)
            self.case("config-get-fails", "echo 'error: stand-in failure' >&2; exit 101", forced, api)
            self.case("config-get-empty-answer", "exit 0", forced, api)
            self.case("config-get-answers-no-env", "echo '{}'; exit 0", forced, api)
            self.case("config-get-hangs", "sleep 600", forced, api)
            self.case("broken-config-file", None, forced + "this is [ not toml\n", api)


Probe(sys.argv[1], sys.argv[2], sys.argv[3]).run()
