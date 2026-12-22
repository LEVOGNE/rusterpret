from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager, ExitStack
from pathlib import Path
import http.client
import json
import os
import secrets
import signal
import socket
import subprocess as sp
import sys
import time

root = Path.cwd()
binary = root / "install/bin/rusterpret"
out = root / "out"
logs = root / "logs"
token = secrets.token_hex(24)
version = sp.check_output([binary, "--version"], text=True).strip().split()[1]
toolchain = "nightly-2026-11-14"
rust_env = dict(os.environ, RUSTUP_TOOLCHAIN=toolchain, CARGO_HOME=str(root / "cargo-home"))
host = next(line.split(": ",1)[1] for line in sp.check_output(["rustc", "-vV"], text=True, env=rust_env).splitlines() if line.startswith("host: "))
library_name = f"{version}-2-{toolchain}-{host}"
reason = "another process has held its preparation for longer than the limit of 3 s"
prepare_line = "preparing the standard library for interpretation"
wait_line = "waiting for another process that prepares the standard library"
api_head = ("rusterpret: cannot prepare the standard library. While the interface for programs is on, "
            "what stands in the way is named only in the output of the server, because it names files "
            "outside the served folder. The next request prepares the standard library again.")

def listener(port, pid=None):
    cmd = ["lsof", "-nP", f"-iTCP:{port}", "-sTCP:LISTEN"]
    if pid is not None:
        cmd.extend(["-a", "-p", str(pid)])
    return sp.run(cmd, capture_output=True, text=True, timeout=5)

class Server:
    def __init__(self, label, site, cache, port, api=False, limit=120):
        self.label, self.site, self.cache, self.port, self.api, self.limit = label, site, cache, port, api, limit
        self.log = logs / f"{label}.operator"
        self.process = None

    def __enter__(self):
        assert int(os.environ["AZ5_PORT_FIRST"]) <= self.port <= int(os.environ["AZ5_PORT_LAST"])
        assert listener(self.port).returncode == 1
        args = [binary, "serve", self.site, "--port", str(self.port), "--cargo-limit", str(self.limit)]
        env = dict(rust_env, RUSTERPRET_CACHE=str(self.cache))
        if self.api:
            args += ["--api"]
            env["RUSTERPRET_TOKEN"] = token
        self.t0 = time.monotonic()
        with self.log.open("wb") as stream:
            self.process = sp.Popen(args, env=env, stdout=stream, stderr=sp.STDOUT, start_new_session=True)
        return self

    def await_bind(self):
        while self.process.poll() is None and time.monotonic() - self.t0 < 20:
            try:
                with socket.create_connection(("127.0.0.1", self.port), timeout=.12):
                    self.tcp = time.monotonic() - self.t0
                    actual = listener(self.port, self.process.pid)
                    assert actual.returncode == 0 and len(actual.stdout.splitlines()) == 2
                    assert f"127.0.0.1:{self.port} (LISTEN)" in actual.stdout
                    (out / f"{self.label}.listener").write_text(actual.stdout)
                    return
            except OSError:
                time.sleep(.015)
        raise RuntimeError(f"{self.label}: kein Listener")

    def await_log(self, line, limit):
        while time.monotonic() - self.t0 < limit and self.process.poll() is None:
            if line in self.log.read_text():
                return time.monotonic() - self.t0
            time.sleep(.015)
        raise RuntimeError(f"{self.label}: fehlende Logzeile {line}")

    def ask(self, api=False):
        start = time.monotonic()
        connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=126)
        try:
            if api:
                connection.request("POST", "/.rusterpret/api/run",
                                   json.dumps({"page": "/", "arguments": {}}),
                                   {"Authorization": f"Bearer {token}", "Content-Type": "application/json"})
            else:
                connection.request("GET", "/")
            response = connection.getresponse()
            body = response.read().decode()
            return dict(status=response.status, headers={key.lower(): value for key, value in response.getheaders()},
                        body=json.loads(body) if api else body, elapsed=time.monotonic() - start)
        finally:
            connection.close()

    def __exit__(self, *_):
        try:
            os.killpg(self.process.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        try:
            self.process.wait(timeout=12)
        except sp.TimeoutExpired:
            os.killpg(self.process.pid, signal.SIGKILL)
            self.process.wait(timeout=5)
        assert listener(self.port).returncode == 1

@contextmanager
def lock_held(path):
    path.parent.mkdir(parents=True)
    literal = ("import sys, fcntl; f = open(sys.argv[1], 'w'); "
               "fcntl.flock(f, fcntl.LOCK_EX); print('ready', flush=True); sys.stdin.buffer.read(1)")
    proc = sp.Popen([sys.executable, "-c", literal, str(path)], stdin=sp.PIPE, stdout=sp.PIPE)
    try:
        assert proc.stdout.readline() == b"ready\n"
        yield proc
    finally:
        proc.stdin.close()
        proc.wait(timeout=5)

def answered(reply, number="42"):
    assert (reply["status"], reply["body"]) == (200, number), reply

def pair(label, mix=False):
    cache = root / ("cache-" + label)
    assert not cache.exists()
    with ExitStack() as stack:
        first = stack.enter_context(Server(label+"-1", site, cache, 25114))
        first.await_bind()
        first.await_log(prepare_line, 25)
        second = stack.enter_context(Server(label+"-2", site, cache, 25115, api=mix))
        second.await_bind()
        with ThreadPoolExecutor(max_workers=2) as pool:
            one, two = [job.result() for job in (pool.submit(first.ask), pool.submit(second.ask))]
        answered(one)
        answered(two)
        first_logs, second_logs = first.log.read_text(), second.log.read_text()
        inventory = sorted(path.parent.name for path in cache.glob("*/ready"))
        assert first_logs.count(prepare_line) == 1 and first_logs.count(wait_line) == 0
        assert second_logs.count(prepare_line) == int(mix) and second_logs.count(wait_line) == int(not mix)
        assert inventory == ([library_name, library_name+"-placed"] if mix else [library_name])
        data = dict(replies=[one, two], prepares=1+int(mix), waits=int(not mix),
                    pids=[first.process.pid, second.process.pid], inventory=inventory)
        if not mix:
            page.write_text("pub fn run() -> i32 {43}\n")
            changed = first.ask()
            answered(changed, "43")
            data["edit"] = changed
            page.write_text("pub fn run() -> i32 {42}\n")
        return data

def held_check(api):
    name = "held-api" if api else "held-plain"
    cache = root / ("cache-" + name)
    folder = cache / (library_name + ("-placed" if api else ""))
    with ExitStack() as server_scope:
        with lock_held(folder / "lock") as lock:
            server = server_scope.enter_context(Server(name, site, cache, 25116, api=api, limit=3))
            server.await_bind()
            notice = server.await_log(f"http://127.0.0.1:{server.port}/", 10)
            assert server.tcp < 2 and 3 <= notice < 6
            http = server.ask()
            assert (http["status"], http["headers"]["x-rusterpret-error"]) == (503, "compiler")
            assert 3 <= http["elapsed"] < 6, http
            assert http["body"].strip() == api_head if api else reason in http["body"]
            wrapped = server.ask(api=True) if api else None
            if wrapped is not None:
                assert wrapped["status"] == 200 and wrapped["body"]["status"] == 503
                assert wrapped["body"]["error"]["kind"] == "compiler"
                assert wrapped["body"]["body"].strip() == api_head
                assert 3 <= wrapped["elapsed"] < 6, wrapped
            preunlock = server.log.read_text()
            assert wait_line in preunlock and reason in preunlock and prepare_line not in preunlock
            assert not (folder / "ready").exists()
            pid = lock.pid
        retry = server.ask()
        if retry["status"] == 200:
            answered(retry)
            prepared_by = "original"
            final = retry
        else:
            assert retry["status"] == 503
            with Server(name+"-prepare", site, cache, 25117, api=api) as auxiliary:
                auxiliary.await_bind()
                answered(auxiliary.ask())
                assert prepare_line in auxiliary.log.read_text()
            prepared_by = "auxiliary"
            final = server.ask()
            answered(final)
        assert (folder / "ready").is_file()
        return dict(pid=server.process.pid, lock_pid=pid, tcp=server.tcp, start_notice=notice,
                    http=http, api=wrapped, retry=retry, prepared_by=prepared_by, final=final)

site = root / "pages"
page = site / "index.rs"
page.write_text("pub fn run() -> i32 {42}\n")
for label, call in (("same",lambda: pair("same")), ("mixed",lambda: pair("mixed", True)),
                    ("held-plain",lambda: held_check(False)), ("held-api",lambda: held_check(True))):
    if len(sys.argv) > 1 and label not in sys.argv[1:]:
        continue
    result = call()
    (out / f"{label}.json").write_text(json.dumps(result, indent=2))
    print(label, "ok", flush=True)
