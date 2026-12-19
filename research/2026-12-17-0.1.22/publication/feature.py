import os
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path


class Feature:
    PAGE = '[package]\nname = "page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n'

    def __init__(self, program, work, port, cache):
        self.program = program
        self.work = Path(work)
        self.port = int(port)
        self.cache = cache

    def library(self, name, more=""):
        return f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n{more}'

    def lay(self, name, workspace):
        site = self.work / name
        (site / "src").mkdir(parents=True)
        (site / "Cargo.toml").write_text(f'{self.PAGE}\n[workspace]\n{workspace}\n[dependencies]\na = {{ path = "crates/a" }}\n')
        (site / "index.rs").write_text('pub fn run() -> String {\n    format!("{}", a::value())\n}\n')
        (site / "src/main.rs").write_text('fn main() {\n    println!("{}", page::run());\n}\n')
        (site / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "nightly-2026-11-14"\n')
        self.member(site, "crates/a", "a", "1")
        self.member(site, "crates/u", "u", "7")
        return site

    def member(self, site, folder, name, value, more=""):
        (site / folder / "src").mkdir(parents=True, exist_ok=True)
        (site / folder / "Cargo.toml").write_text(self.library(name, more))
        (site / folder / "src/lib.rs").write_text(f"pub fn value() -> i32 {{\n    {value}\n}}\n")

    def environment(self):
        kept = {key: value for key, value in os.environ.items() if not key.startswith(("CARGO_", "RUSTERPRET_"))}
        return kept | {"RUSTERPRET_CACHE": self.cache, "RUSTERPRET_TOKEN": "feature-token"}

    def native(self, site):
        done = subprocess.run(["cargo", "run", "--offline", "-q", "--target-dir", str(site.parent / (site.name + "-target"))], cwd=site, capture_output=True, text=True)
        return done.stdout.strip() if done.returncode == 0 else f"fails with exit code {done.returncode}"

    def asked(self):
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/", timeout=120) as answer:
                return f"{answer.status} {answer.read().decode().strip()}"
        except urllib.error.HTTPError as error:
            lines = [line.strip() for line in error.read().decode().splitlines() if line.strip()]
            return f"{error.code} {lines[1] if len(lines) > 1 else lines[0]}"[:330]

    def served(self, site, options, steps):
        log = site.parent / (site.name + ".log")
        with open(log, "w") as out:
            child = subprocess.Popen([self.program, "serve", "--port", str(self.port)] + options, cwd=site, env=self.environment(), stdout=out, stderr=subprocess.STDOUT)
        answers = []
        try:
            while not any(line.startswith("http://") for line in log.read_text().splitlines()):
                if child.poll() is not None:
                    raise SystemExit(f"the server ended: {log.read_text()}")
                time.sleep(0.05)
            answers.append(self.asked())
            for step in steps:
                step(site)
                answers.append(self.asked())
        finally:
            child.terminate()
            child.wait(timeout=30)
        return answers

    def locks(self, twin, site):
        native = (twin / "Cargo.lock").read_bytes() if (twin / "Cargo.lock").exists() else None
        served = (site / "Cargo.lock").read_bytes() if (site / "Cargo.lock").exists() else None
        if served is None:
            return "no lockfile in the served folder"
        return "the lockfile is the one of cargo run, byte for byte" if native == served else "THE LOCKFILE DIFFERS"

    def run(self):
        star = 'members = ["crates/*"]\n'
        arrive = lambda site: self.member(site, "crates/late", "late", "3")
        change = lambda site: (site / "crates/a/src/lib.rs").write_text("pub fn value() -> i32 {\n    2\n}\n")
        twin, site = self.lay("star-native", star), self.lay("star", star)
        before = self.native(twin)
        change(twin)
        middle = self.native(twin)
        arrive(twin)
        after = self.native(twin)
        print(f'members = ["crates/*"], without the interface: cargo run prints {before}, {middle} after a change of the member, {after} after a member arrived')
        print("  served:", " | ".join(self.served(site, [], [change, arrive])), "|", self.locks(twin, site), "| names late:", 'name = "late"' in (site / "Cargo.lock").read_text())
        site = self.lay("star-api", star)
        print('members = ["crates/*"] with --api:', self.served(site, ["--api"], [])[0], "|", self.locks(twin, site))
        lettered = 'members = ["crates/[a-z]*"]\n'
        twin, site = self.lay("lettered-native", lettered), self.lay("lettered-api", lettered)
        print(f'members = ["crates/[a-z]*"] with --api: cargo run prints {self.native(twin)}; served:', self.served(site, ["--api"], [])[0], "|", self.locks(twin, site))
        beside = 'members = ["crates/a", "crates/u"]\ndefault-members = [".", "crates/u"]\n'
        twin, site = self.lay("beside-native", beside), self.lay("beside", beside)
        for laid in (twin, site):
            self.member(laid, "crates/a", "a", 'if cfg!(feature = "loud") { 100 } else { 1 }', "\n[features]\nloud = []\n")
            self.member(laid, "crates/u", "u", "a::value()", '\n[dependencies]\na = { path = "../a", features = ["loud"] }\n')
        print(f"default-members with a member beside the root that turns on a feature: cargo run prints {self.native(twin)}; served:", self.served(site, [], [])[0], "|", self.locks(twin, site))
        heavy = 'members = ["crates/a"]\n'
        twin, site = self.lay("heavy-native", heavy), self.lay("heavy", heavy)
        padding = "# padding of a manifest that is too large\n" * 440_000
        for laid in (twin, site):
            (laid / "crates/a/Cargo.toml").write_text(self.library("a") + padding)
        small = lambda site: (site / "crates/a/Cargo.toml").write_text(self.library("a"))
        size = (site / "crates/a/Cargo.toml").stat().st_size
        print(f"a member with a manifest of {size} bytes: cargo run prints {self.native(twin)}; served:", " | ".join(self.served(site, [], [small])), "(the second answer after the manifest became small)")


Feature(*sys.argv[1:5]).run()
