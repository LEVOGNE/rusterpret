import argparse
import hashlib
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import time
from datetime import datetime, timedelta, timezone
from pathlib import Path


class Area:
    varying = False

    def __init__(self, name, command, profiles, folder="", flags="", max_age_days=7, timeout=900):
        self.name = name
        self.command = command
        self.profiles = profiles
        self.folder = folder
        self.flags = flags
        self.max_age_days = max_age_days
        self.timeout = timeout

    def arguments(self, control):
        return self.command

    def configuration(self):
        return {"profile": "dev"}

    def environment(self, configuration):
        return {"RUSTFLAGS": self.flags} if self.flags else {}

    def account(self, entry, configuration, log, passed):
        return ""

    def missing(self):
        return ""


class Reference(Area):
    SETTING = "RUSTERPRET_REFERENCE"
    PACKAGE = "node_modules/@modelcontextprotocol/sdk/package.json"

    def __init__(self, name, profiles):
        super().__init__(name, [], profiles, timeout=300)

    def home(self):
        return Path(os.environ.get(self.SETTING, "")).resolve()

    def missing(self):
        if os.environ.get(self.SETTING) and (self.home() / self.PACKAGE).is_file():
            return ""
        return (
            f"the reference client is not installed: {self.SETTING} must name a folder "
            "in which `pnpm add @modelcontextprotocol/sdk` has run"
        )

    def arguments(self, control):
        script = self.home() / "check.mjs"
        shutil.copyfile(control.base / "tests/reference/check.mjs", script)
        self.folder = str(self.home())
        program = control.base / "target/debug/rusterpret"
        return ["node", str(script), str(program), str(control.base / "target/tmp/cache")]

    def configuration(self):
        version = json.loads((self.home() / self.PACKAGE).read_text()).get("version", "")
        return {"profile": "dev", "sdk": version}

    def account(self, entry, configuration, log, passed):
        return f", TypeScript SDK {configuration['sdk']}"


class Page(Area):
    def __init__(self, name, profiles):
        super().__init__(name, [], profiles, timeout=300)

    def missing(self):
        return "" if shutil.which("node") else "node is not installed: the script of the playground's page runs in it"

    def arguments(self, control):
        program = control.base / "target/debug/rusterpret"
        return ["node", "tests/playground/page.mjs", str(program), str(control.base / "target/tmp/cache")]

    def configuration(self):
        version = subprocess.run(["node", "--version"], capture_output=True, text=True).stdout.strip()
        return {"profile": "dev", "node": version}

    def account(self, entry, configuration, log, passed):
        return f", Node {configuration['node']}"


class Foreign(Area):
    TARGET = "aarch64-apple-darwin"
    APART = (
        ("searches_in_text_and_vectors_of_the_processor_answer_like_native_rust", "compares vector code of x86_64 with native x86_64"),
        ("the_arguments_of_a_local_library_are_those_cargo_check_gives_the_same_unit", "compares with `cargo check -v` for the target, and the toolchain of the host has no standard library of that target"),
    )

    def __init__(self, name, profiles):
        skipped = [part for test, _ in self.APART for part in ("--skip", test)]
        super().__init__(name, ["cargo", "test", "--test", "acceptance", "--", *skipped], profiles, timeout=1200)

    def configuration(self):
        return {"profile": "dev", "target": self.TARGET}

    def environment(self, configuration):
        return {"RUSTERPRET_TARGET": configuration["target"]}

    def account(self, entry, configuration, log, passed):
        apart = "; ".join(f"{test} left out: {reason}" for test, reason in self.APART)
        return f", the standard library of {configuration['target']} interpreted on this host; {apart}"


class Changed(Foreign):
    early = True
    FLOOR = 300
    CEILING = 600
    MARGIN = 2
    STARTING = 0.7
    TESTS = Path("tests/acceptance.rs")
    HEAD = re.compile(r"^#\[test\]\n(?:#\[[^\n]*\]\n)*fn ([a-z0-9_]+)\(", re.M)
    ITEM = re.compile(r"^(?:#\[[^\n]*\]\n)*(?:struct|enum|impl|const|static|fn|trait) ([A-Za-z0-9_]+)", re.M)

    def __init__(self, name, profiles):
        Area.__init__(self, name, [], profiles, timeout=300)

    @classmethod
    def bodies(cls, text):
        found = {}
        heads = list(cls.HEAD.finditer(text))
        for at, head in enumerate(heads):
            end = heads[at + 1].start() if at + 1 < len(heads) else len(text)
            found[head.group(1)] = text[head.start():end]
        return found

    @classmethod
    def helpers(cls, text):
        found = {}
        items = [item for item in cls.ITEM.finditer(text) if not text[max(0, item.start() - 8):item.start()].endswith("#[test]\n")]
        heads = sorted(list(cls.ITEM.finditer(text)), key=lambda item: item.start())
        starts = [head.start() for head in heads]
        for item in items:
            at = starts.index(item.start())
            end = starts[at + 1] if at + 1 < len(starts) else len(text)
            found.setdefault(item.group(1), []).append(text[item.start():end])
        return found

    @staticmethod
    def tag(root):
        done = subprocess.run(["git", "describe", "--tags", "--abbrev=0", "--match", "v*"], cwd=root, capture_output=True, text=True)
        return done.stdout.strip() if done.returncode == 0 else ""

    def chosen(self, root):
        tag = self.tag(root)
        if not tag:
            return tag, []
        earlier = subprocess.run(["git", "show", f"{tag}:{self.TESTS}"], cwd=root, capture_output=True, text=True)
        old = earlier.stdout if earlier.returncode == 0 else ""
        text = (Path(root) / self.TESTS).read_text()
        before, now = self.bodies(old), self.bodies(text)
        previous, present = self.helpers(old), self.helpers(text)
        changed = {name for name, parts in present.items() if previous.get(name) != parts and name not in now}
        apart = {test for test, _ in self.APART}
        used = lambda body: any(re.search(rf"\b{re.escape(name)}\b", body) for name in changed)
        return tag, sorted(name for name, body in now.items() if (before.get(name) != body or used(body)) and name not in apart)

    def arguments(self, control):
        _, names = self.chosen(control.base)
        return ["cargo", "test", "--test", "acceptance", "--", "--exact", *names] if names else []

    def limit(self, measured, count):
        known = measured and measured.get("tests", 0) > 0 and measured.get("seconds", 0) > 0
        each = measured["seconds"] / measured["tests"] if known else self.STARTING
        return max(self.FLOOR, min(self.CEILING, round(each * count * self.MARGIN)))


class Seeded(Area):
    varying = True
    ROUNDS = 20000

    def configuration(self):
        return {"profile": "dev", "seed": int(time.time()), "rounds": self.ROUNDS}

    def environment(self, configuration):
        return {"RUSTERPRET_SEED": str(configuration["seed"]), "RUSTERPRET_ROUNDS": str(configuration["rounds"])}

    def account(self, entry, configuration, log, passed):
        entry["seeds"] = (entry.get("seeds", []) + [configuration["seed"]])[-50:]
        entry["cumulative_rounds"] = entry.get("cumulative_rounds", 0) + (self.ROUNDS if passed else 0)
        verdict = "nothing found in budget" if passed else "failure to reproduce with this seed"
        return f", seed {configuration['seed']}, {entry['cumulative_rounds']} rounds in total, {verdict}"


class Sampled(Seeded):
    CASES = 500
    ROUNDS = CASES

    def configuration(self):
        return {"profile": "dev", "seed": int(time.time()), "rounds": self.CASES}

    def environment(self, configuration):
        return {"RUSTERPRET_SEED": str(configuration["seed"]), "RUSTERPRET_CASES": str(configuration["rounds"]), "RUSTERPRET_BUDGET": str(self.timeout - 300)}


class Fuzzing(Area):
    varying = True
    SECONDS = 180
    FLAGS = (
        "--cfg fuzzing -Cpasses=sancov-module -Cllvm-args=-sanitizer-coverage-level=4 "
        "-Cllvm-args=-sanitizer-coverage-inline-8bit-counters -Cllvm-args=-sanitizer-coverage-pc-table "
        "-Cllvm-args=-sanitizer-coverage-trace-compares -Cdebug-assertions"
    )

    def __init__(self, name, target, profiles):
        super().__init__(name, [], profiles, folder="fuzz", flags=self.FLAGS, timeout=self.SECONDS + 600)
        self.target = target

    def arguments(self, control):
        store = control.STORE / "fuzz" / self.target
        self.site = store / "site"
        for part in ("corpus", "artifacts", "site"):
            (store / part).mkdir(parents=True, exist_ok=True)
        build = ["cargo", "run", "--release", "--target", control.host(), "--target-dir", "../target/fuzz"]
        limits = [f"-max_total_time={self.SECONDS}", "-max_len=512", "-print_final_stats=1"]
        folders = [str(store / "corpus"), f"seeds/{self.target}", f"-artifact_prefix={store / 'artifacts'}/"]
        return [*build, "--bin", self.target, "--", *folders, *limits]

    def configuration(self):
        return {"profile": "release", "seconds": self.SECONDS, "flags": self.FLAGS}

    def environment(self, configuration):
        return {"RUSTFLAGS": self.flags, "TMPDIR": str(self.site)}

    def account(self, entry, configuration, log, passed):
        shutil.rmtree(self.site, ignore_errors=True)
        done = re.search(r"Done (\d+) runs in (\d+) second", log)
        runs, seconds = (int(done.group(1)), int(done.group(2))) if done else (0, 0)
        entry["cumulative_runs"] = entry.get("cumulative_runs", 0) + runs
        entry["cumulative_seconds"] = entry.get("cumulative_seconds", 0) + seconds
        verdict = "nothing found in budget" if passed else f"see .teststatus/fuzz/{self.target}/artifacts"
        return f", {runs} inputs in {seconds} s, {entry['cumulative_runs']} inputs in total, {verdict}"


class Switches:
    VARIABLE = "RUSTERPRET_TEST_SKIP"
    KINDS = (
        "allocator-symbols",
        "case-folding",
        "compiler-redirect",
        "copy-staging",
        "device-files",
        "duration",
        "fifo",
        "foreign-target",
        "fs-hard-links",
        "fs-links",
        "fs-permissions",
        "fs-race",
        "guest-network",
        "isolation-probe",
        "limit-memory",
        "limit-time",
        "native-hooks",
        "platform-elf",
        "platform-linux",
        "platform-proc",
        "process-control",
    )

    @classmethod
    def named(cls):
        named = [kind.strip() for kind in os.environ.get(cls.VARIABLE, "").split(",") if kind.strip()]
        unknown = [kind for kind in named if kind not in cls.KINDS]
        if unknown:
            raise ValueError(f"{cls.VARIABLE} names `{unknown[0]}`, which is no kind of the tests; the kinds are {', '.join(cls.KINDS)}")
        return sorted(set(named))

    @classmethod
    def counted(cls, skips):
        kinds = {}
        lines = skips.read_text(errors="replace").splitlines() if skips.is_file() else []
        for line in lines:
            test, kind, _ = (line.split("\t", 2) + ["", ""])[:3]
            kinds.setdefault(kind if kind in cls.KINDS else "unnamed", []).append(test)
        return kinds


class Group:
    GRACE = 5
    running = None

    def __init__(self, command, folder, environment, sink):
        self.process = subprocess.Popen(
            command,
            cwd=folder,
            env=environment,
            stdout=sink,
            stderr=subprocess.STDOUT,
            start_new_session=True,
        )
        self.number = self.process.pid
        Group.running = self

    def alive(self):
        try:
            os.killpg(self.number, 0)
        except ProcessLookupError:
            return False
        except PermissionError:
            return True
        return True

    def send(self, sign):
        try:
            os.killpg(self.number, sign)
        except (ProcessLookupError, PermissionError):
            pass

    def end(self):
        self.send(signal.SIGTERM)
        deadline = time.monotonic() + self.GRACE
        while self.alive() and time.monotonic() < deadline:
            self.process.poll()
            time.sleep(0.05)
        self.send(signal.SIGKILL)
        deadline = time.monotonic() + self.GRACE
        while self.alive() and time.monotonic() < deadline:
            self.process.poll()
            time.sleep(0.05)
        self.process.wait()
        return not self.alive()

    def finished(self, limit):
        try:
            code = self.process.wait(timeout=limit)
        except subprocess.TimeoutExpired:
            code = None
        emptied = self.end()
        Group.running = None
        return code, emptied

    @classmethod
    def interrupted(cls, sign, frame):
        if cls.running:
            cls.running.end()
        raise SystemExit(128 + sign)

    @classmethod
    def guard(cls):
        for sign in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP):
            signal.signal(sign, cls.interrupted)


class Cache:
    LIMIT = 3600
    BUILD = ["cargo", "build", "--quiet"]

    def __init__(self, base):
        self.base = base
        self.folder = base / "target" / "tmp" / "cache"
        self.binary = base / "target" / "debug" / "rusterpret"

    def pruned(self, log, shown):
        if not self.folder.is_dir():
            return Outcome("skipped", "cache-prune", "the cache folder of the tests is not there yet")
        built = subprocess.run(self.BUILD, cwd=self.base, capture_output=True, text=True)
        if built.returncode != 0 or not self.binary.is_file():
            return Outcome("skipped", "cache-prune", "warning: the program could not be built, so the cache folder of the tests was not pruned")
        began = time.monotonic()
        try:
            ran = subprocess.run([str(self.binary), "cache", "prune", "--all"], capture_output=True, text=True, timeout=self.LIMIT,
                                 env=dict(os.environ, RUSTERPRET_CACHE=str(self.folder)))
        except subprocess.TimeoutExpired:
            return Outcome("skipped", "cache-prune", f"warning: pruning the cache folder of the tests took longer than {self.LIMIT} s and was ended")
        log.write_text(ran.stdout + ran.stderr)
        lines = [line for line in ran.stdout.splitlines() if line.strip()]
        last = lines[-1] if lines else "no output"
        taken = time.monotonic() - began
        if ran.returncode != 0:
            return Outcome("skipped", "cache-prune", f"warning: `rusterpret cache prune --all` ended with {ran.returncode}: {last}")
        return Outcome("executed", "cache-prune", f"{last}, {taken:.1f} s, outside the budget, {shown}")


class Aside:
    HELD = "aside"
    CACHE = "cache"
    CRATES = "crates"
    NAMED = re.compile(r"^rusterpret-(\d+)-")
    PROCESSES = Path("/proc")
    WHOLE = 1.8
    DUE = 3
    FREE = 20

    def __init__(self, base):
        self.folder = base / "target" / "tmp"
        self.held = self.folder / self.HELD

    def alive(self, number):
        if self.PROCESSES.is_dir():
            return (self.PROCESSES / str(number)).exists()
        try:
            os.kill(number, 0)
        except ProcessLookupError:
            return False
        except OSError:
            return True
        return True

    def busy(self):
        if not self.PROCESSES.is_dir():
            return 0
        built = str(self.folder.parent) + os.sep
        found = 0
        with os.scandir(self.PROCESSES) as entries:
            for entry in entries:
                if not entry.name.isdigit() or int(entry.name) == os.getpid():
                    continue
                try:
                    found += os.readlink(os.path.join(entry.path, "exe")).startswith(built)
                except OSError:
                    continue
        return found

    def found(self):
        with os.scandir(self.folder) as entries:
            for entry in entries:
                named = self.NAMED.match(entry.name)
                linked = entry.is_symlink()
                if named and (linked or entry.is_dir(follow_symlinks=False)):
                    yield entry.path, int(named.group(1)), linked

    def opened(self, folder):
        os.chmod(folder, 0o700)
        with os.scandir(folder) as entries:
            inner = [entry.path for entry in entries if entry.is_dir(follow_symlinks=False)]
        for path in inner:
            self.opened(path)

    def remove(self, path):
        try:
            shutil.rmtree(path)
        except OSError:
            self.opened(path)
            shutil.rmtree(path)

    def batches(self):
        if not self.held.is_dir():
            return []
        with os.scandir(self.held) as entries:
            return sorted(entry.name for entry in entries if entry.is_dir(follow_symlinks=False))

    def weight(self):
        lying = len(self.batches())
        return f"{lying} batches lie aside, about {lying * self.WHOLE:.0f} GB if each holds a whole run ({self.WHOLE} GB measured for one)"

    def due(self):
        return len(self.batches()) > self.DUE

    def crates(self):
        cache = self.folder / self.CACHE
        if cache.is_symlink() or not cache.is_dir():
            return
        with os.scandir(cache) as entries:
            versions = [entry for entry in entries if entry.is_dir(follow_symlinks=False)]
        for version in versions:
            crates = Path(version.path) / self.CRATES
            if crates.is_dir() and not crates.is_symlink():
                yield crates, f"{self.CRATES}-{version.name}"

    def moved(self, stamp, green):
        if not self.folder.is_dir():
            return Outcome("skipped", "aside", "the folder of the tests is not there yet"), False
        began = time.monotonic()
        batch = self.held / stamp
        taken = kept = failed = caches = 0
        ended = []
        for path, number, linked in self.found():
            if self.alive(number):
                kept += 1
            else:
                ended.append((Path(path), Path(path).name))
        busy = self.busy()
        for path, name in ended + ([] if kept or busy else list(self.crates())):
            try:
                batch.mkdir(parents=True, exist_ok=True)
                os.rename(path, batch / name)
                taken += name.startswith("rusterpret-")
                caches += name.startswith(self.CRATES)
            except OSError:
                failed += 1
        spent = time.monotonic() - began
        fate = "removed by `testctl.py clear`" if green else "kept by `testctl.py clear`, because the run before was not green"
        rest = f", {failed} not movable" if failed else ""
        rest += f", {kept} of living processes left" if kept else ""
        rest += f", {busy} processes run a program of this tree" if busy else ""
        rest += ", so the crates of the cache stay too" if kept or busy else ""
        where = f" to target/tmp/{self.HELD}/{stamp}, {fate}" if taken or caches else ""
        return Outcome("executed", "aside", f"{taken} folders of tests of ended processes and the crates of {caches} cache folders moved{where}{rest}, {spent:.1f} s, outside the budget, {self.weight()}"), bool(taken or caches)

    def cleared(self, kept):
        began = time.monotonic()
        removed = failed = 0
        for name in self.batches():
            if name == kept:
                continue
            try:
                self.remove(self.held / name)
                removed += 1
            except OSError:
                failed += 1
        left = self.batches()
        rest = f", {failed} not removable" if failed else ""
        spared = ", the one of the last run that was not green among them" if kept in left else ""
        return Outcome("executed", "aside", f"{removed} batches removed below {self.held}{rest}, {len(left)} left{spared}, {time.monotonic() - began:.1f} s")


class Outcome:
    def __init__(self, group, area, detail):
        self.group = group
        self.area = area
        self.detail = detail

    def line(self):
        return f"{self.group:<11}{self.area:<16}{self.detail}"


class Deferred:
    def __init__(self, name, tool, probe, trigger, calm, alarm):
        self.name = name
        self.tool = tool
        self.probe = probe
        self.trigger = re.compile(trigger)
        self.calm = calm
        self.alarm = alarm

    def version(self, root):
        try:
            result = subprocess.run(self.probe, cwd=root, capture_output=True, text=True, timeout=60)
        except (OSError, subprocess.TimeoutExpired):
            return ""
        return result.stdout.strip().splitlines()[0] if result.returncode == 0 and result.stdout.strip() else ""

    def triggered(self, root):
        sources = sorted((root / "src").rglob("*.rs"))
        return any(self.trigger.search(path.read_text(errors="replace")) for path in sources)


class Excepted(Deferred):
    def __init__(self, name, tool, probe, trigger, calm, alarm, allowed):
        super().__init__(name, tool, probe, trigger, calm, alarm)
        self.allowed = " ".join(allowed.split())

    def triggered(self, root):
        sources = sorted((root / "src").rglob("*.rs"))
        texts = [path.read_text(errors="replace") for path in sources]
        found = sum(len(self.trigger.findall(text)) for text in texts)
        kept = sum(" ".join(text.split()).count(self.allowed) for text in texts)
        return (found, kept) != (1, 1)


class Candidate:
    def __init__(self, root, store):
        self.root = root
        self.store = store
        self.path = store / "deep"
        self.commit = None
        self.tree = ""

    def git(self, *arguments, cwd=None, environment=None):
        result = subprocess.run(
            ["git", *arguments], cwd=cwd or self.root, env=environment, capture_output=True, text=True
        )
        if result.returncode != 0:
            raise RuntimeError(f"git {' '.join(arguments)}: {result.stderr.strip()}")
        return result.stdout.strip()

    def prepare(self):
        head = self.git("rev-parse", "HEAD")
        index = dict(os.environ, GIT_INDEX_FILE=str(self.store / "index"))
        self.git("read-tree", head, environment=index)
        self.git("add", "--all", environment=index)
        self.tree = self.git("write-tree", environment=index)
        source = head
        if self.tree == self.git("rev-parse", f"{head}^{{tree}}"):
            self.commit = head
        else:
            identity = ("-c", "user.name=testctl", "-c", "user.email=testctl@localhost")
            source = self.git(*identity, "commit-tree", self.tree, "-p", head, "-m", "testctl: working tree")
        if (self.path / ".git").exists():
            self.git("checkout", "--detach", "--force", source, cwd=self.path)
            self.git("clean", "-fd", cwd=self.path)
        else:
            self.git("worktree", "prune")
            self.git("worktree", "add", "--detach", "--force", str(self.path), source)
        return self.path

    def label(self):
        if self.commit:
            return f"isolated copy of commit {self.commit}"
        return f"isolated copy of the working tree with uncommitted changes (tree {self.tree[:12]}), no commit"


class Pressure:
    FILE = Path("/proc/pressure/io")
    LIMIT = 25.0

    @classmethod
    def now(cls):
        try:
            first = cls.FILE.read_text().splitlines()[0]
        except (OSError, IndexError):
            return None
        found = re.search(r"avg10=([0-9.]+)", first)
        return float(found.group(1)) if found else None

    @classmethod
    def heavy(cls, value):
        return value is not None and value > cls.LIMIT

    @classmethod
    def shown(cls, value):
        return "not reported by this system" if value is None else f"{value:.2f} percent"


class TestControl:
    ROOT = Path(__file__).resolve().parent
    STORE = ROOT / ".teststatus"
    STATUS = STORE / "status.json"
    LOCK = STORE / "lock"
    LOGS = STORE / "logs"
    INPUTS = (
        "src",
        "tests",
        "examples",
        "docs",
        "fuzz",
        "guest",
        "build.rs",
        "install.sh",
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "README.md",
        "CHANGELOG.md",
        "BENCHMARKS.md",
    )
    BUDGETS = {"quick": 300, "nightly": 5400, "full": 6900}
    CLEAR = "clear"
    MEASURED = "acceptance"
    LONGEST = 900
    CALM = 4.0
    ISOLATED = ("nightly", "full")
    SCHEDULES = {"nightly": 1, "full": 7}
    COVERING = {"nightly": ("nightly", "full"), "full": ("full",)}
    ALWAYS = ("quick", "nightly", "full")
    DEEP = ("nightly", "full")
    AREAS = (
        Area("format", ["cargo", "fmt", "--check"], ALWAYS),
        Area("lint", ["cargo", "clippy", "--all-targets", "--", "-D", "warnings"], ALWAYS),
        Area("fuzz-format", ["cargo", "fmt", "--check"], ALWAYS, folder="fuzz"),
        Area(
            "fuzz-lint",
            ["cargo", "clippy", "--target-dir", "../target/fuzz-lint", "--", "-D", "warnings"],
            ALWAYS,
            folder="fuzz",
            flags="--cfg fuzzing",
        ),
        Area("guest-format", ["cargo", "fmt", "--check"], ALWAYS, folder="guest"),
        Area(
            "guest-lint",
            ["cargo", "clippy", "--release", "--target-dir", "../target/guest", "--", "-D", "warnings"],
            ALWAYS,
            folder="guest",
        ),
        Area("acceptance", ["cargo", "test"], ALWAYS),
        Page("playground-page", ALWAYS),
        Reference("mcp-client", ALWAYS),
        Foreign("foreign-target", DEEP),
        Changed("foreign-new", ("quick",)),
        Seeded(
            "random-deep",
            ["cargo", "test", "--test", "acceptance", "--", "like_native_rust", "random_requests"],
            DEEP,
            timeout=2700,
        ),
        Sampled(
            "random-instances",
            ["cargo", "test", "--test", "acceptance", "deep_random_overflow_checks", "--", "--ignored", "--nocapture"],
            DEEP,
            timeout=2700,
        ),
        Fuzzing("fuzz-request", "request", DEEP),
        Fuzzing("fuzz-json", "json", DEEP),
        Fuzzing("fuzz-message", "message", DEEP),
        Fuzzing("fuzz-inputs", "inputs", DEEP),
        Area("cold-start", ["cargo", "test", "--test", "acceptance", "cold_start", "--", "--ignored", "--test-threads", "1", "--nocapture"], DEEP, timeout=2400),
        Area(
            "measure-tests",
            ["cargo", "test", "--release", "--test", "acceptance", "--", "--ignored", "--exact", "benchmark", "endurance", "--test-threads", "1"],
            ("full",),
            timeout=2400,
        ),
        Area("package", ["cargo", "package", "--allow-dirty", "--target-dir", "target/verify"], DEEP),
    )
    DEFERRED = (
        Excepted(
            "miri",
            "Miri",
            ["cargo", "miri", "--version"],
            r"\bunsafe\s*(\{|fn\b|impl\b|trait\b|extern\b)",
            "not applicable: the only unsafe in src/ is the one allowed block of getrlimit and setrlimit, two calls of the system Miri does not check; checked in this run",
            "unsafe in src/ that is not the one allowed block of getrlimit and setrlimit, or that block changed or is gone: not allowed, and core cases under Miri are due before merging",
            'unsafe extern "C" { safe fn getrlimit(resource: i32, limit: &mut Limit) -> i32; safe fn setrlimit(resource: i32, limit: &Limit) -> i32; }',
        ),
        Deferred(
            "loom",
            "Loom",
            None,
            r"sync::atomic|\bAtomic[A-Z]|\bUnsafeCell\b",
            "not applicable: no atomics and no UnsafeCell in src/, checked in this run",
            "atomics or UnsafeCell in src/: Loom models are due before merging",
        ),
    )

    def __init__(self, profile, force, scheduled, only=()):
        self.only = tuple(only)
        self.load_at_start = os.getloadavg()[0]
        self.pressure_at_start = Pressure.now()
        self.profile = profile
        self.force = force or profile == "full"
        self.scheduled = scheduled
        self.started = time.monotonic()
        self.outcomes = []
        self.candidate = Candidate(self.ROOT, self.STORE) if profile in self.ISOLATED else None
        self.base = self.candidate.prepare() if self.candidate else self.ROOT
        self.tools = {"rustc": self.capture(["rustc", "-vV"]), "cargo": self.capture(["cargo", "-V"])}
        self.switched = Switches.named()
        self.state = self.state_hash()
        self.status = self.load()
        self.granted = self.budget()

    @classmethod
    def main(cls):
        parser = argparse.ArgumentParser(prog="testctl.py")
        parser.add_argument("profile", choices=sorted([*cls.BUDGETS, cls.CLEAR]))
        parser.add_argument("--force", action="store_true")
        parser.add_argument("--scheduled", action="store_true")
        parser.add_argument("--only", default="")
        arguments = parser.parse_args()
        only = [part for part in arguments.only.split(",") if part]
        if only and arguments.profile != "quick":
            print("nothing started: --only belongs to the profile quick")
            return 2
        try:
            Switches.named()
        except ValueError as error:
            print(f"nothing started: {error}")
            return 2
        pressure = Pressure.now()
        if arguments.profile == "full" and Pressure.heavy(pressure):
            print(f"nothing started: the disk is under pressure ({Pressure.shown(pressure)} of the last 10 s in {Pressure.FILE}, above {Pressure.LIMIT:.0f}), and tests of time fail under it whatever the code; full waits for a quiet disk")
            return 2
        if arguments.profile != cls.CLEAR and cls.room() < Aside.FREE:
            print(f"nothing started: {cls.room():.1f} GB are free on the disk of {cls.ROOT}, below {Aside.FREE}; `testctl.py clear` removes what earlier runs left aside")
            return 2
        cls.STORE.mkdir(exist_ok=True)
        if not cls.acquire():
            print("another test run holds .teststatus/lock, nothing started")
            return 2
        Group.guard()
        try:
            if arguments.profile == cls.CLEAR:
                return cls.clear()
            return cls(arguments.profile, arguments.force, arguments.scheduled, only).run()
        except RuntimeError as error:
            print(f"incomplete {arguments.profile}: the isolated copy could not be prepared: {error}")
            return 1
        finally:
            cls.LOCK.unlink(missing_ok=True)

    @classmethod
    def acquire(cls):
        try:
            handle = os.open(cls.LOCK, os.O_CREAT | os.O_EXCL | os.O_WRONLY)
        except FileExistsError:
            owner = cls.LOCK.read_text().strip()
            if owner.isdigit() and cls.alive(int(owner)):
                return False
            cls.LOCK.unlink(missing_ok=True)
            return cls.acquire()
        os.write(handle, str(os.getpid()).encode())
        os.close(handle)
        return True

    @staticmethod
    def alive(process):
        try:
            os.kill(process, 0)
        except OSError:
            return False
        return True

    @staticmethod
    def now():
        return datetime.now(timezone.utc).replace(microsecond=0)

    def capture(self, command):
        result = subprocess.run(command, cwd=self.base, capture_output=True, text=True)
        return result.stdout.strip()

    def host(self):
        return re.search(r"^host: (\S+)", self.tools["rustc"], re.M).group(1)

    def state_hash(self):
        digest = hashlib.sha256()
        files = []
        for entry in self.INPUTS:
            path = self.base / entry
            files.extend(sorted(item for item in path.rglob("*") if item.is_file()) if path.is_dir() else [path])
        for path in files:
            digest.update(str(path.relative_to(self.base)).encode())
            digest.update(path.read_bytes() if path.is_file() else b"missing")
        digest.update(json.dumps(self.tools, sort_keys=True).encode())
        digest.update(json.dumps(self.switched).encode())
        return digest.hexdigest()

    @classmethod
    def swept(cls):
        recorded = cls.load().get(Aside.HELD, {})
        return [Aside(base).cleared(recorded.get(str(base), {}).get("kept")) for base in (cls.ROOT, cls.STORE / "deep")]

    @classmethod
    def clear(cls):
        print("the removal presses the disk: not beside a measurement or a run that counts as proof")
        for outcome in cls.swept():
            print(outcome.line())
        return 0

    @classmethod
    def room(cls):
        return shutil.disk_usage(cls.ROOT).free / 2**30

    @classmethod
    def load(cls):
        try:
            status = json.loads(cls.STATUS.read_text())
            return status if isinstance(status.get("areas"), dict) else {"areas": {}}
        except (OSError, ValueError, AttributeError):
            return {"areas": {}}

    def save(self):
        temporary = self.STATUS.with_suffix(".tmp")
        temporary.write_text(json.dumps(self.status, indent=2, sort_keys=True))
        os.replace(temporary, self.STATUS)

    def commit(self):
        if self.candidate:
            return self.candidate.commit
        head = self.capture(["git", "rev-parse", "HEAD"])
        dirty = self.capture(["git", "status", "--porcelain"])
        return head if head and not dirty else None

    def tested(self):
        if self.candidate:
            return self.candidate.label()
        return f"commit {self.commit() or 'uncommitted working copy'}"

    def calm(self):
        return self.status["areas"].get(self.MEASURED, {}).get("calm_duration_seconds")

    def budget(self):
        return self.BUDGETS[self.profile]

    def apart(self, area):
        return self.profile == "quick" and area.name == self.MEASURED

    def bound(self, area):
        if self.apart(area):
            return self.LONGEST
        return max(1, min(area.timeout, self.remaining()))

    def remaining(self):
        return self.granted - (time.monotonic() - self.started)

    def narrowed(self, area, command):
        if not self.only or area.name != self.MEASURED:
            return command
        return [*command, *([] if "--" in command else ["--"]), *self.only]

    def counted(self, log):
        passed = sum(int(found) for found in re.findall(r"^test result: \w+\. (\d+) passed", log, re.M))
        left = sum(int(found) for found in re.findall(r"(\d+) filtered out", log))
        return passed, left

    def reusable(self, area, entry):
        if self.force or area.varying or not entry:
            return False
        fresh = entry.get("next_due", "") > self.now().isoformat()
        return entry.get("result") == "passed" and entry.get("state") == self.state and fresh

    def execute(self, area, entry):
        configuration = area.configuration()
        command = self.narrowed(area, area.arguments(self))
        early = getattr(area, "early", False)
        if early and not command:
            tag, _ = area.chosen(self.base)
            since = f"since {tag}" if tag else "because no tag is known"
            self.outcomes.append(Outcome("skipped", area.name, f"no test is new or changed {since}"))
            return
        part = bool(self.only) and area.name == self.MEASURED
        environment = dict(os.environ, **area.environment(configuration))
        moment = self.now()
        self.LOGS.mkdir(exist_ok=True)
        log = self.LOGS / f"{area.name}-{moment.strftime('%Y%m%dT%H%M%SZ')}.log"
        skips = log.with_suffix(".skips")
        environment["RUSTERPRET_TEST_SKIPS"] = str(skips)
        began = time.monotonic()
        measured = self.status.get("early", {}).get(area.name)
        limit = area.limit(measured, len(command) - command.index("--exact") - 1) if early else self.bound(area)
        with log.open("w") as sink:
            group = Group(command, self.base / area.folder, environment, sink)
            code, emptied = group.finished(limit)
        result = "passed" if code == 0 else f"failed (exit {code})"
        if code is None:
            result = f"aborted after {limit:.0f} s"
        if not emptied:
            result = f"{result}, and processes of its group {group.number} are left"
        duration = round(time.monotonic() - began, 1)
        if self.apart(area):
            self.started += duration
        passed = result == "passed"
        if early:
            ran, _ = self.counted(log.read_text(errors="replace"))
            tag, _ = area.chosen(self.base)
            if passed and ran:
                self.status.setdefault("early", {})[area.name] = {"seconds": duration, "tests": ran}
                self.save()
            detail = f"{result}, {ran} tests new or changed since {tag} run under {configuration['target']}, {duration} s of at most {limit:.0f}, {log.relative_to(self.ROOT)}; an early warning, never a proof for foreign-target, which full runs"
            self.outcomes.append(Outcome("partial" if passed else "incomplete", area.name, detail))
            return
        if part:
            ran, left = self.counted(log.read_text(errors="replace"))
            named = ",".join(self.only)
            detail = f"{result}, {ran} tests run and {left} left out by --only {named}, {duration} s, {log.relative_to(self.ROOT)}; the area stays due, and this is no proof for a candidate or a release"
            self.outcomes.append(Outcome("partial" if passed else "incomplete", area.name, detail))
            return
        updated = dict(entry or {})
        updated.update(
            last_attempt=moment.isoformat(),
            state=self.state,
            commit=self.commit(),
            isolated=bool(self.candidate),
            command=" ".join(command),
            configuration=configuration,
            tools=self.tools,
            duration_seconds=duration,
            load_at_start=round(self.load_at_start, 2),
            pressure_at_start=self.pressure_at_start,
            result=result,
            log=str(log.relative_to(self.ROOT)),
            next_due=(moment + timedelta(days=area.max_age_days)).isoformat() if passed else moment.isoformat(),
        )
        if passed:
            updated["last_success"] = moment.isoformat()
            if self.load_at_start <= self.CALM and not Pressure.heavy(self.pressure_at_start):
                updated["calm_duration_seconds"] = duration
        account = area.account(updated, configuration, log.read_text(errors="replace"), passed)
        self.status["areas"][area.name] = updated
        self.save()
        kinds = Switches.counted(skips)
        parts = sum(len(tests) for tests in kinds.values())
        left = f", {parts} parts of tests not run, listed in {skips.relative_to(self.ROOT)}" if parts else ""
        detail = f"{result}, {duration} s, {updated['log']}{account}{left}"
        self.outcomes.append(Outcome("executed" if passed else "incomplete", area.name, detail))
        for kind, tests in sorted(kinds.items()):
            switched = "switched off" if kind in self.switched else "not available here"
            self.outcomes.append(Outcome("skipped", area.name, f"{kind} ({switched}): {len(tests)} parts of {len(set(tests))} tests"))
        if parts:
            self.outcomes.append(Outcome("skipped", area.name, f"in all: {parts} parts of {len({test for tests in kinds.values() for test in tests})} tests in {len(kinds)} kinds"))

    def defer(self, deferred):
        version = deferred.version(self.base) if deferred.probe else ""
        tool = f"; {deferred.tool} {version}" if version else f"; {deferred.tool} is not installed"
        tool = tool if deferred.probe else ""
        entry = dict(self.status.setdefault("deferred", {}).get(deferred.name, {}))
        entry.update(checked=self.now().isoformat(), tool=version)
        if not deferred.triggered(self.base):
            entry.pop("due_since", None)
            self.outcomes.append(Outcome("skipped", deferred.name, f"{deferred.calm}{tool}"))
        else:
            entry.setdefault("due_since", self.now().isoformat())
            since = entry["due_since"]
            self.outcomes.append(Outcome("incomplete", deferred.name, f"{deferred.alarm}{tool}; due since {since}"))
        self.status["deferred"][deferred.name] = entry

    def schedule(self):
        recorded = self.status.setdefault("schedule", {})
        if self.scheduled:
            recorded[self.profile] = {"last_run": self.now().isoformat(), "tested": self.tested()}
        for profile, days in self.SCHEDULES.items():
            self.outcomes.append(Outcome("schedule", profile, self.kept(profile, days, recorded)))

    def kept(self, profile, days, recorded):
        runs = [(recorded.get(by, {}).get("last_run", ""), by) for by in self.COVERING[profile]]
        if not recorded.get(profile, {}).get("last_run", ""):
            return "not set up: no automatic run is recorded"
        last, by = max(runs)
        through = "" if by == profile else f", a run of {by}, which has the areas of {profile}"
        if last > (self.now() - timedelta(days=2 * days)).isoformat():
            return f"active: last automatic run {last}{through}"
        return f"stale: last automatic run {last}{through}, expected every {days} day(s)"

    def headed(self):
        switched = f", {Switches.VARIABLE}={','.join(self.switched)}" if self.switched else ""
        print(f"profile {self.profile}, state {self.state[:12]}, {self.tested()}{switched}")
        loaded = ", above 4: an abort at the budget under this load says nothing about the code" if self.load_at_start > self.CALM else ""
        pressed = f", above {Pressure.LIMIT:.0f}: a red test of time under this pressure says nothing about the code" if Pressure.heavy(self.pressure_at_start) else ""
        suite = f", and {self.LONGEST} s for {self.MEASURED} apart from it" if self.profile == "quick" else ""
        print(f"budget {self.granted:.0f} s{suite}, load at the start {self.load_at_start:.2f}{loaded}")
        print(f"pressure of the disk at the start {Pressure.shown(self.pressure_at_start)}{pressed}", flush=True)

    def run(self):
        self.headed()
        self.LOGS.mkdir(exist_ok=True)
        before = self.status.setdefault(Aside.HELD, {}).setdefault(str(self.base), {})
        green = before.get("green", True)
        before["green"] = False
        if not self.only:
            stamp = self.now().strftime("%Y%m%dT%H%M%SZ")
            outcome, taken = Aside(self.base).moved(stamp, green)
            self.outcomes.append(outcome)
            if taken and not green:
                before["kept"] = stamp
            self.save()
            log = self.LOGS / f"cache-prune-{self.now().strftime('%Y%m%dT%H%M%SZ')}.log"
            self.outcomes.append(Cache(self.base).pruned(log, log.relative_to(self.ROOT)))
            self.started = time.monotonic()
        for area in self.AREAS:
            entry = self.status["areas"].get(area.name)
            if self.profile not in area.profiles:
                self.outcomes.append(Outcome("skipped", area.name, f"not part of profile {self.profile}"))
            elif area.missing():
                self.outcomes.append(Outcome("skipped", area.name, area.missing()))
            elif entry and self.reusable(area, entry):
                detail = f"passed on {entry['last_success']}, inputs unchanged, due again {entry['next_due']}"
                self.outcomes.append(Outcome("reused", area.name, detail))
            elif self.remaining() < 1 and not getattr(area, "early", False) and not self.apart(area):
                self.outcomes.append(Outcome("incomplete", area.name, "budget exhausted, stays due"))
            else:
                self.execute(area, entry)
        for deferred in self.DEFERRED:
            self.defer(deferred)
        self.schedule()
        green = not any(outcome.group == "incomplete" for outcome in self.outcomes)
        before["green"] = green
        self.save()
        if self.scheduled:
            self.outcomes.extend(self.swept())
        aside = Aside(self.base)
        if aside.due():
            print(f"`testctl.py clear` is due: {aside.weight()}")
        calm = self.calm()
        if self.profile == "quick" and calm and calm > self.LONGEST:
            self.outcomes.append(Outcome("incomplete", self.MEASURED, f"the suite is too long for quick: it took {calm} s on the quiet machine, and quick gives it at most {self.LONGEST} s"))
        for group in ("executed", "partial", "reused", "skipped", "schedule", "incomplete"):
            for outcome in self.outcomes:
                if outcome.group == group:
                    print(outcome.line())
        return 1 if any(outcome.group == "incomplete" for outcome in self.outcomes) else 0


if __name__ == "__main__":
    sys.exit(TestControl.main())
