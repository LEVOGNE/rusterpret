import json
import os
import shutil
import subprocess
import sys
import time
import urllib.request
from pathlib import Path


class Check:
    PORT = 20012

    def __init__(self, binary, clone, work, cache):
        self.binary = binary
        self.clone = Path(clone)
        self.work = Path(work)
        self.cache = cache
        self.project = self.work / "project"
        self.home = self.work / "cargo-home"

    def lay(self):
        if self.work.exists():
            shutil.rmtree(self.work)
        shutil.copytree(self.clone / "research/2026-12-04-first-crate/project", self.project)
        self.home.mkdir(parents=True)
        (self.home / "config.toml").write_text(
            f'[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "{self.clone / "tests/crates"}"\n'
        )
        (self.project / "index.rs").write_text((self.clone / "research/2026-12-04-first-crate/project/index.rs").read_text())

    def environment(self):
        return dict(os.environ, CARGO_HOME=str(self.home), RUSTERPRET_CACHE=self.cache)

    def serve(self):
        print(f"=== {self.binary} serve in the project")
        log = self.work / "serve.log"
        with open(log, "w") as handle:
            process = subprocess.Popen([self.binary, "serve", "--port", str(self.PORT)], cwd=self.project, env=self.environment(), stdout=handle, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL)
        try:
            ending = time.time() + 120
            while time.time() < ending and "http://" not in log.read_text() and process.poll() is None:
                time.sleep(0.05)
            print(log.read_text().strip())
            ask = lambda: urllib.request.urlopen(f"http://127.0.0.1:{self.PORT}/", timeout=60).read().decode()
            print(f"GET /: {ask()}")
            shutil.copyfile(self.project / "index-two.rs", self.project / "index.rs")
            print(f"GET / after index-two.rs was copied over index.rs: {ask()}")
        finally:
            process.kill()
            process.wait()

    def mcp(self):
        print(f"=== {self.binary} mcp on the project, over standard input")
        shutil.copyfile(self.clone / "research/2026-12-04-first-crate/project/index.rs", self.project / "index.rs")
        process = subprocess.Popen([self.binary, "mcp", str(self.project)], env=self.environment(), stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        serial = [0]

        def ask(method, params):
            serial[0] += 1
            process.stdin.write(json.dumps({"jsonrpc": "2.0", "id": serial[0], "method": method, "params": params}) + "\n")
            process.stdin.flush()
            while True:
                answer = json.loads(process.stdout.readline())
                if answer.get("id") == serial[0]:
                    return answer

        def tool(name, arguments):
            answer = ask("tools/call", {"name": name, "arguments": arguments})
            return "".join(part.get("text", "") for part in answer["result"]["content"])

        try:
            ask("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "publication", "version": "1"}})
            process.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n")
            process.stdin.flush()
            first = json.loads(tool("run", {"page": "/"}))
            print(f"run /: {first['status']} {first['body']}")
            written = tool("write", {"file": "index.rs", "content": (self.project / "index-two.rs").read_text()})
            print(f"write index.rs: {written}")
            second = json.loads(tool("run", {"page": "/"}))
            print(f"run / after the write: {second['status']} {second['body']}")
            described = json.loads(tool("describe", {"page": "/"}))
            print(f"describe: dependencies {json.dumps(described.get('dependencies'))}")
        finally:
            process.stdin.close()
            process.wait(timeout=30)

    def run(self):
        self.lay()
        self.serve()
        self.mcp()


Check(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]).run()
