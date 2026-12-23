import http.client
import json
import os
from pathlib import Path
import queue
import re
import shutil
import signal
import socket
import subprocess
import threading
import time

base = Path(__file__).resolve().parent
raw = base / "raw"
env = dict(os.environ, RUSTUP_TOOLCHAIN="nightly-2026-11-14", CARGO_HOME=str(base / "cargo-home"))
env.pop("CARGO_TARGET_DIR", None)
for key in list(env):
    if key.startswith("RUSTERPRET_"):
        env.pop(key)
binary = base / "install/bin/rusterpret"
ports = [int(os.environ["AZ5_PORT_FIRST"]) + i for i in (0, 1)]
assert ports[-1] <= int(os.environ["AZ5_PORT_LAST"])

def event(**values):
    print(json.dumps(values), flush=True)

def native(project, label, expected):
    proc = subprocess.run(
        ["cargo", "run", "--offline", "--quiet"], cwd=project,
        env=dict(env, CARGO_TARGET_DIR=str(base / ("native-build-c4" if label == "c4" else "native-build-smoke"))),
        capture_output=True, timeout=120
    )
    event(native=label, exit=proc.returncode, stdout=proc.stdout.decode(), stderr=proc.stderr.decode())
    assert proc.returncode == 0 and proc.stdout == expected + b"\n"
    return proc.stdout.removesuffix(b"\n")

def launch(site, cache, port, label):
    cache.mkdir()
    with socket.socket() as test:
        test.bind(("127.0.0.1", port))
    out = queue.Queue()
    path = raw / (label + "-server.log")
    with path.open("wb") as disk:
        started = time.monotonic_ns()
        process = subprocess.Popen(
            [binary, "serve", site, "--port", str(port)], cwd=base,
            env=dict(env, RUSTERPRET_CACHE=str(cache)), stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT
        )

        def read():
            with path.open("ab", buffering=0) as archive:
                for line in process.stdout:
                    stamp = time.monotonic_ns()
                    out.put((line, stamp))
                    archive.write(line)
                out.put((b"", time.monotonic_ns()))

        reader = threading.Thread(target=read, daemon=True)
        reader.start()
    return process, started, out, reader

def ready(proc, start, out, port, label):
    url = f"http://127.0.0.1:{port}/"
    deadline = time.monotonic() + 180
    while True:
        line, stamp = out.get(timeout=max(0.01, deadline - time.monotonic()))
        if not line:
            raise RuntimeError(f"{label} closed stdout, exit={proc.poll()}")
        if line == (url + "\n").encode():
            event(case=label, address_line=line.decode(), pid=proc.pid, start_to_line_ms=(stamp-start)/1e6)
            break

def request(proc, start, port, label):
    assert proc.poll() is None
    begin = time.monotonic_ns()
    conn = http.client.HTTPConnection("127.0.0.1", port, timeout=180)
    try:
        conn.request("GET", "/", headers={"Connection": "close"})
        response = conn.getresponse()
        length = response.getheader("Content-Length")
        body = response.read()
        end = time.monotonic_ns()
        if length is not None:
            assert len(body) == int(length)
        event(case=label, pid=proc.pid, status=response.status, body=body.decode(),
              body_bytes=len(body), content_length=length,
              request_to_full_response_ms=(end-begin)/1e6, start_to_full_response_ms=(end-start)/1e6)
        assert proc.poll() is None
        return response.status, body
    finally:
        conn.close()

def stop(proc, reader, label):
    if proc.poll() is None:
        proc.terminate()
        try:
            proc.wait(timeout=15)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait(timeout=10)
    reader.join(timeout=10)
    assert not reader.is_alive()
    event(case=label, own_process_exit=proc.returncode, pid=proc.pid)

smoke = base / "smoke"
smoke.mkdir()
page = smoke / "hello.rs"
before = "pub fn run() -> i32 { 6 * 7 }\n"
after = "pub fn run() -> i32 { 6 * 8 }\n"
page.write_text(before)
reference = base / "native-smoke"
(reference / "src").mkdir(parents=True)
(reference / "Cargo.toml").write_text('[package]\nname = "native_smoke"\nversion = "0.1.0"\nedition = "2024"\n')
(reference / "src/main.rs").write_text('#[path = "../../smoke/hello.rs"]\nmod page;\nfn main() { println!("{}", page::run()); }\n')
(reg := raw / "smoke-before.rs").write_text(before)
(raw / "smoke-after.rs").write_text(after)
answer = native(reference, "before", b"42")
proc, start, lines, thread = launch(page, base / "empty-rusterpret-cache", ports[0], "smoke")
try:
    ready(proc, start, lines, ports[0], "smoke")
    assert request(proc, start, ports[0], "before") == (200, answer)
    page.write_text(after)
    edit = time.monotonic_ns()
    assert request(proc, start, ports[0], "after") == (200, b"48")
    event(case="after", edit_to_full_response_ms=(time.monotonic_ns()-edit)/1e6)
    assert native(reference, "after", b"48") == b"48"
finally:
    stop(proc, thread, "smoke")

site = base / "c4"
library = site / "mylib"
(library / "src").mkdir(parents=True)
manifest = """[package]
name = "release_c4"
version = "0.1.0"
edition = "2024"
[[bin]]
name = "release_c4"
path = "index.rs"
[dependencies]
c4_dependency = { path = "MyLib" }
"""
source = 'pub fn run() -> i32 { c4_dependency::value() }\nfn main() { println!("{}", run()); }\n'
(site / "Cargo.toml").write_text(manifest)
(site / "index.rs").write_text(source)
(library / "Cargo.toml").write_text('[package]\nname = "c4_dependency"\nversion = "0.1.0"\nedition = "2024"\n')
(library / "src/lib.rs").write_text("pub fn value() -> i32 { 73 }\n")
for file in ("", "Cargo.toml", "src/lib.rs"):
    paths = [site / folder / file for folder in ("mylib", "MyLib")]
    identifiers = [(p.stat().st_dev, p.stat().st_ino) for p in paths]
    assert paths[0].samefile(paths[1])
    event(case="c4", paths=[str(p.relative_to(site)) for p in paths], dev_inode=identifiers, samefile=True)
shutil.copytree(site, raw / "c4-fixture")
twin = base / "native-c4"
shutil.copytree(site, twin)
answer = native(twin, "c4", b"73")
cache = base / "empty-rusterpret-cache"
proc, start, lines, thread = launch(site, base / "empty-c4-cache", ports[1], "c4")
try:
    ready(proc, start, lines, ports[1], "c4")
    assert request(proc, start, ports[1], "c4") == (200, answer)
finally:
    stop(proc, thread, "c4")
