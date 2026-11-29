import argparse
import glob
import http.client
import json
import os
import re
import shutil
import subprocess
import sys
import threading
import time
import urllib.parse
import urllib.request
from pathlib import Path


class Others(threading.Thread):
    def __init__(self, session):
        super().__init__(daemon=True)
        self.session = session
        self.seconds = 0.0
        self.halt = threading.Event()
        self.seen = self.scan()

    def scan(self):
        found = {}
        for entry in os.scandir("/proc"):
            if entry.name.isdigit():
                try:
                    fields = Path(entry.path, "stat").read_text().rsplit(")", 1)[1].split()
                except (OSError, IndexError):
                    continue
                if int(fields[3]) != self.session:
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


class Server:
    def __init__(self, binary, target, port, cache):
        environment = dict(os.environ, RUSTERPRET_CACHE=str(cache))
        command = [str(binary), "serve", str(target), "--port", str(port)]
        began = time.monotonic()
        self.process = subprocess.Popen(
            command, env=environment, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True
        )
        self.port = port
        self.version = ""
        while True:
            line = self.process.stdout.readline()
            if not line:
                self.close()
                raise RuntimeError(f"{binary} ended before it printed its address")
            words = line.split()
            if len(words) > 2 and words[0] == "rusterpret" and words[2] == "serving":
                self.version = words[1]
            if "http://" in line:
                break
        self.taken = time.monotonic() - began
        threading.Thread(target=self.drain, daemon=True).start()

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.close()

    def drain(self):
        for _ in self.process.stdout:
            pass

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


class Interface:
    TOKEN = "measurement-token"
    MODERN = "2026-07-28"
    META = {
        "io.modelcontextprotocol/protocolVersion": MODERN,
        "io.modelcontextprotocol/clientCapabilities": {},
    }
    FRESH = "X-Rusterpret-Prepared"

    def __init__(self, binary, folder, port, cache):
        environment = dict(os.environ, RUSTERPRET_CACHE=str(cache), RUSTERPRET_TOKEN=self.TOKEN)
        self.folder = folder
        self.port = port
        self.count = 0
        self.served = subprocess.Popen(
            [str(binary), "serve", str(folder), "--port", str(port), "--api"],
            env=environment,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
        )
        while "http://" not in (line := self.served.stdout.readline()):
            if not line:
                self.close()
                raise RuntimeError(f"{binary} ended before it printed its address")
        threading.Thread(target=self.drain, daemon=True).start()
        self.piped = subprocess.Popen(
            [str(binary), "mcp", str(folder)],
            env=environment,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
        )

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.close()

    def drain(self):
        for _ in self.served.stdout:
            pass

    def close(self):
        for process in (self.served, getattr(self, "piped", None)):
            if process:
                process.kill()
                process.wait()

    def http(self, method, path, body=None, headers=None):
        connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=120)
        connection.request(method, path, body=body, headers=headers or {})
        reply = connection.getresponse()
        data = reply.read()
        connection.close()
        if reply.status != 200:
            raise RuntimeError(f"{method} {path} answered {reply.status}: {data[:200]!r}")
        return reply, data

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


class Memory:
    def __init__(self, process):
        self.resident = 0.0
        self.anonymous = 0.0
        for line in Path(f"/proc/{process}/smaps_rollup").read_text().splitlines():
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

    def run(self):
        for title, first, second in self.PAIRS:
            self.pair(title, first, second)
        self.endurance()
        names = ["pause.txt", "pages-older.txt", "pages.txt", "long-older.txt", "long.txt"]
        names += sorted(path.name for path in self.results.glob("interface-*.txt"))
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
    PHASES = ("benchmarks", "written", "older_written", "reread", "starts", "pause", "endurance", "pages", "long", "interface", "report")
    QUIET = 0.25
    SHARED = 1.5
    CLIENTS = 4
    ROUNDS = 1000
    STARTS = 15
    CALLS = 2000
    CHANGES = 200
    PAUSES = (0.0, 0.2, 0.5, 1.0)

    def __init__(self, arguments):
        self.results = Path(arguments.results).resolve()
        self.older = Path(arguments.older).resolve()
        self.port = arguments.port
        self.runs = range(1, arguments.runs + 1)
        self.pages_count = arguments.pages
        self.blocks = arguments.blocks
        self.older_blocks = arguments.older_blocks
        self.results.mkdir(parents=True, exist_ok=True)
        self.log = (self.results / "log.txt").open("a")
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
        arguments = parser.parse_args()
        measurement = cls(arguments)
        if arguments.phases != ["report"]:
            measurement.build()
        for phase in arguments.phases:
            getattr(measurement, phase)()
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
        for binary in (self.older, self.NEWER):
            with Server(binary, self.EXAMPLE, self.port, self.CACHE) as server:
                self.note(f"{binary} is version {server.version}, started in {server.taken:.2f} s")

    def settle(self, below=0.9):
        started = time.time()
        patience = 300 if self.calm else 60
        while os.getloadavg()[0] > below and time.time() - started < patience:
            time.sleep(5)
        self.calm = os.getloadavg()[0] <= below
        return self.calm

    def library(self):
        return [file for file in self.CACHE.rglob("*") if file.is_file() and "library" in file.parts]

    def drop(self):
        os.sync()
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
            limit = self.QUIET if self.settle() else self.SHARED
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
            self.cargo(f"benchmark-{run}", "benchmark", self.drop)

    def written(self):
        for run in self.runs:
            self.cargo(f"written-{run}", "benchmark", lambda: self.rewrite(self.NEWER))

    def older_written(self):
        for run in self.runs:
            self.cargo(f"older-written-{run}", "benchmark", lambda: self.rewrite(self.older), self.older)

    def reread(self):
        for run in self.runs:
            self.cargo(f"reread-{run}", "benchmark", self.read_through)

    def endurance(self):
        for run in self.runs:
            self.cargo(f"endurance-{run}", "endurance", self.drop)

    def starts(self):
        fresh = self.results / "fresh-cache"
        for run in self.runs:
            for label, binary in (("older", self.older), ("newer", self.NEWER)):
                self.settle()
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
        self.settle()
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
        for label, binary in (("older", self.older), ("newer", self.NEWER)):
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
        self.many(self.NEWER, "pages.txt")

    def edits(self, server, folder, text, page, start):
        for mark in range(start, start + self.ROUNDS):
            (folder / f"p{page}.rs").write_text(f"{text}\n// {mark}\n")
            server.fresh(f"/p{page}?x=7")

    def lasting(self, binary, blocks, name):
        text = (self.ROOT / "tests/programs/abstractions.rs").read_text()
        folder = self.site({f"p{page}.rs": text for page in range(self.CLIENTS)})
        lines = ["| preparations | seconds | server MiB | each analysis process MiB | sum MiB | anonymous MiB of each analysis process | anonymous sum MiB |"]
        lines.append("| ---: | ---: | ---: | --- | ---: | --- | ---: |")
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
                private = own.anonymous + sum(memory.anonymous for memory in each)
                done = self.CLIENTS * (block + 1) * self.ROUNDS
                seconds = time.monotonic() - began
                lines.append(
                    f"| {done} | {seconds:.0f} | {own.resident:.1f} | {resident} | {total:.1f} | {anonymous} | {private:.1f} |"
                )
        shutil.rmtree(folder)
        (self.results / name).write_text("\n".join(lines) + "\n")
        self.note(f"{name} done")

    def long(self):
        self.lasting(self.NEWER, self.blocks, "long.txt")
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
        unchanged, changed = [head], [head]
        self.settle()
        self.note(f"start {name}")
        began = time.monotonic()
        others = Others(os.getsid(0))
        others.start()
        with Interface(self.NEWER, folder, self.port, self.CACHE) as interface:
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
                    samples = []
                    for mark in range(self.CHANGES):
                        start = time.perf_counter()
                        write(f"{page}.rs", f"{text}\n// {way} {mark}\n")
                        body, prepared = run(f"/{page}", values)
                        samples.append((time.perf_counter() - start) * 1000.0)
                        if body != expected or prepared != "fresh":
                            raise RuntimeError(f"{way} did not prepare /{page} again after change {mark}")
                    changed.append(self.row(way.replace("run", "write and run").replace("GET", "save and GET"), f"/{page}", lines, samples))
        foreign = others.stop() / (time.monotonic() - began)
        shutil.rmtree(folder)
        text = "an unchanged page\n" + "\n".join(unchanged) + "\n\nthe first request after a change\n" + "\n".join(changed) + "\n"
        (self.results / f"{name}.txt").write_text(text)
        self.note(f"end {name}, other processes used {foreign:.2f} processors on average")

    def report(self):
        Report(self.results).run()


if __name__ == "__main__":
    sys.exit(Measurement.main())
