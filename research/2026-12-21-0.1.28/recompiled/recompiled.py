import json
import os
import shutil
import subprocess
import sys
import time
import urllib.request
from pathlib import Path


class Recompiled:
    ROOT = Path(__file__).resolve().parents[3]
    CRATES = ROOT / "tests/crates"
    ORIGIN = ROOT / "research/2026-12-05-local-library/project"
    NAMES = ("rusterpret-test-faulty-0.1.0", "rusterpret-test-outer-0.1.0", "rusterpret-test-inner-0.1.0")
    MANIFEST = '[package]\nname = "recompiled-page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nmylib = { path = "mylib" }\nrusterpret-test-faulty = "=0.1.0"\nrusterpret-test-outer = "=0.1.0"\n'
    MAIN = 'fn main() {\n    let x = std::env::args().nth(1).and_then(|text| text.parse().ok()).unwrap_or(0);\n    println!("{}", recompiled_page::run(x));\n}\n'
    PAGE = 'pub fn run(x: i32) -> String {\n    format!("{x} {} {} {} {} {} {} {} {}", rusterpret_test_faulty::described(), rusterpret_test_faulty::fixed(), rusterpret_test_faulty::scaled(x), rusterpret_test_faulty::inlined(), rusterpret_test_outer::outer(), mylib::next(x), rusterpret_test_faulty::checked(), rusterpret_test_faulty::asserted())\n}\n'
    ADDED = '\npub fn described() -> &\'static str {\n    env!("CARGO_PKG_DESCRIPTION")\n}\n\npub fn fixed() -> i32 {\n    VALUE\n}\n\npub fn scaled<T: Into<i64>>(x: T) -> i64 {\n    x.into() * VALUE\n}\n\n#[inline]\npub fn inlined() -> i32 {\n    VALUE * 10\n}\n\npub fn checked() -> bool {\n    std::panic::catch_unwind(|| std::hint::black_box(i32::MAX) + 1).is_err()\n}\n\npub fn asserted() -> bool {\n    cfg!(debug_assertions)\n}\n'
    STEPPED = "pub fn next(start: i32) -> i32 {\n    step(start)\n}\n\nfn step(start: i32) -> i32 {\n    start + 1\n}\n"

    def __init__(self, work, binary, port, label, api, case="vendor"):
        self.case = case
        self.work = Path(work).resolve() / f"{label}-{case}-{api}"
        self.binary, self.port, self.label, self.api = binary, int(port), label, api == "api"
        self.site, self.home, self.vendor = self.work / "site", self.work / "home", self.work / "home/vendor"

    def lay(self):
        if self.work.exists():
            shutil.rmtree(self.work)
        files = {"Cargo.toml": self.MANIFEST, "index.rs": self.PAGE, "src/main.rs": self.MAIN, "rust-toolchain.toml": (self.ROOT / "rust-toolchain.toml").read_text(), "mylib/Cargo.toml": (self.ORIGIN / "mylib/Cargo.toml").read_text(), "mylib/src/lib.rs": self.STEPPED}
        for name, text in files.items():
            (self.site / name).parent.mkdir(parents=True, exist_ok=True)
            (self.site / name).write_text(text)
        if self.case == "nolocal":
            (self.site / "Cargo.toml").write_text(self.MANIFEST.replace('mylib = { path = "mylib" }\n', ""))
            (self.site / "index.rs").write_text(self.PAGE.replace("mylib::next(x)", "x + 1"))
        for name in self.NAMES:
            shutil.copytree(self.CRATES / name, self.vendor / name)
            sums = self.vendor / name / ".cargo-checksum.json"
            sums.write_text(json.dumps({"files": {}, "package": json.loads(sums.read_text())["package"]}))
        source = self.vendor / self.NAMES[0] / "src/lib.rs"
        source.write_text(source.read_text() + self.ADDED.replace("VALUE", "1"))
        inner = self.vendor / self.NAMES[2] / "src/lib.rs"
        inner.write_text(inner.read_text() + '\npub const DESCRIBED: &str = env!("CARGO_PKG_DESCRIPTION");\n')
        for name in (self.NAMES[0], self.NAMES[2]):
            self.described(name, 1)
        if self.case in ("patch", "paths"):
            shutil.copytree(self.vendor / self.NAMES[0], self.site / "patched")
            (self.site / "patched/.cargo-checksum.json").unlink()
            if self.case == "patch":
                with open(self.site / "Cargo.toml", "a") as manifest:
                    manifest.write('\n[patch.crates-io]\nrusterpret-test-faulty = { path = "patched" }\n')
            else:
                (self.site / ".cargo").mkdir()
                (self.site / ".cargo/config.toml").write_text('paths = ["patched"]\n')
        if self.case == "git":
            repository = self.work / "git"
            shutil.copytree(self.vendor / self.NAMES[0], repository)
            (repository / ".cargo-checksum.json").unlink()
            self.git(repository, "init", "-q")
            self.git(repository, "add", "-A")
            self.git(repository, "commit", "-qm", "one")
            manifest = self.site / "Cargo.toml"
            manifest.write_text(manifest.read_text().replace('rusterpret-test-faulty = "=0.1.0"', f'rusterpret-test-faulty = {{ git = "file://{repository}" }}'))
        (self.home / "config.toml").write_text(f'[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "{self.vendor}"\n')
        self.cargo("generate-lockfile", *([] if self.case == "git" else ["--offline"]))

    def described(self, name, round):
        manifest = self.vendor / name / "Cargo.toml"
        kept = "".join(line + "\n" for line in manifest.read_text().splitlines() if not line.startswith("description = "))
        manifest.write_text(kept.replace('edition = "2021"\n', f'edition = "2021"\ndescription = "round-{round}"\n', 1))

    def git(self, folder, *arguments):
        subprocess.run(["git", "-c", "user.name=probe", "-c", "user.email=probe@localhost", *arguments], cwd=folder, check=True)

    def changed(self, round):
        if self.case not in ("vendor", "nolocal"):
            return self.other(round)
        source = self.vendor / self.NAMES[0] / "src/lib.rs"
        kept = source.read_text().split("\npub fn described()")[0]
        source.write_text(kept + self.ADDED.replace("VALUE", str(round)))
        inner = self.vendor / self.NAMES[2] / "src/lib.rs"
        inner.write_text(inner.read_text().replace("        1\n", f"        {round}\n", 1))
        for name in (self.NAMES[0], self.NAMES[2]):
            self.described(name, round)
        (self.site / "mylib/src/lib.rs").write_text(self.STEPPED.replace("start + 1", f"start + {round}"))
        with open(self.site / "Cargo.toml", "a") as manifest:
            manifest.write("\n")

    def other(self, round):
        manifest = self.site / "Cargo.toml"
        if self.case == "version":
            newer = self.vendor / "rusterpret-test-faulty-0.1.1"
            shutil.copytree(self.vendor / self.NAMES[0], newer)
            declared = newer / "Cargo.toml"
            declared.write_text(declared.read_text().replace('version = "0.1.0"', 'version = "0.1.1"', 1))
            source = newer / "src/lib.rs"
            source.write_text(source.read_text().split("\npub fn described()")[0] + self.ADDED.replace("VALUE", str(round)))
            self.described("rusterpret-test-faulty-0.1.1", round)
            manifest.write_text(manifest.read_text().replace('"=0.1.0"\nrusterpret-test-outer', '"=0.1.1"\nrusterpret-test-outer'))
            self.cargo("update", "--offline", "-p", "rusterpret-test-faulty")
        elif self.case == "feature":
            manifest.write_text(manifest.read_text() + 'rusterpret-test-inner = { version = "0.1", features = ["loud"] }\n')
        elif self.case == "profile":
            manifest.write_text(manifest.read_text() + "\n[profile.dev]\noverflow-checks = false\ndebug-assertions = false\n")
        elif self.case == "opt":
            manifest.write_text(manifest.read_text() + "\n[profile.dev]\nopt-level = 1\n")
        elif self.case in ("patch", "paths"):
            source = self.site / "patched/src/lib.rs"
            source.write_text(source.read_text().split("\npub fn described()")[0] + self.ADDED.replace("VALUE", str(round)))
            with open(manifest, "a") as touched:
                touched.write("\n")
        elif self.case == "git":
            repository = self.work / "git"
            source = repository / "src/lib.rs"
            source.write_text(source.read_text().split("\npub fn described()")[0] + self.ADDED.replace("VALUE", str(round)))
            self.git(repository, "commit", "-qam", "two")
            self.cargo("update", "-p", "rusterpret-test-faulty")

    def environment(self):
        environment = {name: value for name, value in os.environ.items() if not name.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        environment.update(CARGO_HOME=str(self.home), RUSTERPRET_CACHE=str(self.work / "cache"))
        return environment

    def cargo(self, *arguments):
        done = subprocess.run(["cargo", *arguments], cwd=self.site, env=self.environment(), capture_output=True, text=True)
        if done.returncode != 0:
            raise SystemExit(f"cargo {' '.join(arguments)}: {done.stderr}")
        return done.stdout.strip()

    def get(self):
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/?x=9", timeout=300) as reply:
                return reply.status, reply.read().decode()
        except urllib.error.HTTPError as error:
            return error.code, error.read().decode()[:300]

    def run(self):
        self.lay()
        log = self.work / "server.txt"
        options = ["--api"] if self.api else []
        with open(log, "w") as output:
            server = subprocess.Popen([self.binary, "serve", ".", "--port", str(self.port), *options], cwd=self.site, stdout=output, stderr=subprocess.STDOUT, env=self.environment())
        try:
            while "\nhttp://" not in log.read_text() and server.poll() is None:
                time.sleep(0.05)
            for round in (1, 2):
                if round == 2:
                    self.changed(2)
                status, body = self.get()
                native = self.cargo("run", "--locked", "--offline", "-q", "--target-dir", str(self.work / "native"), "--", "9")
                print(f"{self.label}\tround {round}\t{status}\t{body}\tnative {native}\t{'same' if body == native else 'DIFFERENT'}", flush=True)
        finally:
            server.terminate()
            server.wait()


Recompiled(*sys.argv[1:7]).run()
