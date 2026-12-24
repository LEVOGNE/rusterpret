import os, re, shlex, subprocess, sys, tempfile, pathlib
project, crate = sys.argv[1], sys.argv[2]
work = pathlib.Path(os.environ["TMPDIR"]) / "ovf"
probe = work / "probe/target/release/monoprobe"
toolchain = "/srv/az5-runner/.rustup/toolchains/nightly-2026-11-14-x86_64-unknown-linux-gnu"
target = work / ("tb-" + pathlib.Path(project).name)
environment = dict(os.environ, CARGO_TARGET_DIR=str(target), LD_LIBRARY_PATH=f"{toolchain}/lib")
subprocess.run(["cargo", "clean", "-q"], cwd=project, env=environment)
built = subprocess.run(["cargo", "build", "--offline", "-v"], cwd=project, env=environment, capture_output=True, text=True)
lines = [l.strip() for l in built.stderr.splitlines() if l.strip().startswith("Running `")]
def command(name):
    for line in lines:
        text = line[len("Running `"):-1]
        if f"--crate-name {name} " in text:
            parts = shlex.split(text)
            at = next(i for i, p in enumerate(parts) if p.endswith("/rustc"))
            return parts[:at], parts[at + 1:]
    raise SystemExit(f"no call of rustc for {name}")
def adjusted(arguments, out):
    cleaned, i = [], 0
    while i < len(arguments):
        p = arguments[i]
        if p == "-C" and i + 1 < len(arguments) and arguments[i + 1].startswith("incremental="):
            i += 2
            continue
        if p in ("--out-dir", "--emit"):
            i += 2
            continue
        if p.startswith("--emit=") or p.startswith("-Cincremental="):
            i += 1
            continue
        cleaned.append(p)
        i += 1
    return cleaned + ["--emit=metadata", "--out-dir", out, "--sysroot", toolchain]
env_prefix, own = command(crate)
_, page = command(sys.argv[3])
out = tempfile.mkdtemp()
def run(arguments, extra):
    env = dict(environment, **extra)
    for item in env_prefix:
        if "=" in item and not item.startswith("/"):
            k, v = item.split("=", 1)
            env[k] = v
    done = subprocess.run([str(probe)] + adjusted(arguments, out), cwd=project, env=env, capture_output=True, text=True)
    if done.returncode != 0:
        raise SystemExit(done.stderr[-2000:])
    stripped = set()
    for name in done.stdout.split():
        for found in re.finditer(r"C(?:s[0-9A-Za-z]*_)?(\d+)", name):
            rest = name[found.end():]
            if rest and len(rest) == int(found.group(1)) and re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", rest):
                name = name[: found.start()]
                break
        stripped.add(name)
    return stripped
predicted = run(own, {})
exported = run(page, {"PROBE_EXTERN": crate})
print(f"{project} {crate}: rustc exports {len(exported)}, the collector predicts {len(predicted)}, both {len(exported & predicted)}")
for name in sorted(exported - predicted):
    print("  only rustc:", name)
for name in sorted(predicted - exported):
    print("  only predicted:", name)
