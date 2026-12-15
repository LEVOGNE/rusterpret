import os
from pathlib import Path
import shutil
import signal
import subprocess
import time
import urllib.error
import urllib.request

work = Path.cwd()
evidence = work / "evidence"
project = work / "probe"
env = dict(os.environ, RUSTERPRET_CACHE=str(work / "cache-probe"))
binary = work / "installed/bin/rusterpret"
url = "http://127.0.0.1:25180/"

def write_version(name):
    shutil.copyfile(evidence / "probe" / name, project / "index.rs")

def native(label):
    output = subprocess.check_output(
        ["cargo", "run", "--locked", "--quiet"], cwd=project, env=env)
    (evidence / (label + ".native")).write_bytes(output)
    return output.removesuffix(b"\n")

def request(server, label):
    deadline = time.monotonic() + 180
    while True:
        if server.poll() is not None:
            raise RuntimeError(f"server exited with {server.returncode}")
        try:
            response = urllib.request.urlopen(url, timeout=40)
        except urllib.error.HTTPError as error:
            response = error
        except urllib.error.URLError:
            if time.monotonic() >= deadline:
                raise
            time.sleep(.25)
            continue
        with response:
            status, body = response.code, response.read()
            (evidence / (label + ".http-headers")).write_text(f"HTTP {status}\n{response.headers}")
            (evidence / (label + ".http-body")).write_bytes(body)
            return status, body

shutil.copytree(evidence / "probe", project)
write_version("before.rs")
first = native("before")
with (evidence / "reload.server.log").open("wb") as log:
    server = subprocess.Popen(
        [binary, "serve", project, "--port", "25180"], env=env,
        stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
    try:
        before = request(server, "before")
        print(f"before pid={server.pid} url={url} native={first!r} HTTP={before!r}", flush=True)
        time.sleep(1.05)
        write_version("after.rs")
        after = request(server, "after")
        second = native("after")
        print(f"after pid={server.pid} url={url} native={second!r} HTTP={after!r}", flush=True)
    finally:
        if server.poll() is None:
            os.killpg(server.pid, signal.SIGTERM)
            try:
                server.wait(timeout=10)
            except subprocess.TimeoutExpired:
                os.killpg(server.pid, signal.SIGKILL)
                server.wait()
assert (first, before, second, after) == (b"1", (200, b"1"), b"3", (200, b"3"))
