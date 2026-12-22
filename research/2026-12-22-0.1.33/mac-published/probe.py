from pathlib import Path
import http.client
import json
import os
import signal
import socket
import subprocess as sp
import time

root = Path.cwd()
project = root / "project"
out = root / "out"
port = 25116
assert int(os.environ["AZ5_PORT_FIRST"]) <= port <= int(os.environ["AZ5_PORT_LAST"])
env = dict(os.environ, RUSTUP_TOOLCHAIN="nightly-2026-11-14", CARGO_HOME=str(root / "cargo-home"),
           RUSTERPRET_CACHE=str(root / "product-cache"))
binary = root / "install/bin/rusterpret"
assert sp.check_output([binary, "--version"], env=env, text=True).strip() == "rusterpret 0.1.33"

def native(target):
    command = ["cargo", "run", "--quiet", "--offline", "--locked", "--target-dir",
               str(root / "native-target"), "--bin", target]
    run = sp.run(command, cwd=project, env=env, capture_output=True, text=True, timeout=60, check=True)
    return dict(command=command, status=run.returncode, stdout=run.stdout, stderr=run.stderr)

def request(route):
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=120)
    try:
        connection.request("GET", route)
        response = connection.getresponse()
        return dict(status=response.status, body=response.read().decode())
    finally:
        connection.close()

def listener():
    return ["lsof", "-nP", f"-iTCP:{port}", "-sTCP:LISTEN"]

cases = [
    ("/src/lib", "through", "tag_check"),
    ("/src/main", "tag-check", "tag_check"),
    ("/src/bin/x", "x", "x"),
]
sp.run(["cargo", "generate-lockfile", "--offline"], cwd=project, env=env, check=True, timeout=60)
references = [native(target) for _, target, _ in cases]
assert sp.run(listener(), capture_output=True).returncode == 1
with (root / "logs/product-server.log").open("w") as stream:
    process = sp.Popen([binary, "serve", project, "--port", str(port)], env=env,
                       stdout=stream, stderr=sp.STDOUT, start_new_session=True)
    try:
        until = time.monotonic() + 35
        while process.poll() is None and time.monotonic() < until:
            try:
                with socket.create_connection(("127.0.0.1", port), timeout=.12):
                    break
            except OSError:
                time.sleep(.025)
        else:
            raise RuntimeError("Server wurde nicht bereit")
        bound = sp.check_output(listener() + ["-a", "-p", str(process.pid)], text=True, timeout=5)
        assert f"127.0.0.1:{port} (LISTEN)" in bound and len(bound.splitlines()) == 2
        (out / "product.listener").write_text(bound)
        rows = []
        for (page, target, expected), reference in zip(cases, references):
            reply = request(page)
            assert reference["stdout"] == expected + "\n", reference
            assert reply == {"status": 200, "body": reference["stdout"].removesuffix("\n")}, (page, reply)
            rows.append(dict(page=page, target=target, native=reference, http=reply))

        source = project / "src/main.rs"
        original = source.read_text()
        assert original.count("module_path!()") == 1
        source.write_text(original.replace("module_path!()", 'concat!(module_path!(), ":edited")'))
        edited = request("/src/main")
        edited_native = native("tag-check")
        assert edited == {"status": 200, "body": "tag_check:edited"}, edited
        assert edited_native["stdout"] == edited["body"] + "\n"
        (out / "product.json").write_text(json.dumps(dict(server_pid=process.pid, cases=rows,
                    edit=dict(http=edited, native=edited_native)), indent=2))
    finally:
        try:
            os.killpg(process.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        try:
            process.wait(timeout=12)
        except sp.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait(timeout=5)
assert sp.run(listener(), capture_output=True).returncode == 1
