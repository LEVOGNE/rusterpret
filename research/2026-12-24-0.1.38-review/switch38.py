import json, os, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path

LIB = '''use std::hint::black_box;
use std::ops::Add;

pub fn plain(a: u8, b: u8) -> u8 {
    a + b
}

pub fn generic<T: Add<Output = T>>(a: T, b: T) -> T {
    a + b
}

pub fn sum_inside(v: &[u8]) -> u8 {
    v.iter().sum()
}

pub fn shared() -> u8 {
    black_box([200u8, 100]).iter().copied().sum::<u8>() + generic(black_box(1u8), 2)
}
'''
FORMS = ["l::plain(a, b)", "a + b", "l::sum_inside(&[a, b])", "[a, b].iter().copied().sum::<u8>()", "l::generic(a, b)"]
HEAD = '[package]\nname = "page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nl = { path = "l" }\n'
OFF = '\n[profile.dev.package.l]\noverflow-checks = false\n'
PAGES = 22


class Switch:
    def __init__(self, root, work, ports, binary):
        self.root, self.work, self.ports, self.binary = Path(root), Path(work).resolve(), ports, binary

    def lay(self, base, manifest):
        site = base / "site"
        files = {"Cargo.toml": manifest, "rust-toolchain.toml": (self.root / "rust-toolchain.toml").read_text(),
                 "l/Cargo.toml": '[package]\nname = "l"\nversion = "0.1.0"\nedition = "2024"\n', "l/src/lib.rs": LIB}
        for n in range(PAGES):
            name = "index.rs" if n == 0 else f"p{n}.rs"
            files[name] = f"use std::hint::black_box;\n\npub fn run() -> String {{\n    let (a, b) = (black_box(200u8), black_box({100 + n}u8));\n    format!(\"{{}}\", {FORMS[n % len(FORMS)]})\n}}\n"
        for name, text in files.items():
            (site / name).parent.mkdir(parents=True, exist_ok=True)
            (site / name).write_text(text)
        (base / "home").mkdir(exist_ok=True)
        return site

    def start(self, base, site, cache, port, api=False, tag="s"):
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        env.update(CARGO_HOME=str(base / "home"), RUSTERPRET_CACHE=str(cache), RUSTERPRET_TOKEN="t")
        log = base / f"server-{tag}.txt"
        with open(log, "w") as out:
            server = subprocess.Popen([self.binary, "serve", ".", "--port", str(port), *(["--api"] if api else [])], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
        while "\nhttp://" not in log.read_text():
            if server.poll() is not None:
                raise SystemExit(log.read_text())
            time.sleep(0.05)
        return server

    @staticmethod
    def stop(server):
        try:
            os.killpg(server.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        server.wait(30)

    def all(self, port):
        got = []
        for n in range(PAGES):
            path = "/" if n == 0 else f"/p{n}"
            try:
                with urllib.request.urlopen(f"http://127.0.0.1:{port}{path}", timeout=300) as reply:
                    got.append(reply.read().decode().strip())
            except urllib.error.HTTPError as error:
                body = " ".join(error.read().decode().split())
                got.append("panic" if error.code == 500 and "panicked" in body else f"{error.code}: {body[:120]}")
        return got

    def api(self, port, operation, given):
        request = urllib.request.Request(f"http://127.0.0.1:{port}/.rusterpret/api/{operation}", data=json.dumps(given).encode(), headers={"Authorization": "Bearer t", "Content-Type": "application/json"})
        try:
            with urllib.request.urlopen(request, timeout=300) as reply:
                return reply.read().decode()
        except urllib.error.HTTPError as error:
            return f"{error.code} " + error.read().decode()

    @staticmethod
    def folders(cache, name):
        return sorted(str(p.relative_to(cache)) for p in Path(cache).rglob(name) if p.is_dir())

    def run(self):
        base = self.work / "run"
        site = self.lay(base, HEAD)
        cache = base / "cache"
        s = self.start(base, site, cache, self.ports[0])
        r1 = self.all(self.ports[0])
        (site / "Cargo.toml").write_text(HEAD + OFF)
        r2 = self.all(self.ports[0])
        mid_inc, mid_shared = self.folders(cache, "incremental"), self.folders(cache, "shared")
        (site / "Cargo.toml").write_text(HEAD)
        r3 = self.all(self.ports[0])
        (site / "Cargo.toml").write_text(HEAD + OFF)
        r4 = self.all(self.ports[0])
        t = self.start(base, site, cache, self.ports[1], tag="second")
        r5 = self.all(self.ports[1])
        r6 = self.all(self.ports[0])
        self.stop(t)
        self.stop(s)
        print("uniform:   ", " ".join(r1))
        print("differing: ", " ".join(r2))
        print(f"back to uniform equals the first: {r3 == r1}; differing again equals: {r4 == r2}; a second server on the same cache: {r5 == r2}; the first beside it: {r6 == r2}")
        print("changed pages between uniform and differing:", sum(1 for a, b in zip(r1, r2) if a != b))
        inc = self.folders(cache, "incremental")
        print(f"while differing: incremental {mid_inc}; shared {mid_shared}")
        print(f"after the stop: incremental {inc}; size of the cache {sum(p.stat().st_size for p in cache.rglob('*') if p.is_file()) // 1024} KiB")
        for label, manifest, want in (("fresh server, differing", HEAD + OFF, r2), ("fresh server, uniform", HEAD, r1)):
            fresh = self.work / label.replace(" ", "-").replace(",", "")
            fsite = self.lay(fresh, manifest)
            f = self.start(fresh, fsite, fresh / "cache", self.ports[0])
            got = self.all(self.ports[0])
            self.stop(f)
            print(f"{label}: equals the running server's answers: {got == want}")
            if got != want:
                print("   fresh:", " ".join(got))
        apibase = self.work / "api"
        asite = self.lay(apibase, HEAD + OFF)
        a = self.start(apibase, asite, apibase / "cache", self.ports[0], api=True)
        texts = [self.api(self.ports[0], "run", {"page": "/"}), self.api(self.ports[0], "run", {"page": "/p1"}), self.api(self.ports[0], "describe", {"page": "/"}), self.api(self.ports[0], "about", {}), self.api(self.ports[0], "pages", {})]
        (asite / "l/src/lib.rs").write_text(LIB + "\npub fn broken() -> u8 {\n    \"text\"\n}\n")
        texts.append(self.api(self.ports[0], "run", {"page": "/"}))
        self.stop(a)
        log = (apibase / "server-s.txt").read_text()
        needle = str(self.work.parent.parent)
        print(f"--api, differing: a real path in an answer: {any(needle in t or 'incremental' in t for t in texts)}; first answers {texts[0][:90]} | {texts[1][:90]}")
        print(f"   error of the library: {' '.join(texts[-1].split())[:300]}")
        print(f"   incremental under the api cache while it ran is listed after the stop: {self.folders(apibase / 'cache', 'incremental')}")


if __name__ == "__main__":
    Switch(sys.argv[1], sys.argv[2], [int(p) for p in sys.argv[3].split(",")], sys.argv[4]).run()
