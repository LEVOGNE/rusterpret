import contextlib
import hashlib
from http.client import HTTPConnection
import json
import os
from pathlib import Path
import plistlib
import re
import shutil
import stat
import subprocess as sp
import sys
import time

root = Path.cwd()
raw = root / "raw"
tc = "nightly-2026-11-14"
mode = sys.argv[1]
summary = raw / f"{mode}.jsonl"

def record(**values):
    with summary.open("a") as out:
        print(json.dumps(values), file=out, flush=True)
    print(json.dumps(values), flush=True)

@contextlib.contextmanager
def serve(label, binary, site, cache, port, api=False):
    assert int(os.environ["AZ5_PORT_FIRST"]) <= port <= int(os.environ["AZ5_PORT_LAST"])
    address = f"http://127.0.0.1:{port}/"
    args = [str(binary), "serve", str(site), "--port", str(port)]
    if api:
        args += ["--api"]
    env = dict(os.environ, RUSTERPRET_CACHE=str(cache), RUSTUP_TOOLCHAIN=tc,
               CARGO_HOME=str(binary.parent.parent))
    env.pop("RUSTERPRET_TOKEN", None)
    log = raw / f"{label}-server.log"
    started = time.monotonic()
    fresh = not cache.exists() or not any(cache.iterdir())
    with log.open("wb") as out, sp.Popen(args, cwd=site, env=env, stdout=out, stderr=sp.STDOUT) as proc:
        try:
            while address not in log.read_text(errors="replace").splitlines():
                if proc.poll() is not None or time.monotonic() - started > 240:
                    raise RuntimeError(f"{label} did not announce address")
                time.sleep(0.01)
            record(label=label, pid=proc.pid, api=api, cache_empty=fresh, port=port,
                   address_seconds=round(time.monotonic()-started, 3))
            yield proc, port, started
        finally:
            if proc.poll() is None:
                proc.terminate()
                try:
                    proc.wait(12)
                except sp.TimeoutExpired:
                    proc.kill()
                    proc.wait()
            record(label=label, pid=proc.pid, exit=proc.returncode)

def http(ctx, name, path="/", expected=None):
    proc, port, started = ctx
    before = time.monotonic()
    conn = HTTPConnection("127.0.0.1", port, timeout=180)
    try:
        conn.request("GET", path)
        reply = conn.getresponse()
        data = reply.read()
        end = time.monotonic()
    finally:
        conn.close()
    (raw / f"{name}.http").write_bytes(data)
    record(label=name, pid=proc.pid, status=reply.status, bytes=len(data),
           seconds=round(end-before,3), start_to_body_seconds=round(end-started,3),
           native_equal=(data == expected if expected is not None else None))
    assert proc.poll() is None
    assert reply.status == 200 and (expected is None or data == expected), (name, reply.status, data[:300])
    return data

def native(label, cwd, source, args=()):
    project = root / "native-project"
    (project / "src").mkdir(parents=True, exist_ok=True)
    (project / "Cargo.toml").write_text('[package]\nname = "release_probe"\nversion = "0.0.0"\nedition = "2024"\n')
    (project / "src/main.rs").write_text(source)
    env = dict(os.environ, CARGO_HOME=str(root / "native-home"),
               CARGO_TARGET_DIR=str(root / "native-target"))
    res = sp.run(["rustup", "run", tc, "cargo", "run", "--offline", "--quiet",
                  "--manifest-path", str(project / "Cargo.toml"), "--", *args],
                 cwd=cwd, env=env, capture_output=True, timeout=120)
    (raw / f"{label}.native").write_bytes(res.stdout)
    (raw / f"{label}.native.stderr").write_bytes(res.stderr)
    record(label=label, native_exit=res.returncode, bytes=len(res.stdout))
    assert res.returncode == 0
    return res.stdout

def file_state(path):
    info = path.stat()
    return dict(sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                mode=oct(stat.S_IMODE(info.st_mode)), device=info.st_dev,
                mtime_ns=info.st_mtime_ns, flags=info.st_flags,
                xattr=sp.check_output(["xattr", "-px", "com.rusterpret.release-probe", str(path)]).decode().split())

def fixtures(site):
    site.mkdir(exist_ok=True)
    source = site / "sample.txt"
    source.write_bytes(b"release copy marker\n")
    source.chmod(0o640)
    os.utime(source, ns=(1700000123123456789, 1700000123123456789))
    sp.run(["xattr", "-w", "com.rusterpret.release-probe", "release-0143", str(source)], check=True)
    sp.run(["chflags", "nodump", str(source)], check=True)

copy_source = """pub fn run(dest: &str) -> String {
    format!("{:?}", std::fs::copy("sample.txt", dest)
        .map_err(|error| (error.kind(), error.raw_os_error())))
}
"""
links_source = """pub fn run(count: u32) -> String {
    format!("{:?}", std::fs::read(format!("chain/link-{count}"))
        .map(|bytes| bytes.len())
        .map_err(|error| (error.kind(), error.raw_os_error())))
}
"""

def copy_results(site, dest, label):
    remnants = sorted(str(p.relative_to(site)) for p in site.rglob(".rusterpret-copy-*"))
    source, target = file_state(site / "sample.txt"), file_state(site / dest)
    record(label=label, source=source, target=target, remnants=remnants)
    assert not remnants
    assert target["xattr"] == source["xattr"] and target["sha256"] == source["sha256"]
    return source, target

def update():
    site = root / "update-site"
    site.mkdir()
    (site / "index.rs").write_text('pub fn run() -> &\'static str { "update probe" }\n')
    binary = root / "update/bin/rusterpret"
    cache = root / "update-cache"
    for version in ("0.1.42", "0.1.43"):
        assert sp.check_output([binary,"--version"]).strip() == f"rusterpret {version}".encode()
        with serve(f"update-{version}", binary, site, cache, 22740, True) as ctx:
            http(ctx, f"update-{version}", expected=b"update probe")
        if version == "0.1.42":
            with (raw / "upgrade-install.log").open("wb") as log:
                result = sp.run(["/usr/bin/time","-p","rustup","run",tc,"cargo","install",
                                 "rusterpret@0.1.43","--locked"], stdout=log, stderr=sp.STDOUT,
                                env=dict(os.environ,CARGO_HOME=str(binary.parent.parent),CARGO_BUILD_JOBS="3"))
                log.write(f"exit={result.returncode}\n".encode())
                assert result.returncode == 0

def standard():
    binary = root / "locked/bin/rusterpret"
    site = root / "probe-site"
    fixtures(site)
    (site / "chain").mkdir()
    for i in range(1,34):
        (site / f"chain/link-{i}").symlink_to("../sample.txt" if i==1 else f"link-{i-1}")
    page = site / "index.rs"
    src = 'pub fn run() -> &\'static str { "Erste Zeile: Rüsterpret☃\\n" }\n'
    for literal, name in [(src,"page"),(src.replace("Erste","Zweite"),"edit")]:
        expected = native(name,site,literal+'fn main() { print!("{}", run()); }\n')
        if name == "page":
            page.write_text(literal)
            first = expected
        else:
            edited = (literal,expected)
    (site / "copies.rs").write_text(copy_source)
    (site / "links.rs").write_text(links_source)
    nat = native("B11",site,copy_source+'fn main() { print!("{}", run("native.txt")); }\n')
    assert nat == b"Ok(20)"
    _, native_target = copy_results(site,"native.txt","B11-native-metadata")
    links = {}
    for count, value in [(32,b"Ok(20)"),(33,b"Err((FilesystemLoop, Some(62)))")]:
        links[count] = native(f"B15-{count}",site, links_source +
                              f'fn main() {{ print!("{{}}", run({count})); }}')
        assert links[count] == value
    cache = root / "probe-cache"
    for api, port, label in [(True,22741,"api"),(False,22742,"default")]:
        with serve(label,binary,site,cache,port,api) as ctx:
            if api:
                http(ctx,"page",expected=first)
                page.write_text(edited[0])
                http(ctx,"edit",expected=edited[1])
            http(ctx,f"B11-{label}",f"/copies?dest={label}.txt",nat)
            _, target = copy_results(site,f"{label}.txt",f"B11-{label}-metadata")
            assert target["xattr"] == native_target["xattr"]
            for count, value in links.items():
                http(ctx,f"B15-{label}-{count}",f"/links?count={count}",value)

def volume():
    site = root / "p35-site"
    fixtures(site)
    mount = site / "volume"
    mount.mkdir()
    image = root / "P35.dmg"
    label = "P35-" + root.name.split(".")[-1]
    log = raw / "p35-image.log"
    with log.open("wb") as out:
        made = sp.run(["hdiutil","create","-size","96m","-fs","APFS","-volname",label,str(image)],
                      stdout=out,stderr=sp.STDOUT,timeout=90)
        record(label="image-create",exit=made.returncode)
        if made.returncode:
            return False
    with log.open("ab") as out:
        attached = sp.run(["hdiutil","attach","-plist","-nobrowse","-noautoopen","-mountpoint",str(mount),str(image)],
                          stdout=sp.PIPE,stderr=out,timeout=90)
        out.write(attached.stdout)
    record(label="image-attach",exit=attached.returncode)
    if attached.returncode:
        return False
    entities = plistlib.loads(attached.stdout)["system-entities"]
    device = next(e["dev-entry"] for e in entities if re.fullmatch(r"/dev/disk\d+",e["dev-entry"]))
    try:
        assert site.stat().st_dev != mount.stat().st_dev
        record(label="device-check",source_device=site.stat().st_dev,target_device=mount.stat().st_dev)
        page = site / "index.rs"
        page.write_text(copy_source)
        nat = native("P35",site,copy_source+'fn main() { print!("{}", run("volume/native.txt")); }\n')
        assert nat == b"Ok(20)"
        _, native_state = copy_results(site,"volume/native.txt","P35-native-metadata")
        binary = root / "locked/bin/rusterpret"
        errors = []
        for api, port, label in [(False,22743,"default"),(True,22744,"api")]:
            try:
                with serve(f"P35-{label}",binary,site,root/"probe-cache",port,api) as ctx:
                    http(ctx,f"P35-{label}",f"/?dest=volume/{label}.txt")
                    _, state = copy_results(site,f"volume/{label}.txt",f"P35-{label}-metadata")
                    body = (raw / f"P35-{label}.http").read_bytes()
                    assert body == nat and state == native_state, (label, body, state, native_state)
            except Exception as error:
                state = dict(destination_exists=(mount / f"{label}.txt").is_file(),
                             remnants=sorted(str(p.relative_to(site)) for p in site.rglob(".rusterpret-copy-*")))
                record(label=f"P35-{label}-error",error=str(error),**state)
                errors.append(label)
        assert not errors, errors
    finally:
        with log.open("ab") as out:
            done = sp.run(["hdiutil","detach",device],stdout=out,stderr=out,timeout=60)
        record(label="image-detach",exit=done.returncode,device=device,
               mount_released=(mount.stat().st_dev == site.stat().st_dev))
        assert done.returncode == 0 and mount.stat().st_dev == site.stat().st_dev
    return True

if mode == "volume":
    sys.exit(0 if volume() else 77)
{"update":update,"standard":standard}[mode]()
