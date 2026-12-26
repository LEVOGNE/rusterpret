import datetime as dt
from http.client import HTTPConnection
import json
import os
from pathlib import Path
import shutil
import signal
import socket
import subprocess as sp
import sys
import time

root = Path(sys.argv[1]).resolve()
source = root / "evidence/source"
raw = root / "evidence/raw"
work = root / "fixtures"
work.mkdir(mode=0o700, exist_ok=False)
toolchain = "nightly-2026-11-14"
cargo = ["cargo", "+" + toolchain]
binary = root / "install/bin/rusterpret"
ports = [20920, 20921]
assert all(int(os.environ["AZ5_PORT_FIRST"]) <= p <= int(os.environ["AZ5_PORT_LAST"]) for p in ports)
env = dict(os.environ, RUSTUP_TOOLCHAIN=toolchain, CARGO_HOME=str(root / "cargo-home"),
           CARGO_TARGET_DIR=str(root / "native-target"), RUSTERPRET_CACHE=str(root / "rp-cache"),
           TZ="UTC", LC_ALL="C", CARGO_TERM_COLOR="never")
past = 978307200_123456789
payload = b"copy-v1\n"

def clean(value):
    return value.replace(str(root), "<WORK>").replace(str(Path.home()), "<HOME>")

def record(group, **values):
    with (raw / (group + ".jsonl")).open("a") as out:
        out.write(clean(json.dumps(values, ensure_ascii=False)) + "\n")

def command(args, cwd, timeout=60):
    r = sp.run(args, cwd=cwd, env=env, text=True, capture_output=True, timeout=timeout)
    return dict(exit=r.returncode, stdout=r.stdout, stderr=r.stderr)

def project(mode, kind):
    p = work / (kind + "-" + mode)
    (p / "src").mkdir(parents=True)
    (p / "Cargo.toml").write_text('[package]\nname = "probe_' + kind + '"\nversion = "0.1.0"\nedition = "2024"\n')
    shutil.copyfile(source / (kind + ".rs"), p / "index.rs")
    shutil.copyfile(source / ("main-" + kind + ".rs"), p / "src/main.rs")
    lock = command(cargo + ["generate-lockfile", "--offline"], p)
    record("setup", kind=kind, mode=mode, action="generate-lockfile", **lock)
    assert lock["exit"] == 0
    return p

def seeds(p):
    for case in ["31", "32", "33", "40", "loop"]:
        folder = p / "data" / case
        folder.mkdir(parents=True)
        if case == "loop":
            (folder / "a").symlink_to("b")
            (folder / "b").symlink_to("a")
        else:
            (folder / "target").write_bytes(b"x")
            names = ["a"] + [f"link{i:02}" for i in range(1, int(case))]
            for src, dst in zip(names, names[1:] + ["target"]):
                (folder / src).symlink_to(dst)
        record("fixtures", mode=p.name, case=case, links={x.name: os.readlink(x)
               for x in sorted(folder.iterdir()) if x.is_symlink()})
    for case in ["mode640", "mode755", "mtime", "sourceattr", "targetattr"]:
        folder = p / "data" / case
        folder.mkdir()
        src, dst = folder / "src", folder / "dst"
        src.write_bytes(payload)
        src.chmod(0o755 if case == "mode755" else 0o640)
        os.utime(src, ns=(past, past))
        if case == "sourceattr":
            assert command(["xattr", "-w", "org.rusterpret.source", "source-value", str(src)], p)["exit"] == 0
        if case == "targetattr":
            dst.write_bytes(b"old\n")
            dst.chmod(0o600)
            os.utime(dst, ns=(past+1_000_000_000, past+1_000_000_000))
            assert command(["xattr", "-w", "org.rusterpret.target", "target-value", str(dst)], p)["exit"] == 0

def describe(p, case):
    state = {}
    for entry in ("src", "dst"):
        path = p / "data" / case / entry
        if not path.exists():
            state[entry] = dict(exists=False, xattr=command(["xattr", "-l", str(path)], p))
            continue
        st = path.stat()
        attrs = command(["xattr", "-l", str(path)], p)
        assert attrs["exit"] == 0
        state[entry] = dict(exists=True, mode=oct(st.st_mode & 0o7777), mtime_ns=st.st_mtime_ns,
                            bytes_hex=path.read_bytes().hex(), xattr=attrs)
    return state

def listeners(phase):
    for port in ports:
        r = command(["lsof", "-nP", f"-iTCP:{port}", "-sTCP:LISTEN"], work)
        record("ports", phase=phase, port=port, **r)
        assert r["exit"] == 1 and not r["stdout"] and not r["stderr"], r

def http(port, path):
    conn = HTTPConnection("127.0.0.1", port, timeout=90)
    try:
        conn.request("GET", path)
        response = conn.getresponse()
        return dict(status=response.status, headers=dict(response.getheaders()),
                    body=response.read().decode())
    finally:
        conn.close()

from contextlib import contextmanager

@contextmanager
def serve(p, port):
    log = raw / (p.name + "-server.log")
    with log.open("w") as out:
        proc = sp.Popen([binary, "serve", ".", "--port", str(port)], cwd=p, env=env,
                        stdout=out, stderr=sp.STDOUT, start_new_session=True)
        try:
            deadline = time.monotonic() + 420
            while time.monotonic() < deadline:
                if proc.poll() is not None:
                    raise RuntimeError(f"server exited {proc.returncode}")
                with socket.socket() as sock:
                    sock.settimeout(0.5)
                    if sock.connect_ex(("127.0.0.1", port)) == 0:
                        check = command(["lsof", "-nP", "-a", "-p", str(proc.pid), f"-iTCP:{port}", "-sTCP:LISTEN"], p)
                        if check["exit"] == 0 and f"127.0.0.1:{port} (LISTEN)" in check["stdout"]:
                            record("ports", phase="during", port=port, bind=f"127.0.0.1:{port}", owner_verified=True)
                            break
                time.sleep(0.15)
            else:
                raise TimeoutError("server readiness")
            yield
        finally:
            try:
                os.killpg(proc.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
            try:
                proc.wait(timeout=5)
            except sp.TimeoutExpired:
                os.killpg(proc.pid, signal.SIGKILL)
                proc.wait()
    log.write_text(clean(log.read_text()))

def native(p, args, timeout=40):
    return command(cargo + ["run", "--offline", "--locked", "--quiet", "--"] + args, p, timeout)

listeners("before")
try:
    fs_native = project("native", "fs")
    fs_http = project("http", "fs")
    seeds(fs_native)
    seeds(fs_http)
    with serve(fs_http, ports[0]):
        for case in ["31", "32", "33", "40", "loop"]:
            for op in ["read", "metadata", "canonicalize"]:
                record("B15", case=case, op=op, native=native(fs_native, [op, case]),
                       http=http(ports[0], f"/?op={op}&case={case}"))
        for case in ["mode640", "mode755", "mtime", "sourceattr", "targetattr"]:
            for mode, p in [("native", fs_native), ("http", fs_http)]:
                before = describe(p, case)
                start = time.time_ns()
                result = native(p, ["copy", case]) if mode == "native" else http(ports[0], f"/?op=copy&case={case}")
                end = time.time_ns()
                record("B11", case=case, mode=mode, before=before, start_ns=start,
                       end_ns=end, result=result, after=describe(p, case))
    util_native = project("native", "util")
    util_http = project("http", "util")
    record("C3", mode="native", **native(util_native, [], timeout=20))
    with serve(util_http, ports[1]):
        record("C3", mode="http", **http(ports[1], "/"))
finally:
    listeners("after")
