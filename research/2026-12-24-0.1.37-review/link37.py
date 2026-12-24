import os, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path


class Link:
    def __init__(self, root, work, port):
        self.root, self.work, self.port = Path(root), Path(work).resolve(), port

    def lay(self, base, where, how):
        site = base / "site"
        files = {
            "Cargo.toml": '[package]\nname = "linked"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nb = { path = "b" }\n',
            "index.rs": "pub fn run() -> i32 {\n    b::f()\n}\n",
            "rust-toolchain.toml": (self.root / "rust-toolchain.toml").read_text(),
            "b/Cargo.toml": '[package]\nname = "b"\nversion = "0.1.0"\nedition = "2024"\n',
            "b/build.rs": "fn main() {}\n",
            "b/src/lib.rs": "pub fn f() -> i32 {\n    7\n}\n",
        }
        for name, text in files.items():
            (site / name).parent.mkdir(parents=True, exist_ok=True)
            (site / name).write_text(text)
        marker = base / "linker-ran.txt"
        script = base / "tools/my-linker"
        script.parent.mkdir(parents=True, exist_ok=True)
        script.write_text(f'#!/bin/sh\necho "$@" > "{marker}"\nexit 1\n')
        script.chmod(0o755)
        home = base / "home"
        home.mkdir()
        setting = f'[target.x86_64-unknown-linux-gnu]\nlinker = "{script if how == "absolute" else "my-linker"}"\n'
        target = {"project": site / ".cargo/config.toml", "home": home / "config.toml"}[where]
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(setting)
        return site, home, marker, script.parent

    def serve(self, binary, base, site, home, api, path):
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        env.update(CARGO_HOME=str(home), RUSTERPRET_CACHE=str(base / "cache"), RUSTERPRET_TOKEN="t")
        if path:
            env["PATH"] = f"{path}:{env['PATH']}"
        log = base / "server.txt"
        with open(log, "w") as out:
            server = subprocess.Popen([binary, "serve", ".", "--port", str(self.port), *(["--api"] if api else [])], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
        try:
            deadline = time.time() + 300
            while "\nhttp://" not in log.read_text():
                if server.poll() is not None or time.time() > deadline:
                    return "no start: " + log.read_text()[-300:]
                time.sleep(0.05)
            try:
                with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/", timeout=300) as reply:
                    return f"200 {reply.read().decode()[:200]}"
            except urllib.error.HTTPError as error:
                return f"{error.code} " + " ".join(error.read().decode().split())[:400]
        finally:
            try:
                os.killpg(server.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
            server.wait(30)

    def native(self, site, home, path):
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        env.update(CARGO_HOME=str(home), CARGO_TARGET_DIR=str(site.parent / "native"))
        if path:
            env["PATH"] = f"{path}:{env['PATH']}"
        done = subprocess.run(["cargo", "check", "--offline", "-q"], cwd=site, env=env, capture_output=True, text=True)
        return done.returncode

    def run(self, binaries):
        count = 0
        for where in ("project", "home"):
            for how in ("absolute", "on PATH"):
                for name, binary in binaries:
                    for api in (False, True):
                        count += 1
                        base = self.work / f"l{count}"
                        site, home, marker, tools = self.lay(base, where, how)
                        got = self.serve(binary, base, site, home, api, tools if how == "on PATH" else None)
                        ran = marker.exists()
                        print(f"{where:7} {how:8} {name:5} {'--api' if api else 'plain'}: LINKER OF THE PROJECT RAN={ran} | {got.replace(str(base), 'B')[:330]}")
        base = self.work / "native"
        site, home, marker, tools = self.lay(base, "project", "absolute")
        print("native cargo check runs the linker:", self.native(site, home, None), marker.exists())


if __name__ == "__main__":
    Link(sys.argv[1], sys.argv[2], int(sys.argv[3])).run([(pair.split("=")[0], pair.split("=")[1]) for pair in sys.argv[4:]])
