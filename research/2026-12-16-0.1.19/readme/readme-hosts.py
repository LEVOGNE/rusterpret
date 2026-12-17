import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
from pathlib import Path


class Stdio:
    def __init__(self, binary, site, cache, options):
        environment = dict(os.environ, RUSTERPRET_CACHE=cache)
        self.process = subprocess.Popen(
            [binary, "mcp", site, *options],
            env=environment,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
        )
        self.serial = 0

    def ask(self, method, params):
        self.serial += 1
        self.process.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.serial, "method": method, "params": params}) + "\n")
        self.process.stdin.flush()
        while True:
            line = self.process.stdout.readline()
            if not line:
                raise SystemExit(f"the server ended before it answered {method}")
            answer = json.loads(line)
            if answer.get("id") == self.serial:
                return answer

    def tell(self, method):
        self.process.stdin.write(json.dumps({"jsonrpc": "2.0", "method": method}) + "\n")
        self.process.stdin.flush()

    def start(self):
        answer = self.ask("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "readme", "version": "1"}})
        self.tell("notifications/initialized")
        return answer

    def tool(self, name, arguments):
        return self.ask("tools/call", {"name": name, "arguments": arguments})

    def close(self):
        self.process.stdin.close()
        try:
            self.process.wait(timeout=10)
        except subprocess.TimeoutExpired:
            self.process.kill()
            self.process.wait()


class Http:
    @staticmethod
    def get(port, path, host):
        request = urllib.request.Request(f"http://127.0.0.1:{port}{path}", headers={"Host": host})
        try:
            with urllib.request.urlopen(request, timeout=30) as reply:
                return reply.status, reply.read().decode(errors="replace")
        except urllib.error.HTTPError as error:
            return error.code, error.read().decode(errors="replace")


class Check:
    def __init__(self, binary, tree, port, cache):
        self.binary = binary
        self.tree = Path(tree)
        self.port = port
        self.cache = cache
        self.work = Path(tempfile.mkdtemp(prefix="readme-hosts-", dir=os.environ.get("TMPDIR")))
        self.site = self.work / "site"
        shutil.copytree(self.tree / "examples/site", self.site)

    def text(self, answer):
        return "".join(part.get("text", "") for part in answer.get("result", {}).get("content", []))

    def stdio(self, label, options, hosts):
        print(f"=== {label}: rusterpret mcp <copy of examples/site> {' '.join(options)}")
        pipe = Stdio(self.binary, str(self.site), self.cache, options)
        try:
            pipe.start()
            about = self.text(pipe.tool("about", {}))
            found = re.search(r"http://127\.0\.0\.1:(\d+)/", about)
            port = found.group(1) if found else None
            print(f"about names the port {port}")
            listed = pipe.ask("tools/list", {})
            hints = {tool["name"]: tool.get("annotations", {}).get("readOnlyHint") for tool in listed["result"]["tools"]}
            print(f"readOnlyHint of run, get and evaluate: {hints.get('run')}, {hints.get('get')}, {hints.get('evaluate')}")
            for host in hosts:
                shown = host.replace("<port>", str(port))
                status, body = Http.get(port, "/double?x=21", shown)
                print(f"GET /double?x=21 with Host: {shown} -> {status} {body.strip()[:60]}")
        finally:
            pipe.close()

    def serve(self, label, options, hosts):
        print(f"=== {label}: rusterpret serve <copy of examples/site> {' '.join(options)}")
        environment = dict(os.environ, RUSTERPRET_CACHE=self.cache, RUSTERPRET_TOKEN="my-secret")
        log = self.work / "serve.log"
        with open(log, "w") as handle:
            process = subprocess.Popen([self.binary, "serve", str(self.site), "--port", str(self.port), *options], env=environment, stdout=handle, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL)
        try:
            ending = time.time() + 60
            while time.time() < ending and "http://" not in log.read_text() and process.poll() is None:
                time.sleep(0.05)
            if process.poll() is not None:
                print(f"ended with exit {process.returncode}: {log.read_text().strip()[:200]}")
                return
            for host in hosts:
                shown = host.replace("<port>", str(self.port))
                status, body = Http.get(self.port, "/about.html", shown)
                print(f"GET /about.html with Host: {shown} -> {status}")
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()

    def run(self):
        self.stdio("mcp --port 0", ["--port", "0"], ["127.0.0.1:<port>", "localhost:<port>", "rebound.example"])
        self.stdio("mcp --port with --host", ["--port", str(self.port), "--host", "rebound.example"], ["rebound.example", "other.example"])
        self.serve("serve --api", ["--api"], ["rebound.example", "127.0.0.1:<port>"])
        self.serve("serve without --api", [], ["rebound.example", "anything.example"])
        print("=== serve --host without --api")
        done = subprocess.run([self.binary, "serve", str(self.site), "--port", str(self.port), "--host", "rebound.example"], capture_output=True, text=True, env=dict(os.environ, RUSTERPRET_CACHE=self.cache), timeout=60)
        print(f"exit {done.returncode}: {done.stderr.strip().splitlines()[0][:80] if done.stderr.strip() else ''}")
        shutil.rmtree(self.work)


Check(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]).run()
