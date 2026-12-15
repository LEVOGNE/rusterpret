import os
import signal
import subprocess
import time
from pathlib import Path
from urllib.request import urlopen
from urllib.error import HTTPError

class Probe:
    root = Path(os.environ["TMPDIR"])
    candidate = root / "check-017"
    port = os.environ["AZ5_PORT_FIRST"]
    program = candidate / "target/debug/rusterpret"
    toolchain = "+nightly-2026-11-14"
    manifest = '[package]\nname = "probe-page"\nversion = "0.1.0"\nedition = "2024"\n[lib]\npath = "index.rs"\n'
    main = 'fn main() { print!("{}", probe_page::run()); }\n'
    base_env = {name: value for name, value in os.environ.items() if not name.startswith("CARGO_") and name not in ("GREETING", "RUSTFLAGS", "RUSTC_WRAPPER", "RUSTUP_TOOLCHAIN")}
    base_env["RUSTERPRET_CACHE"] = str(root / "sysroot-017")
    base_env["RUSTUP_TOOLCHAIN"] = toolchain[1:]

    def __init__(self, name, page, extra="", project=None, vendor=None, flags=()):
        self.work = self.root / name
        self.work.mkdir()
        self.site = self.work / "site"
        self.env = dict(self.base_env, CARGO_HOME=str(self.work / "cargo-home"))
        if project:
            import shutil
            shutil.copytree(project, self.site)
        else:
            self.put("Cargo.toml", self.manifest + extra)
            self.put("index.rs", page)
            self.put("src/main.rs", self.main)
        if vendor:
            path = Path(self.env["CARGO_HOME"]) / "config.toml"
            path.parent.mkdir()
            path.write_text(f'[source.crates-io]\nreplace-with = "vendored"\n[source.vendored]\ndirectory = "{vendor}"\n')
        self.flags = flags
        self.step = 0

    def put(self, rel, content):
        path = self.site / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content)

    def __enter__(self):
        subprocess.run(["cargo", self.toolchain, "generate-lockfile", "--offline"], cwd=self.site, env=self.env, check=True, capture_output=True, timeout=90)
        self.log = (self.work / "server.log").open("w")
        self.server = subprocess.Popen([self.program, "--port", self.port, *self.flags], cwd=self.site, env=self.env, stdout=self.log, stderr=subprocess.STDOUT, start_new_session=True)
        try:
            for _ in range(1200):
                if self.server.poll() is not None:
                    break
                if f"http://127.0.0.1:{self.port}" in (self.work / "server.log").read_text():
                    return self
                time.sleep(0.1)
            raise RuntimeError((self.work / "server.log").read_text())
        except BaseException:
            self.__exit__()
            raise

    def __exit__(self, *_):
        os.killpg(self.server.pid, signal.SIGTERM)
        try:
            self.server.wait(timeout=10)
        except subprocess.TimeoutExpired:
            os.killpg(self.server.pid, signal.SIGKILL)
            self.server.wait()
        self.log.close()

    def compare(self, name, route="/", marker=None, native_args=()):
        try:
            answer = urlopen(f"http://127.0.0.1:{self.port}{route}", timeout=90)
        except HTTPError as error:
            answer = error
        with answer:
            print(name, "HTTP", answer.status, answer.headers.get("x-rusterpret-error"), "cache", answer.headers.get("x-rusterpret-cache"), repr(answer.read().decode()), flush=True)
        print(name, "marker before Cargo", marker.exists(), flush=True) if marker else None
        self.step += 1
        native = subprocess.run(["cargo", self.toolchain, "run", "--offline", "--quiet", "--target-dir", self.work / f"native-{self.step}", *native_args], cwd=self.site, env=self.env, capture_output=True, text=True, timeout=90)
        print(name, "Cargo", native.returncode, repr(native.stdout), repr(native.stderr), flush=True)
        print(name, "marker after Cargo", marker.exists(), flush=True) if marker else None

    @classmethod
    def run(cls):
        page = 'pub fn run() -> String { format!("{:?}", option_env!("CARGO_PKG_NAME")) }\n'
        with cls("semantics-017-b", page) as probe:
            probe.compare("F3 option_env package name")
            probe.put("index.rs", 'pub fn run() -> String { String::from(env!("CARGO_PKG_VERSION")) }\n')
            probe.compare("F3 env package version")
            probe.put(".cargo/config.toml", '[build]\nrustflags = ["--cfg", "fast"]\n[env]\nGREETING = "hallo"\n')
            probe.put("index.rs", '#![allow(unexpected_cfgs)]\npub fn run() -> String { format!("{} {:?}", cfg!(fast), option_env!("GREETING")) }\n')
            probe.compare("F8 cfg and env")
            probe.put("index.rs", '#![allow(unexpected_cfgs)]\npub fn run() -> String { format!("{}", cfg!(fast)) }\n')
            probe.compare("F8 cfg only")
            (probe.site / ".cargo/config.toml").unlink()
            probe.put("Cargo.toml", cls.manifest + '\n[profile.dev]\npanic = "abort"\n')
            probe.put("index.rs", 'pub fn run() -> String { format!("{}", cfg!(panic = "abort")) }\n')
            probe.compare("F9 panic abort")
            probe.put("Cargo.toml", cls.manifest)
            probe.put("index.rs", 'mod a;\npub fn run() -> i32 { a::v() }\n')
            probe.put("a.rs", 'pub fn v() -> i32 { 1 }\n')
            probe.compare("F4 a.rs only")
            probe.put("a/mod.rs", 'pub fn v() -> i32 { 2 }\n')
            probe.compare("F4 both files")
            (probe.site / "a/mod.rs").unlink()
            probe.compare("F4 a.rs only again")
            marker = probe.work / "native-built"
            probe.put("build.rs", f'fn main() {{ std::fs::write("{marker}", "ran").unwrap(); }}\n')
            probe.compare("F5 late page build script", marker=marker)
        alloc = cls.candidate / "research/2026-12-05-0.1.16/probes/global-allocator"
        with cls("allocator-017-b", None, project=alloc / "project", vendor=alloc / "vendor") as probe:
            probe.compare("global allocator in dependency")

if __name__ == "__main__":
    Probe.run()
