from contextlib import closing
from pathlib import Path
import http.client
import json
import os
import re
import secrets
import signal
import subprocess as sp
import time

evidence = Path(__file__).resolve().parent
root = evidence.parent
site = evidence / "fixture"
raw = evidence / "raw"
env = dict(os.environ, RUSTUP_TOOLCHAIN="nightly-2026-11-14", CARGO_NET_OFFLINE="true")
env.pop("RUSTERPRET_TOKEN", None)
env.pop("CARGO_TARGET_DIR", None)
first = int(os.environ["AZ5_PORT_FIRST"])
last = int(os.environ["AZ5_PORT_LAST"])
ports = (first, first + 1)
assert ports[-1] <= last
token = secrets.token_hex(32)

def clean(value):
    value = value.replace(token, "[entfernt]").replace(str(root), "<Prüflauf>")
    return re.sub(r"(thread 'main') \(\d+\)", r"\1 (<Thread-ID>)", value)

def emit(file, value):
    with (raw / file).open("a") as out:
        print(json.dumps(value, ensure_ascii=False), file=out)

def cargo(directory, *args):
    return sp.run(["cargo", *args], cwd=directory, env=env, capture_output=True, text=True, timeout=60)

def listeners(*args):
    p = sp.run(["/usr/sbin/lsof", "-nP", "-a", *args, "-sTCP:LISTEN"],
               capture_output=True, text=True, timeout=8)
    assert (p.returncode == 0 and p.stdout) or (p.returncode == 1 and not p.stdout and not p.stderr), p.stderr
    return p.stdout

for port in ports:
    found = listeners(f"-iTCP:{port}")
    emit("ports.jsonl", dict(phase="vorher", port=port, listeners=found))
    assert not found, found

lock = cargo(site, "generate-lockfile", "--offline")
assert lock.returncode == 0, lock.stderr
for cmd in (["rustc", "-vV"], ["cargo", "-Vv"]):
    version = sp.check_output(cmd, cwd=site / "member", env=env, text=True)
    with (raw / "stand.txt").open("a") as out:
        out.write(f"\nFixture: {' '.join(cmd)}\n{version}")
for x in (0, 1):
    args = ["run", "--locked", "--offline", "-q", "--target-dir", str(root / "native-target"), "--", str(x)]
    p = cargo(site / "member", *args)
    emit("vergleich.jsonl", dict(mode="cargo", x=x, cwd="fixture/member",
                                command=clean("cargo " + " ".join(args)), exit=p.returncode,
                                stdout=clean(p.stdout), stderr=clean(p.stderr)))

server_env = {k: v for k, v in env.items() if not k.startswith("CARGO_")}
server_env.update(RUSTERPRET_CACHE=str(root / "matrix-cache"), RUSTERPRET_TOKEN=token)

try:
    for mode, port in zip(("plain", "api"), ports):
        cmd = [str(root / "build/debug/rusterpret"), "serve", str(site), "--port", str(port)]
        if mode == "api":
            cmd.append("--api")
        log_path = root / (mode + "-server-private.log")
        with log_path.open("w") as log:
            proc = sp.Popen(cmd, cwd=site, env=server_env, stdout=log, stderr=sp.STDOUT,
                            start_new_session=True)
            try:
                deadline = time.monotonic() + 300
                while f"http://127.0.0.1:{port}/" not in log_path.read_text():
                    if proc.poll() is not None or time.monotonic() >= deadline:
                        raise RuntimeError(f"Serverstart {mode}: {clean(log_path.read_text())[-3000:]}")
                    time.sleep(.25)
                found = listeners("-p", str(proc.pid), "-iTCP")
                emit("ports.jsonl", dict(phase="Server aktiv", mode=mode, port=port, listeners=found))
                assert [line.split()[-2] for line in found.splitlines()[1:]] == [f"127.0.0.1:{port}"], found
                for x in (0, 1):
                    path = f"/member/src/main?x={x}"
                    with closing(http.client.HTTPConnection("127.0.0.1", port, timeout=100)) as connection:
                        connection.request("GET", path)
                        response = connection.getresponse()
                        emit("vergleich.jsonl", dict(mode=mode, x=x, cwd="fixture", command=clean(" ".join(cmd)),
                                                     path=path, status=response.status, body=clean(response.read().decode())))
            finally:
                if proc.poll() is None:
                    os.killpg(proc.pid, signal.SIGTERM)
                    try:
                        proc.wait(10)
                    except sp.TimeoutExpired:
                        os.killpg(proc.pid, signal.SIGKILL)
                proc.wait(5)
                emit("ports.jsonl", dict(phase="Server beendet", mode=mode, port=port, process_exit=proc.returncode))
                (raw / (mode + "-server.log")).write_text(clean(log_path.read_text()))
finally:
    for port in range(first, last + 1):
        found = listeners(f"-iTCP:{port}")
        emit("ports.jsonl", dict(phase="nachher", port=port, listeners=found))
        assert not found, found
