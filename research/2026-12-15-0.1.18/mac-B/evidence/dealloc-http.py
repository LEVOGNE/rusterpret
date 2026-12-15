import os
from pathlib import Path
import signal
import subprocess
import time
import urllib.error
import urllib.request

work = Path.cwd()
evidence = work / "evidence"
env = dict(os.environ, RUSTERPRET_CACHE=str(work / "cache-dealloc"),
           CARGO_HOME=str(work / "cargo-test"))
with (evidence / "dealloc.server.log").open("wb") as log:
    server = subprocess.Popen(
        [work / "installed/bin/rusterpret", "serve", work / "dealloc-native-probe", "--port", "25180"],
        env=env, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
    try:
        deadline = time.monotonic() + 120
        while True:
            if server.poll() is not None:
                raise RuntimeError(f"server exited with {server.returncode}")
            try:
                response = urllib.request.urlopen("http://127.0.0.1:25180/", timeout=40)
            except urllib.error.HTTPError as error:
                response = error
            except urllib.error.URLError:
                if time.monotonic() >= deadline:
                    raise
                time.sleep(.25)
                continue
            with response:
                (evidence / "dealloc.http-headers").write_text(f"HTTP {response.code}\n{response.headers}")
                (evidence / "dealloc.http-body").write_bytes(response.read())
            break
    finally:
        if server.poll() is None:
            os.killpg(server.pid, signal.SIGTERM)
            try:
                server.wait(timeout=10)
            except subprocess.TimeoutExpired:
                os.killpg(server.pid, signal.SIGKILL)
                server.wait()
