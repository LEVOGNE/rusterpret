import os
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path


class Heavy:
    PADDING = "# padding of a manifest that is too large\n" * 440_000

    def __init__(self, work, port, programs):
        self.work = Path(work)
        self.port = int(port)
        self.programs = [pair.split("=", 1) for pair in programs]

    def manifest(self, chosen):
        return f'[package]\nname = "a"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[features]\ndefault = ["{chosen}"]\nloud = []\nsoft = []\n{self.PADDING}'

    def lay(self, name):
        site = self.work / name / "site"
        (site / "src").mkdir(parents=True)
        (site / "a/src").mkdir(parents=True)
        (site / "Cargo.toml").write_text('[package]\nname = "page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\na = { path = "a" }\n')
        (site / "index.rs").write_text('pub fn run() -> String {\n    format!("{}", a::value())\n}\n')
        (site / "src/main.rs").write_text('fn main() {\n    println!("{}", page::run());\n}\n')
        (site / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "nightly-2026-11-14"\n')
        (site / "a/src/lib.rs").write_text('pub fn value() -> i32 {\n    if cfg!(feature = "loud") { 100 } else { 1 }\n}\n')
        (site / "a/Cargo.toml").write_text(self.manifest("loud"))
        return site

    def environment(self, name):
        kept = {key: value for key, value in os.environ.items() if not key.startswith(("CARGO_", "RUSTERPRET_"))}
        return kept | {"RUSTERPRET_CACHE": str(self.work / name / "cache")}

    def native(self, site):
        done = subprocess.run(["cargo", "run", "--offline", "-q", "--target-dir", str(site.parent / "native")], cwd=site, capture_output=True, text=True)
        return done.stdout.strip() or f"exit {done.returncode}"

    def asked(self):
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/", timeout=120) as answer:
                return f"{answer.status} {answer.read().decode().strip()[:60]}"
        except urllib.error.HTTPError as error:
            return f"{error.code} {error.read().decode().strip()[:90]}"

    def run(self):
        twin = self.lay("native")
        size = (twin / "a/Cargo.toml").stat().st_size
        before = self.native(twin)
        (twin / "a/Cargo.toml").write_text(self.manifest("soft"))
        print(f"the manifest of the path dependency a has {size} bytes; cargo run: {before} then {self.native(twin)}", flush=True)
        for name, program in self.programs:
            site = self.lay(name)
            log = self.work / name / "serve.log"
            with open(log, "w") as out:
                child = subprocess.Popen([program, "serve", "--port", str(self.port)], cwd=site, env=self.environment(name), stdout=out, stderr=subprocess.STDOUT)
            try:
                while not any(line.startswith("http://") for line in log.read_text().splitlines()):
                    if child.poll() is not None:
                        raise SystemExit(f"{name} ended: {log.read_text()}")
                    time.sleep(0.05)
                first = self.asked()
                (site / "a/Cargo.toml").write_text(self.manifest("soft"))
                second = self.asked()
                print(f"{name}: {first} then {second}", flush=True)
            finally:
                child.terminate()
                child.wait(timeout=30)


Heavy(sys.argv[1], sys.argv[2], sys.argv[3:]).run()
