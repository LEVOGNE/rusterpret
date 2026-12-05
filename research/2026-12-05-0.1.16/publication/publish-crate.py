import json
import os
import shutil
import subprocess
import sys
import time
import urllib.request
from pathlib import Path


class Check:
    PORT = 24812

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
            print(f"describe: diagnostics {json.dumps(described.get('diagnostics'))}")
        finally:
            process.stdin.close()
            process.wait(timeout=30)

    def warning(self, binary):
        print(f"=== {binary} serve --api, a page with an unused variable")
        site = self.work / f"warn-{Path(binary).parent.parent.name}"
        site.mkdir(parents=True)
        (site / "warn.rs").write_text("pub fn run(x: i32) -> i32 {\n    let unused = 5;\n    x * 2\n}\n")
        log = self.work / f"{site.name}.log"
        environment = dict(os.environ, RUSTERPRET_CACHE=self.cache, RUSTERPRET_TOKEN="my-secret")
        with open(log, "w") as handle:
            process = subprocess.Popen([binary, "serve", str(site), "--api", "--port", str(self.PORT)], env=environment, stdout=handle, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL)
        try:
            ending = time.time() + 120
            while time.time() < ending and "http://" not in log.read_text() and process.poll() is None:
                time.sleep(0.05)
            print(log.read_text().strip().splitlines()[0])
            request = urllib.request.Request(f"http://127.0.0.1:{self.PORT}/.rusterpret/api/run", data=json.dumps({"page": "/warn", "arguments": {"x": 21}}).encode(), method="POST")
            request.add_header("Authorization", "Bearer my-secret")
            request.add_header("Content-Type", "application/json")
            answer = json.loads(urllib.request.urlopen(request, timeout=60).read())
            print(f"run /warn: status {answer['status']}, body {answer['body']!r}")
            notices = answer.get("diagnostics")
            if notices is None:
                print("run /warn: no field diagnostics")
            else:
                for item in notices["items"]:
                    print(f"run /warn: {item['level']} {item['code']} at {item['file']}:{item['line']}:{item['column']}: {item['message']}")
                print(f"run /warn: version {notices['version']}, truncated {notices['truncated']}, omitted {notices['omitted']}")
            plain = urllib.request.urlopen(f"http://127.0.0.1:{self.PORT}/warn?x=21", timeout=60).read().decode()
            print(f"GET /warn?x=21: {plain!r}")
        finally:
            process.kill()
            process.wait()

    def run(self, older):
        self.lay()
        self.serve()
        self.mcp()
        self.warning(self.binary)
        self.warning(older)


Check(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]).run(sys.argv[5])
