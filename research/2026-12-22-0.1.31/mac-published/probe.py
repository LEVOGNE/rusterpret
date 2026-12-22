from pathlib import Path
import http.client
import json
import os
import re
import secrets
import signal
import socket
import subprocess as sp
import time

root = Path.cwd()
cache = root / "libcache"
cargo_home = root / "cargo-home"
bin_path = root / "install/bin/rusterpret"
out = root / "out"
token = secrets.token_hex(24)
env = dict(os.environ, RUSTERPRET_CACHE=str(cache), CARGO_HOME=str(cargo_home),
           RUSTUP_TOOLCHAIN="nightly-2026-11-14")

class Site:
    def __init__(self, path, port, api=False):
        self.path, self.port, self.api = path, port, api

    def __enter__(self):
        assert int(os.environ["AZ5_PORT_FIRST"]) <= self.port <= int(os.environ["AZ5_PORT_LAST"])
        assert sp.run(["lsof", "-nP", f"-iTCP:{self.port}", "-sTCP:LISTEN"], capture_output=True).returncode == 1
        self.log = (root / "logs" / f"server-{self.port}.log").open("w")
        args = [bin_path, "serve", self.path, "--port", str(self.port)]
        local = env.copy()
        if self.api:
            args.append("--api")
            local["RUSTERPRET_TOKEN"] = token
        self.process = sp.Popen(args, env=local, stdout=self.log, stderr=sp.STDOUT, start_new_session=True)
        try:
            until = time.monotonic() + 40
            while self.process.poll() is None and time.monotonic() < until:
                try:
                    socket.create_connection(("127.0.0.1", self.port), 0.1).close()
                    break
                except OSError:
                    time.sleep(0.05)
            else:
                raise RuntimeError("Server wurde nicht bereit")
            listener = sp.check_output(["lsof", "-nP", "-a", "-p", str(self.process.pid),
                                        "-iTCP", "-sTCP:LISTEN"], text=True)
            assert len(listener.splitlines()) == 2 and f"127.0.0.1:{self.port} (LISTEN)" in listener
            (out / f"listener-{self.port}.txt").write_text(listener)
            return self
        except BaseException:
            self.__exit__(None, None, None)
            raise

    def __exit__(self, *_):
        try:
            os.killpg(self.process.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        try:
            self.process.wait(timeout=15)
        except sp.TimeoutExpired:
            os.killpg(self.process.pid, signal.SIGKILL)
            self.process.wait(timeout=5)
        self.log.close()

    def request(self, route, payload=None):
        con = http.client.HTTPConnection("127.0.0.1", self.port, timeout=120)
        try:
            if payload is None:
                con.request("GET", route)
            else:
                con.request("POST", "/.rusterpret/api/" + route, json.dumps(payload),
                            {"Authorization": f"Bearer {token}", "Content-Type": "application/json"})
            response = con.getresponse()
            body = response.read().decode()
            return dict(status=response.status, headers=dict(response.getheaders()),
                        body=body if payload is None else json.loads(body))
        finally:
            con.close()

page = root / "pages/index.rs"
page.write_text("pub fn run() -> i32 { 41 }\n")
with Site(page.parent, 25116) as site:
    first = site.request("/")
    page.write_text("pub fn run() -> i32 { 42 }\n")
    second = site.request("/")
    assert [(item["status"], item["body"]) for item in (first, second)] == [(200,"41"), (200,"42")]
    smoke = dict(pid=site.process.pid, first=first, second=second)
    (out / "smoke.json").write_text(json.dumps(smoke, indent=2))

project = root / "api-site"
fixtures = {"cache": cache, "cargo-home": cargo_home}
for label, path in fixtures.items():
    value = f"{label} fixture [{path}]"
    (project / f"diagnostic-{label}.rs").write_text(f"compile_error!({json.dumps(value)});\npub fn run() -> usize {{ 0 }}\n")

with Site(project, 25117, api=True) as site:
    warm = site.request("/")
    (out / "warm.json").write_text(json.dumps(warm, indent=2))
    assert (warm["status"], warm["body"]) == (200, "1"), warm
    for label, path in fixtures.items():
        result = site.request("run", {"page": f"/diagnostic-{label}", "arguments": {}})
        (out / f"diagnostic-{label}.json").write_text(json.dumps(result, indent=2))
        page = result["body"]
        value = f"{label} fixture [{path}]"
        assert result["status"] == 200 and page["status"] == 500, result
        assert f"error: {value}" in page["body"].splitlines(), result
        assert f"{label} fixture [<{label}>]" not in page["body"], result
    result = site.request("describe", {"page": "/"})
    (out / "describe.json").write_text(json.dumps(result, indent=2))
    assert result["status"] == 200, result
    units = result["body"]["dependencies"]
    page_args = units["page"]
    args = page_args + [arg for library in units["libraries"] for arg in library["arguments"]]
    extern = [arg for arg in page_args if arg.startswith("strsim=<cache>/")]
    dependency = [arg for arg in page_args if arg.startswith("dependency=<cache>/")]
    assert extern and dependency and all(str(cache) not in arg and str(cargo_home) not in arg for arg in args), args
    print(json.dumps(dict(smoke=True, diagnostics=list(fixtures), extern=extern, dependency=dependency), indent=2))
