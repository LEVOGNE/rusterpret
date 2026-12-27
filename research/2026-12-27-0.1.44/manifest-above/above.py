import os
import subprocess
import sys
import time
from pathlib import Path


class Above:
    PORT = 29734
    PAGE = "pub fn run() -> i32 {\n    6 * 7\n}\n"
    MAIN = "fn main() {\n    print!(\"{}\", page::run());\n}\n"
    PROJECT = "[package]\nname = \"page\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"index.rs\"\n"
    CASES = {
        "nothing above": None,
        "a package above with cargo-features": "cargo-features = [\"profile-rustflags\"]\n\n[package]\nname = \"above\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[profile.release]\nrustflags = [\"-C\", \"llvm-args=-align-loops=32\"]\n",
        "a package above without a workspace": "[package]\nname = \"above\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
        "a workspace above that does not name the project": "[workspace]\nmembers = [\"other\"]\nresolver = \"3\"\n",
        "a workspace above that names the project": "[workspace]\nmembers = [\"project\"]\nresolver = \"3\"\n",
    }

    def __init__(self, work, binary):
        self.work, self.binary = Path(work), binary

    def laid(self, name, above):
        root = self.work / name.replace(" ", "-")
        project = root / "project"
        (project / "src").mkdir(parents=True, exist_ok=True)
        (project / "Cargo.toml").write_text(self.PROJECT)
        (project / "index.rs").write_text(self.PAGE)
        (project / "src" / "main.rs").write_text(self.MAIN)
        if above is not None:
            (root / "Cargo.toml").write_text(above)
            (root / "src").mkdir(exist_ok=True)
            (root / "src" / "lib.rs").write_text("")
            other = root / "other" / "src"
            other.mkdir(parents=True, exist_ok=True)
            (other / "lib.rs").write_text("")
            (root / "other" / "Cargo.toml").write_text("[package]\nname = \"other\"\nversion = \"0.1.0\"\nedition = \"2024\"\n")
        return project

    def native(self, project):
        done = subprocess.run(["cargo", "+nightly-2026-11-14", "run", "--quiet", "--offline"], cwd=project,
                              capture_output=True, text=True,
                              env=dict(os.environ, CARGO_TARGET_DIR=str(project.parent / "target-native")))
        first = (done.stderr.strip().splitlines() or [""])
        return f"exit {done.returncode}, prints {done.stdout!r}" + (f", says: {' | '.join(first[:4])}" if done.returncode else "")

    def served(self, project, options):
        log = project.parent / "serve.log"
        with log.open("w") as out:
            child = subprocess.Popen([self.binary, "serve", str(project), "--port", str(self.PORT), *options],
                                     stdout=out, stderr=subprocess.STDOUT,
                                     env=dict(os.environ, RUSTERPRET_CACHE=str(self.work / "cache"), RUSTERPRET_TOKEN="tok"))
        deadline = time.time() + 180
        while time.time() < deadline and "http://" not in log.read_text() and child.poll() is None:
            time.sleep(0.05)
        if child.poll() is not None:
            return f"the server ended with exit {child.returncode}: {' | '.join(log.read_text().strip().splitlines()[-2:])}"
        page = subprocess.run(["curl", "-sS", "-m", "120", "-o", str(project.parent / "body.txt"), "-w", "%{http_code} %header{x-rusterpret-error} %header{x-rusterpret-error-kind}",
                               f"http://127.0.0.1:{self.PORT}/"], capture_output=True, text=True).stdout
        child.terminate()
        child.wait()
        body = (project.parent / "body.txt").read_text()
        told = " ".join(body.split())[:420]
        return f"{page.strip()}: {told}"

    def all(self):
        version = subprocess.run([self.binary, "--version"], capture_output=True, text=True).stdout.strip()
        print(f"{version}; native: cargo +nightly-2026-11-14 run --quiet --offline in the project")
        for name, above in self.CASES.items():
            project = self.laid(name, above)
            print(f"\n== {name}")
            print(f"native: {self.native(project)}")
            print(f"page: {self.served(project, [])}")
            print(f"page with --api: {self.served(project, ['--api'])}")


Above(sys.argv[1], sys.argv[2]).all()
