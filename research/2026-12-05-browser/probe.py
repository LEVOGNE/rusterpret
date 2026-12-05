import http.client
import os
import re
import shutil
import socket
import statistics
import struct
import subprocess
import sys
import time
import urllib.parse
from pathlib import Path


class Places:
    def __init__(self):
        temp = os.environ.get("TMPDIR")
        if not temp:
            raise SystemExit("TMPDIR must name a folder outside the repository")
        self.here = Path(__file__).resolve().parent
        self.repository = self.here.parent.parent
        self.temp = Path(temp)
        self.run = self.temp / "run"
        self.cache = self.temp / "cache"
        self.results = self.here / "results"
        self.run.mkdir(parents=True, exist_ok=True)
        self.results.mkdir(exist_ok=True)
        first = int(os.environ.get("AZ5_PORT_FIRST", "21100"))
        self.model_port = first
        self.server_port = first + 1
        self.rusterpret = self.repository / "target" / "release" / "rusterpret"
        self.probe = self.temp / "target-probe" / "release" / "probe"
        self.environment = dict(os.environ, RUSTERPRET_CACHE=str(self.cache))

    def sysroot(self):
        found = subprocess.run(
            ["rustc", "--print", "sysroot"], cwd=self.repository, capture_output=True, text=True, check=True
        )
        return Path(found.stdout.strip())

    def module(self, name):
        return self.run / f"{name}.wasm"

    def library(self):
        ready = sorted(self.cache.glob("*/ready"))
        if not ready:
            raise SystemExit("no prepared library: start the server once (probe.py build)")
        return ready[-1].parent / "library"


class Machine:
    HEAVY = ("measure.py", "testctl.py")

    @staticmethod
    def others():
        found = []
        for entry in Path("/proc").iterdir():
            if not entry.name.isdigit() or int(entry.name) == os.getpid():
                continue
            try:
                words = (entry / "cmdline").read_bytes().decode("utf-8", "replace").split("\0")
            except OSError:
                continue
            names = [Path(word).name for word in words[:4] if Path(word).name in Machine.HEAVY]
            if names:
                found.append(f"process {entry.name}: {names[0]}")
        return found

    @staticmethod
    def described():
        model = "unknown"
        for line in Path("/proc/cpuinfo").read_text().splitlines():
            if line.startswith("model name"):
                model = line.split(":", 1)[1].strip()
                break
        load = ", ".join(f"{value:.2f}" for value in os.getloadavg())
        node = subprocess.run(["node", "--version"], capture_output=True, text=True).stdout.strip()
        system = subprocess.run(["uname", "-sr"], capture_output=True, text=True).stdout.strip()
        others = Machine.others()
        return [
            f"machine: {model}, {os.cpu_count()} logical processors, {system}, Node {node}",
            f"load average (1, 5, 15 min): {load}",
            f"measurements or test runs of other threads at this moment: {len(others)}",
        ] + [f"  {line}" for line in others]

    @staticmethod
    def quiet():
        others = Machine.others()
        if others:
            raise SystemExit("another thread measures or tests, no heavy run now:\n" + "\n".join(others))


class Builds:
    VARIANTS = {
        "wasm32": ("wasm32-unknown-unknown", None),
        "wasm32cut": ("wasm32-unknown-unknown", "cut"),
        "wasm64": ("wasm64-unknown-unknown", None),
    }

    def __init__(self, places):
        self.places = places

    def program(self):
        subprocess.run(["cargo", "build", "--release"], cwd=self.places.repository, check=True)

    def tool(self):
        environment = dict(os.environ, CARGO_TARGET_DIR=str(self.places.temp / "target-probe"))
        subprocess.run(["cargo", "build", "--release"], cwd=self.places.here, env=environment, check=True)

    def module(self, name):
        target, addresses = self.VARIANTS[name]
        sysroot = self.places.sysroot()
        folder = self.places.temp / f"target-{name}"
        environment = dict(
            os.environ,
            CARGO_HOME=str(self.places.temp / "cargo-home"),
            RUSTC=str(sysroot / "bin" / "rustc"),
        )
        if addresses:
            environment["RUSTERPRET_BROWSER_ADDRESSES"] = addresses
        vendor = sysroot / "lib" / "rustlib" / "src" / "rust" / "library" / "vendor"
        command = [
            str(sysroot / "bin" / "cargo"),
            "build",
            "--release",
            "--lib",
            "--offline",
            "-Zbuild-std=std,panic_abort",
            "--target",
            target,
            "--target-dir",
            str(folder),
            "--config",
            'source.crates-io.replace-with="vendored"',
            "--config",
            f'source.vendored.directory="{vendor}"',
        ]
        began = time.monotonic()
        subprocess.run(command, cwd=self.places.here, env=environment, check=True)
        built = folder / target / "release" / "rusterpret_browser.wasm"
        shutil.copyfile(built, self.places.module(name))
        return time.monotonic() - began

    def all(self):
        Machine.quiet()
        self.program()
        self.tool()
        for name in self.VARIANTS:
            seconds = self.module(name)
            size = self.places.module(name).stat().st_size
            print(f"{name}: {size} bytes, built in {seconds:.1f} s")
        with Served(self.places, self.places.here / "cases"):
            print(f"library: {self.places.library()}")


class Served:
    def __init__(self, places, folder):
        self.places = places
        self.folder = folder
        self.port = places.server_port
        self.process = None
        self.log = None

    def listening(self):
        with socket.socket() as probe:
            probe.settimeout(0.5)
            return probe.connect_ex(("127.0.0.1", self.port)) == 0

    def __enter__(self):
        if self.listening():
            raise SystemExit(f"port {self.port} is taken")
        self.log = open(self.places.run / "served.log", "w")
        environment = dict(self.places.environment, RUSTERPRET_TETHER="1")
        command = [str(self.places.rusterpret), "serve", str(self.folder), "--port", str(self.port)]
        self.process = subprocess.Popen(
            command, stdin=subprocess.PIPE, stdout=self.log, stderr=subprocess.STDOUT, env=environment
        )
        deadline = time.monotonic() + 180
        while not self.listening():
            if self.process.poll() is not None or time.monotonic() > deadline:
                raise SystemExit("the server did not start, see " + self.log.name)
            time.sleep(0.1)
        return self

    def get(self, page, values):
        query = urllib.parse.urlencode(values)
        connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=300)
        connection.request("GET", f"/{page}?{query}")
        answer = connection.getresponse()
        body = answer.read().decode("utf-8", "replace")
        connection.close()
        return answer.status, dict(answer.getheaders()), body

    def __exit__(self, *_):
        self.process.stdin.close()
        try:
            self.process.wait(timeout=15)
        except subprocess.TimeoutExpired:
            self.process.terminate()
            self.process.wait(timeout=15)
        self.log.close()
        if self.listening():
            raise SystemExit(f"port {self.port} is still taken after the server {self.process.pid} ended")


class Row:
    MARKS = {"n": "\n", "t": "\t", "r": "\r", "\\": "\\"}

    def __init__(self, status, text, steps=None, printed=""):
        self.status = status
        self.text = text
        self.steps = steps
        self.printed = printed

    @staticmethod
    def plain(text):
        return re.sub(r"\\(.)", lambda found: Row.MARKS.get(found.group(1), found.group(1)), text)

    @staticmethod
    def of(line):
        fields = line.split("\t")
        if len(fields) != 6:
            return Row(0, f"no row: {line[:200]}")
        return Row(int(float(fields[1])), Row.plain(fields[4]), int(float(fields[3])), Row.plain(fields[5]))

    def shown(self):
        steps = "" if self.steps is None else f" steps {self.steps}"
        return f"{self.status}{steps} {self.text!r}"


class Native:
    WRAPPER = """#[path = "{path}"]
mod page;
{root}

use std::cell::RefCell;
use std::io::{{BufRead, Write}};

thread_local! {{
    static LAST: RefCell<String> = const {{ RefCell::new(String::new()) }};
}}

fn main() {{
    std::panic::set_hook(Box::new(|info| LAST.with_borrow_mut(|last| *last = info.to_string())));
    let mut out = std::fs::File::create(std::env::args().nth(1).unwrap()).unwrap();
    for line in std::io::stdin().lock().lines() {{
        let line = line.unwrap();
        let fields: Vec<&str> = if line.is_empty() {{ Vec::new() }} else {{ line.split('\\t').collect() }};
        let outcome = std::panic::catch_unwind(|| page::run({arguments}).to_string());
        let (kind, text) = match outcome {{
            Ok(text) => ("200", text),
            Err(_) => ("500", LAST.with_borrow(|last| last.clone())),
        }};
        let text = text.replace('\\\\', "\\\\\\\\").replace('\\n', "\\\\n").replace('\\t', "\\\\t").replace('\\r', "\\\\r");
        writeln!(out, "{{kind}}\\t{{text}}").unwrap();
    }}
}}
"""

    def __init__(self, places):
        self.places = places

    @staticmethod
    def parameters(case):
        found = re.search(r"pub fn run\((.*?)\)\s*->", case.read_text(), re.S)
        pairs = [part.split(":") for part in found.group(1).split(",") if part.strip()]
        return [(name.strip(), kind.strip()) for name, kind in pairs]

    def binary(self, case):
        taken = []
        for index, (_, kind) in enumerate(self.parameters(case)):
            taken.append(f"fields[{index}]" if kind == "&str" else f"fields[{index}].parse::<{kind}>().unwrap()")
        folder = self.places.run / "native" / case.stem
        folder.mkdir(parents=True, exist_ok=True)
        main = folder / "main.rs"
        root = "use page::support;" if Libm.SUPPORT in case.read_text() else ""
        main.write_text(self.WRAPPER.format(path=case, root=root, arguments=", ".join(taken)))
        binary = folder / "reference"
        command = ["rustc", "--edition=2024", "-C", "overflow-checks=on", "-C", "debug-assertions=on"]
        subprocess.run(command + ["-A", "warnings", "-o", str(binary), str(main)], cwd=self.places.repository, check=True)
        return binary

    def rows(self, binary, lines, keep):
        groups = [lines] if keep else [[line] for line in lines]
        out = binary.parent / "out.txt"
        rows = []
        for group in groups:
            out.write_text("")
            done = subprocess.run(
                [str(binary), str(out)], input="\n".join(group) + "\n", capture_output=True, text=True, timeout=600
            )
            found = [line.split("\t", 1) for line in out.read_text().splitlines()]
            rows.extend(Row(int(status), Row.plain(text)) for status, text in found)
            rows.extend(Row(-1, f"the native program ended with {done.returncode}") for _ in group[len(found):])
        return rows


class Portable:
    MANIFEST = """[package]
name = "portable"
version = "0.0.0"
edition = "2024"

[dependencies]
libm = {{ path = "{libm}" }}

[[bin]]
name = "system"
path = "system.rs"

[[bin]]
name = "portable"
path = "portable.rs"

[workspace]
"""
    TRAIT = """
trait Portable: Sized {{
{declared}
}}

impl Portable for f64 {{
{double}
}}

impl Portable for f32 {{
{single}
}}
"""
    ONE = {
        "sin": "sin", "cos": "cos", "tan": "tan", "asin": "asin", "acos": "acos", "atan": "atan", "sinh": "sinh",
        "cosh": "cosh", "tanh": "tanh", "exp": "exp", "exp2": "exp2", "exp_m1": "expm1", "ln": "log",
        "log10": "log10", "log2": "log2", "ln_1p": "log1p", "cbrt": "cbrt", "sqrt": "sqrt", "round": "round",
        "floor": "floor",
    }
    TWO = {"powf": "pow", "atan2": "atan2", "hypot": "hypot"}
    COVERED = set(range(0, 9)) | set(range(12, 24)) | {25, 28, 29} | set(range(30, 39))

    def __init__(self, places):
        self.places = places
        self.folder = places.run / "portable"

    def source(self, case):
        text = case.read_text()
        declared, double, single = [], [], []
        for name, target in self.ONE.items():
            text = re.sub(rf"\.{name}\(\)", f".p_{name}()", text)
            declared.append(f"    fn p_{name}(self) -> Self;")
            double.append(f"    fn p_{name}(self) -> f64 {{ libm::{target}(self) }}")
            single.append(f"    fn p_{name}(self) -> f32 {{ libm::{target}f(self) }}")
        for name, target in self.TWO.items():
            text = re.sub(rf"\.{name}\(", f".p_{name}(", text)
            declared.append(f"    fn p_{name}(self, other: Self) -> Self;")
            double.append(f"    fn p_{name}(self, other: f64) -> f64 {{ libm::{target}(self, other) }}")
            single.append(f"    fn p_{name}(self, other: f32) -> f32 {{ libm::{target}f(self, other) }}")
        text = text.replace(".mul_add(", ".p_mul_add(")
        declared.append("    fn p_mul_add(self, by: Self, more: Self) -> Self;")
        double.append("    fn p_mul_add(self, by: f64, more: f64) -> f64 { libm::fma(self, by, more) }")
        single.append("    fn p_mul_add(self, by: f32, more: f32) -> f32 { libm::fmaf(self, by, more) }")
        return text + self.TRAIT.format(declared="\n".join(declared), double="\n".join(double), single="\n".join(single))

    def built(self, case, native):
        self.folder.mkdir(parents=True, exist_ok=True)
        libm = self.places.sysroot() / "lib" / "rustlib" / "src" / "rust" / "library" / "compiler-builtins" / "libm"
        (self.folder / "Cargo.toml").write_text(self.MANIFEST.format(libm=libm))
        (self.folder / "math.rs").write_text(self.source(case))
        taken = [f"fields[{index}].parse::<{kind}>().unwrap()" for index, (_, kind) in enumerate(native.parameters(case))]
        (self.folder / "system.rs").write_text(native.WRAPPER.format(path=case, root="", arguments=", ".join(taken)))
        (self.folder / "portable.rs").write_text(native.WRAPPER.format(path=self.folder / "math.rs", root="", arguments=", ".join(taken)))
        environment = dict(os.environ, CARGO_TARGET_DIR=str(self.places.temp / "target-portable"))
        subprocess.run(["cargo", "build", "--release", "--offline"], cwd=self.folder, env=environment, check=True, capture_output=True)
        release = self.places.temp / "target-portable" / "release"
        return release / "system", release / "portable"

    @staticmethod
    def timed(binary, line, turns=5):
        out = binary.parent / "timed.txt"
        times = []
        for _ in range(turns):
            began = time.perf_counter()
            subprocess.run([str(binary), str(out)], input=line + "\n", capture_output=True, text=True, check=True)
            times.append(time.perf_counter() - began)
        return statistics.median(times)


class Engines:
    def __init__(self, places):
        self.places = places
        (places.run / "programs").mkdir(exist_ok=True)

    def program(self, page, root=None, repeats=1):
        root = root or page.parent
        out = self.places.run / "programs" / f"{page.stem}.bin"
        command = [str(self.places.probe), "program", str(self.places.rusterpret), str(self.places.library())]
        done = subprocess.run(
            command + [str(root), str(page.relative_to(root)), str(out), str(repeats)],
            capture_output=True,
            text=True,
            env=self.places.environment,
        )
        return (out if done.returncode == 0 else None), done.stderr

    def command(self, way, program, mode, inputs):
        if way == "engine":
            return [str(self.places.probe), "call", str(program), mode]
        vm = str(self.places.here / "vm.mjs")
        return ["node", vm, "call", str(self.places.module(way)), str(program), mode, str(inputs)]

    def attempt(self, way, program, mode, lines):
        inputs = self.places.run / f"inputs-{way}.txt"
        inputs.write_text("".join(line + "\n" for line in lines))
        with open(inputs) as given:
            done = subprocess.run(
                self.command(way, program, mode, inputs), stdin=given, capture_output=True, text=True, timeout=3600
            )
        rows = [Row.of(line) for line in done.stdout.split("\n") if line]
        return rows, done.stderr.strip().splitlines()[-1:] if done.returncode else []

    def rows(self, way, program, mode, lines):
        calls = [line for line in lines if not line.startswith("@")]
        rows, trouble = self.attempt(way, program, mode, lines)
        if len(rows) == len(calls) or mode == "keep":
            rows.extend(Row(-2, f"the interpreter itself stopped: {' '.join(trouble)}") for _ in calls[len(rows):])
            return rows
        rows = []
        directives = [line for line in lines if line.startswith("@")]
        for call in calls:
            found, trouble = self.attempt(way, program, mode, directives + [call])
            rows.extend(found or [Row(-2, f"the interpreter itself stopped: {' '.join(trouble)}")])
        return rows


class Sheet:
    def __init__(self, places, name, title):
        self.path = places.results / f"{name}.txt"
        self.folders = [(str(places.here), "<probe>"), (str(places.repository), "<repository>"), (str(places.temp), "<temp>")]
        self.lines = [title, ""] + Machine.described() + [""]

    def add(self, line=""):
        for folder, name in self.folders:
            line = line.replace(folder, name)
        self.lines.append(line)
        print(line)

    def write(self):
        self.path.write_text("\n".join(self.lines) + "\n")
        print(f"written: {self.path}")


class Cases:
    LARGEST = 2**63 - 1
    SMALLEST = -(2**63)
    WIDE = 2**64 - 1
    PAIRS = [
        (1, 2), (LARGEST, 1), (SMALLEST, -1), (SMALLEST, 1), (-7, 2), (7, -2), (0, 0), (5, 0),
        (2147483647, 1), (255, 1), (65535, 65535), (3, 40), (3, 63), (1, 64), (-1, 65),
        (SMALLEST, SMALLEST), (LARGEST, LARGEST), (4294967296, 4294967296), (4294967295, 1),
        (-4294967296, 3), (10, 3), (-10, 3),
    ]
    ADDRESSES = [
        (0, [0, 2, 3, 4294967296, 4294967297, WIDE], True),
        (1, [0, 4, 5, 4294967298, WIDE], True),
        (2, [0, 16, 1000, 2**63, WIDE], True),
        (2, [67108864, 4294967296 + 64, 4294967296 * 3 + 200], False),
        (3, [1, 4096, 1048576, 2**63], True),
        (3, [4294967296 + 16, 4294967296 * 2 + 4096], False),
        (4, [0], True),
        (4, [4294967296, 8589934592 + 8, 2**63, WIDE - 7, 2**32 * 12345], False),
        (5, [0, 8, 16], True),
        (5, [4294967296 + 8, 4294967296 * 5, WIDE], False),
        (6, [0, 8, 16], True),
        (6, [4294967296 + 8, 2**63], False),
        (7, [0, 8, 4096, 4294967296, 4294967296 + 4096 + 64, 2**48, WIDE - 7], False),
        (8, [8, 1024, 2**63], True),
        (8, [67108865, 4294967296 + 8, 4294967296 * 4], False),
        (9, [0, 100, 100000], True),
        (10, [1, 4], True),
        (10, [4294967297, 2**61], False),
        (11, [0, 3], True),
        (11, [536870912, 2**61, 2**61 + 1, 2**61 + 3, 2**60 + 2], False),
        (12, [0, 1, 2, 3, 4, 5], True),
    ]
    SPECIAL = [
        0.0, -0.0, 1.0, -1.0, 0.5, 1.5, 2.5, -2.5, float("inf"), float("-inf"), 1.7976931348623157e308,
        2.2250738585072014e-308, 5e-324, 1e300, 1e-300, 9007199254740993.0, 3.0e9, -3.0e9, 1e19, -1e19,
        0.1, 9223372036854775808.0, 1e39, 255.5, -0.75, 4294967296.5,
    ]
    NANS = [0x7FF8000000000000, 0xFFF8000000000000, 0x7FF0000000000001, 0x7FF8000000001234]
    FLOAT_KINDS = range(39)
    DOUBLE_RESULTS = set(range(0, 14)) | {19, 20, 25, 37} | set(range(27, 36))
    SINGLE_RESULTS = {18, 21, 22, 23, 24}
    PANIC_VALUES = [0, 1, 2, 3, 4, 7, 10, -1, 100]
    LIMITS = [(0, 1), (1, 10), (1, 900), (1, 2000), (2, 1000), (2, 67108865), (2, 80000000), (3, 10), (3, 100), (4, 1000000)]
    OUTSIDE = [(0, 2), (1, 2), (2, 2), (3, 2), (4, 2), (5, 2), (6, 2), (6, 13), (7, 5), (8, 2), (9, 2), (10, 2), (11, 2), (12, 2)]
    TEXTS = [(0, "hello world"), (-12345, "über straße über"), (LARGEST, ""), (4607182418800017408, "a b a"), (7, "<b>&amp;</b>")]
    STATE = [5, 7, 5, -3, 13, 5, 1]

    @staticmethod
    def bits(value):
        return struct.unpack("<Q", struct.pack("<d", value))[0]

    @staticmethod
    def mixed(seed):
        seed = (seed + 0x9E3779B97F4A7C15) % 2**64
        seed = ((seed ^ (seed >> 30)) * 0xBF58476D1CE4E5B9) % 2**64
        seed = ((seed ^ (seed >> 27)) * 0x94D049BB133111EB) % 2**64
        return seed ^ (seed >> 31)

    @classmethod
    def integers(cls):
        return [(f"{kind}\t{a}\t{b}", True) for kind in range(24) for a, b in cls.PAIRS]

    @classmethod
    def addresses(cls):
        return [(f"{kind}\t{value}", native) for kind, values, native in cls.ADDRESSES for value in values]

    @classmethod
    def floats(cls):
        values = [cls.bits(value) for value in cls.SPECIAL] + cls.NANS
        values += [cls.mixed(seed) for seed in range(12)]
        lines = []
        for kind in cls.FLOAT_KINDS:
            for index, first in enumerate(values):
                for step in (1, 5, 11, 17):
                    second = values[(index + step) % len(values)]
                    lines.append((f"{kind}\t{first}\t{second}", True))
        return lines

    @classmethod
    def panics(cls):
        return [(f"{kind}\t{value}", True) for kind in range(19) for value in cls.PANIC_VALUES]

    @classmethod
    def limits(cls):
        return [(f"{kind}\t{value}", False) for kind, value in cls.LIMITS]

    @classmethod
    def outside(cls):
        return [(f"{kind}\t{value}", False) for kind, value in cls.OUTSIDE]

    @classmethod
    def text(cls):
        return [(f"{number}\t{words}", True) for number, words in cls.TEXTS]

    @classmethod
    def state(cls):
        return [(str(value), True) for value in cls.STATE]

    @classmethod
    def trace(cls, frames):
        lines = ["2\t600000\t5"]
        seed, now, burst, sign = 1, 1_000_000, 0, 1
        for frame in range(frames):
            now += 8333
            seed = cls.mixed(seed)
            if burst == 0 and seed % 97 == 0:
                burst = 4 + seed % 17
                sign = 1 if (seed >> 9) % 3 else -1
            if burst > 0:
                burst -= 1
                lines.append(f"1\t{sign * (20000 + seed % 90000)}\t{now}")
            if seed % 1499 == 0:
                lines.append(f"5\t{seed % 5}\t{now}")
            lines.append(f"0\t0\t{now}")
            lines.append(f"3\t0\t{now}")
        return lines


class Equal:
    WAYS = ("engine", "wasm32", "wasm64")
    CLOCK = "@clock\t1765000000000\t5000"

    def __init__(self, places):
        self.places = places
        self.native = Native(places)
        self.engines = Engines(places)

    @staticmethod
    def panic(text, name):
        found = re.search(r"panicked at (.*)", text, re.S)
        if not found:
            return text
        plain = re.sub(r"^\S*?" + re.escape(name), name, found.group(1))
        return re.sub(r"^\S*/library/", "library/", plain)

    @staticmethod
    def nan(bits, single):
        if single:
            return bits & 0x7F800000 == 0x7F800000 and bits & 0x007FFFFF != 0
        return bits & 0x7FF0000000000000 == 0x7FF0000000000000 and bits & 0x000FFFFFFFFFFFFF != 0

    def same(self, name, line, first, second):
        if first.status == second.status and first.text == second.text:
            return "equal"
        if name == "floats" and first.status == second.status == 200:
            kind = int(line.split("\t")[0])
            if kind in Cases.DOUBLE_RESULTS | Cases.SINGLE_RESULTS:
                single = kind in Cases.SINGLE_RESULTS
                if self.nan(int(first.text), single) and self.nan(int(second.text), single):
                    return "nan"
        return "different"

    def case(self, sheet, served, name, inputs, keep=False, cut=False, expected=False):
        case = self.places.here / "cases" / f"{name}.rs"
        lines = [line for line, _ in inputs]
        names = [parameter for parameter, _ in Native.parameters(case)]
        program, report = self.engines.program(case)
        if program is None:
            sheet.add(f"{name}: not prepared\n{report}")
            return
        mode = "keep" if keep else "once"
        ways = self.WAYS + (("wasm32cut",) if cut else ())
        marks = [self.CLOCK, f"@process\t{served.process.pid}"]
        rows = {way: self.engines.rows(way, program, mode, marks + lines) for way in ways}
        binary = self.native.binary(case)
        allowed = [index for index, (_, native) in enumerate(inputs) if native]
        natives = dict(zip(allowed, self.native.rows(binary, [lines[index] for index in allowed], keep)))
        counts = {}
        notes = []

        def count(key, verdict):
            counts[(key, verdict)] = counts.get((key, verdict), 0) + 1

        for index, line in enumerate(lines):
            values = dict(zip(names, line.split("\t")))
            base = None
            if not keep:
                status, headers, body = served.get(name, values)
                steps = headers.get("X-Rusterpret-Steps")
                base = Row(status, body, None if steps is None else int(steps))
            reference = base or rows["engine"][index]
            for way in ways:
                row = rows[way][index]
                if way == "engine" and base is None:
                    continue
                verdict = self.same(name, line, reference, row)
                if verdict == "equal" and reference.steps is not None and row.status == 200 and reference.steps != row.steps:
                    verdict = "different steps"
                count(f"{'server' if base else 'engine'} = {way}", verdict)
                if verdict != "equal" and len(notes) < 400:
                    against = "server" if base else "engine"
                    notes.append(f"  {name}({line.replace(chr(9), ', ')}) {verdict}: {against} {reference.shown()} | {way} {row.shown()}")
            if index in natives:
                native = natives[index]
                shown = Row(native.status, self.panic(native.text, f"{name}.rs"))
                against = Row(reference.status, self.panic(reference.text, f"{name}.rs") if reference.status == 500 else reference.text)
                verdict = self.same(name, line, shown, against)
                count("native = " + ("server" if base else "engine"), verdict)
                if verdict != "equal" and len(notes) < 400:
                    notes.append(f"  {name}({line.replace(chr(9), ', ')}) {verdict}: native {shown.shown()} | {'server' if base else 'engine'} {against.shown()}")
            printed = {rows[way][index].printed for way in self.WAYS}
            count("printed output, engine = wasm32 = wasm64", "equal" if len(printed) == 1 else "different")
        sheet.add(f"{name}.rs, {len(lines)} inputs, {'one page kept over all calls' if keep else 'a fresh page per call'}")
        for (key, verdict), number in sorted(counts.items()):
            sheet.add(f"  {key}: {verdict} {number}")
        if notes:
            sheet.add("  expected differences:" if expected else "  differences:")
            for note in notes:
                sheet.add("  " + note)
        sheet.add()

    def run(self):
        sheet = Sheet(self.places, "equal", "The same Rust file compiled natively, run by the server, by the engine built natively and by its WebAssembly builds")
        sheet.add("native: rustc with overflow checks and debug assertions, one process per call, or one process over all calls where a page is kept")
        sheet.add("server: rusterpret serve of this commit over HTTP, with the header X-Rusterpret-Steps")
        sheet.add("engine: the interpreter taken out of src/main.rs, built natively; wasm32, wasm64: the same code as WebAssembly in Node")
        sheet.add("wasm32cut: wasm32 without the changes for 64-bit addresses, to show what they prevent")
        sheet.add("the engines are told the process number of the server: the text of a panic names it, and every digit of it costs steps")
        sheet.add()
        with Served(self.places, self.places.here / "cases") as served:
            self.case(sheet, served, "integers", Cases.integers())
            self.case(sheet, served, "floats", Cases.floats())
            self.case(sheet, served, "panics", Cases.panics())
            self.case(sheet, served, "text", Cases.text())
            self.case(sheet, served, "addresses", Cases.addresses(), cut=True)
            self.case(sheet, served, "limits", Cases.limits())
            self.case(sheet, served, "state", Cases.state())
            self.case(sheet, served, "state", Cases.state(), keep=True)
            self.case(sheet, served, "outside", Cases.outside(), expected=True)
        sheet.write()


class Scroll:
    def __init__(self, places):
        self.places = places
        self.native = Native(places)
        self.engines = Engines(places)
        self.page = places.here / "pages" / "scroll.rs"

    def run(self):
        sheet = Sheet(self.places, "scroll", "The scroll curve of pages/scroll.rs with its state kept over 12,000 and more calls")
        program, report = self.engines.program(self.page)
        if program is None:
            raise SystemExit(report)
        lines = Cases.trace(6000)
        binary = self.native.binary(self.page)
        found = {"native": self.native.rows(binary, lines, True)}
        for way in Equal.WAYS:
            found[way] = self.engines.rows(way, program, "keep", lines)
        sheet.add(f"calls: {len(lines)} (frames at 120 Hz, the question whether the page rests, wheel events, jumps)")
        base = [row.text for row in found["native"]]
        for way in Equal.WAYS:
            texts = [row.text for row in found[way]]
            different = sum(1 for first, second in zip(base, texts) if first != second) + abs(len(base) - len(texts))
            steps = sum(row.steps or 0 for row in found[way])
            sheet.add(f"  native = {way}: {len(base) - different} equal, {different} different, {steps} steps in all")
        positions = [int(text) for text, line in zip(base, lines) if line.startswith("0\t")]
        sheet.add(f"  positions of the frames: {len(positions)}, from {min(positions) / 1000} to {max(positions) / 1000} px")
        sheet.write()


class Math:
    NAMES = [
        "sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh", "exp",
        "exp2", "exp_m1", "ln", "log10", "log2", "ln_1p", "cbrt", "sqrt", "powf", "atan2", "hypot", "powi",
        "mul_add", "log(base)", "sin_cos", "sin (large)", "exp (small)", "sin f32", "cos f32", "exp f32",
        "ln f32", "powf f32", "tanh f32", "cbrt f32", "atan2 f32", "round, floor", "% (fmod)",
    ]
    SAMPLES = 20000
    BLOCK = 1000
    TIMED = 2000000

    def __init__(self, places):
        self.places = places
        self.native = Native(places)
        self.engines = Engines(places)
        self.case = places.here / "cases" / "math.rs"

    @staticmethod
    def folded(values):
        total = 0
        for value in values:
            total = (((total << 5) | (total >> 59)) & (2**64 - 1)) ^ value
        return total

    @staticmethod
    def distance(first, second):
        return abs(first - second) if (first >> 63) == (second >> 63) else None

    def run(self):
        sheet = Sheet(self.places, "math", "The functions of the mathematical library, bit for bit")
        program, report = self.engines.program(self.case)
        if program is None:
            raise SystemExit(report)
        binary = self.native.binary(self.case)
        portable = Portable(self.places)
        system, ported = portable.built(self.case, self.native)
        sheet.add(f"{self.SAMPLES} inputs for each of {len(self.NAMES)} functions, generated in the program itself with integer arithmetic")
        sheet.add("native: rustc on this machine (glibc); server and engine: the host functions of the interpreter, which call the same glibc;")
        sheet.add("wasm32, wasm64: the same interpreter, where Rust's own `libm` of compiler-builtins computes them;")
        sheet.add("portable: the same file compiled natively with every function taken from that `libm` (the package in rust-src) instead of glibc;")
        sheet.add(f"ns per input: the native release program over {self.TIMED:,} inputs, the generation of the inputs included, glibc and `libm`, median of 5 runs")
        sheet.add()
        sheet.add(
            f"{'function':<14} {'native=engine':>14} {'server=engine':>14} {'wasm32=wasm64':>14} {'engine=wasm32':>14} "
            f"{'different':>10} {'share':>8} {'largest':>11} {'portable=wasm32':>16} {'glibc ns':>9} {'libm ns':>8}"
        )
        with Served(self.places, self.places.here / "cases") as served:
            for function, name in enumerate(self.NAMES):
                lines = [f"{function}\t{index}\t1" for index in range(self.SAMPLES)]
                values = {"native": [int(row.text) for row in self.native.rows(binary, lines, True)]}
                for way in Equal.WAYS:
                    values[way] = [int(row.text) for row in self.engines.rows(way, program, "keep", lines)]
                blocks = 0
                for start in range(0, self.SAMPLES, self.BLOCK):
                    status, _, body = served.get("math", {"function": function, "start": start, "count": self.BLOCK})
                    expected = self.folded(values["engine"][start:start + self.BLOCK])
                    blocks += int(status == 200 and int(body) == expected)
                native = sum(1 for first, second in zip(values["native"], values["engine"]) if first == second)
                both = sum(1 for first, second in zip(values["wasm32"], values["wasm64"]) if first == second)
                pairs = list(zip(values["engine"], values["wasm32"]))
                different = [(first, second) for first, second in pairs if first != second]
                distances = [self.distance(first, second) for first, second in different]
                known = [distance for distance in distances if distance is not None]
                largest = "-" if not different else (f"{max(known)} ulp" if len(known) == len(distances) and function != 27 else "other bits")
                closed, glibc, own = "composed", "", ""
                if function in Portable.COVERED:
                    carried = [int(row.text) for row in self.native.rows(ported, lines, True)]
                    same = sum(1 for first, second in zip(carried, values["wasm32"]) if first == second)
                    closed = f"{same}/{self.SAMPLES}"
                    line = f"{function}\t0\t{self.TIMED}"
                    glibc = f"{Portable.timed(system, line) / self.TIMED * 1e9:.1f}"
                    own = f"{Portable.timed(ported, line) / self.TIMED * 1e9:.1f}"
                sheet.add(
                    f"{name:<14} {native:>8}/{self.SAMPLES} {blocks:>11}/{self.SAMPLES // self.BLOCK} {both:>8}/{self.SAMPLES} "
                    f"{len(pairs) - len(different):>8}/{self.SAMPLES} {len(different):>10} {100 * len(different) / len(pairs):>7.3f}% {largest:>11} "
                    f"{closed:>16} {glibc:>9} {own:>8}"
                )
        sheet.add()
        sheet.add("server=engine counts blocks of 1,000 inputs whose checksum from the server equals the one of the engine's single results")
        sheet.add("composed: asinh, acosh, atanh, log with a base and sin_cos are built in the standard library from the functions above and follow them;")
        sheet.add("powi and % do not come from the mathematical library and were equal as they are")
        sheet.write()


class Corpus:
    INPUTS = [-7, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 39]
    PARTS = ("pages", "found", "found2")

    def __init__(self, places):
        self.places = places
        self.engines = Engines(places)
        self.folder = places.run / "review"
        shutil.rmtree(self.folder, ignore_errors=True)
        shutil.copytree(places.repository / "tests" / "review", self.folder)

    def run(self):
        sheet = Sheet(self.places, "corpus", "The pages of tests/review, each with the 19 inputs of the test suite: the server against the engine and its WebAssembly builds")
        lines = [str(value) for value in self.INPUTS]
        files = [page for part in self.PARTS for page in sorted((self.folder / part).glob("*.rs"))]
        pages = {}
        wavering = set()
        totals = {}
        notes = []
        unprepared = []
        with Served(self.places, self.folder) as served:
            for page in files:
                program, report = self.engines.program(page, self.folder)
                address = f"{page.parent.name}/{page.stem}"
                if program is None:
                    status, _, _ = served.get(address, {"x": 1})
                    unprepared.append(f"  {address}: the server answers {status}")
                    continue
                marks = [Equal.CLOCK, f"@process\t{served.process.pid}"]
                rows = {way: self.engines.rows(way, program, "once", marks + lines) for way in Equal.WAYS}
                for index, value in enumerate(self.INPUTS):
                    status, headers, body = served.get(address, {"x": value})
                    steps = headers.get("X-Rusterpret-Steps")
                    again = served.get(address, {"x": value})
                    if (again[0], again[2], again[1].get("X-Rusterpret-Steps")) != (status, body, steps):
                        wavering.add(address)
                    for way in Equal.WAYS:
                        row = rows[way][index]
                        verdict = "equal"
                        if row.status != status or row.text != body:
                            verdict = "another answer"
                        elif steps is not None and int(steps) != row.steps:
                            verdict = "the same answer in another number of steps"
                        key = (way, verdict)
                        totals[key] = totals.get(key, 0) + 1
                        if verdict != "equal":
                            pages.setdefault((address, verdict), set()).add(way)
                        if verdict == "another answer":
                            server = Row(status, body, None if steps is None else int(steps))
                            notes.append(f"  {address}(x={value}): server {server.shown()[:420]} | {way} {row.shown()[:420]}")
        sheet.add(f"pages: {len(files)}, prepared {len(files) - len(unprepared)}, calls per way: {(len(files) - len(unprepared)) * len(lines)}")
        for (way, verdict), number in sorted(totals.items()):
            sheet.add(f"  server = {way}: {verdict} {number}")
        sheet.add("an answer counts as equal with the same status, the same body byte for byte and the same number of steps")
        if unprepared:
            sheet.add("not prepared (the analysis refused the page, the same for every way):")
            for line in unprepared:
                sheet.add(line)
        if pages:
            sheet.add("pages with a difference:")
            for (address, verdict), ways in sorted(pages.items()):
                own = ", and the server answers two equal requests differently" if address in wavering else ""
                sheet.add(f"  {address}: {verdict} ({', '.join(sorted(ways))}){own}")
            calm = sorted(address for address in wavering if not any(address == found for found, _ in pages))
            sheet.add(f"pages the server answers differently for two equal requests: {len(wavering)}" + (f", without a difference above: {', '.join(calm)}" if calm else ""))
        if notes:
            sheet.add("the other answers:")
            for note in notes:
                sheet.add(note)
        sheet.write()


class Speed:
    RUNS = 7

    def __init__(self, places):
        self.places = places
        self.engines = Engines(places)

    def measured(self, way, program, mode, inputs, runs):
        if way == "engine":
            command = [str(self.places.probe), "measure", str(program), mode, str(inputs), str(runs)]
        else:
            vm = str(self.places.here / "vm.mjs")
            command = ["node", vm, "measure", str(self.places.module(way)), str(program), mode, str(inputs), str(runs)]
        done = subprocess.run(command, capture_output=True, text=True, check=True)
        rows = []
        for line in done.stdout.splitlines():
            fields = line.split()
            rows.append(dict(zip(fields[0::2], fields[1::2])))
        return rows

    def table(self, sheet, program, mode, inputs, pictures=None):
        for way in Equal.WAYS:
            rows = self.measured(way, program, mode, inputs, self.RUNS)
            for row in rows:
                per_step = float(row["ns_mean"]) / float(row["per_call"])
                picture = "" if pictures is None else f", {float(row['ns_mean']) * int(row['calls']) / pictures / 1000:.2f} µs per picture"
                sheet.add(
                    f"  {way:<7} run {row['run']}: {row['calls']} calls, {row['per_call']} steps per call, "
                    f"median {int(row['ns_median']) / 1000:.2f} µs, p95 {int(row['ns_p95']) / 1000:.2f} µs, p99 {int(row['ns_p99']) / 1000:.2f} µs, "
                    f"largest {int(row['ns_max']) / 1000:.1f} µs, mean {float(row['ns_mean']) / 1000:.2f} µs, {per_step:.2f} ns per step{picture}, checksum {row['checksum']}"
                )
            medians = [int(row["ns_median"]) for row in rows]
            means = [float(row["ns_mean"]) for row in rows]
            steps = float(rows[0]["per_call"])
            sheet.add(
                f"  {way:<7} over {len(rows)} runs: median of the medians {statistics.median(medians) / 1000:.2f} µs, "
                f"median of the means {statistics.median(means) / 1000:.2f} µs, {statistics.median(means) / steps:.2f} ns per step, "
                f"{1e9 / (statistics.median(means) / steps) * 0.008333:,.0f} steps in 8.333 ms"
            )
            sheet.add()

    def run(self):
        Machine.quiet()
        sheet = Sheet(self.places, "speed", "Time and steps per call: the engine built natively and its WebAssembly builds in Node")
        page, _ = self.engines.program(self.places.here / "pages" / "scroll.rs")
        lines = Cases.trace(6000)
        trace = self.places.run / "trace.txt"
        trace.write_text("".join(line.replace("\t", " ") + "\n" for line in lines))
        pictures = sum(1 for line in lines if line.startswith("0\t"))
        sheet.add(f"pages/scroll.rs, one page kept: {len(lines)} calls for {pictures} pictures at 120 Hz (per picture the frame and the question whether the page rests, plus the events), {self.RUNS} runs each")
        sheet.add("a call is timed from the first argument to the last value read back, as the page's script makes it")
        self.table(sheet, page, "keep", trace, pictures)
        loop, _ = self.engines.program(self.places.here / "cases" / "limits.rs")
        turns = self.places.run / "turns.txt"
        turns.write_text("4 2000000\n" * 5)
        sheet.add(f"cases/limits.rs, kind 4: a loop of 2,000,000 turns, a fresh page per call, 5 calls per run, {self.RUNS} runs each")
        self.table(sheet, loop, "once", turns)
        sheet.add("after the runs:")
        for line in Machine.described()[1:]:
            sheet.add(line)
        sheet.write()


class Model:
    def __init__(self, places, port, source, module="wasm32"):
        self.places = places
        self.port = port
        self.source = source
        self.module = module
        self.origin = f"http://127.0.0.1:{port}"
        self.process = None
        self.log = None

    def command(self):
        return [
            str(self.places.probe),
            "serve",
            str(self.port),
            str(self.places.rusterpret),
            str(self.places.library()),
            str(self.places.here / "page"),
            str(self.places.module(self.module)),
            str(self.source),
        ]

    def listening(self):
        with socket.socket() as probe:
            probe.settimeout(0.5)
            return probe.connect_ex(("127.0.0.1", self.port)) == 0

    def __enter__(self):
        if self.listening():
            raise SystemExit(f"port {self.port} is taken")
        self.log = open(self.places.run / f"model-{self.port}.log", "w")
        self.process = subprocess.Popen(self.command(), stdout=self.log, stderr=subprocess.STDOUT, env=self.places.environment)
        deadline = time.monotonic() + 60
        while not self.listening():
            if self.process.poll() is not None or time.monotonic() > deadline:
                raise SystemExit("the model did not start, see " + self.log.name)
            time.sleep(0.05)
        return self

    def get(self, path):
        began = time.perf_counter()
        connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=120)
        connection.request("GET", path)
        answer = connection.getresponse()
        body = answer.read()
        connection.close()
        return answer.status, dict(answer.getheaders()), body, (time.perf_counter() - began) * 1000

    def worker(self):
        found = re.search(r"analysis process (\d+)", Path(self.log.name).read_text())
        return int(found.group(1)) if found else 0

    def __exit__(self, *_):
        worker = self.worker()
        self.process.terminate()
        self.process.wait(timeout=15)
        self.log.close()
        deadline = time.monotonic() + 5
        while worker and Path(f"/proc/{worker}").exists() and time.monotonic() < deadline:
            time.sleep(0.05)
        if self.listening() or (worker and Path(f"/proc/{worker}").exists()):
            raise SystemExit(f"the model {self.process.pid} or its analysis process {worker} did not end")


class Site:
    def __init__(self, places):
        self.places = places
        self.folder = places.run / "site"
        shutil.rmtree(self.folder, ignore_errors=True)
        self.folder.mkdir()
        self.source = self.folder / "scroll.rs"
        self.module = self.folder / "curve.rs"
        self.original = (places.here / "pages" / "scroll.rs").read_text()
        self.curve = (places.here / "pages" / "curve.rs").read_text()
        self.source.write_text(self.original)
        self.module.write_text(self.curve)
        self.port = places.model_port + 2

    def visit(self):
        sheet = Sheet(self.places, "page", "The script of the page run in Node against a stand-in for the document and the real model server")
        with Model(self.places, self.port, self.source) as model:
            done = subprocess.run(
                ["node", str(self.places.here / "page.mjs"), model.origin, str(self.source)], capture_output=True, text=True
            )
            for line in (done.stdout + done.stderr).splitlines():
                sheet.add(line)
            sheet.add(f"the script ended with {done.returncode}")
        sheet.add("the log of the model server:")
        for line in Path(model.log.name).read_text().splitlines():
            sheet.add("  " + line)
        sheet.write()
        if done.returncode != 0:
            raise SystemExit(1)

    @staticmethod
    def spread(times):
        ordered = sorted(times)
        return (
            f"median {statistics.median(ordered):.2f} ms, p95 {ordered[(len(ordered) - 1) * 95 // 100]:.2f} ms, "
            f"least {ordered[0]:.2f} ms, most {ordered[-1]:.2f} ms over {len(ordered)}"
        )

    @staticmethod
    def fresh(model, claim, status=200, wanted=None):
        status_found, headers, body, taken = model.get("/program")
        prepared = headers.get("X-Rusterpret-Prepared")
        if status_found != status or prepared != "fresh" or (wanted and wanted not in body):
            raise SystemExit(f"{claim}: {status_found}, {prepared}, {body[:300]!r}")
        return headers, body, taken

    def change(self):
        import gzip

        Machine.quiet()
        sheet = Sheet(self.places, "change", "From a saved change of pages/scroll.rs or its module pages/curve.rs to the new program at the client")
        rounds = 40
        with Model(self.places, self.port, self.source) as model:
            status, headers, body, first = model.get("/program")
            sheet.add(f"the first program after the start of the server: {status}, {len(body):,} bytes, {first:.2f} ms at the client, {headers.get('X-Rusterpret-Preparation')} ms in the server")
            sheet.add(f"the files the analysis read besides scroll.rs: {headers.get('X-Rusterpret-Sources')}")
            module = self.places.module(model.module).read_bytes()
            sheet.add(f"the program: {len(body):,} bytes, {len(gzip.compress(body, 9)):,} bytes with gzip -9; the interpreter: {len(module):,} bytes, {len(gzip.compress(module, 9)):,} bytes with gzip -9")
            sheet.add("the model server sends both without compression")
            same = [model.get("/program")[3] for _ in range(rounds)]
            sheet.add(f"both files unchanged, asked again: {self.spread(same)}")
            changed, inside = [], []
            for turn in range(rounds):
                self.module.write_text(self.curve.replace("const DAMPING: f64 = 22.0;", f"const DAMPING: f64 = {12 + turn}.5;"))
                headers, _, taken = self.fresh(model, "a change of curve.rs alone was not prepared")
                changed.append(taken)
                inside.append(float(headers["X-Rusterpret-Preparation"]))
            sheet.add(f"after a change of the damping in curve.rs alone, from the saved file to the whole program at the client: {self.spread(changed)}")
            sheet.add(f"of that inside the server, reading the files, the analysis and the program: {self.spread(inside)}")
            own = []
            for turn in range(rounds // 2):
                self.source.write_text(self.original + "\n" * (turn + 1))
                own.append(self.fresh(model, "a change of scroll.rs was not prepared")[2])
            self.source.write_text(self.original)
            sheet.add(f"after a change of scroll.rs, empty lines at its end: {self.spread(own)}")
            wrong, right = [], []
            for turn in range(rounds // 2):
                self.module.write_text(self.curve.replace("let step = left.min(Self::STEP);", f"let step: u{8 * (turn % 2 + 1)} = left.min(Self::STEP);"))
                wrong.append(self.fresh(model, "a type error in curve.rs was not reported", 500, b"curve.rs:")[2])
                self.module.write_text(self.curve.replace("const DAMPING: f64 = 22.0;", f"const DAMPING: f64 = {60 + turn}.25;"))
                right.append(self.fresh(model, "the corrected curve.rs was not prepared")[2])
            sheet.add(f"after a type error in curve.rs, until the diagnostic of the compiler, which names curve.rs, is at the client: {self.spread(wrong)}")
            sheet.add(f"after its correction, until the program is at the client: {self.spread(right)}")
            missing, made = [], []
            extra = self.folder / "extra.rs"
            for turn in range(rounds // 4):
                extra.unlink(missing_ok=True)
                self.source.write_text(self.original.replace("mod curve;", f"mod curve;\nmod extra;\n\nconst EXTRA: u32 = extra::VALUE + {turn};"))
                missing.append(self.fresh(model, "a missing module was not reported", 500, b"E0583")[2])
                extra.write_text(f"pub const VALUE: u32 = {turn};\n")
                made.append(self.fresh(model, "the module created afterwards was not prepared")[2])
            extra.unlink(missing_ok=True)
            self.source.write_text(self.original)
            self.module.write_text(self.curve)
            sheet.add(f"scroll.rs names `mod extra;` and extra.rs is missing, until E0583 is at the client: {self.spread(missing)}")
            sheet.add(f"then extra.rs is created and nothing else changes, until the program is at the client: {self.spread(made)}")
        sheet.add("after the runs:")
        for line in Machine.described()[1:]:
            sheet.add(line)
        sheet.write()

    def serve(self):
        model = Model(self.places, self.places.model_port, self.places.here / "pages" / "scroll.rs")
        os.execve(model.command()[0], model.command(), self.places.environment)


class Casts:
    WANTED = "casting `u64` to `usize` may truncate"

    def __init__(self, places):
        self.places = places

    def run(self):
        sheet = Sheet(self.places, "casts", "Where the interpreter turns a 64-bit number of the program into a usize of its own")
        environment = dict(
            os.environ, RUSTERPRET_BROWSER_ADDRESSES="cut", CARGO_TARGET_DIR=str(self.places.temp / "target-lint")
        )
        command = ["cargo", "clippy", "--release", "--lib", "--", "-A", "clippy::all", "-W", "clippy::cast_possible_truncation"]
        done = subprocess.run(command, cwd=self.places.here, env=environment, capture_output=True, text=True)
        blocks = done.stderr.split("\n\n")
        found = [block for block in blocks if self.WANTED in block]
        engine = next(self.places.temp.glob("target-lint/release/build/rusterpret-browser/*/out/engine.rs"))
        lines = engine.read_text().splitlines()
        sheet.add("clippy::cast_possible_truncation over the interpreter as it is taken out of src/main.rs, without the changes for 64-bit addresses")
        sheet.add(f"casts of a u64 to usize: {len(found)}; on a 64-bit machine they lose nothing, as WebAssembly with 32-bit addresses they cut the upper half")
        sheet.add()
        for block in found:
            number = int(re.search(r"engine\.rs:(\d+):", block).group(1))
            owner = next(line.strip() for line in reversed(lines[:number]) if re.match(r"    (fn|const) ", line))
            sheet.add(f"  in `{owner.split('(')[0]}`: {lines[number - 1].strip()}")
        sheet.write()


class Seed:
    TURNS = 3
    COUNT = "40"

    def __init__(self, places):
        self.places = places
        self.engines = Engines(places)
        self.native = Native(places)
        self.case = places.here / "cases" / "seed.rs"

    def run(self):
        sheet = Sheet(self.places, "seed", "Where a page gets its random keys: cases/seed.rs on every way, each three times")
        program, report = self.engines.program(self.case)
        if program is None:
            raise SystemExit(report)
        sheet.add("the page makes a RandomState, fills a HashMap with 40 keys and shows a hash and the first keys of the map")
        sheet.add()
        binary = self.native.binary(self.case)
        for turn in range(self.TURNS):
            row = self.native.rows(binary, [self.COUNT], True)[0]
            sheet.add(f"  native, process {turn + 1}: {row.text}")
        with Served(self.places, self.places.here / "cases") as served:
            for turn in range(self.TURNS):
                status, headers, body = served.get("seed", {"count": self.COUNT})
                sheet.add(f"  server, request {turn + 1}: {status} {body} in {headers.get('X-Rusterpret-Steps')} steps")
        for way in Equal.WAYS:
            for turn in range(self.TURNS):
                rows = self.engines.rows(way, program, "once", [Equal.CLOCK, self.COUNT, self.COUNT])
                shown = "; ".join(f"call {index + 1}: {row.text} in {row.steps} steps" for index, row in enumerate(rows))
                sheet.add(f"  {way}, process {turn + 1}: {shown}")
        sheet.write()


class Libm:
    SAMPLES = 20000
    BLOCK = 1000
    FOCUS = (0, 1, 12, 21, 22)
    TIMED = 500
    RUNS = 5
    SUPPORT = "pub(crate) use math::support;"

    def __init__(self, places):
        self.places = places
        self.engines = Engines(places)
        self.native = Native(places)
        self.case = places.here / "cases" / "math.rs"
        self.folder = places.run / "libm"
        self.folder.mkdir(exist_ok=True)

    def page(self):
        libm = self.places.sysroot() / "lib" / "rustlib" / "src" / "rust" / "library" / "compiler-builtins" / "libm"
        text = Portable(self.places).source(self.case).replace("libm::", "math::")
        head = f'#[path = "{libm}/src/math/mod.rs"]\npub(crate) mod math;\n\n{self.SUPPORT}\n\n'
        page = self.folder / "mathlib.rs"
        page.write_text(head + text)
        return page

    def values(self, way, program, lines):
        rows = self.engines.rows(way, program, "keep", lines)
        bad = [row for row in rows if row.status != 200]
        if bad:
            raise SystemExit(f"{way}: {bad[0].shown()}")
        return [int(row.text) for row in rows], [row.steps for row in rows]

    def timed(self, way, program, function):
        inputs = self.places.run / f"libm-{function}.txt"
        inputs.write_text(f"{function} 0 {self.TIMED}\n" * 20)
        rows = Speed(self.places).measured(way, program, "keep", inputs, self.RUNS)
        return statistics.median(float(row["ns_mean"]) for row in rows) / self.TIMED

    def run(self):
        sheet = Sheet(self.places, "libm", "Rust's own libm interpreted from its MIR, instead of the functions of the host")
        page = self.page()
        began = time.monotonic()
        program, report = self.engines.program(page)
        sheet.add(f"cases/math.rs with every function taken from the module math, which is libm/src/math/mod.rs of rust-src, as compiler-builtins takes it")
        sheet.add(f"the analysis of the page with libm took {time.monotonic() - began:.1f} s")
        if program is None:
            sheet.add(report)
            sheet.write()
            raise SystemExit(1)
        host, _ = self.engines.program(self.case)
        sheet.add(f"host: the page as it is, whose functions the interpreter hands to the host (glibc natively, Rust's libm in the module)")
        sheet.add(f"interpreted: the page with libm, whose MIR the interpreter runs; {self.SAMPLES} inputs per function, the page kept over all calls")
        sheet.add()
        sheet.add(f"{'function':<14} {'interpreted engine = host wasm32':>33} {'interpreted wasm32 = host wasm32':>33} {'server = engine':>16} {'native':>14} {'steps host':>11} {'steps libm':>11} {'more':>8} {'most more':>10}")
        with Served(self.places, self.folder) as served:
            for function in sorted(Portable.COVERED):
                name = Math.NAMES[function]
                lines = [f"{function}\t{index}\t1" for index in range(self.SAMPLES)]
                ported, steps = self.values("engine", program, lines)
                moved, _ = self.values("wasm32", program, lines)
                wasm, _ = self.values("wasm32", host, lines)
                _, before = self.values("engine", host, lines)
                native = [int(row.text) for row in self.native.rows(self.native.binary(page), lines, True)]
                blocks = 0
                for start in range(0, self.SAMPLES, self.BLOCK):
                    status, _, body = served.get("mathlib", {"function": function, "start": start, "count": self.BLOCK})
                    blocks += int(status == 200 and int(body) == Math.folded(ported[start:start + self.BLOCK]))
                same = lambda first, second: sum(1 for one, other in zip(first, second) if one == other)
                more = [after - earlier for after, earlier in zip(steps, before)]
                sheet.add(
                    f"{name:<14} {same(ported, wasm):>27}/{self.SAMPLES} {same(moved, wasm):>27}/{self.SAMPLES} "
                    f"{blocks:>13}/{self.SAMPLES // self.BLOCK} {same(native, ported):>8}/{self.SAMPLES} "
                    f"{statistics.mean(before):>11.0f} {statistics.mean(steps):>11.0f} {statistics.mean(more):>8.0f} {max(more):>10}"
                )
        sheet.add()
        sheet.add("native: the page with libm compiled by rustc with overflow checks and debug assertions, against the interpreted engine")
        sheet.add("steps: the mean per call of the whole page, host and interpreted; more: the mean of the difference per input")
        sheet.add()
        sheet.add(f"time per call in the module, wasm32 in Node: a call computes {self.TIMED} inputs, 20 calls per run, {self.RUNS} runs, median of the means")
        for function in self.FOCUS:
            name = Math.NAMES[function]
            own = self.timed("wasm32", program, function)
            given = self.timed("wasm32", host, function)
            native = self.timed("engine", program, function)
            sheet.add(
                f"  {name:<8} host {given:8.1f} ns, interpreted {own:8.1f} ns, so {own - given:8.1f} ns more per call in wasm32; "
                f"interpreted natively {native:8.1f} ns; in 8.333 ms fit {8_333_333 / max(own - given, 1):,.0f} calls more"
            )
        sheet.add("after the runs:")
        for line in Machine.described()[1:]:
            sheet.add(line)
        sheet.write()


class Mir:
    NAMES = [
        "sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "exp", "exp2", "expm1", "log", "log10",
        "log2", "log1p", "cbrt", "sqrt", "pow", "atan2", "hypot", "fma", "fmod", "round", "floor", "sinf", "cosf",
        "expf", "logf", "powf", "tanhf", "cbrtf", "atan2f",
    ]

    def __init__(self, places):
        self.places = places
        self.folder = places.run / "mir"
        self.folder.mkdir(exist_ok=True)

    def run(self):
        sheet = Sheet(self.places, "mir", "Is the MIR of Rust's own libm in the library Rusterpret prepares?")
        sysroot = self.places.sysroot()
        tool = self.folder / "look"
        compile = [str(sysroot / "bin" / "rustc"), "--edition=2024", "-O", "-o", str(tool), "-C", f"link-arg=-Wl,-rpath,{sysroot}/lib"]
        subprocess.run(compile + [str(self.places.here / "mir.rs")], check=True)
        empty = self.folder / "empty.rs"
        empty.write_text("")
        host = re.search(r"host: (\S+)", subprocess.run([str(sysroot / "bin" / "rustc"), "-vV"], capture_output=True, text=True).stdout).group(1)
        command = [str(tool), "--crate-name=look", "--crate-type=lib", "--edition=2024", "--target", host]
        command += ["--sysroot", str(self.places.library()), str(empty), "--names", *self.NAMES]
        done = subprocess.run(command, capture_output=True, text=True)
        sheet.add(f"mir.rs asks the compiler, with the prepared library as its sysroot, for compiler_builtins::math::libm_math and its functions")
        sheet.add(f"the library: {self.places.library().parent.name}, prepared with {(self.places.library().parent / 'ready').read_text().strip()}")
        sheet.add()
        for line in done.stdout.splitlines():
            sheet.add("  " + line.replace("\t", "  "))
        for line in done.stderr.splitlines()[-5:]:
            sheet.add("  stderr: " + line)
        sheet.add(f"the tool ended with {done.returncode}")
        sheet.write()


class Probe:
    COMMANDS = {
        "seed": lambda places: Seed(places).run(),
        "libm": lambda places: Libm(places).run(),
        "mir": lambda places: Mir(places).run(),
        "casts": lambda places: Casts(places).run(),
        "page": lambda places: Site(places).visit(),
        "change": lambda places: Site(places).change(),
        "serve": lambda places: Site(places).serve(),
        "build": lambda places: Builds(places).all(),
        "equal": lambda places: Equal(places).run(),
        "scroll": lambda places: Scroll(places).run(),
        "math": lambda places: Math(places).run(),
        "corpus": lambda places: Corpus(places).run(),
        "speed": lambda places: Speed(places).run(),
    }

    @staticmethod
    def main(arguments):
        if len(arguments) != 1 or arguments[0] not in Probe.COMMANDS:
            raise SystemExit("usage: uv run --no-project probe.py " + "|".join(Probe.COMMANDS))
        Probe.COMMANDS[arguments[0]](Places())


Probe.main(sys.argv[1:])
