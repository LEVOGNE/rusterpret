import os
import pathlib
import subprocess
import sys
import time

root = pathlib.Path(sys.argv[1])
binary = root / "target/debug/rusterpret"
log = root / "log"
outcomes = []
for soft, port in [(65536, 27098), (256, 27099)]:
    private = root / f"final-serve-{soft}"
    site = private / "site"
    cache = private / "cache"
    site.mkdir(parents=True)
    cache.mkdir()
    assert not list(site.iterdir()) and not list(cache.iterdir())
    env = os.environ.copy()
    for name in ("DYLD_INSERT_LIBRARIES", "RUSTERPRET_TETHER", "RUSTERPRET_MARK"):
        env.pop(name, None)
    env.update(RUSTERPRET_CACHE=str(cache), RUSTUP_TOOLCHAIN="nightly-2026-11-14")
    prefix = log / f"serve-{soft}"
    command = [
        "/bin/zsh", "-f", "-c",
        'if [[ $1 == 256 ]]; then ulimit -Sn 256 || exit 71; fi\n'
        'printf "inherited-soft=%s\\ninherited-hard=%s\\n" "$(ulimit -Sn)" "$(ulimit -Hn)" >&2\n'
        '[[ $(ulimit -Sn) == "$1" ]] || exit 72\n'
        'exec "$2" serve --port "$3"',
        "manual-serve", str(soft), str(binary), str(port),
    ]
    address = f"127.0.0.1:{port}"
    observed = None
    outcome = 1
    listener = False
    warning = None
    with prefix.with_suffix(".stdout").open("wb") as out, prefix.with_suffix(".stderr").open("wb") as err:
        proc = subprocess.Popen(command, cwd=site, env=env, stdin=subprocess.DEVNULL, stdout=out, stderr=err)
        try:
            deadline = time.monotonic() + 40
            while time.monotonic() < deadline and proc.poll() is None:
                if f"http://{address}/".encode() in prefix.with_suffix(".stdout").read_bytes():
                    observed = subprocess.run(
                        ["/usr/sbin/lsof", "-nP", "-a", "-p", str(proc.pid), "-iTCP", "-sTCP:LISTEN", "-Fn"],
                        capture_output=True, text=True, timeout=5,
                    )
                    if observed.returncode == 0 and [line for line in observed.stdout.splitlines() if line.startswith("n")] == [f"n{address}"]:
                        break
                time.sleep(0.1)
            listener = observed is not None and observed.returncode == 0 and [line for line in observed.stdout.splitlines() if line.startswith("n")] == [f"n{address}"]
            alive = proc.poll() is None
            if listener and alive:
                time.sleep(0.35)
            warning = any(b"could be raised by" in prefix.with_suffix(suffix).read_bytes() for suffix in (".stdout", ".stderr"))
            outcome = int(not (listener and alive and proc.poll() is None and not warning))
        finally:
            if proc.poll() is None:
                proc.terminate()
            try:
                status = proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.kill()
                status = proc.wait()
            with prefix.with_suffix(".result").open("w") as summary:
                summary.write(f"command=rusterpret serve --port {port}\n")
                summary.write(f"listener={listener}\nstartup_gate_exit={outcome}\n")
                warning_state = {True: "present", False: "absent", None: "unverified"}[warning]
                summary.write(f"warning={warning_state}\n")
                summary.write(f"server_exit_after_cleanup={status}\nserver_soft_limit=nicht lesbar\n")
                if observed:
                    summary.write(f"lsof_exit={observed.returncode}\n")
                    summary.writelines(f"{line}\n" for line in observed.stdout.splitlines() if line.startswith("n"))
    print(prefix.with_suffix(".result").read_text(), end="")
    outcomes.append(outcome)
sys.exit(any(outcomes))
