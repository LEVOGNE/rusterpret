import base64
import http.client
import json
import os
import shutil
import socket
import subprocess
import threading
import time
import urllib.parse
from pathlib import Path


class Paths:
    BASE = Path(os.environ["TMPDIR"]) / "apiwrite-036"
    CHECKOUT = Path(os.environ["TMPDIR"]) / "wt-probe"
    BINARY = BASE / "keep/rusterpret"
    CRATES = BASE / "keep/crates"
    CACHE = BASE / "cache"
    WORK = BASE / "work"
    OUT = BASE / "out"
    TOOLCHAIN = "nightly-2026-11-14"
    TOKEN = "probe-token-0123456789abcdef0123456789abcdef"


class Project:
    PLAIN = (
        '[package]\nname = "race-page"\nversion = "0.1.0"\nedition = "2024"\n\n'
        '[lib]\npath = "index.rs"\n\n[dependencies]\nrusterpret-test-optional = "=0.1.0"\n'
    )
    PAGE = "pub fn run() -> i32 {\n    rusterpret_test_optional::value()\n}\n"
    FEATURED = PLAIN.replace(
        'rusterpret-test-optional = "=0.1.0"',
        'rusterpret-test-optional = { version = "=0.1.0", features = ["scribe"] }',
    )
    FSOP = r'''use std::fs::{self, File, OpenOptions};
use std::io::Write;

pub fn run(op: &str, a: &str, b: &str) -> String {
    let done: Result<String, std::io::Error> = match op {
        "write" => fs::write(a, b).map(|_| String::from("written")),
        "create" => File::create(a).and_then(|mut f| f.write_all(b.as_bytes())).map(|_| String::from("created")),
        "append" => OpenOptions::new().append(true).create(true).open(a).and_then(|mut f| f.write_all(b.as_bytes())).map(|_| String::from("appended")),
        "mkdir" => fs::create_dir(a).map(|_| String::from("made")),
        "mkdirs" => fs::create_dir_all(a).map(|_| String::from("made all")),
        "rename" => fs::rename(a, b).map(|_| String::from("renamed")),
        "symlink" => std::os::unix::fs::symlink(a, b).map(|_| String::from("linked")),
        "hardlink" => fs::hard_link(a, b).map(|_| String::from("hard linked")),
        "copy" => fs::copy(a, b).map(|n| format!("copied {n}")),
        "read" => fs::read_to_string(a),
        "remove" => fs::remove_file(a).map(|_| String::from("removed")),
        "rmdir" => fs::remove_dir(a).map(|_| String::from("removed folder")),
        "cdwrite" => std::env::set_current_dir(a).and_then(|_| fs::write(b, "[build]\n")).map(|_| String::from("written after cd")),
        _ => Ok(String::from("unknown op")),
    };
    format!("{done:?}")
}
'''

    def __init__(self, name, manifest=None, lock=True, files=None):
        self.directory = Paths.WORK / name
        if self.directory.exists():
            shutil.rmtree(self.directory)
        self.site = self.directory / "site"
        self.home = self.directory / "cargo-home"
        self.mark = self.directory / "mark"
        self.site.mkdir(parents=True)
        self.home.mkdir()
        (self.home / "config.toml").write_text(
            '[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "%s"\n' % Paths.CRATES
        )
        self.put("Cargo.toml", manifest or self.PLAIN)
        self.put("index.rs", self.PAGE)
        self.put("fsop.rs", self.FSOP)
        for path, content in (files or {}).items():
            self.put(path, content)
        if lock:
            self.locked()

    def put(self, path, content):
        target = self.site / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(content)

    def environment(self):
        kept = {k: v for k, v in os.environ.items() if not (k == "CARGO" or k.startswith("CARGO_") or k.startswith("RUSTERPRET_"))}
        kept.update(CARGO_HOME=str(self.home), HOME=str(self.directory), RUSTERPRET_TEST_MARK=str(self.mark))
        return kept

    def locked(self):
        env = self.environment()
        env["HOME"] = os.environ["HOME"]
        done = subprocess.run(
            ["cargo", "+" + Paths.TOOLCHAIN, "generate-lockfile", "--offline", "--manifest-path", str(self.site / "Cargo.toml")],
            cwd=self.site, env=env, capture_output=True, text=True,
        )
        if done.returncode != 0:
            raise RuntimeError(done.stderr)

    def lock_of(self, manifest):
        scratch = Project(self.directory.name + "-scratch", manifest=manifest)
        text = (scratch.site / "Cargo.lock").read_text()
        shutil.rmtree(scratch.directory)
        return text

    def tree(self):
        lines = []
        for path in sorted(self.site.rglob("*")):
            shown = str(path.relative_to(self.site))
            if path.is_symlink():
                lines.append("%s -> %s" % (shown, os.readlink(path)))
            elif path.is_dir():
                lines.append(shown + "/")
            else:
                lines.append("%s (%d bytes, inode links %d)" % (shown, path.stat().st_size, path.stat().st_nlink))
        return lines

    def marked(self):
        return self.mark.read_text() if self.mark.exists() else None


class Reply:
    def __init__(self, status, headers, body):
        self.status = status
        self.headers = headers
        self.body = body

    def short(self, most=400):
        text = self.body.strip().replace("\n", " | ")
        return "%d %s" % (self.status, text[:most])


class Server:
    def __init__(self, project, port, options=("--api",), settings=None):
        self.project = project
        self.port = port
        self.log = project.directory / "server.log"
        env = project.environment()
        env["RUSTERPRET_CACHE"] = str(Paths.CACHE)
        env["RUSTERPRET_TOKEN"] = Paths.TOKEN
        env.update(settings or {})
        self.handle = open(self.log, "wb")
        self.child = subprocess.Popen(
            [str(Paths.BINARY), "serve", str(project.site), "--port", str(port), *options],
            cwd=project.site, env=env, stdout=self.handle, stderr=subprocess.STDOUT,
        )
        self.pid = self.child.pid

    def ready(self, patience=900):
        end = time.time() + patience
        while time.time() < end:
            if self.child.poll() is not None:
                raise RuntimeError("server ended: " + self.told())
            try:
                socket.create_connection(("127.0.0.1", self.port), timeout=1).close()
                return self
            except OSError:
                time.sleep(0.2)
        raise RuntimeError("server not ready")

    def ask(self, method, path, headers=None, body=None, timeout=900):
        connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=timeout)
        connection.request(method, path, body=body, headers=headers or {})
        answer = connection.getresponse()
        text = answer.read().decode("utf-8", "replace")
        connection.close()
        return Reply(answer.status, dict(answer.getheaders()), text)

    def get(self, path):
        return self.ask("GET", path)

    def page(self, op, a="", b=""):
        query = urllib.parse.urlencode({"op": op, "a": a, "b": b})
        return self.get("/fsop?" + query)

    def api(self, operation, arguments):
        return self.ask(
            "POST", "/.rusterpret/api/" + operation,
            {"Authorization": "Bearer " + Paths.TOKEN, "Content-Type": "application/json"},
            json.dumps(arguments).encode(),
        )

    def mcp(self, tool, arguments, number=2):
        message = {"jsonrpc": "2.0", "id": number, "method": "tools/call", "params": {"name": tool, "arguments": arguments}}
        return self.ask(
            "POST", "/.rusterpret/mcp",
            {"Authorization": "Bearer " + Paths.TOKEN, "Content-Type": "application/json", "Accept": "application/json, text/event-stream"},
            json.dumps(message).encode(),
        )

    def told(self):
        self.handle.flush()
        return self.log.read_text(errors="replace")

    def stop(self):
        if self.child.poll() is None:
            self.child.terminate()
            try:
                self.child.wait(20)
            except subprocess.TimeoutExpired:
                self.child.kill()
                self.child.wait()
        self.handle.close()


class Held:
    def __init__(self, name, stream):
        self.name = name
        self.stream = stream

    def release(self, word="go"):
        try:
            self.stream.sendall((word + "\n").encode())
            self.stream.close()
        except OSError:
            pass


class Gate:
    def __init__(self, port, kept):
        self.kept = kept
        self.listener = socket.socket()
        self.listener.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self.listener.bind(("127.0.0.1", port))
        self.listener.listen(64)
        self.address = "127.0.0.1:%d" % port
        self.seen = []
        self.waiting = []
        self.condition = threading.Condition()
        self.open = True
        threading.Thread(target=self.accepting, daemon=True).start()

    def accepting(self):
        while self.open:
            try:
                stream, _ = self.listener.accept()
            except OSError:
                return
            line = stream.makefile("r").readline().strip()
            held = Held(line, stream)
            with self.condition:
                self.seen.append(line)
                if line.startswith(self.kept):
                    self.waiting.append(held)
                    self.condition.notify_all()
                    continue
            held.release()

    def next(self, patience=600):
        with self.condition:
            end = time.time() + patience
            while not self.waiting:
                left = end - time.time()
                if left <= 0:
                    raise RuntimeError("nothing reached the gate with " + self.kept)
                self.condition.wait(left)
            return self.waiting.pop(0)

    def close(self):
        self.open = False
        try:
            self.listener.shutdown(socket.SHUT_RDWR)
        except OSError:
            pass
        self.listener.close()
        with self.condition:
            for held in self.waiting:
                held.release()


class Record:
    def __init__(self, name):
        Paths.OUT.mkdir(parents=True, exist_ok=True)
        self.path = Paths.OUT / (name + ".txt")
        self.lines = []

    def note(self, text):
        print(text, flush=True)
        self.lines.append(text)
        self.path.write_text("\n".join(self.lines) + "\n")
