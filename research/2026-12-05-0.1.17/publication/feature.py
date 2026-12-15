import json
import os
import shutil
import subprocess
import sys
import time
import urllib.request
from pathlib import Path


class Check:
    PORT = 21117

    def __init__(self, binary, clone, work, cache):
        self.binary, self.clone, self.work, self.cache = binary, Path(clone), Path(work), cache
        self.project = self.work / "project"
        self.origin = self.clone / "research/2026-12-05-local-library/project"

    def environment(self):
        return dict(os.environ, RUSTERPRET_CACHE=self.cache)

    def lay(self):
        if self.work.exists():
            shutil.rmtree(self.work)
        shutil.copytree(self.origin, self.project)

    def edit(self, old, new):
        path = self.project / "mylib/src/lib.rs"
        text = path.read_text()
        assert old in text
        path.write_text(text.replace(old, new))

    def serve(self):
        print("=== the installed command: serve in a copy of research/2026-12-05-local-library/project")
        log = self.work / "serve.log"
        with open(log, "w") as handle:
            process = subprocess.Popen([self.binary, "serve", "--port", str(self.PORT)], cwd=self.project, env=self.environment(), stdout=handle, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL)
        try:
            ending = time.time() + 120
            while time.time() < ending and "http://" not in log.read_text() and process.poll() is None:
                time.sleep(0.05)
            print(log.read_text().strip().replace(str(self.work), "<work>"))
            ask = lambda: urllib.request.urlopen(f"http://127.0.0.1:{self.PORT}/", timeout=60).read().decode()
            print(f"GET /: {ask()}")
            self.edit("self.start + 1", "self.start + 2")
            print(f"GET / after self.start + 1 became self.start + 2 in mylib/src/lib.rs: {ask()}")
            same = (self.project / "index.rs").read_bytes() == (self.origin / "index.rs").read_bytes()
            print(f"the page is unchanged: {same}")
        finally:
            process.kill()
            process.wait()
        native = lambda: subprocess.run(["cargo", "run", "--offline", "-q", "--target-dir", str(self.work / "native")], cwd=self.project, capture_output=True, text=True).stdout.strip()
        print(f"cargo run with self.start + 2: {native()}")
        self.edit("self.start + 2", "self.start + 1")
        print(f"cargo run with self.start + 1: {native()}")

    def mcp(self):
        print("=== the installed command: mcp . --port=0 in the project, the command line of the entry, over standard input")
        process = subprocess.Popen([self.binary, "mcp", ".", "--port=0"], cwd=self.project, env=self.environment(), stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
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
            return ask("tools/call", {"name": name, "arguments": arguments})["result"]["structuredContent"]

        try:
            started = ask("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "publication", "version": "1"}})
            print(f"server: {started['result']['serverInfo']}")
            process.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n")
            process.stdin.flush()
            about = tool("about", {})
            port = about["address"].rsplit(":", 1)[1].strip("/")
            print(f"about: serving {about['serving'].replace(str(self.work), '<work>')}, a port the system picked: {port != '0'}")
            first = tool("run", {"page": "/"})
            print(f"run /: {first['status']} {first['body']}")
            source = (self.project / "mylib/src/lib.rs").read_text().replace("self.start + 1", "self.start + 2")
            written = tool("write", {"file": "mylib/src/lib.rs", "content": source})
            print(f"write mylib/src/lib.rs: created {written.get('created')}")
            second = tool("run", {"page": "/"})
            print(f"run / after the write: {second['status']} {second['body']}")
            described = tool("describe", {"page": "/"})["dependencies"]
            print(f"describe: state {described['state']}, libraries {[(l['name'], l['path']) for l in described['libraries']]}")
            print(f"GET at the address of about: {urllib.request.urlopen(about['address'], timeout=60).read().decode()}")
        finally:
            process.stdin.close()
            print(f"exit {process.wait(timeout=30)}")
        refused = subprocess.run([self.binary, "serve", str(self.project), "--api=true"], capture_output=True, text=True, env=self.environment())
        print(f"serve <project> --api=true: exit {refused.returncode}, {refused.stderr.splitlines()[0][:38]}")

    def refusal(self):
        print("=== the installed command: a page with a function in .init_array")
        site = self.work / "site"
        site.mkdir()
        (site / "index.rs").write_text('extern "C" fn start() {}\n\n#[used]\n#[unsafe(link_section = ".init_array")]\nstatic START: extern "C" fn() = start;\n\npub fn run() -> i32 {\n    1\n}\n')
        log = self.work / "site.log"
        with open(log, "w") as handle:
            process = subprocess.Popen([self.binary, "serve", str(site), "--port", str(self.PORT)], env=self.environment(), stdout=handle, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL)
        try:
            ending = time.time() + 120
            while time.time() < ending and "http://" not in log.read_text() and process.poll() is None:
                time.sleep(0.05)
            try:
                urllib.request.urlopen(f"http://127.0.0.1:{self.PORT}/", timeout=60)
                print("GET /: 200")
            except urllib.error.HTTPError as error:
                body = error.read().decode()
                found = [line.strip() for line in body.splitlines() if "loader" in line]
                print(f"GET /: {error.code} {error.headers.get('X-Rusterpret-Error')}: {found[0] if found else body[:200]}")
        finally:
            process.kill()
            process.wait()

    def run(self):
        self.lay()
        self.serve()
        self.mcp()
        self.refusal()


Check(*sys.argv[1:5]).run()
