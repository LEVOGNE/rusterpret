import json
import os
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request

FIXED = """pub fn run() -> String {
    let total: i32 = 6 * 7;
    format!("<h1>Rusterpret</h1><p>Total: {total}</p>")
}
"""


class Installed:
    def __init__(self, program, cache):
        self.program = program
        self.cache = cache
        self.site = tempfile.mkdtemp(prefix="installed-site-")
        self.log = open(os.path.join(self.site + "-server.log"), "w+")
        self.number = 0
        self.started = time.monotonic()
        self.process = subprocess.Popen(
            [program, "mcp", ".", "--port", "0"],
            cwd=self.site,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=self.log,
            env=dict(os.environ, RUSTERPRET_CACHE=cache),
            text=True,
        )

    def ask(self, method, params=None):
        self.number += 1
        message = {"jsonrpc": "2.0", "id": self.number, "method": method}
        if params is not None:
            message["params"] = params
        self.process.stdin.write(json.dumps(message) + "\n")
        self.process.stdin.flush()
        return json.loads(self.process.stdout.readline())

    def call(self, name, arguments):
        return self.ask("tools/call", {"name": name, "arguments": arguments})["result"]["structuredContent"]

    def fetch(self, address, host):
        request = urllib.request.Request(f"http://{address}/")
        request.add_header("Host", host)
        try:
            with urllib.request.urlopen(request, timeout=60) as answer:
                return answer.status, answer.read().decode()
        except urllib.error.HTTPError as answer:
            return answer.code, answer.read().decode()

    def run(self):
        try:
            hello = self.ask("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "installed", "version": "1"}})
            print("initialize answered after %.2f s: %s %s" % (time.monotonic() - self.started, hello["result"]["serverInfo"]["name"], hello["result"]["serverInfo"]["version"]))
            tools = self.ask("tools/list")["result"]["tools"]
            print("tools:", ", ".join("%s(%s)" % (tool["name"], "reads" if tool["annotations"]["readOnlyHint"] else "changes") for tool in tools))
            address = self.call("about", {})["address"].removeprefix("http://").rstrip("/")
            print("about.address:", address)
            self.call("write", {"file": "index.rs", "content": FIXED.replace("6 * 7", '"42"')})
            first = self.call("get", {"address": "/"})
            body = first["body"]
            print("get / after the broken write:", first["status"], [part for part in ("error[E0308]: mismatched types", "index.rs:2:22", "expected `i32`, found `&str`") if part in body])
            print("browser request:", self.fetch(address, address)[0])
            self.call("write", {"file": "index.rs", "content": FIXED})
            second = self.call("get", {"address": "/"})
            print("get / after the corrected write:", second["status"], second["body"])
            print("browser request:", self.fetch(address, address))
            status, body = self.fetch(address, "rebound.example")
            print("Host rebound.example:", status, body[:120])
        finally:
            self.process.kill()
            self.process.wait()
            print("server log:", self.log.name)


if __name__ == "__main__":
    Installed(sys.argv[1], sys.argv[2]).run()
