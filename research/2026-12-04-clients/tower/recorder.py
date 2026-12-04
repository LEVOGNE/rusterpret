import json
import os
import subprocess
import sys
import threading
import time
import urllib.error
import urllib.request


class Journal:
    def __init__(self, folder):
        self.folder = folder
        self.lock = threading.Lock()
        self.summary = open(os.path.join(folder, "transport.ndjson"), "a", encoding="utf-8")
        self.raw = open(os.path.join(folder, "raw.ndjson"), "a", encoding="utf-8")

    def note(self, entry):
        with self.lock:
            self.summary.write(json.dumps({"time": time.time(), **entry}, ensure_ascii=False) + "\n")
            self.summary.flush()

    def keep(self, direction, line):
        with self.lock:
            self.raw.write(json.dumps({"time": time.time(), "direction": direction, "line": line}, ensure_ascii=False) + "\n")
            self.raw.flush()


class Observer:
    NAMES = {500: "http-error", 200: "http-fixed"}

    def __init__(self, folder, port):
        self.folder = folder
        self.port = port
        self.seen = set()

    def wanted(self, status):
        return status in self.NAMES and status not in self.seen

    def look(self, address, status):
        url = "http://127.0.0.1:%s%s" % (self.port, address)
        try:
            with urllib.request.urlopen(url, timeout=30) as answer:
                found = {"url": url, "http": answer.status, "body": answer.read().decode("utf-8", "replace")}
        except urllib.error.HTTPError as answer:
            found = {"url": url, "http": answer.code, "body": answer.read().decode("utf-8", "replace")}
        with open(os.path.join(self.folder, self.NAMES[status] + ".json"), "w", encoding="utf-8") as out:
            json.dump(found, out, ensure_ascii=False, indent=2)
            out.write("\n")
        self.seen.add(status)
        return found["http"]


class Recorder:
    def __init__(self, settings, arguments):
        self.settings = settings
        self.arguments = arguments
        self.folder = settings["out"]
        self.journal = Journal(self.folder)
        self.methods = {}
        self.calls = {}
        self.guard = threading.Lock()
        self.gate = threading.Lock()
        self.observer = Observer(self.folder, self.port())

    def port(self):
        return self.arguments[self.arguments.index("--port") + 1]

    def start(self):
        environment = dict(os.environ)
        environment["RUSTERPRET_CACHE"] = self.settings["cache"]
        log = open(os.path.join(self.folder, "server.stderr.raw"), "ab")
        self.engine = subprocess.Popen(
            [self.settings["engine"], *self.arguments],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=log,
            env=environment,
        )

    def run(self):
        self.start()
        threading.Thread(target=self.inbound, daemon=True).start()
        self.outbound()
        code = self.engine.wait()
        with open(os.path.join(self.folder, "engine-exit.txt"), "w", encoding="utf-8") as out:
            out.write(str(code))
        return code

    def inbound(self):
        for line in sys.stdin.buffer:
            text = line.decode("utf-8", "replace")
            self.journal.keep("client", text.rstrip("\n"))
            for message in self.messages(text):
                self.request(message)
            with self.gate:
                self.engine.stdin.write(line)
                self.engine.stdin.flush()
        self.engine.stdin.close()

    def outbound(self):
        for line in self.engine.stdout:
            text = line.decode("utf-8", "replace")
            self.journal.keep("server", text.rstrip("\n"))
            for message in self.messages(text):
                self.response(message)
            sys.stdout.buffer.write(line)
            sys.stdout.buffer.flush()

    def messages(self, text):
        try:
            parsed = json.loads(text)
        except ValueError:
            return []
        found = parsed if isinstance(parsed, list) else [parsed]
        return [message for message in found if isinstance(message, dict)]

    def request(self, message):
        method = message.get("method")
        if method is None:
            return
        identity = message.get("id")
        parameters = message.get("params") or {}
        if method == "tools/call":
            with self.guard:
                self.calls[identity] = (parameters.get("name"), parameters.get("arguments") or {})
            self.journal.note({"request": identity, "tool": parameters.get("name"), "args": parameters.get("arguments")})
            return
        if identity is not None:
            with self.guard:
                self.methods[identity] = method
        self.journal.note({"method": method, "id": identity, "version": parameters.get("protocolVersion")})
        if method == "initialize":
            self.journal.note({"initialize": parameters.get("clientInfo")})

    def response(self, message):
        if "method" in message:
            self.journal.note({"server_method": message.get("method"), "id": message.get("id")})
            return
        identity = message.get("id")
        result = message.get("result")
        with self.guard:
            call = self.calls.pop(identity, None)
            method = self.methods.pop(identity, None)
        if call is not None:
            self.journal.note({"response": identity, "tool": call[0], "result": result, "error": message.get("error")})
            self.observe(call, result)
            return
        shape = result if isinstance(result, dict) else {}
        tools = [tool.get("name") for tool in shape.get("tools", [])]
        self.journal.note({"method_response": method, "id": identity, "protocol": shape.get("protocolVersion"), "tools": tools, "error": message.get("error")})

    def observe(self, call, result):
        if call[0] != "get" or not isinstance(result, dict):
            return
        status = (result.get("structuredContent") or {}).get("status")
        if not self.observer.wanted(status):
            return
        with self.gate:
            try:
                seen = self.observer.look(call[1].get("address", "/"), status)
                self.journal.note({"http_observed": True, "observed_after": status, "http": seen})
            except Exception as trouble:
                self.journal.note({"http_observed": False, "observed_after": status, "trouble": repr(trouble)})


class Entry:
    @staticmethod
    def main():
        with open(sys.argv[1], encoding="utf-8") as source:
            settings = json.load(source)
        sys.exit(Recorder(settings, sys.argv[2:]).run())


Entry.main()
