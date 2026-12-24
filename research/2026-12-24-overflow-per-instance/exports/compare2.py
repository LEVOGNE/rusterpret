import os, re, shlex, subprocess, sys, pathlib
project, page_crate, crates = sys.argv[1], sys.argv[2], sys.argv[3:]
work = pathlib.Path(os.environ["TMPDIR"]) / "ovf"
probe = work / "probe/target/release/monoprobe"
toolchain = "/srv/az5-runner/.rustup/toolchains/nightly-2026-11-14-x86_64-unknown-linux-gnu"
def calls(target, command, extra):
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), **extra)
    subprocess.run(["cargo", "clean", "-q"], cwd=project, env=env)
    done = subprocess.run(["cargo"] + command + ["--offline", "-v"], cwd=project, env=env, capture_output=True, text=True)
    if done.returncode:
        raise SystemExit(done.stderr[-3000:])
    return [l.strip()[len("Running `"):-1] for l in done.stderr.splitlines() if l.strip().startswith("Running `")]
def page_arguments(lines):
    for text in lines:
        if f"--crate-name {page_crate} " in text:
            parts = shlex.split(text)
            at = next(i for i, p in enumerate(parts) if p.endswith("/rustc"))
            arguments, i, cleaned = parts[at + 1:], 0, []
            while i < len(arguments):
                p = arguments[i]
                if p == "-C" and arguments[i + 1].startswith("incremental="):
                    i += 2; continue
                if p in ("--out-dir", "--emit"):
                    i += 2; continue
                if p.startswith("--emit="):
                    i += 1; continue
                cleaned.append(p); i += 1
            return cleaned
def exported(arguments, crate):
    out = work / "cmp2-out"; out.mkdir(exist_ok=True)
    env = dict(os.environ, LD_LIBRARY_PATH=f"{toolchain}/lib", PROBE_EXTERN=crate)
    done = subprocess.run([str(probe)] + arguments + ["--emit=metadata", "--out-dir", str(out), "--sysroot", toolchain], cwd=project, env=env, capture_output=True, text=True)
    if done.returncode:
        raise SystemExit(done.stderr[-2000:])
    names = set()
    for name in done.stdout.split():
        for found in re.finditer(r"C(?:s[0-9A-Za-z]*_)?(\d+)", name):
            rest = name[found.end():]
            if rest and len(rest) == int(found.group(1)) and re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", rest):
                name = name[: found.start()]
                break
        names.add(re.sub(r"Cs[0-9A-Za-z]*_", "C_", name))
    return names
built = page_arguments(calls(work / "cmp2-build", ["build"], {}))
checked = page_arguments(calls(work / "cmp2-check", ["check"], {"RUSTFLAGS": "--emit=mir"}))
for crate in crates:
    a, b = exported(built, crate), exported(checked, crate)
    print(f"{crate}: real build {len(a)}, check with --emit=mir {len(b)}, both {len(a & b)}")
