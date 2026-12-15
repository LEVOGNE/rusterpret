import os
from pathlib import Path
import signal
import subprocess
import time
import urllib.error
import urllib.request

work = Path.cwd()
evidence = work / "evidence"
pages = work / "links"
pages.mkdir()
libraries = {"pthread": 200, "dl": 200, "util": 501}
env = dict(os.environ, RUSTERPRET_CACHE=str(work / "cache-darwin"))
binary = work / "installed/bin/rusterpret"
for library in libraries:
    source = f'#[link(name = "{library}")]\nunsafe extern "C" {{}}\npub fn run() -> i32 {{ 42 }}\n'
    (pages / (library + ".rs")).write_text(source)
    (evidence / (library + ".rs")).write_text(source)
    native = work / ("native-" + library)
    native_source = work / (library + ".rs")
    native_source.write_text(source + 'fn main() { print!("{}", run()); }\n')
    subprocess.run(
        ["rustc", "+nightly-2026-11-14", "--edition=2024", "-o", native, native_source],
        env=env, check=True)
    output = subprocess.check_output([native])
    (evidence / (library + ".native")).write_bytes(output)

failed = []
with (evidence / "darwin.server.log").open("wb") as log:
    server = subprocess.Popen([binary, "serve", pages, "--port", "25180"], env=env,
        stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
    try:
        for lib, expected in libraries.items():
            url = f"http://127.0.0.1:25180/{lib}"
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
                break
            with response:
                status, body = response.code, response.read()
                (evidence / (lib + ".http-headers")).write_text(f"HTTP {status}\n{response.headers}")
                (evidence / (lib + ".http-body")).write_bytes(body)
                native = (evidence / (lib + ".native")).read_bytes()
                print(f"{lib} native={native!r} HTTP={status} {body!r}", flush=True)
                if status != expected or (expected == 200 and body != native):
                    failed.append(lib)
    finally:
        if server.poll() is None:
            os.killpg(server.pid, signal.SIGTERM)
            try:
                server.wait(timeout=10)
            except subprocess.TimeoutExpired:
                os.killpg(server.pid, signal.SIGKILL)
                server.wait()

assert not failed, failed
