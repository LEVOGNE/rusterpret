import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path


class Probe:
    FIELDS = ("analysis_memory_mib", "analysis_memory_enforced")

    def __init__(self, work, programs):
        self.work = Path(work)
        self.programs = programs
        self.site = self.work / "feature-site"
        self.site.mkdir(parents=True, exist_ok=True)
        (self.site / "index.rs").write_text("pub fn run(x: i32) -> i32 {\n    x * 2\n}\n")

    def environment(self, program):
        version = subprocess.run([program, "--version"], capture_output=True, text=True).stdout.split()[-1]
        return dict(os.environ, RUSTERPRET_CACHE=str(self.work / f"feature-cache-{version}"), RUSTERPRET_TOKEN="tok")

    def about(self, program, options):
        child = subprocess.Popen([program, "mcp", str(self.site), "--port", "0", "--api", *options],
                                 stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                 text=True, env=self.environment(program))
        asked = [
            {"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {
                "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "probe", "version": "1"}}},
            {"jsonrpc": "2.0", "method": "notifications/initialized"},
            {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "about", "arguments": {}}},
        ]
        for message in asked:
            child.stdin.write(json.dumps(message) + "\n")
            child.stdin.flush()
        answer = ""
        deadline = time.time() + 120
        while time.time() < deadline:
            line = child.stdout.readline()
            if not line:
                break
            if '"id":1' in line.replace(" ", ""):
                answer = line
                break
        child.stdin.close()
        try:
            child.wait(timeout=30)
        except subprocess.TimeoutExpired:
            child.kill()
        plain = answer.replace("\\\"", "\"")
        found = []
        for field in self.FIELDS:
            match = re.search(rf'"{field}":\s*([a-z0-9]+)', plain)
            found.append(f"{field} {match.group(1) if match else 'absent'}")
        return ", ".join(found) if answer else f"no answer: {child.stderr.read()[:300]}"

    def start(self, program, port):
        log = self.work / "feature-start.log"
        with log.open("w") as out:
            child = subprocess.Popen([program, "serve", str(self.site), "--port", str(port), "--analysis-memory", "4096"],
                                     stdout=out, stderr=subprocess.STDOUT, env=self.environment(program))
        deadline = time.time() + 120
        while time.time() < deadline and "http://" not in log.read_text() and child.poll() is None:
            time.sleep(0.05)
        page = subprocess.run(["curl", "-sS", "-m", "60", "-w", " [%{http_code}]", f"http://127.0.0.1:{port}/?x=21"],
                              capture_output=True, text=True).stdout
        child.terminate()
        child.wait()
        lines = [line for line in log.read_text().splitlines() if "analysis process" in line]
        return f"{lines[0] if lines else 'no line about an analysis process'} | page: {page}"

    def all(self):
        for program in self.programs:
            version = subprocess.run([program, "--version"], capture_output=True, text=True).stdout.strip()
            print(f"== {version}")
            print(f"about with --analysis-memory 2048: {self.about(program, ['--analysis-memory', '2048'])}")
            print(f"about without the option: {self.about(program, [])}")
            print(f"serve --analysis-memory 4096: {self.start(program, 29733)}")


Probe(sys.argv[1], sys.argv[2:]).all()
