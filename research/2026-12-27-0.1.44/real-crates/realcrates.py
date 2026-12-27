import json
import os
import subprocess
import sys
import time
from pathlib import Path


class Trial:
    TOOLCHAIN = "nightly-2026-11-14"
    PORT = 29736
    CASES = [
        ("smallvec-may_dangle", 'smallvec = { version = "=1.13.2", features = ["may_dangle"] }', "smallvec"),
        ("smallvec-specialization", 'smallvec = { version = "=1.13.2", features = ["specialization"] }', "smallvec"),
        ("smallvec-union", 'smallvec = { version = "=1.13.2", features = ["union"] }', "smallvec"),
        ("hashbrown-nightly", 'hashbrown = { version = "=0.14.5", default-features = false, features = ["nightly"] }', "hashbrown"),
        ("bumpalo-allocator_api", 'bumpalo = { version = "=3.16.0", features = ["allocator_api"] }', "bumpalo"),
        ("parking_lot-nightly", 'parking_lot = { version = "=0.12.3", features = ["nightly"] }', "parking_lot"),
        ("bytemuck-portable_simd", 'bytemuck = { version = "=1.16.0", features = ["nightly_portable_simd"] }', "bytemuck"),
        ("nodrop-use_union", 'nodrop = { version = "=0.1.14", features = ["use_union"] }', "nodrop"),
        ("graphviz-nll", 'rustc-ap-rustc_graphviz = "=727.0.0"', "rustc_ap_rustc_graphviz"),
    ]

    def __init__(self, work, binary, cache):
        self.work, self.binary, self.cache = Path(work), binary, cache

    def laid(self, name, dependency, crate):
        site = self.work / name / "site"
        (site / "src").mkdir(parents=True, exist_ok=True)
        (site / "Cargo.toml").write_text(f'[package]\nname = "page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[workspace]\n\n[dependencies]\n{dependency}\n')
        (site / "index.rs").write_text(f"extern crate {crate};\n\npub fn run() -> i32 {{\n    42\n}}\n")
        (site / "src/main.rs").write_text('fn main() {\n    print!("{}", page::run());\n}\n')
        (site / "rust-toolchain.toml").write_text(f'[toolchain]\nchannel = "{self.TOOLCHAIN}"\n')
        return site

    def cargo(self, site, home, *arguments):
        return subprocess.run(["cargo", *arguments], cwd=site, capture_output=True, text=True,
                              env=dict(os.environ, CARGO_HOME=str(home)))

    def codes(self, site, home, target):
        checked = self.cargo(site, home, "check", "--offline", "--message-format=json", "-Zallow-features=", "--target-dir", str(target))
        found = []
        for line in checked.stdout.splitlines():
            try:
                message = json.loads(line)
            except ValueError:
                continue
            told = message.get("message") or {}
            if message.get("reason") == "compiler-message" and told.get("level") == "error":
                code = (told.get("code") or {}).get("code")
                if code or not told.get("message", "").startswith("aborting due to"):
                    found.append(f"{message.get('target', {}).get('name')}:{code}")
        counted = {}
        for code in found:
            counted[code] = counted.get(code, 0) + 1
        return ", ".join(f"{code} x{count}" for code, count in sorted(counted.items())) or "none"

    def served(self, site, home, options):
        log = site.parent / "serve.log"
        with log.open("w") as out:
            child = subprocess.Popen([self.binary, "serve", ".", "--port", str(self.PORT), *options], cwd=site,
                                     stdout=out, stderr=subprocess.STDOUT,
                                     env=dict(os.environ, CARGO_HOME=str(home), RUSTERPRET_CACHE=self.cache, RUSTERPRET_TOKEN="tok"))
        deadline = time.time() + 300
        while time.time() < deadline and "http://" not in log.read_text() and child.poll() is None:
            time.sleep(0.1)
        body = site.parent / "body.txt"
        told = subprocess.run(["curl", "-sS", "-m", "300", "-o", str(body), "-w", "%{http_code} %header{x-rusterpret-error-kind}",
                               f"http://127.0.0.1:{self.PORT}/"], capture_output=True, text=True).stdout.strip()
        child.terminate()
        child.wait()
        text = " ".join(body.read_text(errors="replace").split())
        kind = text.split("Kind: ", 1)[1].split(". ", 1)[0] if "Kind: " in text else text[:150]
        return f"{told}: {kind[:150]}"

    def all(self):
        print(subprocess.run([self.binary, "--version"], capture_output=True, text=True).stdout.strip())
        for name, dependency, crate in self.CASES:
            site = self.laid(name, dependency, crate)
            home = site.parent / "home"
            locked = self.cargo(site, home, "generate-lockfile")
            fetched = self.cargo(site, home, "fetch")
            print(f"\n== {name}: {dependency}")
            if locked.returncode or fetched.returncode:
                print("not fetched:", (locked.stderr + fetched.stderr).strip().splitlines()[-1])
                continue
            packages = [line.split('"')[1] for line in (site / "Cargo.lock").read_text().splitlines() if line.startswith("name = ")]
            print("packages:", ", ".join(packages))
            native = self.cargo(site, home, "run", "-q", "--offline", "--target-dir", str(site.parent / "native"))
            first = [line for line in native.stderr.splitlines() if line.startswith("error")][:2]
            print(f"native: exit {native.returncode}, prints {native.stdout!r}" + (f", {' | '.join(first)}" if native.returncode else ""))
            print("codes under -Zallow-features=:", self.codes(site, home, site.parent / "checked"))
            print("page:", self.served(site, home, []))
            print("page with --api:", self.served(site, home, ["--api"]))
            sys.stdout.flush()


Trial(sys.argv[1], sys.argv[2], sys.argv[3]).all()
