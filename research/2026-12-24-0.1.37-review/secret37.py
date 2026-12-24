import json, os, signal, stat, subprocess, sys, threading, time, urllib.request, urllib.error
from pathlib import Path

TOKEN = "SECRET-TOKEN-4242"
CONFIG = f'[registries.mine]\nindex = "sparse+https://example.invalid/index/"\ntoken = "{TOKEN}"\n'


class Secret:
    def __init__(self, root, work, port, binary):
        self.root, self.work, self.port, self.binary = Path(root), Path(work).resolve(), port, binary

    def lay(self, base):
        site = base / "site"
        texts = {"Cargo.toml": '[package]\nname = "sec"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nb = { path = "b" }\n',
                 "index.rs": "pub fn run() -> i32 {\n    b::f()\n}\n", "rust-toolchain.toml": (self.root / "rust-toolchain.toml").read_text(),
                 "b/Cargo.toml": '[package]\nname = "b"\nversion = "0.1.0"\nedition = "2024"\n', "b/src/lib.rs": "pub fn f() -> i32 {\n    3\n}\n",
                 ".cargo/config.toml": CONFIG}
        for name, text in texts.items():
            (site / name).parent.mkdir(parents=True, exist_ok=True)
            (site / name).write_text(text)
        (base / "home").mkdir()
        return site

    def start(self, base, site, cache, api):
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        env.update(CARGO_HOME=str(base / "home"), RUSTERPRET_CACHE=str(cache), RUSTERPRET_TOKEN="t")
        log = base / f"server-{time.time_ns()}.txt"
        out = open(log, "w")
        server = subprocess.Popen([self.binary, "serve", ".", "--port", str(self.port), *(["--api"] if api else [])], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
        while "\nhttp://" not in log.read_text():
            if server.poll() is not None:
                raise SystemExit(log.read_text())
            time.sleep(0.02)
        return server, log

    def get(self, path, results):
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{self.port}{path}", timeout=120) as reply:
                results.append((reply.status, reply.read().decode()))
        except Exception as error:
            results.append(("error", str(error)[:120]))

    def api(self, operation, given):
        request = urllib.request.Request(f"http://127.0.0.1:{self.port}/.rusterpret/api/{operation}", data=json.dumps(given).encode(), headers={"Authorization": "Bearer t", "Content-Type": "application/json"})
        try:
            with urllib.request.urlopen(request, timeout=60) as reply:
                return reply.status, reply.read().decode()
        except urllib.error.HTTPError as error:
            return error.code, error.read().decode()

    @staticmethod
    def holding(cache):
        found = []
        for path in Path(cache).rglob("*"):
            try:
                if path.is_file() and not path.is_symlink() and TOKEN.encode() in path.read_bytes():
                    found.append(path)
            except OSError:
                pass
        return found

    def snapshot(self, cache, patience=60):
        deadline = time.time() + patience
        while time.time() < deadline:
            for path in Path(cache).rglob("snapshot.toml"):
                return path
            time.sleep(0.003)
        return None

    def stop(self, server, how):
        try:
            os.killpg(server.pid, how)
        except ProcessLookupError:
            pass
        server.wait(30)

    def run(self):
        base = self.work / "kill"
        site = self.lay(base)
        cache = base / "cache"
        server, log = self.start(base, site, cache, False)
        results = []
        self.get("/", results)
        with open(site / "Cargo.toml", "a") as file:
            file.write("\n")
        threading.Thread(target=self.get, args=("/", results), daemon=True).start()
        found = self.snapshot(cache)
        mode = oct(stat.S_IMODE(found.stat().st_mode)) if found else None
        self.stop(server, signal.SIGKILL)
        left = self.holding(cache)
        print(f"kill -9 during the preparation: snapshot seen {found is not None}, mode {mode}; files with the token afterwards: {[str(p.relative_to(cache)) for p in left]}")
        server, log = self.start(base, site, cache, False)
        results = []
        self.get("/", results)
        self.stop(server, signal.SIGTERM)
        left = self.holding(cache)
        print(f"next start, one GET {results[0][0]}, normal stop: files with the token: {[str(p.relative_to(cache)) for p in left]}")
        leftcalls = [str(p.relative_to(cache)) for p in cache.rglob("calls/*")]
        print(f"   folders under calls left: {leftcalls}")

        base = self.work / "api"
        site = self.lay(base)
        cache = site / ".c"
        server, log = self.start(base, site, cache, True)
        results = []
        self.api("run", {"page": "/"})
        with open(site / "Cargo.toml", "a") as file:
            file.write("\n")
        threading.Thread(target=self.api, args=("run", {"page": "/"}), daemon=True).start()
        found = self.snapshot(cache)
        reads = []
        if found:
            relative = str(found.relative_to(site))
            reads.append(("read", self.api("read", {"file": relative})))
            reads.append(("read folder", self.api("read", {"file": str(found.parent.relative_to(site))})))
            reads.append(("pages", self.api("pages", {})))
        time.sleep(3)
        self.stop(server, signal.SIGTERM)
        for label, (status, body) in reads:
            print(f"--api, cache in the served folder as .c, {label}: {status} {'TOKEN SHOWN' if TOKEN in body else 'no token'} {body[:200]}")
        print("   files with the token after the stop:", [str(p.relative_to(cache)) for p in self.holding(cache)])


if __name__ == "__main__":
    Secret(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]).run()
