import http.client
import json
import os
from pathlib import Path
import re
import secrets
import signal
import subprocess as sp
import time

root = Path(__file__).resolve().parent
site = root / "site"
raw = root / "raw"
port = 25117
assert port >= int(os.environ["AZ5_PORT_FIRST"]) and port <= int(os.environ.get("AZ5_PORT_LAST") or 24759)
token = secrets.token_hex(24)
base = {key: os.environ[key] for key in ("HOME", "PATH", "USER", "LOGNAME") if key in os.environ}
base.update(RUSTUP_TOOLCHAIN="nightly-2026-11-14", RUST_BACKTRACE="0",
            CARGO_HOME=str(root / "cargo"), CARGO_TARGET_DIR=str(root / "native-target"),
            CARGO_NET_OFFLINE="true", TMPDIR=str(root / "tmp"), LC_ALL="C")
if "RUSTUP_HOME" in os.environ:
    base["RUSTUP_HOME"] = os.environ["RUSTUP_HOME"]

def record(path, value):
    cleaned = value.replace(token, "<fixture-token>").replace(str(root), "<lauf>")
    cleaned = cleaned.replace(base["HOME"], "<home>")
    (raw / path).write_text(cleaned)

def listener():
    return sp.run(["lsof", "-nP", f"-iTCP:{port}", "-sTCP:LISTEN"],
                  capture_output=True, text=True, timeout=5).stdout

def group_pids(group):
    listing = sp.check_output(["ps", "-axo", "pid=,pgid="], text=True, timeout=5)
    return [int(pid) for pid, pgid in (line.split() for line in listing.splitlines()) if int(pgid) == group]

def cleanup(p, name):
    if group_pids(p.pid):
        try:
            os.killpg(p.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
    try:
        p.wait(timeout=10)
    except sp.TimeoutExpired:
        os.killpg(p.pid, signal.SIGKILL)
        p.wait(timeout=5)
    deadline = time.monotonic() + 5
    while group_pids(p.pid) and time.monotonic() < deadline:
        time.sleep(0.1)
    if group_pids(p.pid):
        os.killpg(p.pid, signal.SIGKILL)
        time.sleep(0.3)
    remaining = group_pids(p.pid)
    active_listener = listener()
    record(name + "-cleanup.txt",
           f"PID/PGID {p.pid}\nServer-Exit {p.returncode}\nRest-PIDs {remaining}\nListener {active_listener or 'keiner'}\n")
    assert not remaining and not active_listener

def request(case, api):
    conn = http.client.HTTPConnection("127.0.0.1", port, timeout=180)
    try:
        if api:
            conn.request("POST", "/.rusterpret/api/run", json.dumps({"page": "/", "arguments": {"case": case}}),
                         {"Authorization": f"Bearer {token}", "Content-Type": "application/json"})
        else:
            conn.request("GET", f"/?case={case}")
        response = conn.getresponse()
        return dict(status=response.status, headers=dict(response.getheaders()),
                    body=response.read().decode())
    finally:
        conn.close()

api_only = "--api-only" in os.sys.argv
for case in (() if api_only else range(15)):
    cargo = sp.run(["cargo", "run", "--quiet", "--offline", "--locked", "--", str(case)], cwd=site, env=base,
                   capture_output=True, text=True, timeout=90)
    record(f"native-{case}.json", json.dumps(dict(status=cargo.returncode, stdout=cargo.stdout, stderr=cargo.stderr), indent=2))
    assert cargo.returncode == (101 if case < 7 or case == 14 else 0)

for version in ("candidate",):
    for api in ((True,) if api_only else (False, True)):
        name = f"{version}-{'api' if api else 'http'}"
        assert not listener(), "Der Festport ist belegt"
        env = dict(base, DYLD_INSERT_LIBRARIES=str(root / "guard.dylib"),
                   RUSTERPRET_CACHE=str(root / "cache" / version))
        env.pop("CARGO_NET_OFFLINE",None)
        assert "CARGO_NET_OFFLINE" not in env
        env.update(CARGO_HOME=str(root / ("cargo-"+name)), CARGO_TARGET_DIR=str(root / ("target-"+name)), RUSTERPRET_CACHE=str(root / ("cache-"+name)), TMPDIR=str(root / ("tmp-"+name)))
        for k in ("CARGO_HOME","CARGO_TARGET_DIR","RUSTERPRET_CACHE","TMPDIR"): Path(env[k]).mkdir(exist_ok=True)
        if api:
            env["RUSTERPRET_TOKEN"] = token
        output = root / "server.tmp.log"
        with output.open("w") as log:
            p = sp.Popen([str(root / "bin" / version), "serve", ".", "--port", str(port),
                          *(["--api"] if api else [])], cwd=site, env=env,
                         stdout=log, stderr=sp.STDOUT, start_new_session=True)
            try:
                bound = f"F8BIND pid={p.pid} address=127.0.0.1:{port}"
                deadline = time.monotonic() + 45
                while bound not in output.read_text():
                    if p.poll() is not None or time.monotonic() >= deadline:
                        raise RuntimeError(f"{name}: Bindung fehlt")
                    time.sleep(0.1)
                deadline = time.monotonic() + 10
                while time.monotonic() < deadline:
                    report = listener()
                    if re.search(rf"\s{p.pid}\s.*127\.0\.0\.1:{port} \(LISTEN\)", report):
                        break
                    time.sleep(0.1)
                else:
                    raise RuntimeError(f"{name}: Listen-PID fehlt")
                assert len(report.splitlines()) == 2, report
                record(name + "-listener.txt", report)
                for case in range(15):
                    record(f"{name}-{case}.json", json.dumps(request(case, api), indent=2))
                print(name, "erfasst", flush=True)
            finally:
                try:
                    cleanup(p, name)
                finally:
                    record(name + "-server.log", output.read_text())
                    output.unlink()
