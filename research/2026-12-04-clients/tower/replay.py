import json
import os
import re
import subprocess
import sys


class Recorded:
    def __init__(self, path):
        with open(path, encoding="utf-8") as source:
            self.entries = [json.loads(line) for line in source if line.strip()]

    def client(self):
        for entry in self.entries:
            if "initialize" in entry:
                return entry["initialize"]
        return None

    def calls(self):
        return [entry for entry in self.entries if "request" in entry]

    def answers(self):
        return {entry["response"]: entry for entry in self.entries if "response" in entry}


class Preamble:
    def __init__(self, recorded, raw):
        self.recorded = recorded
        self.raw = raw

    def lines(self):
        if self.raw is None:
            return self.handshake()
        with open(self.raw, encoding="utf-8") as source:
            kept = [json.loads(line) for line in source if line.strip()]
        return [json.loads(entry["line"]) for entry in kept if entry["direction"] == "client"]

    def handshake(self):
        return [
            {"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": self.recorded.client()}},
            {"jsonrpc": "2.0", "method": "notifications/initialized"},
            {"jsonrpc": "2.0", "id": 1, "method": "tools/list"},
        ]

    def meta(self):
        for message in self.lines():
            found = (message.get("params") or {}).get("_meta")
            if found is not None:
                return found
        return None


class Replay:
    def __init__(self, base, engine, name, recorded, raw, port):
        self.base = base
        self.engine = engine
        self.name = name
        self.recorded = Recorded(recorded)
        self.preamble = Preamble(self.recorded, raw)
        self.port = port
        self.site = os.path.join(base, name, "site")
        self.out = os.path.join(base, name, "out")
        self.report = []

    def settings(self):
        with open(os.path.join(self.base, "tools", "settings.json"), "w", encoding="utf-8") as out:
            json.dump({"engine": self.engine, "cache": os.path.join(self.base, "cache"), "out": self.out}, out, indent=2)

    def start(self):
        environment = dict(os.environ)
        environment["PATH"] = os.path.join(self.base, "tools", "bin") + os.pathsep + environment["PATH"]
        self.server = subprocess.Popen(
            ["rusterpret", "mcp", ".", "--port", self.port],
            cwd=self.site,
            env=environment,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
        )

    def exchange(self, message):
        self.server.stdin.write((json.dumps(message, ensure_ascii=False, separators=(",", ":")) + "\n").encode("utf-8"))
        self.server.stdin.flush()
        if "id" not in message:
            return None
        while True:
            line = self.server.stdout.readline()
            if not line:
                raise RuntimeError("the server closed its output before answering %r" % message.get("id"))
            answer = json.loads(line)
            if answer.get("id") == message["id"]:
                return answer

    def call(self, entry, meta):
        parameters = {"name": entry["tool"], "arguments": entry["args"]}
        if meta is not None:
            parameters["_meta"] = meta
        return self.exchange({"jsonrpc": "2.0", "id": entry["request"], "method": "tools/call", "params": parameters})

    def plain(self, shape):
        text = json.dumps(shape, ensure_ascii=False, sort_keys=True).replace(self.site, "<site>")
        text = re.sub(r"127\.0\.0\.1:\d+", "127.0.0.1:<port>", text)
        return re.sub(r"in \d+ ms", "in <n> ms", text)

    def compare(self, entry, answer, expected):
        ours = (answer.get("result") or {}).get("structuredContent")
        theirs = (expected.get("result") or {}).get("structuredContent")
        if ours == theirs:
            verdict = "same"
        elif self.plain(ours) == self.plain(theirs):
            verdict = "same apart from the port and the milliseconds of a preparation"
        else:
            verdict = "differs"
        self.report.append("%s %s %s: %s" % (entry["request"], entry["tool"], json.dumps(entry["args"], ensure_ascii=False)[:60], verdict))
        if verdict == "differs":
            self.report.append("  mac:   " + self.plain(theirs))
            self.report.append("  linux: " + self.plain(ours))

    def run(self):
        self.settings()
        self.start()
        for message in self.preamble.lines():
            self.exchange(message)
        meta = self.preamble.meta()
        answers = self.recorded.answers()
        for entry in self.recorded.calls():
            self.compare(entry, self.call(entry, meta), answers[entry["request"]])
        self.server.stdin.close()
        code = self.server.wait()
        self.report.append("server exit %s" % code)
        with open(os.path.join(self.out, "compare.txt"), "w", encoding="utf-8") as out:
            out.write("\n".join(self.report) + "\n")
        return self.report


class Entry:
    @staticmethod
    def main():
        base, engine, name, recorded, raw, port = sys.argv[1:7]
        for line in Replay(base, engine, name, recorded, None if raw == "-" else raw, port).run():
            print(line)


Entry.main()
