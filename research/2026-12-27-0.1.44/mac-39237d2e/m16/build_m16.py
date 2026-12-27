import hashlib, json, os, re, subprocess, time
from pathlib import Path

base = Path(__file__).resolve().parent
src, logs = base / "m16-source", base / "raw/m16"
names = ["control", "small-before-machine", "large-before-workers", "small-before-cli", "large-at-the-end"]
flags = {"normal": "", "loops32": "-C llvm-args=-align-loops=32", "loops64": "-C llvm-args=-align-loops=64"}
env = {k:v for k,v in os.environ.items() if not k.startswith(("CARGO", "RUST", "MACOSX_DEPLOYMENT_TARGET"))}
env.update(CARGO_HOME=str(base/"cache"), RUSTUP_TOOLCHAIN="nightly-2026-11-14")

def git(*args):
    return subprocess.check_output(["git", *args], cwd=src)

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

with (logs/"builds.jsonl").open("a") as summary:
    for name in names:
        git("restore", "src/main.rs")
        if name != "control":
            git("apply", str(logs/f"{name}.diff"))
        assert git("diff", "--name-only").decode().splitlines() == ([] if name == "control" else ["src/main.rs"])
        for kind, flag in flags.items():
            label = f"{kind}-{name}"
            root = base/"roots"/label
            binary = root/"bin/rusterpret"
            if binary.exists():
                continue
            command = ["cargo", "install", "--locked", "--path", str(src), "--root", str(root), "-vv"]
            runenv = dict(env, CARGO_TARGET_DIR=str(base/"targets"/kind))
            if flag:
                runenv["RUSTFLAGS"] = flag
            begin = time.monotonic()
            with (logs/f"{label}.log").open("w") as out:
                result = subprocess.run(command, cwd=src, env=runenv, stdout=out, stderr=subprocess.STDOUT)
            compiler = [line for line in (logs/f"{label}.log").read_text().splitlines() if "--crate-name rusterpret " in line]
            entry = dict(label=label, commit=git("rev-parse","HEAD").decode().strip(), sha_main=sha(src/"src/main.rs"),
                         sha_manifest=sha(src/"Cargo.toml"), flags=flag, exit=result.returncode, seconds=round(time.monotonic()-begin,3),
                         bytes=binary.stat().st_size if binary.exists() else None, sha_binary=sha(binary) if binary.exists() else None,
                         effective_flags=[re.findall(r"-align-loops=\d+|-C codegen-units=\d+", line) for line in compiler])
            print(json.dumps(entry), file=summary, flush=True)
            print(label, entry["exit"], entry["seconds"], entry["bytes"], entry["effective_flags"], flush=True)
    git("restore", "src/main.rs")
