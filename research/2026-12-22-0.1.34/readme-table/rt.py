import json
import os
import re
import shutil
import signal
import socket
import subprocess
import sys
import time
from pathlib import Path


class Paths:
    TMP = Path(os.environ["TMPDIR"])
    BASE = TMP / "p17"
    WORK = BASE / "work"
    CACHE = BASE / "cache"
    LOGS = BASE / "logs"
    RESULTS = BASE / "results.jsonl"
    SOURCE = Path("<tmp-other>/r034")
    TREE = SOURCE / "tree"
    BINARY = SOURCE / "rusterpret-b995b12c"

    @classmethod
    def fresh(cls, name, source=None):
        target = cls.WORK / name
        if target.exists():
            for root, folders, _ in os.walk(target):
                for folder in folders:
                    os.chmod(Path(root) / folder, 0o755)
            shutil.rmtree(target)
        if source is None:
            target.mkdir(parents=True)
        elif Path(source).is_dir():
            shutil.copytree(source, target, symlinks=True)
        else:
            target.mkdir(parents=True)
            shutil.copy(source, target)
        return target

    @classmethod
    def hide(cls, text):
        return str(text).replace(str(cls.TMP), "<tmp>")


class Ports:
    FIRST = int(os.environ["AZ5_PORT_FIRST"])
    LAST = int(os.environ["AZ5_PORT_LAST"])
    taken = set()

    @classmethod
    def next(cls):
        for port in range(cls.FIRST, cls.LAST + 1):
            if port in cls.taken:
                continue
            probe = socket.socket()
            try:
                probe.bind(("127.0.0.1", port))
            except OSError:
                continue
            finally:
                probe.close()
            cls.taken.add(port)
            return port
        raise RuntimeError("no free port in my range")


class Answer:
    def __init__(self, raw):
        head, _, body = raw.partition(b"\r\n\r\n")
        lines = head.decode("latin-1").split("\r\n")
        self.status_line = lines[0] if lines else ""
        parts = self.status_line.split(" ", 2)
        self.status = int(parts[1]) if len(parts) > 1 and parts[1].isdigit() else 0
        self.headers = {}
        for line in lines[1:]:
            name, _, value = line.partition(":")
            self.headers[name.strip().lower()] = value.strip()
        self.body = body.decode("utf-8", "replace")

    def header(self, name):
        return self.headers.get(name.lower(), "")

    def short(self, limit=160):
        body = " ".join(self.body.split())
        if len(body) > limit:
            body = body[:limit] + " …"
        return f"{self.status} {body}"


class Http:
    @staticmethod
    def call(port, method, path, body=None, headers=None, host=None, timeout=300):
        headers = dict(headers or {})
        data = b""
        if body is not None:
            data = body.encode() if isinstance(body, str) else body
            headers.setdefault("Content-Type", "application/x-www-form-urlencoded")
            headers["Content-Length"] = str(len(data))
        elif method == "POST":
            headers["Content-Length"] = "0"
        lines = [f"{method} {path} HTTP/1.1", f"Host: {host or f'127.0.0.1:{port}'}", "Connection: close"]
        lines += [f"{name}: {value}" for name, value in headers.items()]
        request = ("\r\n".join(lines) + "\r\n\r\n").encode() + data
        with socket.create_connection(("127.0.0.1", port), timeout=timeout) as connection:
            connection.sendall(request)
            chunks = []
            while True:
                chunk = connection.recv(65536)
                if not chunk:
                    break
                chunks.append(chunk)
        return Answer(b"".join(chunks))

    @classmethod
    def api(cls, port, operation, payload=None, token="my-secret", method="POST", query="", extra=None):
        headers = {"Authorization": f"Bearer {token}"} if token else {}
        headers.update(extra or {})
        if method == "GET":
            return cls.call(port, "GET", f"/.rusterpret/api/{operation}{query}", headers=headers)
        headers["Content-Type"] = "application/json"
        return cls.call(port, "POST", f"/.rusterpret/api/{operation}", body=json.dumps(payload), headers=headers)


class Load:
    @staticmethod
    def now():
        return Path("/proc/loadavg").read_text().split()[0]


class Server:
    def __init__(self, name, arguments, folder, environment=None, cache=None, ready="http://127.0.0.1:"):
        self.name = name
        self.arguments = arguments
        self.folder = folder
        self.log_path = Paths.LOGS / f"{name}.log"
        self.environment = dict(os.environ)
        self.environment["RUSTERPRET_CACHE"] = str(cache or Paths.CACHE)
        self.environment.update(environment or {})
        self.ready = ready
        self.process = None
        self.port = None
        self.load_at_start = None

    def start(self, timeout=600):
        Paths.LOGS.mkdir(parents=True, exist_ok=True)
        self.load_at_start = Load.now()
        self.log = open(self.log_path, "ab")
        self.log.write(f"=== start {self.arguments} load {self.load_at_start}\n".encode())
        self.log.flush()
        self.offset = self.log.tell()
        self.process = subprocess.Popen(
            [str(Paths.BINARY)] + self.arguments,
            cwd=self.folder,
            env=self.environment,
            stdin=subprocess.DEVNULL,
            stdout=self.log,
            stderr=self.log,
            start_new_session=True,
        )
        deadline = time.time() + timeout
        while time.time() < deadline:
            text = self.text()
            found = re.search(r"http://127\.0\.0\.1:(\d+)/", text)
            if found:
                self.port = int(found.group(1))
                return self
            if self.process.poll() is not None:
                return self
            time.sleep(0.1)
        raise RuntimeError(f"{self.name} did not start")

    def text(self):
        with open(self.log_path, "rb") as handle:
            handle.seek(self.offset)
            return handle.read().decode("utf-8", "replace")

    def stop(self):
        if self.process and self.process.poll() is None:
            self.process.send_signal(signal.SIGINT)
            try:
                self.process.wait(30)
            except subprocess.TimeoutExpired:
                self.process.kill()
                self.process.wait()
        self.log.close()
        return self.process.returncode

    def finish(self, timeout=60):
        try:
            self.process.wait(timeout)
        except subprocess.TimeoutExpired:
            self.process.kill()
            self.process.wait()
        self.log.close()
        return self.process.returncode


class Mcp:
    def __init__(self, name, arguments, folder, environment=None):
        self.log_path = Paths.LOGS / f"{name}.log"
        Paths.LOGS.mkdir(parents=True, exist_ok=True)
        self.log = open(self.log_path, "ab")
        variables = dict(os.environ)
        variables["RUSTERPRET_CACHE"] = str(Paths.CACHE)
        variables.update(environment or {})
        self.process = subprocess.Popen(
            [str(Paths.BINARY)] + arguments,
            cwd=folder,
            env=variables,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=self.log,
            start_new_session=True,
        )
        self.counter = 0

    def ask(self, method, params=None):
        self.counter += 1
        message = {"jsonrpc": "2.0", "id": self.counter, "method": method}
        if params is not None:
            message["params"] = params
        self.process.stdin.write((json.dumps(message) + "\n").encode())
        self.process.stdin.flush()
        while True:
            line = self.process.stdout.readline()
            if not line:
                raise RuntimeError("mcp ended")
            reply = json.loads(line)
            if reply.get("id") == self.counter:
                return reply

    def tell(self, method):
        self.process.stdin.write((json.dumps({"jsonrpc": "2.0", "method": method}) + "\n").encode())
        self.process.stdin.flush()

    def begin(self):
        reply = self.ask("initialize", {"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "p17", "version": "1"}})
        self.tell("notifications/initialized")
        return reply

    def tool(self, name, arguments=None):
        return self.ask("tools/call", {"name": name, "arguments": arguments or {}})["result"]

    def stop(self):
        self.process.stdin.close()
        try:
            self.process.wait(30)
        except subprocess.TimeoutExpired:
            self.process.send_signal(signal.SIGINT)
            self.process.wait(30)
        self.log.close()
        return self.process.returncode


class Table:
    @staticmethod
    def record(row, command, result, verdict, note=""):
        entry = {"row": row, "command": Paths.hide(command), "result": Paths.hide(result), "verdict": verdict, "note": Paths.hide(note)}
        with open(Paths.RESULTS, "a") as handle:
            handle.write(json.dumps(entry, ensure_ascii=False) + "\n")
        print(f"[{row}] {verdict}: {Paths.hide(result)}" + (f" | {Paths.hide(note)}" if note else ""), flush=True)

    @staticmethod
    def verdict(condition):
        return "gleich" if condition else "abweichend"


class Cargo:
    @staticmethod
    def run(folder):
        variables = dict(os.environ)
        variables["CARGO_TARGET_DIR"] = str(Paths.BASE / "cargo-target" / Path(folder).name)
        done = subprocess.run(["cargo", "run", "--offline", "-q"], cwd=folder, env=variables, capture_output=True, text=True, timeout=900)
        return done.stdout.strip() or done.stderr.strip()[-300:]
