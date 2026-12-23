#!/opt/homebrew/bin/python3
import os
from pathlib import Path
import stat
import subprocess
import sys
import time

wrapper = Path(__file__).resolve()
root = wrapper.parents[2]
base = root / "target/tmp" / f"rusterpret-{os.getppid()}-cache-prune"
cache = base / "cache"
args = sys.argv[1:]
assert args and args[0] == "cache", args
given = Path(os.environ["RUSTERPRET_CACHE"])
assert given.is_absolute() and given.resolve(strict=True) == cache
assert cache.resolve(strict=True) == cache and cache.is_dir()
for p in (root, base, cache):
    assert p.stat().st_uid == os.getuid()
assert root.stat().st_mode & 0o077 == 0
for item in cache.iterdir():
    try:
        mode = item.lstat().st_mode
    except FileNotFoundError:
        continue
    if stat.S_ISLNK(mode):
        assert item.name == "0.1.21-2-linked"
        assert item.resolve(strict=True) == base / "outside/0.1.20-2-out"
    else:
        assert stat.S_ISDIR(mode)
entry = root / "test-kinder" / str(os.getpid())
entry.write_text(f"Cache-Pfad geprüft: <privat>/{cache.relative_to(root)} | {' '.join(args)}\n")
started = time.monotonic()
env = {"RUSTERPRET_CACHE": str(cache), "PATH": "/usr/bin:/bin", "TMPDIR": str(root / "test-tmp")}
child = subprocess.run([wrapper.with_name("rusterpret-original"), *args], env=env,
                       capture_output=True, timeout=3)
with entry.open("a") as log:
    log.write(f"Exit {child.returncode} | {(time.monotonic() - started) * 1000:.1f} ms\n")
    for title, stream in (("stdout", child.stdout), ("stderr", child.stderr)):
        log.write(f"{title}:\n" + stream.decode().replace(str(root), "<privat>"))
sys.stdout.buffer.write(child.stdout)
sys.stderr.buffer.write(child.stderr)
sys.exit(child.returncode)
