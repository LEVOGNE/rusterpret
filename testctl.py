import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
import time
from datetime import datetime, timedelta, timezone
from pathlib import Path


class Area:
    def __init__(self, name, command, profiles, max_age_days=7, varying=False, timeout=900):
        self.name = name
        self.command = command
        self.profiles = profiles
        self.max_age_days = max_age_days
        self.varying = varying
        self.timeout = timeout


class Outcome:
    def __init__(self, group, area, detail):
        self.group = group
        self.area = area
        self.detail = detail

    def line(self):
        return f"{self.group:<11}{self.area:<13}{self.detail}"


class Deferred:
    def __init__(self, name, tool, probe, trigger, calm, alarm, blocking):
        self.name = name
        self.blocking = blocking
        self.tool = tool
        self.probe = probe
        self.trigger = re.compile(trigger) if trigger else None
        self.calm = calm
        self.alarm = alarm

    def version(self, root):
        try:
            result = subprocess.run(self.probe, cwd=root, capture_output=True, text=True, timeout=60)
        except (OSError, subprocess.TimeoutExpired):
            return ""
        return result.stdout.strip().splitlines()[0] if result.returncode == 0 and result.stdout.strip() else ""

    def triggered(self, root):
        if self.trigger is None:
            return True
        sources = sorted((root / "src").rglob("*.rs"))
        return any(self.trigger.search(path.read_text(errors="replace")) for path in sources)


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
        "build.rs",
        "install.sh",
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "README.md",
        "CHANGELOG.md",
        "BENCHMARKS.md",
    )
    BUDGETS = {"quick": 300, "nightly": 5400, "full": 3600}
    ISOLATED = ("nightly", "full")
    SCHEDULES = {"nightly": 1, "full": 7}
    DEEP_ROUNDS = 20000
    AREAS = (
        Area("format", ["cargo", "fmt", "--check"], ("quick", "nightly", "full")),
        Area("lint", ["cargo", "clippy", "--all-targets", "--", "-D", "warnings"], ("quick", "nightly", "full")),
        Area("acceptance", ["cargo", "test"], ("quick", "nightly", "full")),
        Area(
            "random-deep",
            ["cargo", "test", "--test", "acceptance", "--", "like_native_rust", "random_requests"],
            ("nightly", "full"),
            varying=True,
            timeout=1800,
        ),
        Area("package", ["cargo", "package", "--allow-dirty", "--target-dir", "target/verify"], ("nightly", "full")),
    )
    DEFERRED = (
        Deferred(
            "miri",
            "Miri",
            ["cargo", "miri", "--version"],
            r"\bunsafe\s*(\{|fn\b|impl\b|trait\b|extern\b)",
            "not applicable: no unsafe in src/, checked in this run",
            "unsafe in src/: core cases under Miri are due before merging",
            True,
        ),
        Deferred(
            "loom",
            "Loom",
            None,
            r"sync::atomic|\bAtomic[A-Z]|\bUnsafeCell\b",
            "not applicable: no atomics and no UnsafeCell in src/, checked in this run",
            "atomics or UnsafeCell in src/: Loom models are due before merging",
            True,
        ),
        Deferred(
            "fuzzing",
            "cargo-fuzz",
            ["cargo", "fuzz", "--version"],
            None,
            "",
            "the HTTP parser reads input from outside and has no coverage-guided fuzzing",
            False,
        ),
    )

    def __init__(self, profile, force, scheduled):
        self.profile = profile
        self.force = force or profile == "full"
        self.scheduled = scheduled
        self.started = time.monotonic()
        self.outcomes = []
        self.candidate = Candidate(self.ROOT, self.STORE) if profile in self.ISOLATED else None
        self.base = self.candidate.prepare() if self.candidate else self.ROOT
        self.tools = {"rustc": self.capture(["rustc", "-vV"]), "cargo": self.capture(["cargo", "-V"])}
        self.state = self.state_hash()
        self.status = self.load()

    @classmethod
    def main(cls):
        parser = argparse.ArgumentParser(prog="testctl.py")
        parser.add_argument("profile", choices=sorted(cls.BUDGETS))
        parser.add_argument("--force", action="store_true")
        parser.add_argument("--scheduled", action="store_true")
        arguments = parser.parse_args()
        cls.STORE.mkdir(exist_ok=True)
        if not cls.acquire():
            print("another test run holds .teststatus/lock, nothing started")
            return 2
        try:
            return cls(arguments.profile, arguments.force, arguments.scheduled).run()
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
        return digest.hexdigest()

    def load(self):
        try:
            status = json.loads(self.STATUS.read_text())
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

    def remaining(self):
        return self.BUDGETS[self.profile] - (time.monotonic() - self.started)

    def reusable(self, area, entry):
        if self.force or area.varying or not entry:
            return False
        fresh = entry.get("next_due", "") > self.now().isoformat()
        return entry.get("result") == "passed" and entry.get("state") == self.state and fresh

    def execute(self, area, entry):
        environment = dict(os.environ)
        configuration = {"profile": "dev"}
        if area.varying:
            configuration = {"profile": "dev", "seed": int(time.time()), "rounds": self.DEEP_ROUNDS}
            environment["RUSTERPRET_SEED"] = str(configuration["seed"])
            environment["RUSTERPRET_ROUNDS"] = str(configuration["rounds"])
        moment = self.now()
        self.LOGS.mkdir(exist_ok=True)
        log = self.LOGS / f"{area.name}-{moment.strftime('%Y%m%dT%H%M%SZ')}.log"
        began = time.monotonic()
        limit = max(1, min(area.timeout, self.remaining()))
        with log.open("w") as sink:
            try:
                code = subprocess.run(
                    area.command, cwd=self.base, env=environment, stdout=sink, stderr=subprocess.STDOUT, timeout=limit
                ).returncode
                result = "passed" if code == 0 else f"failed (exit {code})"
            except subprocess.TimeoutExpired:
                result = f"aborted after {limit:.0f} s"
        duration = round(time.monotonic() - began, 1)
        passed = result == "passed"
        updated = dict(entry or {})
        updated.update(
            last_attempt=moment.isoformat(),
            state=self.state,
            commit=self.commit(),
            isolated=bool(self.candidate),
            command=" ".join(area.command),
            configuration=configuration,
            tools=self.tools,
            duration_seconds=duration,
            result=result,
            log=str(log.relative_to(self.ROOT)),
            next_due=(moment + timedelta(days=area.max_age_days)).isoformat() if passed else moment.isoformat(),
        )
        if passed:
            updated["last_success"] = moment.isoformat()
        if area.varying:
            updated["seeds"] = (updated.get("seeds", []) + [configuration["seed"]])[-50:]
            updated["cumulative_rounds"] = updated.get("cumulative_rounds", 0) + (self.DEEP_ROUNDS if passed else 0)
        self.status["areas"][area.name] = updated
        self.save()
        detail = f"{result}, {duration} s, {updated['log']}"
        if area.varying:
            verdict = "nothing found in budget" if passed else "failure to reproduce with this seed"
            detail += f", seed {configuration['seed']}, {updated['cumulative_rounds']} rounds in total, {verdict}"
        self.outcomes.append(Outcome("executed" if passed else "incomplete", area.name, detail))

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
            group = "incomplete" if deferred.blocking else "due"
            self.outcomes.append(Outcome(group, deferred.name, f"{deferred.alarm}{tool}; due since {since}"))
        self.status["deferred"][deferred.name] = entry

    def schedule(self):
        recorded = self.status.setdefault("schedule", {})
        if self.scheduled:
            recorded[self.profile] = {"last_run": self.now().isoformat(), "tested": self.tested()}
        for profile, days in self.SCHEDULES.items():
            last = recorded.get(profile, {}).get("last_run", "")
            if not last:
                detail = "not set up: no automatic run is recorded"
            elif last > (self.now() - timedelta(days=2 * days)).isoformat():
                detail = f"active: last automatic run {last}"
            else:
                detail = f"stale: last automatic run {last}, expected every {days} day(s)"
            self.outcomes.append(Outcome("schedule", profile, detail))

    def run(self):
        for area in self.AREAS:
            entry = self.status["areas"].get(area.name)
            if self.profile not in area.profiles:
                self.outcomes.append(Outcome("skipped", area.name, f"not part of profile {self.profile}"))
            elif entry and self.reusable(area, entry):
                detail = f"passed on {entry['last_success']}, inputs unchanged, due again {entry['next_due']}"
                self.outcomes.append(Outcome("reused", area.name, detail))
            elif self.remaining() < 1:
                self.outcomes.append(Outcome("incomplete", area.name, "budget exhausted, stays due"))
            else:
                self.execute(area, entry)
        for deferred in self.DEFERRED:
            self.defer(deferred)
        self.schedule()
        self.save()
        print(f"profile {self.profile}, state {self.state[:12]}, {self.tested()}")
        for group in ("executed", "reused", "skipped", "due", "schedule", "incomplete"):
            for outcome in self.outcomes:
                if outcome.group == group:
                    print(outcome.line())
        return 1 if any(outcome.group == "incomplete" for outcome in self.outcomes) else 0


if __name__ == "__main__":
    sys.exit(TestControl.main())
