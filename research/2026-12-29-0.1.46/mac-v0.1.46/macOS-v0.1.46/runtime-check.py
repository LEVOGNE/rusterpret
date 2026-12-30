import hashlib
import http.client
import json
import os
from pathlib import Path
import secrets
import signal
import subprocess
import sys
import tarfile
import time
import tomllib

base = Path(__file__).resolve().parent
raw = base / "raw"
projects = base / "projects"
private = base / "runtime"
cache_root = private / "caches"
toolchain = base / "locked/rustup"
tool_bin = base / "locked/cargo/bin"
binary = base / "locked/root/bin/rusterpret"
port_first, port_last = (int(os.environ[k]) for k in ("AZ5_PORT_FIRST", "AZ5_PORT_LAST"))

def save(name, value):
    (raw / name).write_text(json.dumps(value, indent=2) + "\n")

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def listeners(first, last):
    target = str(first) if first == last else f"{first}-{last}"
    run = subprocess.run(["/usr/sbin/lsof", "-nP", f"-iTCP:{target}", "-sTCP:LISTEN", "-Fp"],
                         capture_output=True, text=True)
    assert run.returncode in (0, 1) and not run.stderr, run
    return run.stdout.strip()

def env_for(name, cache):
    area = private / name
    home = area / "home"
    home.mkdir(parents=True, exist_ok=True)
    cargo = home / ("the file is a named pipe, a socket or a device and no file the compiler can read"
                    if name == "traitobject" else "cargo")
    cargo.mkdir(exist_ok=True)
    return dict(HOME=str(home), CARGO_HOME=str(cargo), RUSTUP_HOME=str(toolchain),
                RUSTUP_TOOLCHAIN="nightly-2026-11-14", RUSTERPRET_CACHE=str(cache),
                TMPDIR=os.environ["TMPDIR"], LANG="en_US.UTF-8",
                PATH=f"{tool_bin}:/usr/bin:/bin:/usr/sbin:/sbin")

def request(port, path, token=None):
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=60)
    try:
        if token:
            connection.request("POST", path, "{}", {"Authorization": f"Bearer {token}",
                               "Content-Type": "application/json"})
        else:
            connection.request("GET", path)
        response = connection.getresponse()
        return response.status, dict(response.getheaders()), response.read()
    finally:
        connection.close()

def server(label, project, offset, cache, expected, *, api=False, fd=False, memory=False):
    working = projects / project
    cache.mkdir(parents=True, exist_ok=True)
    env = env_for(project, cache)
    port = port_first + offset
    assert port <= port_last and not listeners(port, port), port
    args = [str(binary), "serve", "." if project not in ("single", "fd") else "index.rs",
            "--port", str(port)]
    if api:
        args.append("--api")
        env["RUSTERPRET_TOKEN"] = secrets.token_hex(24)
    if fd:
        args = ["/bin/sh", "-c", 'ulimit -S -n 256 && exec "$@"', "limit-probe"] + args
    if memory:
        args += ["--analysis-memory", "1024"]
    result = dict(command=args, cache_empty=not any(cache.iterdir()), port=port,
                  checkout_independent=True, binary_sha256=digest(binary))
    if label.startswith("cold-"):
        assert result["cache_empty"]
        result["previous_toolchain_reads"] = ("package builds and rustc -Vv"
            if label == "cold-1" else "package builds, rustc -Vv, and cold-1")
    out_path = raw / f"{label}.server.stdout"
    with out_path.open("wb") as out, (raw/f"{label}.server.stderr").open("wb") as err:
        started = time.monotonic()
        child = subprocess.Popen(args, cwd=working, env=env, stdout=out, stderr=err,
                                 stdin=subprocess.DEVNULL, start_new_session=True)
        try:
            address = f"http://127.0.0.1:{port}/"
            while address not in out_path.read_text(errors="replace").splitlines():
                assert child.poll() is None, f"server exit {child.returncode}"
                assert time.monotonic() - started < 180, "address timeout"
                time.sleep(0.005)
            result["address_seconds"] = round(time.monotonic() - started, 3)
            status, headers, body = request(port, "/")
            result["full_response_seconds"] = round(time.monotonic()-started, 3)
            result.update(status=status, bytes=len(body), kind=headers.get("X-Rusterpret-Error-Kind"))
            save(f"{label}.headers.json", headers)
            (raw/f"{label}.body").write_bytes(body)
            assert status == expected[0], (status, body)
            if status == 200:
                assert body == expected[1], body
            else:
                assert result["kind"] == expected[1], (headers, body)
                if status == 501:
                    assert b"smallvec" in body, body
            if memory:
                api_status, api_headers, api_body = request(port, "/.rusterpret/api/about",
                                                            env["RUSTERPRET_TOKEN"])
                (raw/f"{label}.about.json").write_bytes(api_body)
                save(f"{label}.about.headers.json", api_headers)
                result["about_http_status"] = api_status
                assert api_status == 200, api_body
                about = json.loads(api_body)
                assert about["analysis_memory_mib"] == 1024, about
                assert about["analysis_memory_enforced"] is False, about
                assert "macOS has no limit of address space to set" in out_path.read_text(), out_path.read_text()
        finally:
            result["server_exit_before_cleanup"] = child.poll()
            if child.poll() is None:
                os.killpg(child.pid, signal.SIGTERM)
                try:
                    child.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    os.killpg(child.pid, signal.SIGKILL)
                    child.wait(timeout=5)
            result["server_exit_after_cleanup"] = child.returncode
            result["port_listeners_after_cleanup"] = listeners(port, port)
            save(f"{label}.json", result)
    assert not result["port_listeners_after_cleanup"], result
    print(label, json.dumps(result), flush=True)

def native(label, args, folder, env):
    start = time.monotonic()
    run = subprocess.run(args, cwd=folder, env=env, capture_output=True,
                         stdin=subprocess.DEVNULL, timeout=150)
    (raw/f"{label}.stdout").write_bytes(run.stdout)
    (raw/f"{label}.stderr").write_bytes(run.stderr)
    save(f"{label}.json", dict(command=args, exit=run.returncode, seconds=round(time.monotonic()-start,3)))
    print(label, run.returncode, flush=True)
    return run

def crate_cases():
    for offset, project in enumerate(("may_dangle", "specialization", "traitobject")):
        folder = projects / project
        cache = cache_root / "cold-2"
        env = env_for(project, cache)
        registry = Path(env["CARGO_HOME"]) / "registry"
        is_smallvec = project != "traitobject"
        name, version = ("smallvec", "1.13.2") if is_smallvec else ("traitobject", "0.1.0")
        package = f"{name}-{version}"
        entry = next(p for p in tomllib.loads((folder/"Cargo.lock").read_text())["package"]
                     if p["name"] == name)
        fetch = native(f"{project}-fetch", ["cargo", "fetch", "--locked"], folder, env)
        assert fetch.returncode == 0, fetch.stderr
        archive, = (registry/"cache").glob(f"*/{package}.crate")
        unpacked, = (registry/"src").glob(f"*/{package}")
        sha = digest(archive)
        assert sha == entry["checksum"], entry
        run = native(f"{project}-native", ["cargo", "run", "--locked", "--bin", "native-reference"],
                     folder, env)
        if is_smallvec:
            assert (run.returncode, run.stdout) == (0, b"42\n"), run
        else:
            assert run.returncode == 101 and run.stderr.count(b"error[E0119]") == 3, run
        expected = (501, "unsupported") if is_smallvec else (500, "diagnostic")
        for mode, api in enumerate((False, True)):
            server(f"{project}-{'api' if api else 'plain'}", project, 4+2*offset+mode,
                   cache, expected, api=api)
        count = 0
        with tarfile.open(archive, "r:gz") as packed:
            for item in packed.getmembers():
                if item.isfile():
                    entry_path = Path(item.name).relative_to(package)
                    assert packed.extractfile(item).read() == (unpacked/entry_path).read_bytes(), item.name
                    count += 1
        save(f"{project}-crate.json", dict(name=name, version=version, sha256=sha, verified_files=count))

phase = sys.argv[1]
if phase == "cold":
    save("ports-before.json", dict(first=port_first, last=port_last,
                                  listening=listeners(port_first, port_last)))
    for index in (1, 2):
        label = f"cold-{index}"
        server(label, "single", index-1, cache_root/label, (200, b"42"))
elif phase == "fd":
    folder = projects / "fd"
    sandbox = private / "fd"
    env = env_for("fd", cache_root/"cold-2")
    compiled = native("fd-compile", ["rustc", "--edition", "2024", "-o",
                      str(sandbox/"native"), "main.rs"], folder, env)
    assert compiled.returncode == 0, compiled
    run = native("fd-native", ["/bin/sh", "-c", 'ulimit -S -n 256 && exec "$0"',
                 str(sandbox/"native")], folder, env)
    assert (run.returncode, run.stdout) == (0, b"253 Some(24)"), run
    server("fd-page", "fd", 2, cache_root/"cold-2", (200, run.stdout), fd=True)
elif phase == "memory":
    server("memory", "single", 3, cache_root/"cold-2", (200, b"42"), api=True, memory=True)
elif phase == "crates":
    crate_cases()
elif phase == "ports":
    remaining = listeners(port_first, port_last)
    save("ports-after.json", dict(first=port_first, last=port_last, listening=remaining))
    assert not remaining, remaining
else:
    raise ValueError(phase)
