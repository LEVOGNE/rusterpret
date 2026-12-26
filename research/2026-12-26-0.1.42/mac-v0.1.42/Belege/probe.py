import contextlib
import http.client
import json
import os
from pathlib import Path
import re
import secrets
import signal
import socket
import subprocess
import sys
import time

w = Path(sys.argv[1]).resolve()
raw = w / "raw"
port = 23540
token = secrets.token_hex(16)
site = w / "site"
site.mkdir(exist_ok=True)
page = site / "index.rs"
initial = "pub fn run() -> i32 { 6 * 7 }\n"
edited = "pub fn run() -> i32 { 6 * 8 }\n"
native = w / "native"
(native / "src").mkdir(parents=True, exist_ok=True)
(native / "Cargo.toml").write_text('[package]\nname = "mac-release-probe"\nversion = "0.1.0"\nedition = "2024"\n')
(native / "src/main.rs").write_text('#[path = "../../site/index.rs"]\nmod page;\nfn main() { print!("{}", page::run()); }\n')
env = dict(os.environ, RUSTUP_TOOLCHAIN="nightly-2026-11-14",
           CARGO_HOME=str(w/"probe-cargo"), CARGO_TARGET_DIR=str(w/"probe-build"),
           RUSTERPRET_TOKEN=token)
result = (raw/"http.jsonl").open("a", buffering=1)

def log(**fields):
    print(json.dumps(fields, sort_keys=True), file=result)
    print(json.dumps(fields, sort_keys=True), flush=True)

def listeners(pid=None):
    cmd = ["lsof", "-nP", "-iTCP:" + str(port), "-sTCP:LISTEN", "-Fn"]
    if pid is not None:
        cmd.extend(["-a", "-p", str(pid)])
    found = subprocess.run(cmd, capture_output=True, text=True)
    assert found.returncode in (0, 1) and not found.stderr, found.stderr
    return [line for line in found.stdout.splitlines() if not line.startswith("f")]

def cache_state(cache):
    return sum(1 for entry in cache.rglob("*") if entry.is_file())

@contextlib.contextmanager
def serve(binary, name, cache, extra=()):
    assert not listeners(), "port already in use"
    start_log = w / (name+"-unsanitized.log")
    with start_log.open("wb") as stream:
        start = time.monotonic()
        p = subprocess.Popen([binary, "serve", site, "--port", str(port), "--api", *extra],
                             cwd=site, env=dict(env, RUSTERPRET_CACHE=str(cache)),
                             stdout=stream, stderr=subprocess.STDOUT, start_new_session=True)
        try:
            address = f"http://127.0.0.1:{port}/"
            while address not in start_log.read_text(errors="replace").splitlines():
                assert p.poll() is None, f"{name}: start exited {p.returncode}"
                assert time.monotonic() - start < 180, "start deadline"
                time.sleep(0.02)
            address_seconds = time.monotonic() - start
            bound = listeners(p.pid)
            assert bound == [f"p{p.pid}", f"n127.0.0.1:{port}"], bound
            log(probe=name, address_s=round(address_seconds, 3), pid=p.pid, bind=bound)
            yield start, p
        finally:
            if p.poll() is None:
                os.killpg(p.pid, signal.SIGTERM)
                try:
                    p.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    os.killpg(p.pid, signal.SIGKILL)
                    p.wait()
            (raw/(name+"-server.log")).write_text(start_log.read_text(errors="replace").replace(token, "[Testtoken]"))
            assert not listeners(), name

def request(name, path, start, body=None):
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=180)
    before = time.monotonic()
    try:
        connection.request("POST" if body is not None else "GET", path,
                           json.dumps(body) if body is not None else None,
                           {"Authorization": f"Bearer {token}", "Content-Type": "application/json"})
        response = connection.getresponse()
        data = response.read()
        end = time.monotonic()
        rawbody = data
        if path.endswith("/about"):
            document = json.loads(data)
            document["serving"] = "[Testseite]"
            rawbody = (json.dumps(document, indent=2)+"\n").encode()
        (raw/(name+".body")).write_bytes(rawbody)
        log(probe=name, status=response.status, request_s=round(end-before,3),
            full_since_launch_s=round(end-start,3), bytes=len(data),
            version=response.getheader("X-Rusterpret-Version"),
            prepared=response.getheader("X-Rusterpret-Prepared"))
        assert response.status == 200, (name, response.status)
        return data
    finally:
        connection.close()

def reference(name):
    reply = subprocess.run(["cargo", "run", "--quiet"], cwd=native, env=env,
                           capture_output=True, check=True, timeout=120)
    (raw/(name+"-cargo-run.body")).write_bytes(reply.stdout)
    return reply.stdout

update = w/"install-update/bin/rusterpret"
published = w/"install-cargo/bin/rusterpret"
shared_cache = w/"cache-update"
page.write_text(initial)
if sys.argv[2] == "old":
    assert subprocess.check_output([update, "--version"]).strip() == b"rusterpret 0.1.41"
    assert cache_state(shared_cache) == 0
    with serve(update, "update-41", shared_cache) as (start, _):
        assert request("update-41", "/", start) == b"42"
    log(probe="update-41-cache", files=cache_state(shared_cache))
elif sys.argv[2] == "new":
    assert subprocess.check_output([update, "--version"]).strip() == b"rusterpret 0.1.42"
    assert cache_state(shared_cache) > 0
    log(probe="update-42-cache-vor-start", files=cache_state(shared_cache))
    with serve(update, "update-42", shared_cache) as (start, _):
        assert request("update-42", "/", start) == b"42"
elif sys.argv[2] == "cold":
    cold = w/"cache-cold"
    assert cache_state(cold) == 0
    with serve(published, "kalt-42", cold) as (start, process):
        first = request("kalt-42-seite", "/", start)
        assert first == reference("vor-edit") == b"42"
        request("kalt-42-edit", "/.rusterpret/api/write", start, {"file":"index.rs", "content":edited})
        assert page.read_text() == edited
        second = request("kalt-42-nach-edit", "/", start)
        assert second == reference("nach-edit") == b"48"
        assert process.poll() is None and listeners(process.pid) == [f"p{process.pid}", f"n127.0.0.1:{port}"]
        log(probe="kalt-42-bytevergleich", pid_vor_edit=process.pid, pid_nach_edit=process.pid, bytegleich=True)
    with serve(published, "speicher-42", cold, ("--analysis-memory", "4096")) as (start, _):
        assert request("speicher-42", "/", start) == b"48"
        about = json.loads(request("speicher-42-about", "/.rusterpret/api/about", start))
        assert about["analysis_memory_mib"] == 4096 and about["analysis_memory_enforced"] is False
    expected = "rusterpret: `--analysis-memory 4096` is taken, and macOS has no limit of address space to set: an analysis process is not bounded here"
    assert expected in (raw/"speicher-42-server.log").read_text().splitlines()
    (raw/"speicher-42-startzeile.txt").write_text(expected+"\n")
