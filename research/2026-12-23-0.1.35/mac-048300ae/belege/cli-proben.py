from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import stat
import subprocess
from threading import Barrier
from time import monotonic

root = Path.cwd().resolve()
binary = root / "target/debug/rusterpret"
out = root / "belege"
fixtures = root / "cli-fixtures"
fixtures.mkdir(mode=0o700)
os.chdir(fixtures)

def run(cache, args, label, allowed):
    assert cache.parent == fixtures and cache.resolve(strict=True) == cache
    assert cache.stat().st_uid == os.getuid() and cache.stat().st_mode & 0o077 == 0
    for item in cache.iterdir():
        aside = re.fullmatch(r"\.rusterpret-removing-\d+-(.+)", item.name)
        assert item.name in allowed or aside and aside[1] in allowed, item
        try:
            kind = item.lstat()
        except FileNotFoundError:
            continue # An own concurrent prune already removed it.
        assert stat.S_ISDIR(kind.st_mode) and kind.st_uid == os.getuid(), item
    env = {"RUSTERPRET_CACHE": str(cache), "PATH": "/usr/bin:/bin", "TMPDIR": str(root / "cli-tmp")}
    start = monotonic()
    try:
        process = subprocess.run([binary, *args], env=env, capture_output=True, timeout=3)
    except subprocess.TimeoutExpired as failure:
        (out / f"{label}.log").write_text(f"cache={cache.name} {args} timeout nach {(monotonic()-start)*1000:.1f} ms\n"
                                         f"stdout={failure.stdout!r}\nstderr={failure.stderr!r}\n")
        raise
    elapsed = (monotonic() - start) * 1000
    stdout = process.stdout.decode().replace(str(root), "<privat>")
    stderr = process.stderr.decode().replace(str(root), "<privat>")
    (out / f"{label}.log").write_text(
        f"Cache geprüft: {cache.name} | {' '.join(args)} | Exit {process.returncode} | {elapsed:.1f} ms\n"
        f"stdout:\n{stdout}stderr:\n{stderr}"
    )
    return process.returncode, stdout

def make_cache(label):
    cache = fixtures / label
    cache.mkdir(mode=0o700)
    assert not list(cache.iterdir())
    return cache

def make_shelf(cache, name, data=b""):
    folder = cache / name
    folder.mkdir()
    (folder / "ready").write_bytes(data)
    return folder

def snapshot(folder):
    entries = [folder, *sorted(folder.rglob("*"))]
    observed = {}
    for p in entries:
        info = p.lstat()
        entry = {"typ": stat.S_IFMT(info.st_mode), "groesse": info.st_size, "mtime_ns": info.st_mtime_ns}
        if p.is_file():
            data = p.read_bytes()
            entry.update(bytes_hex=data.hex(), sha256=sha256(data).hexdigest())
        observed[str(p.relative_to(folder))] = entry
    return observed

def show(label, data):
    (out / f"{label}.json").write_text(json.dumps(data, indent=2, sort_keys=True) + "\n")

readonly = [
    ("cache",),
    ("cache", "prune", "--dry-run"),
    ("cache", "prune", "--all", "--dry-run"),
]
cache = make_cache("cache-ready-048300ae")
name = "0.1.90-2-mac-048300ae-ready"
folder = make_shelf(cache, name, b"ready fixture 048300ae\n")
states = {"vorher": snapshot(folder)}
try:
    for number, args in enumerate(readonly, 1):
        status, stdout = run(cache, args, f"ready-{number}", [name])
        states[" ".join(args)] = snapshot(folder)
        assert states[" ".join(args)] == states["vorher"]
        assert status == 0 and name in stdout
        assert ("would remove" if number > 1 else "no server uses it") in stdout
    status, stdout = run(cache, ("cache", "prune"), "ready-4", [name])
    states["Restverzeichnis nach prune"] = sorted(p.name for p in cache.iterdir())
    assert status == 0 and f"removed {name} " in stdout and not states["Restverzeichnis nach prune"]
finally:
    show("ready-zustand", states)

cache = make_cache("cache-parallel-048300ae")
names = [f"0.1.{minor}-2-mac-048300ae-parallel" for minor in range(100, 120)]
for name in names:
    folder = make_shelf(cache, name)
    (folder / "library").mkdir()
    (folder / "library/lib.rlib").write_bytes(bytes(300_000))
barrier = Barrier(4)
def parallel(number):
    barrier.wait(timeout=3)
    return run(cache, ("cache", "prune", "--all"), f"parallel-{number}", names)
with ThreadPoolExecutor(max_workers=4) as threads:
    runs = list(threads.map(parallel, range(1, 5)))
totals = Counter()
by_name = {name: Counter() for name in names}
reasons = Counter()
for status, stdout in runs:
    assert status == 0
    for line in stdout.splitlines():
        if line.startswith(("removed ", "gone ", "kept ")):
            state, name, *_ = line.split()
            name = name.rstrip(":")
            totals[state] += 1
            by_name[name][state] += 1
            if state == "kept":
                reasons[line.split("): ", 1)[1]] += 1
rest = sorted(p.name for p in cache.iterdir())
show("parallel-auswertung", {"gesamt": {**dict.fromkeys(("removed", "gone", "kept"), 0), **totals},
                            "pro_name": by_name, "ohne_meldung": 80 - sum(totals.values()),
                            "kept_gruende": reasons, "rest": rest,
                            "exit_codes": [status for status, _ in runs]})
assert not rest and all(count["removed"] == 1 for count in by_name.values())
assert set(reasons) <= {
    "another process holds its lock: a start of that version that prepares it, or another prune",
    "another process holds its file in-use: a server of that version, or another prune",
}

cache = make_cache("cache-fifo-048300ae")
name = "0.1.95-2-mac-048300ae-in-use-fifo"
folder = make_shelf(cache, name)
(folder / "lock").touch()
os.mkfifo(folder / "in-use", 0o600)
states = {"vorher": snapshot(folder)}
try:
    for number, args in enumerate([*readonly[:2], ("cache", "prune")], 1):
        status, stdout = run(cache, args, f"fifo-{number}", [name])
        states[" ".join(args)] = snapshot(folder)
        assert status == 0 and name in stdout and "its file in-use is no regular file" in stdout
        assert states[" ".join(args)] == states["vorher"]
finally:
    show("fifo-zustand", states)
