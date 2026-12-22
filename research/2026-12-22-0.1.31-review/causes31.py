import json
import os
import re
import signal
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from any30 import Any


class Causes:
    PAGE = "pub fn run(x: i32) -> i32 {\n    rusterpret_test_faulty::each(&[x], |one| one + 1) + mylib::next(x)\n}\n"
    LIBRARY = "pub fn next(start: i32) -> i32 {\n    start + 1\n}\n"

    def __init__(self, root, work, port, binaries):
        self.root, self.work, self.port, self.binaries = Path(root), Path(work).resolve(), port, binaries

    def cases(self):
        def write(project, name, text, mode="w"):
            path = project.site / name
            path.parent.mkdir(parents=True, exist_ok=True)
            with open(path, mode) as file:
                file.write(text)

        def vendor(project):
            return project.home / "vendor/rusterpret-test-faulty-0.1.0/src/lib.rs"

        cases = {
            "fine": lambda p: None,
            "env in config": lambda p: write(p, ".cargo/config.toml", '[env]\nNOTE = "1"\n'),
            "patch": lambda p: write(p, "Cargo.toml", '\n[patch.crates-io]\nrusterpret-test-faulty = { path = "mylib" }\n', "a"),
            "paths": lambda p: write(p, ".cargo/config.toml", 'paths = ["mylib"]\n'),
            "include": lambda p: (write(p, ".cargo/config.toml", 'include = ["more.toml"]\n'), write(p, ".cargo/more.toml", "")),
            "wrapper": lambda p: write(p, ".cargo/config.toml", '[build]\nrustc-wrapper = "/usr/bin/env"\n'),
            "linker": lambda p: write(p, ".cargo/config.toml", '[target.x86_64-unknown-linux-gnu]\nlinker = "/usr/bin/cc"\n'),
            "rustflags refused": lambda p: write(p, ".cargo/config.toml", '[build]\nrustflags = ["-Ctarget-cpu=native"]\n'),
            "rustflags cfg with a path": lambda p: write(p, ".cargo/config.toml", f'[build]\nrustflags = ["--cfg", "guess=\\"{p.home}\\"", "--cfg", "other=\\"{p.work}/cache\\""]\n'),
            "profile": lambda p: write(p, "Cargo.toml", '\n[profile.dev]\npanic = "abort"\nlto = true\n', "a"),
            "workspace above": lambda p: (p.work / "Cargo.toml").write_text('[workspace]\nmembers = ["site"]\n'),
            "workspace with a member": lambda p: (write(p, "Cargo.toml", '\n[workspace]\nmembers = ["member"]\ndefault-members = ["member"]\n', "a"), write(p, "member/Cargo.toml", '[package]\nname = "member"\nversion = "0.1.0"\nedition = "2024"\n'), write(p, "member/src/lib.rs", "pub fn m() {}\n")),
            "stale lock": lambda p: write(p, "Cargo.toml", 'rusterpret-test-inner = "=0.1.0"\n', "a"),
            "manifest syntax": lambda p: write(p, "Cargo.toml", "\n[broken\n", "a"),
            "unresolvable dependency": lambda p: (write(p, "Cargo.toml", 'nothing-like-this-crate = "=9.9.9"\n', "a"), (p.site / "Cargo.lock").unlink()),
            "no lock": lambda p: (p.site / "Cargo.lock").unlink(),
            "crate with a syntax error": lambda p: vendor(p).write_text(vendor(p).read_text() + "\npub fn broken( {\n"),
            "crate with a type error": lambda p: vendor(p).write_text(vendor(p).read_text() + '\npub fn typed() -> i32 {\n    "text"\n}\n'),
            "crate with a warning": lambda p: vendor(p).write_text(vendor(p).read_text() + "\npub fn warned() -> i32 {\n    let unused = 1;\n    2\n}\n"),
            "crate with feature": lambda p: vendor(p).write_text("#![feature(never_type)]\n" + vendor(p).read_text()),
            "crate with build script": lambda p: (vendor(p).parent.parent / "build.rs").write_text("fn main() {}\n"),
            "local library with a type error": lambda p: write(p, "mylib/src/lib.rs", 'pub fn next(start: i32) -> i32 {\n    "text"\n}\n'),
            "local library with a warning": lambda p: write(p, "mylib/src/lib.rs", "pub fn next(start: i32) -> i32 {\n    let unused = 1;\n    start + 1\n}\n"),
            "local library missing file": lambda p: (p.site / "mylib/src/lib.rs").unlink(),
            "local library with a build script": lambda p: write(p, "mylib/build.rs", "fn main() {}\n"),
            "local library with include of a missing file": lambda p: write(p, "mylib/src/lib.rs", 'pub fn next(start: i32) -> i32 {\n    include_str!("nothing.txt").len() as i32 + start\n}\n'),
            "local library with a module outside": lambda p: write(p, "mylib/src/lib.rs", f'#[path = "{p.home}/config.toml"]\nmod outside;\npub fn next(start: i32) -> i32 {{\n    start\n}}\n'),
            "page with a type error at the crate": lambda p: write(p, "index.rs", "pub fn run(x: i32) -> i32 {\n    rusterpret_test_faulty::each(x, 2) + mylib::next(x, 3)\n}\n"),
            "page with a panic in the crate": lambda p: write(p, "index.rs", "pub fn run(x: i32) -> i32 {\n    rusterpret_test_faulty::third(&[x]) + mylib::next(x)\n}\n"),
            "git dependency": lambda p: write(p, "Cargo.toml", 'gitdep = { git = "file:///nothing/there" }\n', "a"),
            "package build script": lambda p: write(p, "build.rs", "fn main() {}\n"),
            "proc macro library": lambda p: write(p, "mylib/Cargo.toml", "\n[lib]\nproc-macro = true\n", "a"),
            "manifest link": lambda p: (os.rename(p.site / "Cargo.toml", p.work / "real.toml"), os.symlink(p.work / "real.toml", p.site / "Cargo.toml")),
            "library link outside": lambda p: (os.rename(p.site / "mylib", p.work / "mylib-out"), os.symlink(p.work / "mylib-out", p.site / "mylib")),
            "cache below a workspace": lambda p: (p.work / "ws").mkdir(),
            "cargo limit": lambda p: None,
            "cold start cache not writable": lambda p: None,
            "cold start cargo hangs": lambda p: None,
            "cargo home inside the served folder": lambda p: write(p, "index.rs", "pub fn run(x: i32) -> i32 {\n    rusterpret_test_faulty::each(x, 2) + rusterpret_test_faulty::third(&[x])\n}\n"),
            "cargo home inside, panic": lambda p: write(p, "index.rs", "pub fn run(x: i32) -> i32 {\n    rusterpret_test_faulty::third(&[x])\n}\n"),
        }
        return cases

    def call(self, target, data=None):
        request = urllib.request.Request(f"http://127.0.0.1:{self.port}{target}", data=json.dumps(data).encode() if data is not None else None, headers={"Authorization": "Bearer t", "Content-Type": "application/json"})
        try:
            with urllib.request.urlopen(request, timeout=240) as reply:
                return reply.status, reply.read().decode()
        except urllib.error.HTTPError as error:
            return error.code, error.read().decode()
        except Exception as error:
            return 0, str(error)

    def one(self, name, change, tag, binary, api):
        slug = re.sub(r"[^a-z]+", "-", name)
        project = Any(self.root, self.work / f"{slug}-{tag}-{'api' if api else 'plain'}")
        project.lay()
        (project.site / "index.rs").write_text(self.PAGE)
        (project.site / "mylib/src/lib.rs").write_text(self.LIBRARY)
        change(project)
        environment = project.environment()
        environment["RUSTERPRET_CACHE"] = str(self.work / f"cache-{tag}")
        options = ["--api"] if api else []
        if name == "cache below a workspace":
            (project.work / "ws/Cargo.toml").write_text('[workspace]\nmembers = ["nothing"]\n')
            environment["RUSTERPRET_CACHE"] = str(project.work / "ws/cache")
        if name == "cargo limit":
            options += ["--cargo-limit", "1"]
            os.mkfifo(project.home / "vendor/rusterpret-test-faulty-0.1.0/src/pipe")
            source = project.home / "vendor/rusterpret-test-faulty-0.1.0/src/lib.rs"
            source.write_text(source.read_text() + '\npub const PIPED: &str = include_str!("pipe");\n')
        if name == "cold start cache not writable":
            closed = project.work / "closed"
            closed.mkdir()
            os.chmod(closed, 0o555)
            environment["RUSTERPRET_CACHE"] = str(closed / "cache")
        if name == "cold start cargo hangs":
            fake = project.work / "fake"
            fake.mkdir()
            (fake / "cargo").write_text("#!/bin/sh\nsleep 40\n")
            os.chmod(fake / "cargo", 0o755)
            environment["PATH"] = f"{fake}:{environment['PATH']}"
            environment["RUSTERPRET_CACHE"] = str(project.work / "fresh-cache")
            options += ["--cargo-limit", "2"]
        if name.startswith("cargo home inside"):
            inner = project.site / "kept-home"
            os.rename(project.home, inner)
            (inner / "config.toml").write_text(f'[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "{inner / "vendor"}"\n')
            environment["CARGO_HOME"] = str(inner)
        log = project.work / "server.txt"
        with open(log, "w") as output:
            server = subprocess.Popen([binary, "serve", ".", "--port", str(self.port), *options], cwd=project.site, stdout=output, stderr=subprocess.STDOUT, env=environment, start_new_session=True)
        found = {}
        try:
            deadline = time.time() + 400
            while "\nhttp://" not in log.read_text():
                if server.poll() is not None or time.time() > deadline or (name.startswith("cold") and time.time() > deadline - 370):
                    if api and server.poll() is None:
                        break
                    return {"start": (0, log.read_text())}, log.read_text(), project
                time.sleep(0.05)
            found["get"] = self.call("/?x=1")
            if api:
                found["run"] = self.call("/.rusterpret/api/run", {"page": "/", "arguments": {"x": 1}})
                found["describe"] = self.call("/.rusterpret/api/describe", {"page": "/"})
                found["about"] = self.call("/.rusterpret/api/about", {})
                found["pages"] = self.call("/.rusterpret/api/pages", {})
                found["evaluate"] = self.call("/.rusterpret/api/evaluate", {"source": self.PAGE, "arguments": {"x": "1"}})
                found["mcp"] = self.call("/.rusterpret/mcp", {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "describe", "arguments": {"page": "/"}}})
        finally:
            try:
                os.killpg(server.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
            try:
                server.wait(30)
            except subprocess.TimeoutExpired:
                os.killpg(server.pid, signal.SIGKILL)
        return found, log.read_text(), project

    def run(self, only):
        (old_tag, old), (new_tag, new) = self.binaries
        hits = 0
        for name, change in self.cases().items():
            if only and name not in only:
                continue
            new_api, _, project = self.one(name, change, new_tag, new, True)
            old_api, _, _ = self.one(name, change, old_tag, old, True)
            new_plain, new_log, plain_new = self.one(name, change, new_tag, new, False)
            old_plain, old_log, plain_old = self.one(name, change, old_tag, old, False)
            blob = json.dumps(new_api)
            real = sorted(set(re.findall(r"/srv/az5-runner[^\s\"'\\`:,)\]]*", blob)))
            shown = lambda text: sorted(set(re.findall(r"<(?:cache|cargo-home|copy|toolchain|outside)>", text)))
            status = new_api.get("get", new_api.get("start"))[0]
            same_status = old_api.get("get", old_api.get("start"))[0]
            norm = lambda value, p: json.dumps(value).replace(str(p.work), "W").replace(new_tag, "V").replace(old_tag, "V")
            plain_same = norm(new_plain, plain_new) == norm(old_plain, plain_old)
            strip = lambda text, p: [re.sub(r" in \d+ ms|Steps=\d+|127\.0\.0\.1:\d+", "", l).replace(str(p.work), "W").replace(str(self.work), "WW").replace(new_tag, "V").replace(old_tag, "V") for l in text.splitlines()]
            log_same = strip(new_log, plain_new) == strip(old_log, plain_old)
            was = sorted(set(re.findall(r"/srv/az5-runner[^\s\"'\\`:,)\]]*", json.dumps(old_api))))
            gen = lambda paths, tag: sorted({q.replace(f"-{tag}-api", "-T-api") for q in paths})
            fresh = [q for q in gen(real, new_tag) if q not in gen(was, old_tag)]
            real = fresh
            older = len(gen(was, old_tag))
            hits += bool(real)
            body = new_api.get("get", new_api.get("start"))[1]
            print(f"{name}: api {same_status}->{status}; placeholders {shown(json.dumps(old_api))} -> {shown(blob)}; real paths as in {old_tag}: {older}; new: {('HIT ' + str([r.replace(str(project.work), 'W') for r in real[:5]])) if real else 'none'}; without --api same as {old_tag}: answers {plain_same}, output {log_same}")
            print(f"    {body[:330]!r}".replace(str(project.work), "REAL"))
            if real:
                for key, (code, text) in new_api.items():
                    for match in re.finditer(r"/srv/az5-runner", text):
                        print(f"    in {key}: ...{text[max(0, match.start() - 110):match.start() + 90]!r}".replace(str(project.work), "REAL"))
                        break
            with open(self.work / f"{re.sub(r'[^a-z]+', '-', name)}.json", "w") as kept:
                json.dump({"new_api": new_api, "old_api": old_api}, kept, indent=1)
        print(f"\ncases with a real path behind --api: {hits}")


if __name__ == "__main__":
    root, work, port, old, new = sys.argv[1:6]
    Causes(root, work, int(port), [old.split("=", 1), new.split("=", 1)]).run(sys.argv[6:])
