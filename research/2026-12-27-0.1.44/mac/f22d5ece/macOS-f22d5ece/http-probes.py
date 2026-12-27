from pathlib import Path
import hashlib, http.client, json, os, re, socket, subprocess, sys, tarfile, time

base = Path(sys.argv[1]).resolve()
raw = base / "raw"
installation = base.parent
home = base / "probe-cargo"
vendor = home / "vendor"
index = base / "fixture-registry"
vendor.mkdir(parents=True)
index.mkdir()
env = {k:v for k,v in os.environ.items() if not k.startswith(("CARGO_", "RUST", "DYLD_"))}
env.update(CARGO_HOME=str(home), CARGO_TARGET_DIR=str(base / "fixture-target"),
           RUSTUP_TOOLCHAIN="nightly-2026-11-14")
if "RUSTUP_HOME" in os.environ:
    env["RUSTUP_HOME"] = os.environ["RUSTUP_HOME"]

def command(log, args, folder, settings=env):
    started = time.monotonic()
    run = subprocess.run(args, cwd=folder, env=settings, capture_output=True, timeout=180)
    (raw / log).write_bytes(run.stdout + b"\n--- stderr ---\n" + run.stderr
                            + f"\nexit={run.returncode} seconds={time.monotonic()-started:.3f}\n".encode())
    return run.returncode

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

cases = {
    "feature": "#![feature(rustc_attrs)]\npub fn value() -> i32 { 42 }\n",
    "quotation": 'compile_error!("the file is a named pipe, a socket or a device and no file the compiler can read");\npub fn value() -> i32 { 42 }\n',
}
origin = index.as_uri()
index.joinpath("config.json").write_text(json.dumps({"dl": (base / "fixture-target/package").as_uri() + "/{crate}-{version}.crate"}))
for case, source in cases.items():
    name = f"rusterpret-qa-local-{case}"
    folder = base / f"source-{case}"
    (folder / "src").mkdir(parents=True)
    (folder / "Cargo.toml").write_text(f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n')
    (folder / "src/lib.rs").write_text(source)
    assert command(f"fixture-{case}-package.log", ["cargo", "package", "--offline", "--allow-dirty", "--no-verify"], folder) == 0
    stem = f"{name}-0.1.0"
    package = base / "fixture-target/package" / f"{stem}.crate"
    with tarfile.open(package) as archive:
        assert all(m.name.startswith(stem + "/") and m.isfile() and ".." not in Path(m.name).parts for m in archive)
        for member in archive:
            dest = vendor / member.name
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(archive.extractfile(member).read())
    unpacked = vendor / stem
    assert (unpacked / "src/lib.rs").read_text() == source
    files = {f.relative_to(unpacked).as_posix(): sha(f) for f in sorted(unpacked.rglob("*")) if f.is_file()}
    metadata = {"files": files, "package": sha(package)}
    (unpacked / ".cargo-checksum.json").write_text(json.dumps(metadata))
    (raw / f"fixture-{case}-checksum.json").write_text(json.dumps(metadata, indent=2) + "\n")
    entry = index / name[:2] / name[2:4] / name
    entry.parent.mkdir(parents=True, exist_ok=True)
    entry.write_text(json.dumps(dict(name=name, vers="0.1.0", deps=[], cksum=sha(package),
                                     features={}, yanked=False, links=None)) + "\n")

# The origin is explicitly a local fixture registry. Cargo records its registry URL in the lockfile.
config = f'[registries.fixture]\nindex = "{origin}"\n[source.crates-io]\nreplace-with = "vendored"\n[source.fixture]\nregistry = "{origin}"\nreplace-with = "vendored"\n[source.vendored]\ndirectory = "{vendor}"\n'
(home / "config.toml").write_text(config)
(raw / "fixture-config.toml").write_text(config)

for i, case in enumerate(cases):
    project = base / f"project-{case}"
    (project / "src").mkdir(parents=True)
    name = f"rusterpret-qa-local-{case}"
    manifest = f'[package]\nname = "probe-{case}"\nversion = "0.1.0"\nedition = "2024"\n[lib]\npath = "index.rs"\n[dependencies]\n{name} = {{ version = "=0.1.0", registry = "fixture" }}\n'
    (project / "Cargo.toml").write_text(manifest)
    (project / "index.rs").write_text(f"pub fn run() -> i32 {{ {name.replace('-', '_')}::value() }}\n")
    (project / "src/main.rs").write_text(f'fn main() {{ println!("{{}}", probe_{case}::run()); }}\n')
    assert not vendor.is_relative_to(project)
    assert command(f"{case}-lock.log", ["cargo", "generate-lockfile", "--offline"], project) == 0
    lock = (project / "Cargo.lock").read_text()
    assert f'registry+{origin}' in lock and sha(base / "fixture-target/package" / f"{name}-0.1.0.crate") in lock
    (raw / f"{case}-Cargo.lock").write_text(lock)
    native = command(f"{case}-native.log", ["cargo", "run", "--locked", "--offline", "-vv"], project)
    with (raw / "http-summary.tsv").open("a") as summary:
        print(case, "native", native, sep="\t", file=summary)
    for api in (False, True):
        mode = "api" if api else "plain"
        port = 25230 + i * 2 + api
        settings = env.copy()
        del settings["CARGO_TARGET_DIR"]
        settings.update(RUSTERPRET_TOKEN="local-probe-token", RUSTERPRET_CACHE=str(base / "product-cache"),
                        MAC44_BIND_LIB=str(installation / "port-guard.dylib"), MAC44_BIND_LOG=str(raw / "product-bindings.log"))
        args = [str(installation / "raw/port-runner.sh"), str(installation / "install-locked/bin/rusterpret"),
                "serve", str(project), "--port", str(port)]
        if api:
            args.append("--api")
        with (raw / f"{case}-{mode}-server.log").open("wb") as out:
            server = subprocess.Popen(args, cwd=project, env=settings, stdout=out, stderr=subprocess.STDOUT)
            try:
                for attempt in range(150):
                    if server.poll() is not None:
                        raise RuntimeError(f"server exited {server.returncode}")
                    try:
                        with socket.create_connection(("127.0.0.1", port), timeout=.15):
                            break
                    except OSError:
                        time.sleep(.1)
                else:
                    raise RuntimeError("no loopback listener")
                recorded = (raw / "product-bindings.log").read_text()
                assert re.search(rf"bound-loopback pid={server.pid} process=rusterpret port={port}$", recorded, re.M)
                conn = http.client.HTTPConnection("127.0.0.1", port, timeout=180)
                try:
                    conn.request("GET", "/")
                    response = conn.getresponse()
                    body = response.read()
                    head = f"HTTP {response.status}\n" + "\n".join(f"{k}: {v}" for k,v in response.getheaders())
                    (raw / f"{case}-{mode}-http.log").write_bytes(head.encode()+b"\n\n"+body)
                    with (raw / "http-summary.tsv").open("a") as summary:
                        print(case, mode, response.status, response.getheader("X-Rusterpret-Error-Kind"), sep="\t", file=summary)
                finally:
                    conn.close()
            finally:
                server.terminate()
                try:
                    server.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    server.kill()
                    server.wait()
