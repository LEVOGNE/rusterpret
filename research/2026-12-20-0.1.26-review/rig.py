import json
import os
import shutil
import subprocess
import time
import urllib.error
import urllib.request
from pathlib import Path


class Rig:
    TOKEN = "review-token"
    SECRET = "geheim-4711"
    DROPPED = ("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS", "GITHUB", "AZ5", "SECRET")

    def __init__(self, work, binary, port, api=True, cache=None, extra=None, options=None):
        self.work = Path(work).resolve()
        self.binary = str(Path(binary).resolve())
        self.port = int(port)
        self.api = api
        self.home = self.work / "home"
        self.site = self.work / "site"
        self.cache = Path(cache).resolve() if cache else self.work / "cache"
        self.extra = extra or {}
        self.options = options or []
        self.server = None
        self.log = self.work / "server.txt"

    def fresh(self):
        for folder in (self.home, self.site):
            if folder.exists():
                shutil.rmtree(folder)
        self.home.mkdir(parents=True)
        self.site.mkdir(parents=True)
        (self.home / "config.toml").write_text(
            f'[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "{self.home}/vendor"\n'
        )
        (self.home / "vendor").mkdir()
        return self

    def crate(self, name, files, dependencies="", edition="2021", manifest=""):
        folder = self.home / "vendor" / f"{name}-0.1.0"
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "Cargo.toml").write_text(
            f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "{edition}"\n{manifest}\n[dependencies]\n{dependencies}'
        )
        (folder / ".cargo-checksum.json").write_text('{"files":{}}')
        for path, content in files.items():
            target = folder / path
            target.parent.mkdir(parents=True, exist_ok=True)
            if isinstance(content, bytes):
                target.write_bytes(content)
            else:
                target.write_text(content)
        return folder

    def page(self, source, crates, graph=None, extra=""):
        graph = graph or {}
        listed = "".join(f'{name} = "=0.1.0"\n' for name in crates)
        (self.site / "Cargo.toml").write_text(
            f'[package]\nname = "page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n{extra}\n[dependencies]\n{listed}'
        )
        every = sorted(set(crates) | set(graph) | {inner for inners in graph.values() for inner in inners})
        lock = ["version = 4", ""]
        for name in sorted(every + ["page"]):
            lock += ["[[package]]", f'name = "{name}"', 'version = "0.1.0"']
            inner = sorted(crates) if name == "page" else sorted(graph.get(name, []))
            if name != "page":
                lock.append('source = "registry+https://github.com/rust-lang/crates.io-index"')
            if inner:
                lock += ["dependencies = ["] + [f' "{entry}",' for entry in inner] + ["]"]
            lock.append("")
        (self.site / "Cargo.lock").write_text("\n".join(lock))
        (self.site / "index.rs").write_text(source)

    def environment(self):
        kept = {name: os.environ[name] for name in ("PATH", "HOME", "LANG", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN") if name in os.environ}
        kept["TMPDIR"] = str(self.work / "tmp")
        (self.work / "tmp").mkdir(parents=True, exist_ok=True)
        kept.update(
            {
                "CARGO_HOME": str(self.home),
                "SECRET_PROBE": self.SECRET,
                "RUSTERPRET_CACHE": str(self.cache),
                "RUSTERPRET_TOKEN": self.TOKEN,
            }
        )
        kept.update(self.extra)
        return kept

    def start(self, served="."):
        options = (["--api"] if self.api else []) + self.options
        self.began = time.time()
        with open(self.log, "w") as output:
            self.server = subprocess.Popen(
                [self.binary, "serve", served, "--port", str(self.port), *options],
                cwd=self.site,
                stdout=output,
                stderr=subprocess.STDOUT,
                env=self.environment(),
                start_new_session=True,
            )
        deadline = time.time() + 900
        while "\nhttp://" not in "\n" + self.log.read_text() and self.server.poll() is None and time.time() < deadline:
            time.sleep(0.1)
        return self.server.pid

    def posted(self, operation, arguments, timeout=300):
        request = urllib.request.Request(
            f"http://127.0.0.1:{self.port}/.rusterpret/api/{operation}",
            data=json.dumps(arguments).encode(),
            headers={"Authorization": f"Bearer {self.TOKEN}", "Content-Type": "application/json"},
        )
        return self.sent(request, timeout)

    def mcp(self, tool, arguments, timeout=300):
        request = urllib.request.Request(
            f"http://127.0.0.1:{self.port}/.rusterpret/mcp",
            data=json.dumps(
                {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": tool, "arguments": arguments}}
            ).encode(),
            headers={"Authorization": f"Bearer {self.TOKEN}", "Content-Type": "application/json"},
        )
        return self.sent(request, timeout)

    def got(self, address, timeout=300):
        return self.sent(urllib.request.Request(f"http://127.0.0.1:{self.port}{address}"), timeout)

    def sent(self, request, timeout):
        try:
            with urllib.request.urlopen(request, timeout=timeout) as reply:
                return reply.status, reply.read().decode("utf-8", "replace")
        except urllib.error.HTTPError as error:
            return error.code, error.read().decode("utf-8", "replace")
        except Exception as error:
            return 0, f"NO ANSWER: {error!r}"

    def run(self, x, page="/"):
        if self.api:
            return self.posted("run", {"page": page, "arguments": {"x": x}})
        return self.got(f"{page}?x={x}")

    def children(self):
        listed = subprocess.run(
            ["ps", "-eo", "pid,pgid,args"], capture_output=True, text=True
        ).stdout.splitlines()
        return [line for line in listed if line.split()[1:2] == [str(self.server.pid)]]

    def stop(self):
        if self.server is None:
            return ""
        pid = self.server.pid
        self.server.terminate()
        try:
            self.server.wait(30)
        except subprocess.TimeoutExpired:
            self.server.kill()
            self.server.wait()
        time.sleep(0.3)
        left = self.children()
        for line in left:
            try:
                os.kill(int(line.split()[0]), 9)
            except ProcessLookupError:
                pass
        listening = subprocess.run(["ss", "-ltn"], capture_output=True, text=True).stdout
        bound = [line for line in listening.splitlines() if f":{self.port} " in line]
        self.server = None
        return f"stopped {pid}; left in group: {len(left)}; port bound: {len(bound)}"

    def needles(self):
        toolchain = subprocess.run(
            ["rustc", "--print", "sysroot"], capture_output=True, text=True, cwd=Path(__file__).parent
        ).stdout.strip()
        return {
            "secret": self.SECRET,
            "token": self.TOKEN,
            "home": str(self.home),
            "work": str(self.work),
            "cache": str(self.cache),
            "tmp": "/srv/az5-runner",
            "toolchain": toolchain or "rustup/toolchains",
            "host": "towerserver",
        }

    def searched(self, texts):
        found = []
        for label, needle in self.needles().items():
            spellings = {
                "plain": needle,
                "hex": needle.encode().hex(),
                "reversed": needle[::-1],
                "escaped": json.dumps(needle)[1:-1],
            }
            for where, text in texts.items():
                for spelling, wanted in spellings.items():
                    if wanted in text or wanted in text.replace("\\\\", "\\"):
                        found.append(f"FOUND\t{label}\t{spelling}\t{where}")
        return sorted(set(found))
