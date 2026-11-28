import argparse
import hashlib
import json
import os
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
    NOT_RUN = (
        ("miri", "not applicable: no unsafe code; the binary needs librustc_driver, sockets and child processes"),
        ("fuzzing", "missing tool: cargo-fuzz is not installed; random-deep with fresh seeds stands in"),
        ("loom", "not applicable: no hand-written synchronisation, only Mutex and Arc"),
    )

    def __init__(self, profile, force):
        self.profile = profile
        self.force = force or profile == "full"
        self.started = time.monotonic()
        self.outcomes = []
        self.tools = {"rustc": self.capture(["rustc", "-vV"]), "cargo": self.capture(["cargo", "-V"])}
        self.state = self.state_hash()
        self.status = self.load()

    @classmethod
    def main(cls):
        parser = argparse.ArgumentParser(prog="testctl.py")
        parser.add_argument("profile", choices=sorted(cls.BUDGETS))
        parser.add_argument("--force", action="store_true")
        arguments = parser.parse_args()
        cls.STORE.mkdir(exist_ok=True)
        if not cls.acquire():
            print("another test run holds .teststatus/lock, nothing started")
            return 2
        try:
            return cls(arguments.profile, arguments.force).run()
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
        result = subprocess.run(command, cwd=self.ROOT, capture_output=True, text=True)
        return result.stdout.strip()

    def state_hash(self):
        digest = hashlib.sha256()
        files = []
        for entry in self.INPUTS:
            path = self.ROOT / entry
            files.extend(sorted(item for item in path.rglob("*") if item.is_file()) if path.is_dir() else [path])
        for path in files:
            digest.update(str(path.relative_to(self.ROOT)).encode())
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
        head = self.capture(["git", "rev-parse", "HEAD"])
        dirty = self.capture(["git", "status", "--porcelain"])
        return head if head and not dirty else None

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
                    area.command, cwd=self.ROOT, env=environment, stdout=sink, stderr=subprocess.STDOUT, timeout=limit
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
        for name, reason in self.NOT_RUN:
            self.outcomes.append(Outcome("skipped", name, reason))
        print(f"profile {self.profile}, state {self.state[:12]}, commit {self.commit() or 'uncommitted working copy'}")
        for group in ("executed", "reused", "skipped", "incomplete"):
            for outcome in self.outcomes:
                if outcome.group == group:
                    print(outcome.line())
        return 1 if any(outcome.group == "incomplete" for outcome in self.outcomes) else 0


if __name__ == "__main__":
    sys.exit(TestControl.main())
