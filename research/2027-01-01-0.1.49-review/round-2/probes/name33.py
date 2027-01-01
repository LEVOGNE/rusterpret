import json, os, re, signal, subprocess, sys, time, urllib.request, urllib.error
from pathlib import Path


class Names:
    BODY = '''mod inner {
    pub struct Local;
}

pub fn run(x: i32) -> String {
    if x < 0 {
        panic!("asked to panic in {}", module_path!());
    }
    format!("{} {} EXTRA{x}", std::any::type_name::<inner::Local>(), module_path!())
}
'''
    MAIN = '''
#[allow(dead_code)]
fn main() {
    println!("{}", run(1));
}
'''
    MANIFEST = '''[package]
name = "my-pkg"
version = "0.1.0"
edition = "2024"
publish = false
AUTOBINS
[lib]
name = "named_lib"
path = "src/lib.rs"

[[bin]]
name = "ZED"
path = "src/bin/z.rs"

TWINS
[[bin]]
name = "mylib"
path = "src/col.rs"

[[bin]]
name = "core"
path = "src/corey.rs"

[[bin]]
name = "top-level"
path = "top.rs"

[dependencies]
mylib = { path = "mylib" }
'''
    TWINS = '[[bin]]\nname = "twin_a"\npath = "src/twin.rs"\n\n[[bin]]\nname = "twin_b"\npath = "src/twin.rs"\n'

    def __init__(self, root, work, port):
        self.root, self.work, self.port = Path(root), Path(work).resolve(), port
        self.site = self.work / "site"

    def files(self):
        page = lambda extra="": self.BODY.replace("EXTRA", extra) + self.MAIN
        return {
            "src/lib.rs": self.BODY.replace("EXTRA", ""),
            "src/main.rs": page(),
            "src/bin/x-y.rs": page(),
            "src/bin/tool/main.rs": page(),
            "src/bin/z.rs": page(),
            "src/twin.rs": page(),
            "src/col.rs": self.BODY.replace('EXTRA{x}", ', '{} {x}", ').replace("module_path!())\n}", "module_path!(), mylib::next(1))\n}") + self.MAIN,
            "src/corey.rs": page(),
            "top.rs": page(),
            "examples/ex.rs": page(),
            "other.rs": page(),
            "src/helper.rs": page(),
            "src/bin/libcheck.rs": 'fn main() {\n    println!("{}", named_lib::run(1));\n}\n',
            "mylib/Cargo.toml": '[package]\nname = "mylib"\nversion = "0.1.0"\nedition = "2024"\n',
            "mylib/src/lib.rs": "pub fn next(start: i32) -> i32 {\n    start + 1\n}\n",
            "rust-toolchain.toml": (self.root / "rust-toolchain.toml").read_text(),
        }

    def manifest(self, autobins=True, twins=True, zed="ZED"):
        text = self.MANIFEST.replace("AUTOBINS", "" if autobins else "autobins = false\n").replace("TWINS", self.TWINS if twins else "").replace('"ZED"', f'"{zed}"')
        (self.site / "Cargo.toml").write_text(text)

    def env(self):
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS", "RUST_BACKTRACE"))}
        env.update(RUSTERPRET_CACHE=str(self.work / "cache"), RUSTERPRET_TOKEN="t", CARGO_TARGET_DIR=str(self.work / "native"))
        return env

    def native(self, kind, name):
        done = subprocess.run(["cargo", "run", "-q", "--offline", f"--{kind}", name], cwd=self.site, env=self.env(), capture_output=True, text=True)
        return done.stdout.strip() if done.returncode == 0 else "native fails: " + (done.stderr.strip().splitlines() or ["?"])[-1][:140]

    def get(self, page, x=1):
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/{page}?x={x}", timeout=300) as reply:
                return reply.status, reply.read().decode()
        except urllib.error.HTTPError as error:
            return error.code, error.read().decode()

    TARGETS = [("src/lib", "bin", "libcheck"), ("src/main", "bin", "my-pkg"), ("src/bin/x-y", "bin", "x-y"), ("src/bin/tool/main", "bin", "tool"), ("src/bin/z", "bin", "ZED"),
               ("src/twin", "bin", "twin_a"), ("src/twin", "bin", "twin_b"), ("src/col", "bin", "mylib"), ("src/corey", "bin", "core"), ("top", "bin", "top-level"), ("examples/ex", "example", "ex"),
               ("other", None, None), ("src/helper", None, None)]

    def round(self, label, targets, api):
        wrong = 0
        for page, kind, name in targets:
            status, body = self.get(page)
            native = self.native(kind, name) if kind else "(no target: rusterpret_source expected)"
            if kind:
                same = status == 200 and body == native
            else:
                same = status == 200 and body.startswith("rusterpret_source::inner::Local rusterpret_source ")
            wrong += not same
            panic = self.get(page, -1)[1].replace("\n", " | ")[:130]
            print(f"[{label}] {page} ({kind} {name}): {status} {body[:110]!r} | native {native[:110]!r} | {'same' if same else 'DIFFERENT'} | panic: {panic!r}")
            if api and "/srv/" in body + panic:
                print("    PATH IN THE ANSWER")
                wrong += 1
        return wrong

    def run(self, binary, api):
        for name, text in self.files().items():
            (self.site / name).parent.mkdir(parents=True, exist_ok=True)
            (self.site / name).write_text(text)
        self.manifest()
        subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=self.site, env=self.env(), capture_output=True)
        log = self.work / "server.txt"
        with open(log, "w") as out:
            server = subprocess.Popen([binary, "serve", ".", "--port", str(self.port), *(["--api"] if api else [])], cwd=self.site, stdout=out, stderr=subprocess.STDOUT, env=self.env(), start_new_session=True)
        wrong = 0
        try:
            while "http://" not in log.read_text():
                if server.poll() is not None:
                    raise SystemExit(log.read_text()[-800:])
                time.sleep(0.05)
            wrong += self.round("first", self.TARGETS, api)
            self.manifest(autobins=False, twins=False, zed="zeta")
            changed = [("src/lib", "bin", "libcheck"), ("src/bin/z", "bin", "zeta"), ("src/twin", None, None), ("src/main", None, None), ("src/bin/x-y", None, None), ("src/bin/tool/main", None, None), ("src/col", "bin", "mylib"), ("top", "bin", "top-level")]
            (self.site / "src/bin/libcheck.rs").unlink()
            changed[0] = ("src/lib", None, None)
            print()
            wrong += self.round("after Cargo.toml changed: autobins off, twins gone, ZED renamed", changed[1:], api)
            status, body = self.get("src/lib")
            ok = status == 200 and body.startswith("named_lib::inner::Local named_lib ")
            wrong += not ok
            print(f"[after] src/lib: {status} {body[:80]!r} {'as expected (named_lib)' if ok else 'UNEXPECTED'}")
            self.manifest()
            print()
            wrong += self.round("back to the first manifest", [t for t in self.TARGETS if t[2] != "libcheck"][:6], api)
        finally:
            os.killpg(server.pid, signal.SIGTERM)
            server.wait(30)
        print(f"\nwrong: {wrong}; lines with 'internal' in the output: {log.read_text().count('internal')}")


if __name__ == "__main__":
    Names(sys.argv[1], sys.argv[2], int(sys.argv[3])).run(sys.argv[4], sys.argv[5] == "api")
