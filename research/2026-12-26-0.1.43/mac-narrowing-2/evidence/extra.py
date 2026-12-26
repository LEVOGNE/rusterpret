from contextlib import contextmanager
import errno
import json
import os
from pathlib import Path
import re
import secrets
import shutil
import stat
import subprocess
import sys
import urllib.parse

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "repo"))
from measure import Launched, Probe

root = Path(__file__).resolve().parents[1]
head = root / "extra"
head.mkdir()
modes = {mode: head / mode for mode in ("native", "http", "api")}
for mode, site in modes.items():
    site.mkdir()
    if mode != "native":
        shutil.copyfile(root / "evidence/extra-page.rs", site / "compare.rs")
operations = ("read", "metadata", "read_dir", "symlink_metadata", "read_link", "open_write", "fs_write")
base_port = int(os.environ["AZ5_PORT_FIRST"])
binary = root / "install/bin/rusterpret"
chflags = shutil.which("chflags")
payload = b"copy data\x00\xff\n"
acl_re = re.compile(r"^\s*\d+:\s+(.+)$")

def external(command, cwd):
    result = subprocess.run(command, cwd=cwd, capture_output=True, text=True)
    return dict(exit=result.returncode, stdout=result.stdout, stderr=result.stderr)

def only_acl(output):
    return [match[1] for line in output.splitlines() if (match := acl_re.match(line))]

def attributes(folder, name):
    file = folder / name
    try:
        info = file.stat()
    except FileNotFoundError:
        return {"exists": False}
    acl = external(["/bin/ls", "-lde", name], folder)
    xattrs = external(["/usr/bin/xattr", name], folder)
    values = {}
    if xattrs["exit"] == 0:
        for key in xattrs["stdout"].splitlines():
            values[key] = external(["/usr/bin/xattr", "-px", key, name], folder)
    return dict(exists=True, flags=info.st_flags, hidden=bool(info.st_flags & stat.UF_HIDDEN),
                mode=oct(info.st_mode & 0o7777), data_hex=file.read_bytes().hex(),
                acl=only_acl(acl["stdout"]), acl_exit=acl["exit"], acl_stderr=acl["stderr"],
                xattrs=values, xattr_listing=xattrs)

def interposed(folder, first, count, leaf):
    next_names = [first] + [f"{first}-{i:02}" for i in range(1, count)] + [leaf]
    for name, next_name in zip(next_names, next_names[1:]):
        (folder / name).symlink_to(next_name)
    return {name: os.readlink(folder / name) for name in next_names[:-1]}

def chain_fixture(site, case, length):
    folder = site / case
    folder.mkdir()
    target = folder / "target"
    target.mkdir()
    outer = interposed(folder, "kette", length, "target")
    if case.startswith("double-"):
        inner = interposed(target, "innen", 17, "leaf")
        target = target / "leaf"
        target.mkdir()
    else:
        inner = {}
    file = target / "datei.txt"
    file.write_bytes(b"fixture\n")
    return file, {"outer": outer, "inner": inner}

@contextmanager
def serve(mode, port):
    if mode == "native":
        yield None
        return
    command = [str(binary), "serve", str(modes[mode]), "--port", str(port)]
    if mode == "api":
        command.append("--api")
    environment = dict(os.environ, RUSTERPRET_CACHE=str(root / "extra-cache"),
                       RUSTERPRET_TOKEN=secrets.token_urlsafe(24))
    server = Launched(binary, command, environment, port)
    try:
        while f"http://127.0.0.1:{port}" not in server.line():
            pass
        server.drain()
        yield Probe(port)
    finally:
        if server.process.poll() is None:
            server.process.kill()
        server.process.wait()
        server.ended()

def request(mode, probe, op, case):
    if mode == "native":
        result = external([str(root / "extra-native"), op, case], modes[mode])
        return dict(body=result["stdout"].removesuffix("\n"), **result)
    path = "/compare?" + urllib.parse.urlencode({"op": op, "id": case})
    answer = probe.ask(path)
    return dict(path=path, status=answer.status, body=answer.body,
                prepared=answer.prepared, version_header=answer.version, ms=answer.taken)

def prepare_copy(folder, variant):
    if variant == "hidden":
        cmd = [chflags, "hidden", "source.bin"] if chflags else None
    elif variant == "acl":
        cmd = ["/bin/chmod", "+a", "everyone allow read", "source.bin"]
    else:
        cmd = ["/usr/bin/xattr", "-wx", "com.apple.ResourceFork", "525352432d50524f424500ff", "source.bin"]
    prepared = external(cmd, folder) if cmd else dict(exit=127, stderr="chflags unavailable")
    before = attributes(folder, "source.bin")
    present = {"hidden": bool(before["hidden"]), "acl": bool(before["acl"]),
               "resource": "com.apple.ResourceFork" in before["xattrs"]}[variant]
    return prepared, before, prepared["exit"] == 0 and present

outpath = root / "evidence/extra-results.jsonl"
with outpath.open("w", buffering=1) as out:
    def emit(**row):
        print(json.dumps(row).replace(str(root), "<work>"), file=out)
    for mode, port in zip(modes, (0, base_port + 3, base_port + 4)):
        site = modes[mode]
        with serve(mode, port) as probe:
            cases = [("double", 16)] if mode == "api" else [("32", 32), ("33", 33), ("40", 40), ("double", 16)]
            for label, length in cases:
                for op in operations:
                    case = f"{label}-{op}"
                    file, layout = chain_fixture(site, case, length)
                    before = file.read_bytes().hex()
                    result = request(mode, probe, op, case)
                    emit(block="B15", mode=mode, chain="16+17" if label == "double" else label,
                         op=op, case=case, layout=layout, target_before_hex=before,
                         target_after_hex=file.read_bytes().hex(), result=result)
            if mode != "api":
                for variant in ("hidden", "acl", "resource"):
                    case = f"copy-{variant}"
                    folder = site / case
                    folder.mkdir()
                    (folder / "source.bin").write_bytes(payload)
                    prepared, source_before, available = prepare_copy(folder, variant)
                    destination_before = attributes(folder, "copy.bin")
                    result = request(mode, probe, "copy", case) if available else None
                    emit(block="B11", mode=mode, variant=variant, setup=prepared, available=available,
                         source_before=source_before, source_after=attributes(folder, "source.bin"),
                         destination_before=destination_before, destination_after=attributes(folder, "copy.bin"),
                         result=result)
