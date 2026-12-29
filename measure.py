import argparse
import collections
import glob
import hashlib
import http.client
import json
import os
import platform
import re
import shutil
import signal
import socket
import statistics
import subprocess
import sys
import threading
import time
import urllib.parse
import urllib.request
from pathlib import Path


class Marks:
    VARIABLE = "RUSTERPRET_MEASURE_MARKS"

    def __init__(self, purpose, hours):
        folder = os.environ.get(self.VARIABLE, "")
        self.folder = Path(folder) if folder else None
        self.purpose = purpose
        self.hours = hours
        self.path = self.folder / f"rusterpret-{os.getpid()}.json" if self.folder else None

    def __enter__(self):
        if self.path:
            self.folder.mkdir(parents=True, exist_ok=True)
            start = time.time()
            stamp = lambda moment: time.strftime("%Y-%m-%dT%H:%M:%S%z", time.localtime(moment))
            draft = self.path.with_suffix(".tmp")
            draft.write_text(json.dumps({"pid": os.getpid(), "start": stamp(start), "ende": stamp(start + self.hours * 3600), "was": self.purpose}))
            os.replace(draft, self.path)
        return self

    def __exit__(self, *_):
        if self.path:
            self.path.unlink(missing_ok=True)

    def others(self):
        found = []
        if not self.folder or not self.folder.is_dir():
            return found
        for path in sorted(self.folder.glob("*.json")):
            try:
                mark = json.loads(path.read_text())
                pid = int(mark["pid"])
            except (OSError, ValueError, KeyError, TypeError):
                continue
            if pid == os.getpid():
                continue
            try:
                os.kill(pid, 0)
            except ProcessLookupError:
                continue
            except PermissionError:
                pass
            found.append(f"{path.stem} ({mark.get('was', '')}, until {mark.get('ende', '')})")
        return found


class Others(threading.Thread):
    OWN = set()

    def __init__(self, session):
        super().__init__(daemon=True)
        self.session = session
        self.seconds = 0.0
        self.halt = threading.Event()
        self.seen = self.scan()

    @staticmethod
    def clock_seconds(text):
        days, _, clock = text.rpartition("-")
        total = 0.0
        for part in clock.split(":"):
            total = total * 60 + float(part)
        return total + int(days or 0) * 86400

    def own(self, session):
        return session == self.session or session in self.OWN

    def listed(self):
        found = {}
        output = subprocess.run(["ps", "-A", "-o", "pid=,pgid=,time="], capture_output=True, text=True).stdout
        for line in output.splitlines():
            parts = line.split()
            if len(parts) == 3 and not self.own(int(parts[1])):
                found[parts[0]] = round(self.clock_seconds(parts[2]) * os.sysconf("SC_CLK_TCK"))
        return found

    def scan(self):
        if not Path("/proc/self/stat").exists():
            return self.listed()
        found = {}
        for entry in os.scandir("/proc"):
            if entry.name.isdigit():
                try:
                    fields = Path(entry.path, "stat").read_text().rsplit(")", 1)[1].split()
                except (OSError, IndexError):
                    continue
                if not self.own(int(fields[3])):
                    found[entry.name] = int(fields[11]) + int(fields[12])
        return found

    def step(self):
        now = self.scan()
        ticks = sum(value - self.seen.get(pid, 0) for pid, value in now.items() if value >= self.seen.get(pid, 0))
        self.seen = now
        self.seconds += ticks / os.sysconf("SC_CLK_TCK")

    def run(self):
        while not self.halt.wait(2):
            self.step()

    def stop(self):
        self.halt.set()
        self.join()
        self.step()
        return self.seconds


class Port:
    PATIENCE = 2.0

    @staticmethod
    def free(port):
        began = time.monotonic()
        while True:
            probe = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
            probe.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            try:
                probe.bind(("127.0.0.1", port))
                return
            except OSError as error:
                if time.monotonic() - began < Port.PATIENCE:
                    time.sleep(0.01)
                    continue
                raise RuntimeError(
                    f"port {port} on 127.0.0.1 is taken ({error.strerror}) after {Port.PATIENCE:.0f} s: another program "
                    f"listens there, for example a server of an earlier step. Stop it or give measure.py another port"
                ) from None
            finally:
                probe.close()


class Tail(threading.Thread):
    KEPT = 20

    def __init__(self, stream, record=None):
        super().__init__(daemon=True)
        self.stream = stream
        self.lines = collections.deque(maxlen=self.KEPT)
        self.record = record

    def keep(self, line):
        self.lines.append(line.rstrip("\n"))
        if self.record:
            with open(self.record, "a") as kept:
                kept.write(f"{time.monotonic():.4f} {line.rstrip()}\n")
        return line

    def run(self):
        for line in self.stream:
            self.keep(line)

    def shown(self):
        return "\n".join(f"    {line}" for line in self.lines) or "    (nothing)"


class Launched:
    def __init__(self, binary, command, environment, port, record=None):
        Port.free(port)
        self.binary = binary
        self.process = subprocess.Popen(
            command, env=environment, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
            start_new_session=True,
        )
        Others.OWN.add(self.process.pid)
        self.said = Tail(self.process.stdout, record)
        self.errors = Tail(self.process.stderr, record)
        self.errors.start()

    def line(self):
        line = self.process.stdout.readline()
        if not line:
            self.process.kill()
            code = self.process.wait()
            self.errors.join(5)
            raise RuntimeError(
                f"{self.binary} ended with exit {code} before it printed its address\n"
                f"  last lines of its standard output:\n{self.said.shown()}\n"
                f"  last lines of its standard error:\n{self.errors.shown()}"
            )
        return self.said.keep(line)

    def drain(self):
        threading.Thread(target=self.said.run, daemon=True).start()

    def ended(self, limit=30):
        until = time.monotonic() + limit
        while time.monotonic() < until:
            try:
                os.killpg(self.process.pid, 0)
            except ProcessLookupError:
                Others.OWN.discard(self.process.pid)
                return
            time.sleep(0.05)
        try:
            os.killpg(self.process.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        Others.OWN.discard(self.process.pid)


class Pressure:
    FILE = Path("/proc/pressure/io")

    def __init__(self):
        self.before = self.read()
        self.began = time.monotonic()

    def read(self):
        if not self.FILE.exists():
            return None
        totals = {}
        for line in self.FILE.read_text().splitlines():
            kind, *fields = line.split()
            totals[kind] = int(dict(field.split("=") for field in fields)["total"])
        return totals

    def stalled(self):
        after = self.read()
        if self.before is None or after is None:
            return "pressure on the disk: /proc/pressure/io is not there"
        seconds = time.monotonic() - self.began
        some = (after["some"] - self.before["some"]) / 1000.0
        full = (after["full"] - self.before["full"]) / 1000.0
        return f"pressure on the disk during the run of {seconds:.0f} s: some process waited for it {some:.0f} ms (some), all processes at once {full:.0f} ms (full)"


class Call:
    @staticmethod
    def made(port, method, path, body=None, headers=None):
        connection = http.client.HTTPConnection("127.0.0.1", port, timeout=120)
        connection.request(method, path, body=body, headers=headers or {})
        reply = connection.getresponse()
        data = reply.read()
        connection.close()
        if reply.status != 200:
            raise RuntimeError(f"{method} {path} answered {reply.status}: {data[:200]!r}")
        return reply, data


class Server:
    PREPARING = "preparing the standard library"

    def __init__(self, binary, target, port, cache, environment=None):
        environment = dict(os.environ if environment is None else environment, RUSTERPRET_CACHE=str(cache))
        command = [str(binary), "serve", str(target), "--port", str(port)]
        began = time.monotonic()
        self.launched = Launched(binary, command, environment, port)
        self.process = self.launched.process
        self.port = port
        self.version = ""
        self.preparing = None
        self.announced = None
        self.told = []
        while True:
            line = self.launched.line()
            self.told.append(line)
            moment = time.monotonic() - began
            words = line.split()
            if self.PREPARING in line:
                self.preparing = moment
            if len(words) > 2 and words[0] == "rusterpret" and words[2] == "serving":
                self.version = words[1]
                self.announced = moment
            if "http://" in line:
                break
        self.taken = time.monotonic() - began
        self.launched.drain()

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.close()

    def get(self, path):
        return urllib.request.urlopen(f"http://127.0.0.1:{self.port}{path}", timeout=120)

    def fresh(self, path):
        reply = self.get(path)
        body = reply.read()
        if reply.status != 200 or reply.headers["X-Rusterpret-Prepared"] != "fresh":
            raise RuntimeError(f"{path} was not prepared by this request")
        return body

    def analysers(self):
        found = subprocess.run(["pgrep", "-P", str(self.process.pid)], capture_output=True, text=True)
        return [int(process) for process in found.stdout.split()]

    def close(self):
        self.process.kill()
        self.process.wait()
        self.launched.ended()


class Interface:
    TOKEN = "measurement-token"
    MODERN = "2026-07-28"
    META = {
        "io.modelcontextprotocol/protocolVersion": MODERN,
        "io.modelcontextprotocol/clientCapabilities": {},
    }
    FRESH = "X-Rusterpret-Prepared"

    def __init__(self, binary, folder, port, cache, record=None):
        environment = dict(os.environ, RUSTERPRET_CACHE=str(cache), RUSTERPRET_TOKEN=self.TOKEN)
        self.folder = folder
        self.port = port
        self.count = 0
        launched = Launched(binary, [str(binary), "serve", str(folder), "--port", str(port), "--api"], environment, port, record)
        self.served = launched.process
        while "http://" not in launched.line():
            pass
        launched.drain()
        self.journal = open(record.with_suffix(".mcp.log"), "w") if record else subprocess.DEVNULL
        self.piped = subprocess.Popen(
            [str(binary), "mcp", str(folder)],
            env=environment,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=self.journal,
            text=True,
        )

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.close()

    def close(self):
        for process in (self.served, getattr(self, "piped", None)):
            if process:
                process.kill()
                process.wait()
        if getattr(self, "journal", subprocess.DEVNULL) is not subprocess.DEVNULL:
            self.journal.close()

    def http(self, method, path, body=None, headers=None):
        return Call.made(self.port, method, path, body, headers)

    def authorized(self, more=None):
        return dict({"Authorization": f"Bearer {self.TOKEN}", "Content-Type": "application/json"}, **(more or {}))

    def message(self, tool, given, modern):
        self.count += 1
        params = {"name": tool, "arguments": given}
        if modern:
            params["_meta"] = self.META
        return json.dumps({"jsonrpc": "2.0", "id": self.count, "method": "tools/call", "params": params})

    @staticmethod
    def result(text):
        result = json.loads(text)["result"]
        if result["isError"]:
            raise RuntimeError(result["content"][0]["text"])
        return result["structuredContent"]

    def api(self, operation, given):
        return json.loads(self.http("POST", f"/.rusterpret/api/{operation}", json.dumps(given), self.authorized())[1])

    def remote(self, tool, given):
        headers = self.authorized({
            "Accept": "application/json, text/event-stream",
            "MCP-Protocol-Version": self.MODERN,
            "Mcp-Method": "tools/call",
            "Mcp-Name": tool,
        })
        return self.result(self.http("POST", "/.rusterpret/mcp", self.message(tool, given, True), headers)[1])

    def local(self, tool, given):
        self.piped.stdin.write(self.message(tool, given, False) + "\n")
        self.piped.stdin.flush()
        return self.result(self.piped.stdout.readline())

    def browser_run(self, page, values):
        reply, data = self.http("GET", f"{page}?{urllib.parse.urlencode(values)}" if values else page)
        return data.decode(), reply.headers[self.FRESH]

    def through(self, call, page, values):
        answer = call("run", {"page": page, "arguments": values})
        return answer["body"], answer["headers"][self.FRESH]

    def ways(self):
        return (
            ("browser: GET", self.browser_run, lambda file, text: (self.folder / file).write_text(text)),
            ("api: run", lambda page, values: self.through(self.api, page, values), lambda file, text: self.api("write", {"file": file, "content": text})),
            ("mcp over http: run", lambda page, values: self.through(self.remote, page, values), lambda file, text: self.remote("write", {"file": file, "content": text})),
            ("mcp over stdio: run", lambda page, values: self.through(self.local, page, values), lambda file, text: self.local("write", {"file": file, "content": text})),
        )


class Visitor:
    def __init__(self, answer):
        told = json.loads(answer)
        address = urllib.parse.urlsplit(told["preview"])
        self.token = told["session"]
        self.port = address.port
        self.mount = address.path
        self.key = self.mount.rstrip("/").rsplit("/", 1)[1]


class Playground:
    OPEN = "/.rusterpret/playground/session"
    RESET = "/.rusterpret/playground/reset"
    WRITE = "/.rusterpret/api/write"
    FILE = "index.rs"
    LABEL = 'const KNOPF: &str = "Erledigt";'
    BUTTON = "<button type=\"submit\">{}</button>"

    def __init__(self, binary, port, cache, home, seats):
        Port.free(port + 1)
        environment = dict(os.environ, RUSTERPRET_CACHE=str(cache), TMPDIR=str(home))
        command = [str(binary), "playground", "--port", str(port), "--preview-port", str(port + 1), "--sessions", str(seats)]
        launched = Launched(binary, command, environment, port)
        self.process = launched.process
        self.port = port
        while "isolation:" not in launched.line():
            pass
        launched.drain()

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.process.kill()
        self.process.wait()

    def posted(self, path, token=None, body=""):
        headers = {"Content-Type": "application/json"}
        if token:
            headers["Authorization"] = f"Bearer {token}"
        return Call.made(self.port, "POST", path, body, headers)[1]

    def open(self):
        return Visitor(self.posted(self.OPEN))

    def reset(self, visitor):
        return Visitor(self.posted(self.RESET, visitor.token))

    def save(self, visitor, text):
        self.posted(self.WRITE, visitor.token, json.dumps({"file": self.FILE, "content": text}))

    def shown(self, visitor, label, prepared):
        reply, data = Call.made(visitor.port, "GET", visitor.mount)
        Playground.check(reply, data, label, prepared)

    @classmethod
    def check(cls, reply, data, label, prepared):
        if cls.BUTTON.format(label) not in data.decode() or reply.headers[Interface.FRESH] != prepared:
            raise RuntimeError(f"a page did not show the button {label} as {prepared}: {reply.headers[Interface.FRESH]} {data[:200]!r}")

    @classmethod
    def labelled(cls, seed, label):
        return seed.replace(cls.LABEL, cls.LABEL.replace("Erledigt", label))

    @staticmethod
    def children(process, *named):
        found = subprocess.run(["pgrep", "-P", str(process), *named], capture_output=True, text=True)
        return [int(child) for child in found.stdout.split()]

    def held(self, visitor):
        servers = self.children(self.process.pid, "-f", visitor.key)
        if len(servers) != 1:
            raise RuntimeError(f"the session {visitor.key[:4]} has {len(servers)} servers")
        analysers = self.children(servers[0])
        return Memory(servers[0]).resident, sum(Memory(process).resident for process in analysers)


class Answer:
    def __init__(self, status, version, prepared, body, taken):
        self.status = status
        self.version = version
        self.prepared = prepared
        self.body = body
        self.taken = taken

    def line(self, run, page, step, index, saved=None, written=None):
        cells = [str(run), page, step, str(index), f"{self.taken:.3f}"]
        cells += ["" if value is None else f"{value:.3f}" for value in (saved, written)]
        cells += [str(self.status), self.version, self.prepared, json.dumps(self.body, ensure_ascii=False)]
        return "\t".join(cells) + "\n"


class Probe:
    def __init__(self, port):
        self.port = port

    def ask(self, path):
        connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=120)
        began = time.perf_counter()
        try:
            connection.request("GET", path)
            reply = connection.getresponse()
            body = reply.read()
            taken = (time.perf_counter() - began) * 1000.0
        finally:
            connection.close()
        version = reply.getheader("X-Rusterpret-Version") or ""
        prepared = reply.getheader("X-Rusterpret-Prepared") or ""
        return Answer(reply.status, version, prepared, body.decode("utf-8", "replace"), taken)


class Example:
    def __init__(self, name, address, files, edited):
        self.name = name
        self.address = address
        self.files = files
        self.edited = edited

    def lines(self):
        return sum(text.count("\n") for text in self.files.values())

    def state(self, number):
        raise NotImplementedError

    def fits(self, body, number):
        raise NotImplementedError

    def check(self, answer, number, version, prepared):
        expected = (200, str(version), prepared)
        found = (answer.status, answer.version, answer.prepared)
        if found != expected or not self.fits(answer.body, number):
            raise RuntimeError(
                f"{self.address}: expected status, version and preparation {expected} and the body of state {number}, "
                f"got {found} and {answer.body[:400]!r}"
            )


class Calculator(Example):
    LINE = "    let x = 8;\n"

    def __init__(self, text):
        if self.LINE not in text:
            raise RuntimeError("examples/calculator.rs no longer sets x to 8")
        super().__init__("calculator", "/calculator", {"calculator.rs": text}, "calculator.rs")

    def state(self, number):
        return self.files["calculator.rs"].replace(self.LINE, f"    let x = {8 + number};\n")

    def fits(self, body, number):
        return body == str(2 * (8 + number))


class Cases(Example):
    OPEN = '            id: "A-103",\n            title: "Termin bestätigen",\n            status: Status::Open,\n'

    def __init__(self, page, records):
        if self.OPEN not in records:
            raise RuntimeError("examples/vorgaenge/records.rs no longer has A-103 open")
        super().__init__("vorgaenge", "/vorgaenge?status=offen", {"vorgaenge.rs": page, "records.rs": records}, "records.rs")
        self.bodies = {}

    def state(self, number):
        text = self.files["records.rs"]
        if number % 2:
            text = text.replace(self.OPEN, self.OPEN.replace("Status::Open", "Status::Done"))
        return f"{text}\n// edit {number}\n" if number else text

    def fits(self, body, number):
        shown = "A-101" in body and "A-102" not in body and ("A-103" in body) == (number % 2 == 0)
        return shown and self.bodies.setdefault(number % 2, body) == body


class Memory:
    def __init__(self, process):
        self.resident = 0.0
        self.anonymous = float("nan")
        rollup = Path(f"/proc/{process}/smaps_rollup")
        if not rollup.exists():
            output = subprocess.run(["ps", "-o", "rss=", "-p", str(process)], capture_output=True, text=True).stdout
            self.resident = int(output.split()[0]) / 1024.0 if output.split() else 0.0
            return
        self.anonymous = 0.0
        for line in rollup.read_text().splitlines():
            parts = line.split()
            if parts[0] == "Rss:":
                self.resident = int(parts[1]) / 1024.0
            if parts[0] == "Anonymous:":
                self.anonymous = int(parts[1]) / 1024.0


class Series:
    HEADS = ("| ---", "| measurement", "| program", "| preparations")

    def __init__(self, pattern):
        self.rows = {}
        self.order = []
        self.count = 0
        for path in sorted(glob.glob(str(pattern))):
            self.count += 1
            for line in Path(path).read_text().splitlines():
                if line.startswith("| ") and not line.startswith(self.HEADS):
                    cells = [cell.strip() for cell in line.strip("|").split("|")]
                    label = f"{cells[0]} preparations, {cells[1]} clients" if cells[0].isdigit() else cells[0]
                    if label not in self.rows:
                        self.rows[label] = []
                        self.order.append(label)
                    self.rows[label].append(cells[1:])

    @staticmethod
    def span(values, digits=3):
        numbers = [float(value) for value in values]
        low, high = f"{min(numbers):.{digits}f}", f"{max(numbers):.{digits}f}"
        return low if low == high else f"{low} to {high}"

    def column(self, label, index, digits=3):
        runs = self.rows.get(label)
        return self.span([run[index] for run in runs], digits) if runs else "-"


class Report:
    PAIRS = (
        ("the older program against this one, libraries dropped", "benchmark-older-*.txt", "benchmark-[0-9]*.txt"),
        ("this program: library dropped against written", "benchmark-[0-9]*.txt", "written-*.txt"),
        ("this program: library dropped against dropped and read", "benchmark-[0-9]*.txt", "reread-*.txt"),
        ("the older program: library dropped against written", "benchmark-older-*.txt", "older-written-*.txt"),
    )

    def __init__(self, results):
        self.results = results

    def pair(self, title, first, second):
        left, right = Series(self.results / first), Series(self.results / second)
        if not left.count or not right.count:
            return
        print(f"\n{title} ({left.count} and {right.count} runs)")
        print("| measurement | samples | first median | first p95 | second median | second p95 | second max |")
        print("| --- | ---: | ---: | ---: | ---: | ---: | ---: |")
        for label in right.order:
            runs = right.rows[label]
            if len(runs[0]) == 5:
                cells = [label, runs[0][0], left.column(label, 2), left.column(label, 3)]
                cells += [right.column(label, 2), right.column(label, 3), right.column(label, 4)]
                print("| " + " | ".join(cells) + " |")
        print("\n| program | lines | first steps | second steps | first median | second median | second p95 | native median us |")
        print("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |")
        for label in right.order:
            runs = right.rows[label]
            if len(runs[0]) == 6:
                cells = [label, runs[0][0], left.column(label, 1, 0), right.column(label, 1, 0)]
                cells += [left.column(label, 2), right.column(label, 2), right.column(label, 3)]
                cells += [right.column(label, 4, 2)]
                print("| " + " | ".join(cells) + " |")

    def endurance(self):
        series = Series(self.results / "endurance-*.txt")
        if not series.count:
            return
        print(f"\nendurance ({series.count} runs)")
        print("| measurement | samples | lowest | median | p95 | highest |")
        print("| --- | ---: | ---: | ---: | ---: | ---: |")
        for label in series.order:
            runs = series.rows[label]
            if len(runs[0]) == 5:
                cells = [label, runs[0][0]] + [series.column(label, index) for index in (1, 2, 3, 4)]
                print("| " + " | ".join(cells) + " |")
        print("\n| preparations and clients | server MiB | each analysis process MiB | sum MiB | anonymous MiB |")
        print("| --- | ---: | --- | ---: | ---: |")
        for label in series.order:
            runs = series.rows[label]
            if len(runs[0]) == 6:
                each = self.span([size for run in runs for size in run[3].split(", ")])
                cells = [label, series.column(label, 1, 1), each, series.column(label, 4, 1), series.column(label, 5, 1)]
                print("| " + " | ".join(cells) + " |")

    @staticmethod
    def span(values):
        return Series.span(values, 1)

    def waits(self):
        path = self.results / "waits.tsv"
        if not path.exists():
            return
        rows = [line.split("\t") for line in path.read_text().splitlines()[1:] if line]
        missed = [row for row in rows if row[6] == "no"]
        waited = [float(row[4]) for row in rows]
        print(f"\nwaits for a quiet machine ({len(rows)} waits, threshold {', '.join(sorted({row[2] for row in rows}))})")
        print("| waits | threshold reached | not reached | waited in all s | longest wait s |")
        print("| ---: | ---: | ---: | ---: | ---: |")
        print(f"| {len(rows)} | {len(rows) - len(missed)} | {len(missed)} | {sum(waited):.0f} | {max(waited):.0f} |")
        for row in missed:
            print(f"not reached: {row[1]} at {row[0]}, waited {row[4]} s, load {row[5]}")

    def run(self):
        self.waits()
        for title, first, second in self.PAIRS:
            self.pair(title, first, second)
        self.endurance()
        names = ["pause.txt", "pages-older.txt", "pages.txt", "long-older.txt", "long.txt", "install.txt"]
        names += sorted(path.name for path in self.results.glob("interface-*.txt"))
        names += sorted(path.name for path in self.results.glob("playground-*.txt"))
        for name in names:
            if (self.results / name).exists():
                print(f"\n{name}")
                print((self.results / name).read_text().rstrip())


class Measurement:
    ROOT = Path(__file__).resolve().parent
    CACHE = ROOT / "target/tmp/cache"
    NEWER = ROOT / "target/release/rusterpret"
    EXAMPLE = ROOT / "examples/calculator.rs"
    PROGRAMS = ("numbers", "shapes", "collections", "abstractions", "system", "waiting", "details", "math", "integers")
    PHASES = ("benchmarks", "written", "older_written", "reread", "starts", "pause", "endurance", "pages", "long", "interface", "playground", "crates", "instances", "install", "report")
    PROJECT = ROOT / "research/2026-12-04-first-crate/project"
    VENDORED = ROOT / "tests/crates"
    PROJECT_FILES = ("Cargo.toml", "Cargo.lock", "index.rs", "src/main.rs")
    PROJECT_STARTS = 5
    MANIFEST_CHANGES = 20
    COMPONENTS = ("rustc-dev", "llvm-tools", "rust-src")
    SYSTEM_PATH = "/usr/local/bin:/usr/bin:/bin"
    RUSTUP = "https://sh.rustup.rs"
    QUIET = 0.25
    SHARED = 1.5
    CLIENTS = 4
    ROUNDS = 1000
    STARTS = 15
    CALLS = 2000
    CHANGES = 200
    PAUSES = (0.0, 0.2, 0.5, 1.0)
    LOAD = 0.9
    PATIENCE = 300
    LATER = 60

    def __init__(self, arguments):
        self.results = Path(arguments.results).resolve()
        self.older = Path(arguments.older).resolve()
        self.newer = Path(arguments.newer).resolve() if arguments.newer else self.NEWER
        self.given = self.newer if arguments.newer else None
        self.port = arguments.port
        self.runs = range(1, arguments.runs + 1)
        self.pages_count = arguments.pages
        self.blocks = arguments.blocks
        self.older_blocks = arguments.older_blocks
        self.published = arguments.published
        self.rustup = arguments.rustup
        self.start_count = arguments.starts
        self.call_count = arguments.calls
        self.change_count = arguments.changes
        self.threshold = arguments.load
        self.results.mkdir(parents=True, exist_ok=True)
        self.log = (self.results / "log.txt").open("a")
        self.waits = self.results / "waits.tsv"
        self.calm = True

    @classmethod
    def main(cls):
        parser = argparse.ArgumentParser(prog="measure.py")
        parser.add_argument("results")
        parser.add_argument("older")
        parser.add_argument("port", type=int)
        parser.add_argument("phases", nargs="+", choices=cls.PHASES)
        parser.add_argument("--runs", type=int, default=3)
        parser.add_argument("--pages", type=int, default=24)
        parser.add_argument("--blocks", type=int, default=25)
        parser.add_argument("--older-blocks", type=int, default=5)
        parser.add_argument("--published", default="")
        parser.add_argument("--newer", default="")
        parser.add_argument("--rustup", choices=("fresh", "present"), default="fresh")
        parser.add_argument("--starts", type=int, default=cls.STARTS)
        parser.add_argument("--calls", type=int, default=cls.CALLS)
        parser.add_argument("--changes", type=int, default=cls.CHANGES)
        parser.add_argument("--load", type=float, default=cls.LOAD)
        parser.add_argument("--hours", type=float, default=4.0)
        arguments = parser.parse_args()
        measurement = cls(arguments)
        with Marks(f"measure.py {' '.join(arguments.phases)}", arguments.hours) as marks:
            measurement.marks = marks
            return measurement.phases(arguments)

    def phases(self, arguments):
        cls, measurement = type(self), self
        lost = [phase for phase in arguments.phases if not callable(getattr(measurement, phase, None))]
        if lost:
            raise RuntimeError(f"these phases are hidden by an attribute of the same name: {', '.join(lost)}")
        try:
            if set(arguments.phases) - {"report"} and measurement.results.is_relative_to(cls.ROOT):
                raise RuntimeError("the folder of results lies inside the checkout; there a fresh toolchain gets the components of rust-toolchain.toml as well, and the project of the phase crates lies below the manifest of Rusterpret")
            if set(arguments.phases) - {"report"}:
                Port.free(arguments.port)
            if set(arguments.phases) - {"install", "report"}:
                measurement.build()
            for phase in arguments.phases:
                getattr(measurement, phase)()
        except RuntimeError as error:
            measurement.note(f"stopped: {error}")
            return 1
        return 0

    def note(self, text):
        line = f"{time.strftime('%H:%M:%S')} load {os.getloadavg()[0]:.2f} {text}"
        self.log.write(line + "\n")
        self.log.flush()
        print(line, flush=True)

    def build(self):
        for command in (["cargo", "build", "--release"], ["cargo", "test", "--release", "--test", "acceptance", "--no-run"]):
            built = subprocess.run(command, cwd=self.ROOT, capture_output=True, text=True)
            if built.returncode != 0:
                raise RuntimeError(f"{' '.join(command)} failed:\n{built.stderr}")
        for binary in (self.older, self.newer):
            with Server(binary, self.EXAMPLE, self.port, self.CACHE) as server:
                self.note(f"{binary} is version {server.version}, started in {server.taken:.2f} s")
        for binary in (self.older, self.newer):
            self.note(self.weighed(binary))
        self.note(self.alike(self.older, self.newer))

    @staticmethod
    def weighed(binary):
        data = Path(binary).read_bytes()
        return f"{binary} has {len(data)} bytes, sha256 {hashlib.sha256(data).hexdigest()[:16]}"

    @staticmethod
    def built(binary):
        return Path(binary).parts[-3:] == ("target", "release", "rusterpret")

    @classmethod
    def alike(cls, older, newer):
        if cls.built(older) and cls.built(newer):
            return "built alike: both programs are release builds of a checkout, and neither is the program a user installs"
        if not cls.built(older) and not cls.built(newer):
            return "built alike: both programs are installed ones, and the newer one is the program a user installs"
        return "not built alike: one program is an installed one and the other the build of a checkout, so a difference of the two builds is in every number beside a difference of the code"

    def settle(self, purpose):
        patience = self.PATIENCE if self.calm else self.LATER
        load = os.getloadavg()[0]
        self.note(f"{purpose}: waiting up to {patience} s for a load average below {self.threshold:.2f}, now {load:.2f}")
        started = time.monotonic()
        others = self.marks.others()
        if others:
            self.note(f"{purpose}: measurements marked by others: {', '.join(others)}")
        while (load > self.threshold or others) and time.monotonic() - started < patience:
            time.sleep(min(5.0, patience - (time.monotonic() - started)))
            load = os.getloadavg()[0]
            others = self.marks.others()
        waited = time.monotonic() - started
        if others:
            self.note(f"{purpose}: still marked by others: {', '.join(others)}")
        self.calm = load <= self.threshold and not others
        reached = "reached" if self.calm else "not reached, measuring anyway"
        self.note(f"{purpose}: waited {waited:.0f} s, load {load:.2f}, threshold {self.threshold:.2f} {reached}")
        fresh = not self.waits.exists()
        with self.waits.open("a") as waits:
            if fresh:
                waits.write("time\tpurpose\tthreshold\tlongest wait s\twaited s\tload\treached\n")
            waits.write(f"{time.strftime('%Y-%m-%d %H:%M:%S')}\t{purpose}\t{self.threshold:.2f}\t{patience}\t{waited:.0f}\t{load:.2f}\t{'yes' if self.calm else 'no'}\n")
        return self.calm

    def library(self):
        return [file for file in self.CACHE.rglob("*") if file.is_file() and "library" in file.parts]

    def drop(self):
        os.sync()
        if not hasattr(os, "posix_fadvise"):
            self.note("this system has no posix_fadvise: the library files stay in the page cache")
            return
        files = self.library()
        for file in files:
            handle = os.open(file, os.O_RDONLY)
            os.posix_fadvise(handle, 0, 0, os.POSIX_FADV_DONTNEED)
            os.close(handle)
        self.note(f"dropped {len(files)} library files from the page cache")

    def read_through(self):
        self.drop()
        size = 0
        for file in self.library():
            with file.open("rb") as handle:
                while chunk := handle.read(1 << 20):
                    size += len(chunk)
        self.note(f"read the library files from start to end, {size} bytes")

    def rewrite(self, binary):
        with Server(binary, self.EXAMPLE, self.port, self.CACHE) as server:
            version = server.version
        for folder in self.CACHE.iterdir():
            if folder.name.startswith(f"{version}-"):
                shutil.rmtree(folder)
        with Server(binary, self.EXAMPLE, self.port, self.CACHE) as server:
            self.note(f"the library of {version} was written again in {server.taken:.2f} s and is not dropped")

    def cargo(self, name, test, before, binary=None):
        if (self.results / f"{name}.txt").exists():
            return
        environment = dict(os.environ, RUSTERPRET_BINARY=str(binary)) if binary else dict(os.environ)
        command = ["cargo", "test", "--release", "--test", "acceptance", test, "--", "--ignored", "--nocapture"]
        best = None
        for attempt in (1, 2, 3):
            limit = self.QUIET if self.settle(f"{name} attempt {attempt}") else self.SHARED
            before()
            self.note(f"start {name} attempt {attempt}")
            began = time.monotonic()
            process = subprocess.Popen(
                command,
                cwd=self.ROOT,
                env=environment,
                stdout=subprocess.PIPE,
                stderr=subprocess.DEVNULL,
                text=True,
                start_new_session=True,
            )
            others = Others(process.pid)
            others.start()
            output = process.communicate()[0]
            foreign = others.stop() / (time.monotonic() - began)
            self.note(f"end {name} exit {process.returncode}, other processes used {foreign:.2f} processors on average")
            if process.returncode == 0 and (best is None or foreign < best[0]):
                best = (foreign, output)
            if process.returncode == 0 and foreign <= limit:
                break
        if best:
            (self.results / f"{name}.txt").write_text(best[1])
            self.note(f"kept {name} with {best[0]:.2f} processors used by other processes")

    def benchmarks(self):
        for run in self.runs:
            self.cargo(f"benchmark-older-{run}", "benchmark", self.drop, self.older)
            self.cargo(f"benchmark-{run}", "benchmark", self.drop, self.given)

    def written(self):
        for run in self.runs:
            self.cargo(f"written-{run}", "benchmark", lambda: self.rewrite(self.newer), self.given)

    def older_written(self):
        for run in self.runs:
            self.cargo(f"older-written-{run}", "benchmark", lambda: self.rewrite(self.older), self.older)

    def reread(self):
        for run in self.runs:
            self.cargo(f"reread-{run}", "benchmark", self.read_through, self.given)

    def endurance(self):
        for run in self.runs:
            self.cargo(f"endurance-{run}", "endurance", self.drop, self.given)

    def starts(self):
        fresh = self.results / "fresh-cache"
        for run in self.runs:
            for label, binary in (("older", self.older), ("newer", self.newer)):
                self.settle(f"first start {label} run {run}")
                if fresh.exists():
                    shutil.rmtree(fresh)
                with Server(binary, self.EXAMPLE, self.port, fresh) as server:
                    taken = server.taken
                files = [file for file in fresh.rglob("*") if file.is_file()]
                size = sum(file.stat().st_size for file in files)
                self.note(f"first start {label} run {run}: {taken:.2f} s, {size} bytes in the cache folder")
        if fresh.exists():
            shutil.rmtree(fresh)
        clean = self.results / "clean-target"
        self.settle("clean release build")
        began = time.monotonic()
        command = ["cargo", "build", "--release", "--target-dir", str(clean)]
        built = subprocess.run(command, cwd=self.ROOT, capture_output=True, text=True)
        size = (clean / "release/rusterpret").stat().st_size
        self.note(f"clean release build {time.monotonic() - began:.2f} s exit {built.returncode}, binary {size} bytes")
        shutil.rmtree(clean)

    def first(self, binary, pause):
        with Server(binary, self.EXAMPLE, self.port, self.CACHE) as server:
            time.sleep(pause)
            began = time.monotonic()
            server.get("/").read()
            return (time.monotonic() - began) * 1000.0

    def pause(self):
        lines = ["| program | pause before the first request, s | starts | lowest ms | median ms | highest ms |"]
        lines.append("| --- | ---: | ---: | ---: | ---: | ---: |")
        for label, binary in (("older", self.older), ("newer", self.newer)):
            for pause in self.PAUSES:
                values = sorted(self.first(binary, pause) for _ in range(self.STARTS))
                middle = values[len(values) // 2]
                lines.append(f"| {label} | {pause:.1f} | {len(values)} | {values[0]:.1f} | {middle:.1f} | {values[-1]:.1f} |")
        (self.results / "pause.txt").write_text("\n".join(lines) + "\n")
        self.note("pause done")

    def source(self, page):
        return (self.ROOT / f"tests/programs/{self.PROGRAMS[page % len(self.PROGRAMS)]}.rs").read_text()

    def site(self, sources):
        folder = self.results / "site"
        if folder.exists():
            shutil.rmtree(folder)
        folder.mkdir()
        for name, text in sources.items():
            (folder / name).write_text(text)
        return folder

    def many(self, binary, name):
        folder = self.site({f"p{page:02}.rs": self.source(page) for page in range(self.pages_count)})
        lines = ["| pass | pages prepared | analysis processes | anonymous MiB of each analysis process | anonymous MiB of the server |"]
        lines.append("| ---: | ---: | ---: | --- | ---: |")
        with Server(binary, folder, self.port, self.CACHE) as server:
            for turn in range(3):
                for page in range(self.pages_count):
                    if turn:
                        (folder / f"p{page:02}.rs").write_text(self.source(page) + "\n" * turn)
                    server.fresh(f"/p{page:02}?x=39")
                    each = " / ".join(f"{Memory(process).anonymous:.1f}" for process in server.analysers())
                    own = Memory(server.process.pid).anonymous
                    lines.append(f"| {turn + 1} | {page + 1} | {len(server.analysers())} | {each} | {own:.1f} |")
        shutil.rmtree(folder)
        (self.results / name).write_text("\n".join(lines) + "\n")
        self.note(f"{name} done")

    def pages(self):
        self.many(self.older, "pages-older.txt")
        self.many(self.newer, "pages.txt")

    def edits(self, server, folder, text, page, start):
        for mark in range(start, start + self.ROUNDS):
            (folder / f"p{page}.rs").write_text(f"{text}\n// {mark}\n")
            server.fresh(f"/p{page}?x=7")

    def lasting(self, binary, blocks, name):
        text = (self.ROOT / "tests/programs/abstractions.rs").read_text()
        folder = self.site({f"p{page}.rs": text for page in range(self.CLIENTS)})
        lines = ["| preparations | seconds | server MiB | each analysis process MiB | sum MiB | anonymous MiB of each analysis process | anonymous MiB of the analysis processes together | anonymous MiB of the server and the analysis processes |"]
        lines.append("| ---: | ---: | ---: | --- | ---: | --- | ---: | ---: |")
        with Server(binary, folder, self.port, self.CACHE) as server:
            began = time.monotonic()
            for block in range(blocks):
                clients = [
                    threading.Thread(target=self.edits, args=(server, folder, text, page, block * self.ROUNDS))
                    for page in range(self.CLIENTS)
                ]
                for client in clients:
                    client.start()
                for client in clients:
                    client.join()
                own = Memory(server.process.pid)
                each = [Memory(process) for process in server.analysers()]
                resident = " / ".join(f"{memory.resident:.1f}" for memory in each)
                anonymous = " / ".join(f"{memory.anonymous:.1f}" for memory in each)
                total = own.resident + sum(memory.resident for memory in each)
                analysing = sum(memory.anonymous for memory in each)
                private = own.anonymous + analysing
                done = self.CLIENTS * (block + 1) * self.ROUNDS
                seconds = time.monotonic() - began
                lines.append(
                    f"| {done} | {seconds:.0f} | {own.resident:.1f} | {resident} | {total:.1f} | {anonymous} | {analysing:.1f} | {private:.1f} |"
                )
        shutil.rmtree(folder)
        (self.results / name).write_text("\n".join(lines) + "\n")
        self.note(f"{name} done")

    def long(self):
        self.lasting(self.newer, self.blocks, "long.txt")
        self.lasting(self.older, self.older_blocks, "long-older.txt")

    @staticmethod
    def row(way, page, lines, samples):
        ordered = sorted(samples)
        middle = ordered[len(ordered) // 2]
        high = ordered[round((len(ordered) - 1) * 0.95)]
        return f"| {way} | {page} | {lines} | {len(ordered)} | {middle:.3f} | {high:.3f} | {ordered[-1]:.3f} |"

    def interface(self):
        for run in self.runs:
            if not (self.results / f"interface-{run}.txt").exists():
                self.interfaced(f"interface-{run}")

    def interfaced(self, name):
        pages = (("small", self.EXAMPLE, {}), ("large", self.ROOT / "tests/programs/abstractions.rs", {"x": 7}))
        folder = self.site({f"{page}.rs": source.read_text() for page, source, _ in pages})
        head = "| way | page | lines | calls | median ms | p95 ms | highest ms |\n| --- | --- | ---: | ---: | ---: | ---: | ---: |"
        unchanged, changed, saved, asked = [head], [head], [head], [head]
        record = self.results / f"{name}-server.log"
        record.unlink(missing_ok=True)
        self.settle(name)
        self.note(f"start {name}")
        pressure = Pressure()
        began = time.monotonic()
        others = Others(os.getsid(0))
        others.start()
        with Interface(self.newer, folder, self.port, self.CACHE, record) as interface:
            for page, source, values in pages:
                text = source.read_text()
                lines = text.count("\n")
                expected = interface.browser_run(f"/{page}", values)[0]
                for way, run, write in interface.ways():
                    if run(f"/{page}", values)[0] != expected:
                        raise RuntimeError(f"{way} answers /{page} differently from the browser")
                    samples = []
                    for _ in range(self.CALLS):
                        start = time.perf_counter()
                        run(f"/{page}", values)
                        samples.append((time.perf_counter() - start) * 1000.0)
                    unchanged.append(self.row(way, f"/{page}", lines, samples))
                    samples, saves, asks = [], [], []
                    for mark in range(self.CHANGES):
                        start = time.perf_counter()
                        write(f"{page}.rs", f"{text}\n// {way} {mark}\n")
                        written = time.perf_counter()
                        body, prepared = run(f"/{page}", values)
                        end = time.perf_counter()
                        samples.append((end - start) * 1000.0)
                        saves.append((written - start) * 1000.0)
                        asks.append((end - written) * 1000.0)
                        if body != expected or prepared != "fresh":
                            raise RuntimeError(f"{way} did not prepare /{page} again after change {mark}")
                    changed.append(self.row(way.replace("run", "write and run").replace("GET", "save and GET"), f"/{page}", lines, samples))
                    saved.append(self.row(way.replace("run", "write").replace("GET", "save"), f"/{page}", lines, saves))
                    asked.append(self.row(way, f"/{page}", lines, asks))
        foreign = others.stop() / (time.monotonic() - began)
        shutil.rmtree(folder)
        stalled = pressure.stalled()
        text = (
            "an unchanged page\n" + "\n".join(unchanged)
            + "\n\nthe first request after a change\n" + "\n".join(changed)
            + "\n\nof it the save alone: the file written by the client, or the call `write` through the interface\n" + "\n".join(saved)
            + "\n\nof it the request after the save\n" + "\n".join(asked)
            + f"\n\n{stalled}\nthe server log with the lines `prepared ... in N ms` is {record.name}, the log of `rusterpret mcp` {record.with_suffix('.mcp.log').name}\n"
        )
        (self.results / f"{name}.txt").write_text(text)
        self.note(f"end {name}, other processes used {foreign:.2f} processors on average; {stalled}")

    def playground(self):
        for run in self.runs:
            if not (self.results / f"playground-{run}.txt").exists():
                self.played(f"playground-{run}")

    def clocked(self, samples, call):
        start = time.perf_counter()
        result = call()
        samples.append((time.perf_counter() - start) * 1000.0)
        return result

    def played(self, name):
        seed = (self.ROOT / "examples/playground/index.rs").read_text()
        lines = seed.count("\n")
        seats = self.start_count
        home = self.results / f"{name}-sessions"
        if home.exists():
            shutil.rmtree(home)
        home.mkdir()
        opened, first, kept, saved, again, after, direct, edited = [], [], [], [], [], [], [], []
        servers, analysers, both = [], [], []
        self.settle(name)
        self.note(f"start {name}")
        began = time.monotonic()
        others = Others(os.getsid(0))
        others.start()
        with Playground(self.newer, self.port, self.CACHE, home, seats) as playground:
            visitors = []
            for _ in range(seats):
                visitors.append(self.clocked(opened, playground.open))
                self.clocked(first, lambda: playground.shown(visitors[-1], "Erledigt", "fresh"))
            for visitor in visitors:
                server, analyser = playground.held(visitor)
                servers.append(server)
                analysers.append(analyser)
                both.append(server + analyser)
            house = Memory(playground.process.pid).resident
            visitor = visitors[0]
            for _ in range(self.call_count):
                self.clocked(kept, lambda: playground.shown(visitor, "Erledigt", "reused"))
            for mark in range(self.change_count):
                label = f"Fertig {mark}"
                text = Playground.labelled(seed, label)
                self.clocked(saved, lambda: (playground.save(visitor, text), playground.shown(visitor, label, "fresh")))
            worn = sum(playground.held(visitor))
            for index, visitor in enumerate(visitors):
                visitors[index] = self.clocked(again, lambda: playground.reset(visitor))
                self.clocked(after, lambda: playground.shown(visitors[index], "Erledigt", "fresh"))
        folder = self.site({Playground.FILE: seed})
        with Server(self.newer, folder, self.port, self.CACHE) as server:
            Playground.check(*Call.made(self.port, "GET", "/"), "Erledigt", "fresh")
            for _ in range(self.call_count):
                self.clocked(direct, lambda: Playground.check(*Call.made(self.port, "GET", "/"), "Erledigt", "reused"))
            for mark in range(self.change_count):
                label = f"Fertig {mark}"
                text = Playground.labelled(seed, label)
                self.clocked(edited, lambda: ((folder / Playground.FILE).write_text(text), Playground.check(*Call.made(self.port, "GET", "/"), label, "fresh")))
        foreign = others.stop() / (time.monotonic() - began)
        shutil.rmtree(folder)
        shutil.rmtree(home)
        times = (
            ("the start of a session", opened),
            ("the first preview of a session", first),
            ("an unchanged preview", kept),
            ("a save until the preview shows it", saved),
            ("a reset: the session ends and a new one starts", again),
            ("the first preview after a reset", after),
            ("the same page from serve: an unchanged GET", direct),
            ("the same page from serve: a save on the disk and the GET", edited),
        )
        memory = (
            ("the server of a session after its first preview", servers),
            ("the analysis process of a session after its first preview", analysers),
            ("both processes of a session after its first preview", both),
            (f"both processes of a session after {self.change_count} saves", [worn]),
            (f"the playground itself with {seats} sessions", [house]),
        )
        text = [
            f"machine: {self.described()}",
            f"measured: target/release/rusterpret of {self.stand()}",
            f"a playground for {seats} sessions without a border between them: every session is a process of the user of the playground, its folder is on the disk",
            f"{seats} sessions are started one after another and stay; one of them is then asked {self.call_count} times and saved {self.change_count} times, each save a new label of the button; then every session is reset",
            "every request opens a new connection and is timed until the last byte of the answer; every answer is checked for the label it has to show and for whether it was prepared by this request",
            "median: the sorted sample at index n // 2; p95: the sorted sample at index round(0.95 x (n - 1))",
            "",
            "times",
            "| measurement | page | lines | samples | median ms | p95 ms | highest ms |",
            "| --- | --- | ---: | ---: | ---: | ---: | ---: |",
            *(self.row(label, "/", lines, samples) for label, samples in times),
            "",
            "resident memory",
            "| measurement | page | lines | samples | median MiB | p95 MiB | highest MiB |",
            "| --- | --- | ---: | ---: | ---: | ---: | ---: |",
            *(self.row(label, "/", lines, samples) for label, samples in memory),
        ]
        (self.results / f"{name}.txt").write_text("\n".join(text) + "\n")
        self.note(f"end {name}, other processes used {foreign:.2f} processors on average")

    @staticmethod
    def described():
        if platform.system() == "Darwin":
            asked = lambda name: subprocess.run(["sysctl", "-n", name], capture_output=True, text=True).stdout.strip()
            chip, memory = asked("machdep.cpu.brand_string"), int(asked("hw.memsize") or 0)
            system = f"macOS {platform.mac_ver()[0]}"
        else:
            lines = Path("/proc/cpuinfo").read_text().splitlines()
            chip = next((line.split(":", 1)[1].strip() for line in lines if line.startswith("model name")), "")
            memory = int(Path("/proc/meminfo").read_text().split()[1]) * 1024
            system = f"{platform.system()} {platform.release()}"
        return f"{chip}, {os.cpu_count()} logical processors, {memory / 2**30:.0f} GiB, {system}, {platform.machine()}"

    @staticmethod
    def size(folder):
        return sum(file.stat().st_size for file in Path(folder).rglob("*") if file.is_file() and not file.is_symlink())

    def timed(self, label, command, environment, folder):
        began = time.monotonic()
        done = subprocess.run(command, env=environment, cwd=folder, capture_output=True, text=True)
        taken = time.monotonic() - began
        if done.returncode != 0:
            raise RuntimeError(f"{label} failed with exit {done.returncode}:\n{done.stderr[-3000:]}")
        self.note(f"{label} took {taken:.1f} s")
        return taken

    @staticmethod
    def spread(samples):
        ordered = sorted(samples)
        return statistics.median(ordered), ordered[round((len(ordered) - 1) * 0.95)]

    def git(self, *arguments):
        return subprocess.run(["git", *arguments], cwd=self.ROOT, capture_output=True, text=True, check=True).stdout.strip()

    def measured_text(self, path):
        if self.published:
            return self.git("show", f"v{self.published}:{path}") + "\n"
        return (self.ROOT / path).read_text()

    def origin(self):
        if self.published:
            return f"rusterpret {self.published} from crates.io, examples and toolchain file from tag v{self.published} (commit {self.git('rev-list', '-n', '1', f'v{self.published}')})"
        return f"{self.stand()}, built with cargo install --path"

    def stand(self):
        changed = ", with uncommitted changes" if self.git("status", "--porcelain") else ""
        return f"the checkout at commit {self.git('rev-parse', 'HEAD')}{changed}"

    def channel(self):
        found = re.search(r'channel\s*=\s*"([^"]+)"', self.measured_text("rust-toolchain.toml"))
        if not found:
            raise RuntimeError("rust-toolchain.toml names no channel")
        return found.group(1)

    def examples(self):
        calculator = Calculator(self.measured_text("examples/calculator.rs"))
        cases = Cases(self.measured_text("examples/vorgaenge/vorgaenge.rs"), self.measured_text("examples/vorgaenge/records.rs"))
        return calculator, cases

    def isolated(self, home):
        foreign = ("RUSTUP_", "CARGO_", "RUSTERPRET_", "RUSTC", "RUSTDOC", "RUSTFLAGS", "RUST_")
        environment = {name: value for name, value in os.environ.items() if not name.startswith(foreign)}
        environment.update(HOME=str(home), RUSTUP_HOME=str(home / "rustup"), CARGO_HOME=str(home / "cargo"))
        if self.rustup == "fresh":
            environment["PATH"] = f"{home / 'cargo/bin'}:{self.SYSTEM_PATH}"
        else:
            present = shutil.which("rustup")
            if not present:
                raise RuntimeError("--rustup present, and no rustup is on the PATH")
            environment["PATH"] = f"{Path(present).parent}:{self.SYSTEM_PATH}"
        return environment

    def asked(self, command, environment, folder):
        return subprocess.run(command, env=environment, cwd=folder, capture_output=True, text=True, check=True).stdout.strip()

    def rustup_setup(self, run, environment, home):
        if self.rustup == "present":
            return None
        command = ["sh", "-c", f"curl --proto '=https' --tlsv1.2 -sSf {self.RUSTUP} | sh -s -- -y --default-toolchain none --no-modify-path"]
        return self.timed(f"install-{run}: rustup from {self.RUSTUP}", command, environment, home)

    def installed(self, run):
        home = self.results / f"install-{run}"
        if home.exists():
            shutil.rmtree(home)
        home.mkdir()
        environment = self.isolated(home)
        channel = self.channel()
        self.settle(f"install-{run}")
        self.note(f"start install-{run}, rustup {self.rustup}, {self.origin()}")
        setup = self.rustup_setup(run, environment, home)
        rustup = shutil.which("rustup", path=environment["PATH"])
        components = [part for component in self.COMPONENTS for part in ("--component", component)]
        toolchain = self.timed(
            f"install-{run}: rustup toolchain install",
            [rustup, "toolchain", "install", channel, "--profile", "minimal", *components, "--no-self-update"],
            environment,
            home,
        )
        building = dict(environment, CARGO_TARGET_DIR=str(home / "target"))
        source = [f"rusterpret@{self.published}"] if self.published else ["--path", str(self.ROOT)]
        build = self.timed(f"install-{run}: cargo install", [rustup, "run", channel, "cargo", "install", *source], building, home)
        binary = home / "cargo/bin/rusterpret"
        versions = {
            "rustup": self.asked([rustup, "--version"], environment, home).splitlines()[0],
            "rustc": self.asked([rustup, "run", channel, "rustc", "-vV"], environment, home),
            "cargo": self.asked([rustup, "run", channel, "cargo", "-V"], environment, home),
        }
        if (home / "target").exists():
            shutil.rmtree(home / "target")
        examples = self.examples()
        folder = self.site({name: text for example in examples for name, text in example.files.items()})
        cache = home / "cache"
        probe = Probe(self.port)
        with (self.results / f"install-{run}-raw.tsv").open("w") as raw:
            raw.write("run\tpage\tstep\tindex\tms\tsave until answer ms\tsave ms\tstatus\tversion\tprepared\tbody\n")
            with Server(binary, folder, self.port, cache, environment) as server:
                first_start = server.taken
                library = server.announced - server.preparing if server.preparing is not None else None
                version = server.version
                calculator = examples[0]
                answer = probe.ask(calculator.address)
                raw.write(answer.line(run, calculator.name, "first request after the first start", 0))
                calculator.check(answer, 0, 1, "fresh")
                first = answer.taken
            restarts, after_start = [], {}
            for example in examples:
                after_start[example.name] = []
                for index in range(self.start_count):
                    with Server(binary, folder, self.port, cache, environment) as server:
                        restarts.append(server.taken)
                        answer = probe.ask(example.address)
                        raw.write(answer.line(run, example.name, "first request after a restart", index))
                        example.check(answer, 0, 1, "fresh")
                        after_start[example.name].append(answer.taken)
            unchanged, saved, after_save, writes = {}, {}, {}, {}
            with Server(binary, folder, self.port, cache, environment) as server:
                for example in examples:
                    answer = probe.ask(example.address)
                    raw.write(answer.line(run, example.name, "prepared", 0))
                    example.check(answer, 0, 1, "fresh")
                    unchanged[example.name] = []
                    for index in range(self.call_count):
                        answer = probe.ask(example.address)
                        raw.write(answer.line(run, example.name, "unchanged", index))
                        example.check(answer, 0, 1, "reused")
                        unchanged[example.name].append(answer.taken)
                    saved[example.name], after_save[example.name], writes[example.name] = [], [], []
                    for number in range(1, self.change_count + 1):
                        text = example.state(number)
                        began = time.perf_counter()
                        (folder / example.edited).write_text(text)
                        written = (time.perf_counter() - began) * 1000.0
                        answer = probe.ask(example.address)
                        total = (time.perf_counter() - began) * 1000.0
                        raw.write(answer.line(run, example.name, "after a change", number, total, written))
                        example.check(answer, number, 1 + number, "fresh")
                        saved[example.name].append(total)
                        after_save[example.name].append(answer.taken)
                        writes[example.name].append(written)
                    (folder / example.edited).write_text(example.files[example.edited])
                server_memory = Memory(server.process.pid).resident
                analysis_memory = sum(Memory(process).resident for process in server.analysers())
        sizes = (self.size(home / "rustup"), binary.stat().st_size, self.size(cache))
        shutil.rmtree(folder)
        shutil.rmtree(home)
        self.note(f"end install-{run}")
        setup_cell = "present, not timed" if setup is None else f"{setup:.1f}"
        library_cell = "-" if library is None else f"{library:.2f}"
        once = (
            f"| {run} | {version} | {setup_cell} | {toolchain:.1f} | {sizes[0]} | {build:.1f} | {sizes[1]} | {first_start:.2f} "
            f"| {library_cell} | {sizes[2]} | {first:.2f} |"
        )
        rows = []
        for example in examples:
            starts = self.spread(after_start[example.name])
            kept = self.spread(unchanged[example.name])
            whole = self.spread(saved[example.name])
            alone = self.spread(after_save[example.name])
            save = self.spread(writes[example.name])
            rows.append(
                f"| {run} | {example.address} | {example.lines()} | {self.start_count} | {starts[0]:.2f} | {starts[1]:.2f} "
                f"| {self.call_count} | {kept[0]:.3f} | {kept[1]:.3f} | {self.change_count} | {whole[0]:.3f} | {whole[1]:.3f} "
                f"| {save[0]:.3f} | {save[1]:.3f} | {alone[0]:.3f} | {alone[1]:.3f} |"
            )
        restart = self.spread(restarts)
        memory = f"| {run} | {len(restarts)} | {restart[0]:.3f} | {restart[1]:.3f} | {server_memory:.1f} | {analysis_memory:.1f} |"
        return versions, once, rows, memory

    def crates(self):
        for run in self.runs:
            if not (self.results / f"crates-{run}.txt").exists():
                self.crated(f"crates-{run}")

    DIFFERING = "\n[profile.dev.package.strsim]\noverflow-checks = false\n"

    def instances(self):
        for run in self.runs:
            if not (self.results / f"instances-{run}.txt").exists():
                self.crated(f"instances-{run}", self.DIFFERING)

    def project(self, name):
        folder = self.results / f"project-{name}"
        home = self.results / f"cargo-home-{name}"
        for place in (folder, home):
            if place.exists():
                shutil.rmtree(place)
        for file in self.PROJECT_FILES:
            target = folder / file
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text((self.PROJECT / file).read_text())
        home.mkdir(parents=True)
        (home / "config.toml").write_text(
            f'[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "{self.VENDORED}"\n'
        )
        return folder, home

    @staticmethod
    def preparation(server):
        for line in server.told:
            found = re.search(r"prepared the dependencies of .* in (\d+) ms \(ready", line)
            if found:
                return float(found.group(1))
        raise RuntimeError("the server did not prepare the dependencies before it announced its address")

    @staticmethod
    def summary(what, samples):
        ordered = sorted(samples)
        middle = ordered[len(ordered) // 2]
        high = ordered[round((len(ordered) - 1) * 0.95)]
        return f"| {what} | {len(ordered)} | {middle:.2f} | {high:.2f} | {ordered[-1]:.2f} |"

    def crated(self, name, more=""):
        pages = {1: (self.PROJECT / "index.rs").read_text(), 3: (self.PROJECT / "index-two.rs").read_text()}
        manifest = (self.PROJECT / "Cargo.toml").read_text() + more
        folder, home = self.project(name)
        (folder / "Cargo.toml").write_text(manifest)
        environment = dict(os.environ, CARGO_HOME=str(home))
        self.settle(name)
        self.note(f"start {name}")
        began = time.monotonic()
        others = Others(os.getsid(0))
        others.start()
        starts, prepared = [], []
        for index in range(self.PROJECT_STARTS):
            server = Server(self.newer, folder, self.port, self.CACHE, environment)
            starts.append(server.taken * 1000.0)
            prepared.append(self.preparation(server))
            if index + 1 < self.PROJECT_STARTS:
                server.close()
        with server:
            unchanged = []
            for _ in range(self.call_count):
                start = time.perf_counter()
                body = server.get("/").read()
                unchanged.append((time.perf_counter() - start) * 1000.0)
                if body != b"1":
                    raise RuntimeError(f"the page of the project answered {body!r} and not 1")
            edited = []
            for mark in range(self.change_count):
                value = 3 if mark % 2 == 0 else 1
                start = time.perf_counter()
                (folder / "index.rs").write_text(f"{pages[value]}\n// {mark}\n")
                body = server.fresh("/")
                edited.append((time.perf_counter() - start) * 1000.0)
                if body != str(value).encode():
                    raise RuntimeError(f"after change {mark} the page answered {body!r} and not {value}")
            (folder / "index.rs").write_text(pages[1])
            server.fresh("/")
            manifested = []
            for mark in range(self.MANIFEST_CHANGES):
                start = time.perf_counter()
                (folder / "Cargo.toml").write_text(f"{manifest}\n# {mark}\n")
                body = server.fresh("/")
                manifested.append((time.perf_counter() - start) * 1000.0)
                if body != b"1":
                    raise RuntimeError(f"after change {mark} of Cargo.toml the page answered {body!r} and not 1")
        foreign = others.stop() / (time.monotonic() - began)
        shutil.rmtree(folder)
        shutil.rmtree(home)
        lines = [
            "| what | count | median ms | p95 ms | highest ms |",
            "| --- | ---: | ---: | ---: | ---: |",
            self.summary("first start on the project, until the address is printed", starts[:1]),
            self.summary("its preparation of the dependencies, as logged", prepared[:1]),
            self.summary("later starts on the same project", starts[1:]),
            self.summary("their preparation of the dependencies, as logged", prepared[1:]),
            self.summary("an unchanged request", unchanged),
            self.summary("save and GET, the first request after a change of the page", edited),
            self.summary("save and GET, the first request after a change of Cargo.toml", manifested),
        ]
        (self.results / f"{name}.txt").write_text("\n".join(lines) + "\n")
        self.note(f"end {name}, other processes used {foreign:.2f} processors on average")

    def install(self):
        name = self.results / "install.txt"
        once = [
            "| run | version | rustup setup s | toolchain install s | toolchain bytes | cargo install s | binary bytes | first start s | of it the standard library s | cache bytes | first request after the first start ms |",
            "| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
        ]
        requests = [
            "| run | page | lines | restarts | first request after a restart median ms | p95 ms | unchanged requests | median ms | p95 ms | changes | save until answer median ms | p95 ms | the save median ms | p95 ms | GET after the save median ms | p95 ms |",
            "| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
        ]
        memory = [
            "| run | restarts | start of the server median s | p95 s | server resident MiB | analysis processes resident MiB |",
            "| ---: | ---: | ---: | ---: | ---: | ---: |",
        ]
        head = []
        for run in self.runs:
            versions, first, rows, held = self.installed(run)
            once.append(first)
            requests.extend(rows)
            memory.append(held)
            if not head:
                head = [
                    f"machine: {self.described()}",
                    f"measured: {self.origin()}",
                    f"rustup: {versions['rustup']}, " + ("set up in every run by the official installer from " + self.RUSTUP if self.rustup == "fresh" else "present on the machine, not timed"),
                    "toolchain: " + "; ".join(versions["rustc"].splitlines()),
                    f"cargo: {versions['cargo']}",
                    f"pages: {', '.join(f'{example.address} ({example.lines()} lines in {len(example.files)} files)' for example in self.examples())}",
                    f"per run and page: {self.start_count} starts with a cached library, each followed by one request; {self.call_count} unchanged requests; {self.change_count} changes, each a new value",
                    "the first start of a run has an empty cache folder and prepares the standard library; the time of that is from the line that announces it to the line that announces the server",
                    "every request opens a new connection and is timed until the last byte of the answer; save until answer starts before the file is written, GET after the save after it is written",
                    "median: statistics.median; p95: the sorted sample at index round(0.95 x (n - 1)), as the benchmark computes it",
                    f"every answer is checked and kept in install-<run>-raw.tsv",
                ]
            text = head + ["", "one-time setup and the first start", *once, "", "requests", *requests, "", "starts and memory", *memory]
            name.write_text("\n".join(text) + "\n")
        self.note("install done")

    def report(self):
        Report(self.results).run()


if __name__ == "__main__":
    sys.exit(Measurement.main())
