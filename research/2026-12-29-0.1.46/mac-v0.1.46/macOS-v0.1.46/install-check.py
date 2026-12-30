import hashlib, json, os, subprocess, sys, time
from pathlib import Path
base = Path(__file__).resolve().parent
kind = sys.argv[1]
private = base / kind
raw = base / "raw"
env = dict(HOME=str(private/"home"), CARGO_HOME=str(private/"cargo"),
           RUSTUP_HOME=str(private/"rustup"), RUSTERPRET_CACHE=str(private/"cache"),
           CARGO_TARGET_DIR=str(private/"target"), RUSTUP_TOOLCHAIN="nightly-2026-11-14",
           TMPDIR=os.environ["TMPDIR"], PATH=f"{private/'cargo/bin'}:/usr/bin:/bin:/usr/sbin:/sbin",
           LANG="en_US.UTF-8")
def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()
commands = {
    "locked": ["cargo", "install", "--locked", "rusterpret", "--version", "0.1.46", "--root", str(private/"root")],
    "tag": ["/bin/sh", str(base/"src/install.sh"), "--root", str(private/"root")],
    "readme": ["/bin/sh", str(raw/"readme-command.txt")],
}
binary = private / ("cargo/bin/rusterpret" if kind == "readme" else "root/bin/rusterpret")
with (raw/f"{kind}.stdout").open("wb") as out, (raw/f"{kind}.stderr").open("wb") as err:
    start = time.monotonic()
    run = subprocess.run(commands[kind], cwd=private/"home", env=env, stdout=out, stderr=err)
result = dict(command=commands[kind], seconds=round(time.monotonic()-start,3), exit=run.returncode)
if binary.is_file():
    version = subprocess.run([binary, "--version"], env=env, capture_output=True, text=True)
    result.update(version=version.stdout.strip(), version_exit=version.returncode,
                  version_stderr=version.stderr, binary_sha256=digest(binary))
archives = list((private/"cargo/registry/cache").glob("*/rusterpret-0.1.46.crate"))
result["installed_crate_sha256"] = [digest(p) for p in archives]
(raw/f"{kind}.json").write_text(json.dumps(result, indent=2)+"\n")
print(json.dumps(result))
assert run.returncode == result.get("version_exit") == 0
assert result["version"] == "rusterpret 0.1.46"
assert result["installed_crate_sha256"] == [digest(base/"rusterpret.crate")]
