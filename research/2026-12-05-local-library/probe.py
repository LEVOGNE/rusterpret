import http.client
import json
import os
import shutil
import socket
import statistics
import struct
import subprocess
import sys
import time
from pathlib import Path


class Places:
    def __init__(self):
        temp = os.environ.get("TMPDIR")
        if not temp:
            raise SystemExit("TMPDIR must name a folder outside the repository")
        self.here = Path(__file__).resolve().parent
        self.repository = self.here.parent.parent
        self.temp = Path(temp)
        self.run = self.temp / "local-run"
        self.run.mkdir(parents=True, exist_ok=True)
        self.results = self.here / "results"
        self.results.mkdir(exist_ok=True)
        self.project = self.here / "project"
        self.sysroot = Path(
            subprocess.run(["rustc", "--print", "sysroot"], cwd=self.repository, capture_output=True, text=True, check=True).stdout.strip()
        )
        self.host = "x86_64-unknown-linux-gnu"
        self.rusterpret = Path(os.environ.get("PROBE_RUSTERPRET", self.repository / "target" / "release" / "rusterpret"))
        self.engine = Path(os.environ["PROBE_ENGINE"])
        self.cache = Path(os.environ.get("PROBE_CACHE", self.temp / "cache"))
        self.port = int(os.environ.get("AZ5_PORT_FIRST", "21100")) + 4
        self.label = os.environ.get("PROBE_LABEL", "")

    def library(self):
        ready = sorted(self.cache.glob("*/ready"))
        if not ready:
            raise SystemExit("no prepared library in " + str(self.cache))
        return ready[-1].parent / "library"


class Sheet:
    def __init__(self, places, name, title):
        self.places = places
        self.path = places.results / (f"{name}-{places.label}.txt" if places.label else f"{name}.txt")
        load = ", ".join(f"{value:.2f}" for value in os.getloadavg())
        self.lines = [title, "", f"load average (1, 5, 15 min) at the start: {load}", ""]
        self.folders = [(str(places.here), "<probe>"), (str(places.temp), "<temp>"), (str(places.sysroot), "<toolchain>")]

    def add(self, line=""):
        for folder, name in self.folders:
            line = line.replace(folder, name)
        self.lines.append(line)
        print(line)

    def write(self):
        load = ", ".join(f"{value:.2f}" for value in os.getloadavg())
        self.lines += ["", f"load average (1, 5, 15 min) at the end: {load}"]
        self.path.write_text("\n".join(self.lines) + "\n")


class Spread:
    @staticmethod
    def of(times):
        ordered = sorted(times)
        return f"median {statistics.median(ordered):.1f} ms, p95 {ordered[(len(ordered) - 1) * 95 // 100]:.1f} ms, least {ordered[0]:.1f}, most {ordered[-1]:.1f} over {len(ordered)}"


class Copy:
    BODY = "self.start + 1"

    def __init__(self, places, name, keep_times=False):
        self.places = places
        self.root = places.run / name
        shutil.rmtree(self.root, ignore_errors=True)
        copier = shutil.copy2 if keep_times else shutil.copy
        shutil.copytree(places.project, self.root, ignore=shutil.ignore_patterns("target"), copy_function=copier)
        self.library = self.root / "mylib" / "src" / "lib.rs"
        self.original = self.library.read_text()

    def body(self, step):
        self.library.write_text(self.original.replace(self.BODY, f"self.start + {step}"))

    def rest(self, turn):
        self.body(1)
        (self.root / "index.rs").write_text((self.places.project / "index.rs").read_text())
        return "1"

    def same(self, turn):
        return "1"

    def library_changed(self, turn):
        step = 2 + turn % 9
        self.body(step)
        return str(step)

    def page_changed(self, turn):
        added = 10 + turn
        original = (self.places.project / "index.rs").read_text()
        (self.root / "index.rs").write_text(original.replace("mylib::value()", f"mylib::value() + {added}"))
        return str(1 + added)

    def manifest_changed(self, turn):
        original = (self.places.project / "Cargo.toml").read_text()
        (self.root / "Cargo.toml").write_text(original + f"\n# turn {turn}\n")
        return "1"


class Large:
    FUNCTIONS = 400
    USED = 200
    TOP = '[package]\nname = "large-page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nbiglib = { path = "biglib" }\n'
    LIBRARY = '[package]\nname = "biglib"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n'

    def __init__(self, places, name):
        self.places = places
        self.root = places.run / name
        shutil.rmtree(self.root, ignore_errors=True)
        (self.root / "biglib" / "src").mkdir(parents=True)
        (self.root / "Cargo.toml").write_text(self.TOP)
        (self.root / "biglib" / "Cargo.toml").write_text(self.LIBRARY)
        shutil.copy(places.project / "rust-toolchain.toml", self.root / "rust-toolchain.toml")
        self.library = self.root / "biglib" / "src" / "lib.rs"
        self.page = self.root / "index.rs"
        self.rest(0)
        subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=self.root, check=True, capture_output=True)

    @staticmethod
    def wrapped(value):
        return (value + 2**31) % 2**32 - 2**31

    def constant(self, index, first):
        return first if index == 0 else index * 7

    def function(self, index, first):
        return (
            f"pub fn f{index}(x: i32) -> i32 {{\n    let mut total = x.wrapping_mul({index + 1});\n"
            f"    for step in 0..3 {{\n        total = total.wrapping_add(step ^ {index});\n    }}\n"
            f"    total.wrapping_add({self.constant(index, first)})\n}}\n"
        )

    def value(self, index, first):
        total = self.wrapped(index * (index + 1))
        for step in range(3):
            total = self.wrapped(total + (step ^ index))
        return self.wrapped(total + self.constant(index, first))

    def written(self, first):
        self.library.write_text("\n".join(self.function(index, first) for index in range(self.FUNCTIONS)))

    def paged(self, added):
        calls = "\n".join(f"    total = total.wrapping_add(biglib::f{index}({index}));" for index in range(self.USED))
        self.page.write_text(f"pub fn run() -> i32 {{\n    let mut total = {added}i32;\n{calls}\n    total\n}}\n")

    def expected(self, first, added):
        total = added
        for index in range(self.USED):
            total = self.wrapped(total + self.value(index, first))
        return str(total)

    def native(self):
        (self.root / "src").mkdir(exist_ok=True)
        (self.root / "src" / "main.rs").write_text('fn main() {\n    println!("{}", large_page::run());\n}\n')
        ran = subprocess.run(
            ["cargo", "run", "-q", "--offline", "--manifest-path", str(self.root / "Cargo.toml")],
            capture_output=True, text=True, env=dict(os.environ, CARGO_TARGET_DIR=str(self.places.run / "native-large")),
        )
        return ran.stdout.strip()

    def described(self):
        lines = len(self.library.read_text().splitlines())
        return f"generated by probe.py: a library of {self.FUNCTIONS} functions in {lines} lines, a page of {len(self.page.read_text().splitlines())} lines that calls {self.USED} of them"

    def rest(self, turn):
        self.written(0)
        self.paged(0)
        (self.root / "Cargo.toml").write_text(self.TOP)
        return self.expected(0, 0)

    def same(self, turn):
        return self.expected(0, 0)

    def library_changed(self, turn):
        self.written(turn + 1)
        return self.expected(turn + 1, 0)

    def page_changed(self, turn):
        self.paged(turn + 1)
        return self.expected(0, turn + 1)

    def manifest_changed(self, turn):
        (self.root / "Cargo.toml").write_text(self.TOP + f"\n# turn {turn}\n")
        return self.expected(0, 0)


class Vendored:
    REGISTRY = Path.home() / ".cargo" / "registry" / "src" / "index.crates.io-1949cf8c6b5b557f"
    TOOLCHAIN = '[toolchain]\nchannel = "nightly-2026-11-14"\n'
    MAIN = 'fn main() {\n    println!("{}", vendored_page::run());\n}\n'

    def __init__(self, places, folder, call):
        self.places = places
        self.folder = folder
        self.name, self.version = folder.rsplit("-", 1)
        self.call = call
        place = places.run / f"vendored-{folder}"
        if place.exists():
            shutil.rmtree(place)
        vendor = place / "vendor"
        shutil.copytree(self.REGISTRY / folder, vendor / folder, ignore=shutil.ignore_patterns(".cargo-ok", ".cargo_vcs_info.json"))
        (vendor / folder / ".cargo-checksum.json").write_text(json.dumps({"files": {}, "package": "0" * 64}))
        self.home = place / "cargo-home"
        self.home.mkdir(parents=True)
        (self.home / "config.toml").write_text(f'[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "{vendor}"\n')
        self.root = place / "site"
        (self.root / "src").mkdir(parents=True)
        (self.root / "Cargo.toml").write_text(
            f'[package]\nname = "vendored-page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\n{self.name} = "={self.version}"\n'
        )
        (self.root / "rust-toolchain.toml").write_text(self.TOOLCHAIN)
        (self.root / "src" / "main.rs").write_text(self.MAIN)
        self.page = self.root / "index.rs"
        self.text = f"pub fn run() -> String {{\n    {call}\n}}\n"
        self.page.write_text(self.text)
        self.cargo(["generate-lockfile", "--offline"])
        self.sources = sum(file.stat().st_size for file in (vendor / folder).rglob("*.rs"))
        self.files = len(list((vendor / folder).rglob("*.rs")))

    def cargo(self, arguments):
        environment = dict(os.environ, CARGO_HOME=str(self.home), CARGO_TARGET_DIR=str(self.root.parent / "native"))
        done = subprocess.run(["cargo", *arguments, "--manifest-path", str(self.root / "Cargo.toml")], env=environment, capture_output=True, text=True)
        if done.returncode != 0:
            raise SystemExit(f"cargo {' '.join(arguments)} failed:\n{done.stderr}")
        return done.stdout.strip()

    def native(self):
        return self.cargo(["run", "--offline", "--locked", "-q"])

    def described(self):
        return f"a page that calls `{self.call}`, with {self.name} {self.version} ({self.files} files, {self.sources // 1024} KiB of Rust) from a directory source"


class Cargo:
    SWITCHED = [
        "unstable.codegen-backend=false", "unstable.profile-rustflags=false", "unstable.host-config=false",
        "unstable.target-applies-to-host=false", "unstable.bindeps=false", "unstable.dual-proc-macros=false",
        "unstable.json-target-spec=false", "unstable.panic-immediate-abort=false", "unstable.public-dependency=false",
        "unstable.section-timings=false", "unstable.hint-min-opt-level=false", "unstable.profile-hint-mostly-unused=false",
        "unstable.unstable-options=false",
    ]

    def __init__(self, places, place):
        self.places = places
        self.place = place
        self.place.mkdir(parents=True, exist_ok=True)

    def environment(self):
        untargeted = self.place / "no-target-specifications"
        untargeted.mkdir(exist_ok=True)
        environment = {key: value for key, value in os.environ.items() if key not in ("RUSTFLAGS", "CARGO_BUILD_TARGET", "RUSTUP_TOOLCHAIN")}
        environment.update(
            RUSTC=str(self.places.sysroot / "bin" / "rustc"),
            CARGO_ENCODED_RUSTFLAGS=f"-Zalways-encode-mir\x1f--sysroot\x1f{self.places.library()}",
            RUST_TARGET_PATH=str(untargeted),
            CARGO_TARGET_DIR=str(self.place),
            CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER="/nonexistent/rusterpret-links-no-native-code",
            RUSTC_WRAPPER="",
            RUSTC_WORKSPACE_WRAPPER="",
        )
        return environment

    def call(self, root, flags, arguments):
        command = [str(self.places.sysroot / "bin" / "cargo"), *flags]
        for setting in self.SWITCHED:
            command += ["--config", setting]
        command += arguments
        began = time.perf_counter()
        done = subprocess.run(command, cwd=root, env=self.environment(), capture_output=True, text=True)
        return done, (time.perf_counter() - began) * 1000

    def check(self, root, package):
        arguments = ["check", "--frozen", "--message-format=json", "--target", self.places.host, "--manifest-path", str(root / "Cargo.toml"), "-p", package]
        done, taken = self.call(root, ["-Zallow-features="], arguments)
        artifacts = {}
        fresh = {}
        for line in done.stdout.splitlines():
            message = json.loads(line)
            if message.get("reason") == "compiler-artifact":
                name = message["target"]["name"]
                artifacts[name] = [file for file in message["filenames"] if file.endswith(".rmeta")][0]
                fresh[name] = message.get("fresh")
        if done.returncode != 0:
            raise SystemExit(done.stderr[-3000:])
        return artifacts, fresh, taken

    def plan(self, root, package):
        arguments = ["check", "--frozen", "--unit-graph", "--target", self.places.host, "--manifest-path", str(root / "Cargo.toml"), "-p", package]
        done, taken = self.call(root, ["-Zallow-features=unstable-options", "-Zunstable-options"], arguments)
        return json.loads(done.stdout), taken

    def metadata(self, root):
        arguments = ["metadata", "--format-version", "1", "--frozen", "--filter-platform", self.places.host, "--manifest-path", str(root / "Cargo.toml")]
        done, taken = self.call(root, ["-Zallow-features="], arguments)
        return json.loads(done.stdout), taken


class Rustc:
    def __init__(self, places, out):
        self.places = places
        self.out = out
        self.out.mkdir(parents=True, exist_ok=True)

    def library(self, source, metadata="probe"):
        command = [
            str(self.places.sysroot / "bin" / "rustc"), "--crate-name", "mylib", "--edition=2024", "--crate-type", "lib",
            "--emit=dep-info,metadata", "-C", "debuginfo=2", "-C", "debug-assertions=on", "-C", f"metadata={metadata}",
            "--out-dir", str(self.out), "--target", self.places.host, "-Zalways-encode-mir", "--sysroot", str(self.places.library()),
            str(source),
        ]
        began = time.perf_counter()
        done = subprocess.run(command, capture_output=True, text=True)
        taken = (time.perf_counter() - began) * 1000
        if done.returncode != 0:
            raise SystemExit(done.stderr[-3000:])
        return self.out / "libmylib.rmeta", taken


class Wire:
    @staticmethod
    def text(value):
        data = value.encode()
        return struct.pack("<Q", len(data)) + data

    @staticmethod
    def texts(values):
        return struct.pack("<Q", len(values)) + b"".join(Wire.text(value) for value in values)

    @staticmethod
    def job(path, source, root, options):
        return (
            Wire.text(path) + Wire.text(source) + Wire.text(str(root)) + Wire.text("") + struct.pack("<I", 0)
            + Wire.text("2024") + Wire.texts(options) + Wire.texts([])
        )


class Worker:
    def __init__(self, places):
        self.places = places
        self.process = subprocess.Popen(
            [str(places.rusterpret), "--worker", str(places.library())], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            env=dict(os.environ, RUSTERPRET_CACHE=str(places.cache)),
        )

    def prepare(self, root, options):
        source = (root / "index.rs").read_text()
        body = Wire.job("index.rs", source, root, options)
        began = time.perf_counter()
        self.process.stdin.write(struct.pack("<Q", len(body)) + body)
        self.process.stdin.flush()
        size = struct.unpack("<Q", self.process.stdout.read(8))[0]
        answer = self.process.stdout.read(size)
        taken = (time.perf_counter() - began) * 1000
        if answer[0] != 0:
            length = struct.unpack("<Q", answer[2:10])[0]
            return None, answer[10:10 + length].decode(errors="replace"), taken
        return answer[1:], "", taken

    def end(self):
        self.process.stdin.close()
        self.process.wait(timeout=30)


class Engine:
    def __init__(self, places):
        self.places = places

    def run(self, program):
        file = self.places.run / "program.bin"
        file.write_bytes(program)
        done = subprocess.run([str(self.places.engine), "call", str(file), "once"], input="\n", capture_output=True, text=True)
        fields = done.stdout.strip().split("\t")
        return fields[4] if len(fields) > 4 else done.stdout + done.stderr


class Server:
    def __init__(self, places, folder):
        self.places = places
        self.folder = folder
        self.process = None

    def __enter__(self):
        self.log = open(self.places.run / "server.log", "w")
        environment = dict(os.environ, RUSTERPRET_CACHE=str(self.places.cache), RUSTERPRET_TETHER="1")
        self.process = subprocess.Popen(
            [str(self.places.rusterpret), "serve", str(self.folder), "--port", str(self.places.port)],
            stdin=subprocess.PIPE, stdout=self.log, stderr=subprocess.STDOUT, env=environment,
        )
        deadline = time.monotonic() + 120
        while True:
            with socket.socket() as probe:
                if probe.connect_ex(("127.0.0.1", self.places.port)) == 0:
                    break
            if time.monotonic() > deadline or self.process.poll() is not None:
                raise SystemExit("the server did not start")
            time.sleep(0.05)
        return self

    def get(self, path="/"):
        began = time.perf_counter()
        connection = http.client.HTTPConnection("127.0.0.1", self.places.port, timeout=120)
        connection.request("GET", path)
        answer = connection.getresponse()
        body = answer.read().decode(errors="replace")
        connection.close()
        return answer.status, body, (time.perf_counter() - began) * 1000

    def __exit__(self, *_):
        self.process.stdin.close()
        self.process.wait(timeout=30)
        self.log.close()


class Probe:
    ROUNDS = 10

    def __init__(self):
        self.places = Places()
        self.engine = Engine(self.places)

    def options(self, artifacts):
        rmeta = artifacts["mylib"]
        return ["--extern", f"mylib={rmeta}", "-L", f"dependency={Path(rmeta).parent}"]

    def today(self):
        sheet = Sheet(self.places, "today", "What 0.1.15 answers for a page whose project names a local library")
        copy = Copy(self.places, "today")
        native = subprocess.run(
            ["cargo", "run", "-q", "--offline", "--manifest-path", str(copy.root / "Cargo.toml")],
            capture_output=True, text=True, env=dict(os.environ, CARGO_TARGET_DIR=str(self.places.run / "native")),
        )
        sheet.add(f"cargo run of the project: {native.stdout.strip()}")
        copy.body(2)
        native = subprocess.run(
            ["cargo", "run", "-q", "--offline", "--manifest-path", str(copy.root / "Cargo.toml")],
            capture_output=True, text=True, env=dict(os.environ, CARGO_TARGET_DIR=str(self.places.run / "native")),
        )
        sheet.add(f"cargo run after `self.start + 1` became `self.start + 2` in mylib: {native.stdout.strip()}")
        copy.body(1)
        with Server(self.places, copy.root) as server:
            status, body, _ = server.get()
            sheet.add(f"rusterpret serve of the project, GET /: {status}")
            for line in body.strip().splitlines():
                sheet.add("  " + line)
        sheet.write()

    def cargo(self):
        sheet = Sheet(self.places, "cargo", "Way 1: cargo check prepares the local library, as 0.1.15 prepares a library from crates.io")
        copy = Copy(self.places, "cargo")
        cargo = Cargo(self.places, self.places.run / "cargo-target")
        metadata, taken = cargo.metadata(copy.root)
        local = [package for package in metadata["packages"] if package["source"] is None]
        sheet.add(f"cargo metadata: {taken:.0f} ms; packages without a source (path): {', '.join(package['id'] for package in local)}")
        plan, taken = cargo.plan(copy.root, "mylib")
        for unit in plan["units"]:
            sheet.add(f"cargo check --unit-graph -p mylib ({taken:.0f} ms): unit {unit['pkg_id']}, mode {unit['mode']}, kinds {unit['target']['kind']}, platform {unit.get('platform')}")
        artifacts, fresh, taken = cargo.check(copy.root, "mylib")
        sheet.add(f"first cargo check -p mylib: {taken:.0f} ms, rmeta {artifacts['mylib']}")
        first = artifacts["mylib"]
        depinfo = Path(first).parent / (Path(first).stem.removeprefix("lib") + ".d")
        if depinfo.exists():
            sheet.add("its dep-info, relative to the root of the project:")
            for line in depinfo.read_text().splitlines()[:1]:
                sheet.add("  " + line.split(": ", 1)[-1][:200])
        same, edited = [], []
        for turn in range(self.ROUNDS):
            artifacts, fresh, taken = cargo.check(copy.root, "mylib")
            same.append(taken)
            copy.body(2 + turn % 2)
            artifacts, fresh, taken = cargo.check(copy.root, "mylib")
            edited.append(taken)
            if artifacts["mylib"] != first or fresh.get("mylib"):
                sheet.add(f"  turn {turn}: rmeta {artifacts['mylib']}, fresh {fresh.get('mylib')}")
        sheet.add(f"cargo check -p mylib with nothing changed: {Spread.of(same)}")
        sheet.add(f"cargo check -p mylib after a change of one function body: {Spread.of(edited)}")
        sheet.add(f"the rmeta keeps its name after a change of the body: {artifacts['mylib'] == first}")
        sheet.add(f"the last body in the rmeta: self.start + {2 + (self.ROUNDS - 1) % 2}")
        for keep in (True, False):
            moved = Copy(self.places, "cargo-moved", keep_times=keep)
            artifacts, fresh, taken = cargo.check(moved.root, "mylib")
            times = "the times of the files kept (copy2)" if keep else "new times of the files"
            worker = Worker(self.places)
            program, report, _ = worker.prepare(moved.root, self.options(artifacts))
            worker.end()
            value = Engine(self.places).run(program) if program else report
            sheet.add(f"the project with body `self.start + 1` in another folder, {times}, same target folder: rmeta {Path(artifacts['mylib']).name}, fresh {fresh.get('mylib')}, {taken:.0f} ms, a new analysis process runs it as {value} (native 1)")
        sheet.write()

    def rustc(self):
        sheet = Sheet(self.places, "rustc", "Way 2: the library compiled as a second crate without cargo (rustc as its own process, an upper bound)")
        copy = Copy(self.places, "rustc")
        rustc = Rustc(self.places, self.places.run / "rustc-out")
        times = []
        for turn in range(self.ROUNDS):
            copy.body(1 + turn % 2)
            _, taken = rustc.library(copy.library)
            times.append(taken)
        sheet.add(f"rustc --emit=dep-info,metadata -Zalways-encode-mir of mylib, after a change each time: {Spread.of(times)}")
        empty = self.places.run / "empty.rs"
        empty.write_text("")
        starts = []
        for _ in range(self.ROUNDS):
            began = time.perf_counter()
            subprocess.run(
                [str(self.places.sysroot / "bin" / "rustc"), "--crate-type", "lib", "--emit=metadata", "--crate-name", "empty",
                 "--out-dir", str(self.places.run), "--sysroot", str(self.places.library()), str(empty)],
                capture_output=True, check=True,
            )
            starts.append((time.perf_counter() - began) * 1000)
        sheet.add(f"rustc of an empty crate, the cost of the process and of loading the standard library: {Spread.of(starts)}")
        sheet.write()

    def stale(self):
        sheet = Sheet(self.places, "stale", "A changed body under the same name: does one analysis process run the old translation?")
        sheet.add("one `rusterpret --worker` of 0.1.15 prepares index.rs twice with --extern mylib=<rmeta>; between the two, only the body of Counter::next changes and cargo check runs again")
        sheet.add()
        for way, moved in (("same folder of the project, so the same rmeta name and -C metadata", False), ("the project copied to a new folder each time, as the private copy of 0.1.15 is", True)):
            cargo = Cargo(self.places, self.places.run / ("stale-target-moved" if moved else "stale-target"))
            copy = Copy(self.places, "stale-a")
            worker = Worker(self.places)
            artifacts, _, _ = cargo.check(copy.root, "mylib")
            program, report, taken = worker.prepare(copy.root, self.options(artifacts))
            first = self.engine.run(program) if program else report
            sheet.add(f"{way}:")
            sheet.add(f"  1st preparation ({taken:.0f} ms): run() = {first}, rmeta {Path(artifacts['mylib']).name}")
            if moved:
                copy = Copy(self.places, "stale-b")
            copy.body(2)
            native = subprocess.run(
                ["cargo", "run", "-q", "--offline", "--manifest-path", str(copy.root / "Cargo.toml")],
                capture_output=True, text=True, env=dict(os.environ, CARGO_TARGET_DIR=str(self.places.run / "native")),
            ).stdout.strip()
            artifacts, _, _ = cargo.check(copy.root, "mylib")
            program, report, taken = worker.prepare(copy.root, self.options(artifacts))
            second = self.engine.run(program) if program else report
            sheet.add(f"  2nd preparation after the change ({taken:.0f} ms): run() = {second}, native {native}, rmeta {Path(artifacts['mylib']).name}")
            sheet.add(f"  {'STALE: the old body ran' if second != native else 'the new body ran'}")
            fresh = Worker(self.places)
            program, report, taken = fresh.prepare(copy.root, self.options(artifacts))
            sheet.add(f"  a new analysis process ({taken:.0f} ms): run() = {self.engine.run(program) if program else report}")
            fresh.end()
            worker.end()
        sheet.write()

    def loop(self):
        sheet = Sheet(self.places, "loop", "The whole cycle of way 1 by hand: a change of the library, cargo check, the analysis of the unchanged page, the run")
        cargo = Cargo(self.places, self.places.run / "loop-target")
        rustc = Rustc(self.places, self.places.run / "loop-rustc")
        for way in ("cargo", "rustc"):
            times, checks, analyses, values = [], [], [], []
            for turn in range(self.ROUNDS):
                copy = Copy(self.places, f"loop-{way}-{turn}")
                copy.body(2 + turn)
                worker = Worker(self.places)
                if way == "cargo":
                    artifacts, _, _ = cargo.check(copy.root, "mylib")
                    worker.prepare(copy.root, self.options(artifacts))
                    copy.body(3 + turn)
                    began = time.perf_counter()
                    artifacts, _, check = cargo.check(copy.root, "mylib")
                    options = self.options(artifacts)
                else:
                    rmeta, _ = rustc.library(copy.library, metadata=f"turn{turn}a")
                    worker.prepare(copy.root, ["--extern", f"mylib={rmeta}"])
                    copy.body(3 + turn)
                    began = time.perf_counter()
                    rmeta, check = rustc.library(copy.library, metadata=f"turn{turn}b")
                    options = ["--extern", f"mylib={rmeta}"]
                program, report, analysis = worker.prepare(copy.root, options)
                times.append((time.perf_counter() - began) * 1000)
                checks.append(check)
                analyses.append(analysis)
                values.append((self.engine.run(program) if program else report, 3 + turn + 0))
                worker.end()
            wrong = [found for found, wanted in values if found != str(wanted)]
            sheet.add(f"way {way}: library {Spread.of(checks)}")
            sheet.add(f"          analysis of the unchanged page {Spread.of(analyses)}")
            sheet.add(f"          together {Spread.of(times)}; values not equal to native: {len(wrong)} {wrong[:3]}")
        sheet.write()

    def references(self):
        sheet = Sheet(self.places, "references", "References on the same machine with 0.1.15: a change of the page, and a change of Cargo.toml")
        folder = self.places.run / "reference-page"
        shutil.rmtree(folder, ignore_errors=True)
        folder.mkdir()
        page = folder / "index.rs"
        page.write_text("pub fn run() -> i32 {\n    1\n}\n")
        with Server(self.places, folder) as server:
            server.get()
            times = []
            for turn in range(self.ROUNDS * 2):
                page.write_text(f"pub fn run() -> i32 {{\n    {turn + 2}\n}}\n")
                status, body, taken = server.get()
                times.append(taken)
            sheet.add(f"a one-file page without a project, after a change of the page: {Spread.of(times)}")
        crate = self.places.run / "reference-crate"
        shutil.rmtree(crate, ignore_errors=True)
        shutil.copytree(self.places.repository / "research" / "2026-12-04-first-crate" / "project", crate)
        manifest = crate / "Cargo.toml"
        original = manifest.read_text()
        with Server(self.places, crate) as server:
            server.get()
            times = []
            for turn in range(self.ROUNDS):
                manifest.write_text(original + "\n" * (turn + 1))
                status, body, taken = server.get()
                times.append(taken)
            sheet.add(f"the strsim project, after a change of Cargo.toml (empty lines at its end): {Spread.of(times)}, last answer {status} {body.strip()}")
            times = []
            page = crate / "index.rs"
            text = page.read_text()
            for turn in range(self.ROUNDS):
                page.write_text(text + "\n" * (turn + 1))
                status, body, taken = server.get()
                times.append(taken)
            sheet.add(f"the strsim project, after a change of the page: {Spread.of(times)}")
        sheet.write()

    def timed(self, sheet, project, described):
        rounds = 40
        cpu = next((line.split(":", 1)[1].strip() for line in Path("/proc/cpuinfo").read_text().splitlines() if line.startswith("model name")), "unknown")
        memory = next((line.split(":", 1)[1].strip() for line in Path("/proc/meminfo").read_text().splitlines() if line.startswith("MemTotal")), "unknown")
        version = next((line.split(" = ", 1)[1].strip('"') for line in (self.places.repository / "Cargo.toml").read_text().splitlines() if line.startswith("version = ")), "unknown")
        commit = subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=self.places.repository, capture_output=True, text=True).stdout.strip()
        sheet.add(f"hardware: {cpu}, {os.cpu_count()} logical cores, {memory} memory")
        sheet.add(f"program: rusterpret {version} from Cargo.toml, release build of commit {commit}" if not self.places.label else f"program: {self.places.rusterpret} (label {self.places.label}); the repository is at commit {commit}")
        sheet.add(f"project: {described}")
        sheet.add(f"rounds per kind: {rounds}, one request at a time, each change written just before its request")
        sheet.add("")
        with Server(self.places, project.root) as server:
            status, body, taken = server.get()
            sheet.add(f"first request after the start, the first analysis of library and page (cargo ran before the server listened): {status} {body.strip()} in {taken:.1f} ms")
            times = {"unchanged": [], "library": [], "page": [], "manifest": []}
            wrong = []
            changes = {"unchanged": project.same, "library": project.library_changed, "page": project.page_changed, "manifest": project.manifest_changed}
            for kind, change in changes.items():
                project.rest(0)
                server.get()
                for turn in range(rounds):
                    expected = change(turn)
                    status, body, taken = server.get()
                    times[kind].append(taken)
                    if (status, body.strip()) != (200, expected):
                        wrong.append((kind, status, body.strip()[:80], expected))
        names = {
            "unchanged": "unchanged request",
            "library": "change of one function of the local library",
            "page": "change of the page",
            "manifest": "change of Cargo.toml (a comment), with cargo",
        }
        for kind, taken in times.items():
            sheet.add(f"{names[kind]}: {Spread.of(taken)}")
        log = (self.places.run / "server.log").read_text()
        kept = [line.split("(ready, ")[1].split(" sent")[0] for line in log.splitlines() if "library functions kept" in line]
        sheet.add("")
        sheet.add(f"the last preparation of the page in the log: {kept[-1] if kept else '-'} sent")
        sheet.add(f"preparations of the dependencies with cargo in the log: {log.count('prepared the dependencies of')}")
        sheet.add(f"answers that differed from the expected value: {len(wrong)} {wrong[:3]}")
        sheet.write()

    def served(self):
        sheet = Sheet(self.places, "served", "Way 2 in the server: the time from a change to the answer, for a change of the library, of the page and of Cargo.toml")
        self.timed(sheet, Copy(self.places, "served"), "project/, a page of 3 lines and a library of 13 lines with 2 functions, both used")

    def large(self):
        sheet = Sheet(self.places, "large", "Way 2 in the server with a library of some hundred functions: the time from a change to the answer")
        project = Large(self.places, "large")
        sheet.add(f"cargo run of the generated project: {project.native()}, computed by probe.py: {project.expected(0, 0)}")
        project.library_changed(4)
        sheet.add(f"cargo run after a change of f0: {project.native()}, computed by probe.py: {project.expected(5, 0)}")
        self.timed(sheet, project, project.described())

    def chosen(self):
        folder = os.environ.get("PROBE_CRATE", "pxfm-0.1.30")
        call = os.environ.get("PROBE_CALL", 'format!("{:.6}", pxfm::f_cbrt(27.0) + pxfm::f_sin(0.5))')
        return folder, Vendored(self.places, folder, call)

    def started(self):
        folder, project = self.chosen()
        starts = int(os.environ.get("PROBE_STARTS", "15"))
        sheet = Sheet(self.places, f"start-{folder}", "A page with a large crate from crates.io: the first request after each of several starts of the server")
        expected = project.native()
        sheet.add(f"program: {self.places.rusterpret}")
        sheet.add(f"project: {project.described()}")
        sheet.add(f"cargo run: {expected}")
        sheet.add(f"starts: {starts} after one that is not counted, each followed by one request, which is the first analysis of the page")
        sheet.add("")
        environment = dict(os.environ)
        os.environ["CARGO_HOME"] = str(project.home)
        times, wrong = [], 0
        try:
            for turn in range(starts + 1):
                with Server(self.places, project.root) as server:
                    status, body, taken = server.get()
                    wrong += (status, body.strip()) != (200, expected)
                    if turn:
                        times.append(taken)
        finally:
            os.environ.clear()
            os.environ.update(environment)
        sheet.add(f"first request after a start: {Spread.of(times)}")
        sheet.add(f"answers that differed from cargo run: {wrong}")
        sheet.write()

    def vendored(self):
        folder, project = self.chosen()
        sheet = Sheet(self.places, f"crate-{folder}", "A page with a large crate from crates.io: the time of an unchanged request and of the first request after a change of the page")
        rounds = 40
        expected = project.native()
        cpu = next((line.split(":", 1)[1].strip() for line in Path("/proc/cpuinfo").read_text().splitlines() if line.startswith("model name")), "unknown")
        sheet.add(f"hardware: {cpu}, {os.cpu_count()} logical cores")
        sheet.add(f"program: {self.places.rusterpret}")
        sheet.add(f"project: {project.described()}")
        sheet.add(f"cargo run: {expected}")
        sheet.add(f"rounds per kind: {rounds}, one request at a time, each change written just before its request")
        sheet.add("")
        environment = dict(os.environ)
        os.environ["CARGO_HOME"] = str(project.home)
        try:
            with Server(self.places, project.root) as server:
                status, body, taken = server.get()
                sheet.add(f"first request after the start: {status} {body.strip()[:120]} in {taken:.1f} ms")
                times = {"unchanged": [], "page": []}
                wrong = 0
                for turn in range(rounds):
                    status, body, taken = server.get()
                    times["unchanged"].append(taken)
                    wrong += (status, body.strip()) != (200, expected)
                for turn in range(rounds):
                    project.page.write_text(project.text + "\n" * (turn + 1))
                    status, body, taken = server.get()
                    times["page"].append(taken)
                    wrong += (status, body.strip()) != (200, expected)
        finally:
            os.environ.clear()
            os.environ.update(environment)
        sheet.add(f"unchanged request: {Spread.of(times['unchanged'])}")
        sheet.add(f"first request after a change of the page: {Spread.of(times['page'])}")
        sheet.add(f"answers that differed from cargo run: {wrong}")
        sheet.write()

    def resident(self, process):
        for line in Path(f"/proc/{process}/status").read_text().splitlines():
            if line.startswith("VmRSS:"):
                return int(line.split()[1])
        return 0

    def children(self, process):
        found = []
        for entry in Path("/proc").iterdir():
            if not entry.name.isdigit():
                continue
            try:
                fields = (entry / "stat").read_text().rsplit(")", 1)[1].split()
            except OSError:
                continue
            if int(fields[1]) == process:
                found.append(int(entry.name))
        return found

    def memory(self):
        changes = int(os.environ.get("PROBE_CHANGES", "1000"))
        sheet = Sheet(self.places, "memory", f"Way 2 in the server: the memory of the server and of its analysis processes over {changes:,} changes of one function of the local library")
        commit = subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=self.places.repository, capture_output=True, text=True).stdout.strip()
        built = f"release build of commit {commit}" if not self.places.label else f"{self.places.rusterpret} (label {self.places.label}); the repository is at commit {commit}"
        sheet.add(f"{built}; VmRSS from /proc, in KiB, one request after each change")
        sheet.add("")
        project = Large(self.places, "memory")
        sheet.add(f"project: {project.described()}")
        with Server(self.places, project.root) as server:
            status, body, _ = server.get()
            wrong = 0
            for turn in range(changes + 1):
                if turn:
                    expected = project.library_changed(turn)
                    status, body, _ = server.get()
                    wrong += (status, body.strip()) != (200, expected)
                if turn in (0, 1, 10, 25, 50, 75, 100, 250, 500, 750, 1000):
                    workers = self.children(server.process.pid)
                    sizes = ", ".join(str(self.resident(worker)) for worker in workers)
                    sheet.add(f"after {turn} changes: server {self.resident(server.process.pid)}, analysis processes [{sizes}]")
        log = (self.places.run / "server.log").read_text()
        kept = [line.split("(ready, ")[1].split(" library functions kept")[0] for line in log.splitlines() if "library functions kept" in line]
        sheet.add("")
        if kept:
            sheet.add(f"library functions kept at the first, second and last preparation: {kept[0]}, {kept[1] if len(kept) > 1 else '-'}, {kept[-1]}")
        sheet.add(f"answers that differed from the expected value: {wrong}")
        sheet.write()

    def main(self, steps):
        for step in steps:
            getattr(self, step)()


Probe().main(sys.argv[1:])
