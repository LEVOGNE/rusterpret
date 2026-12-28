import os
import subprocess
import sys
import time
from pathlib import Path


class Seen:
    PORT = 29739
    NAMES = ["RUSTC_ICE", "MALLOC_ARENA_MAX", "PROBE_SET", "PATH", "HOME", "TMPDIR", "USER", "LANG", "TERM", "PWD", "OLDPWD", "SHLVL", "_",
             "CARGO", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "RUSTC", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "LD_LIBRARY_PATH",
             "RUST_RECURSION_COUNT", "CARGO_PKG_NAME", "CARGO_PKG_VERSION", "CARGO_PKG_DESCRIPTION", "CARGO_CRATE_NAME", "CARGO_MANIFEST_DIR",
             "CARGO_MANIFEST_PATH", "CARGO_PRIMARY_PACKAGE", "CARGO_BIN_NAME", "CARGO_TARGET_DIR", "CARGO_MAKEFLAGS", "CARGO_ENCODED_RUSTFLAGS",
             "CARGO_SBOM_PATH", "OUT_DIR", "TARGET", "HOST", "PROFILE", "RUSTERPRET_CACHE", "RUSTERPRET_TOKEN", "RUSTERPRET_GATE",
             "RUSTERPRET_CALLS", "RUSTERPRET_PLACED"]
    MANIFEST = '[package]\nname = "seen-page"\nversion = "0.1.0"\nedition = "2024"\ndescription = "a page"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[workspace]\n'

    def __init__(self, work, binary):
        self.work, self.binary = Path(work), binary
        self.home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
        self.rustup = Path(os.environ.get("RUSTUP_HOME", Path.home() / ".rustup"))

    def page(self):
        rows = "\n".join(f'        ("{name}", option_env!("{name}")),' for name in self.NAMES)
        return f"pub fn run() -> String {{\n    let seen: [(&str, Option<&str>); {len(self.NAMES)}] = [\n{rows}\n    ];\n    seen.iter().map(|(name, value)| format!(\"{{name}}={{}}\\n\", match value {{ Some(_) => \"set\", None => \"-\" }})).collect()\n}}\n"

    def laid(self, name, project):
        site = self.work / name / "site"
        (site / "src").mkdir(parents=True, exist_ok=True)
        (site / "index.rs").write_text(self.page())
        (site / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "nightly-2026-11-14"\n')
        if project:
            (site / "Cargo.toml").write_text(self.MANIFEST)
            (site / "src/main.rs").write_text('fn main() {\n    print!("{}", seen_page::run());\n}\n')
        return site

    def environment(self, filled, site):
        base = {"PATH": f"{self.home}/bin:/usr/bin:/bin", "HOME": str(Path.home()), "CARGO_HOME": str(self.home), "RUSTUP_HOME": str(self.rustup)}
        if filled:
            base.update(RUSTC_ICE="1", MALLOC_ARENA_MAX="7", PROBE_SET="1", TMPDIR=str(site.parent), USER="probe", LANG="C", TERM="dumb")
        return base

    def native(self, site, environment):
        ran = subprocess.run(["cargo", "run", "-q", "--offline", "--target-dir", str(site.parent / "native")], cwd=site, capture_output=True, text=True, env=environment)
        return ran.stdout if ran.returncode == 0 else f"exit {ran.returncode}: {ran.stderr.strip()[-200:]}"

    def served(self, site, environment, options, project):
        log = site.parent / "serve.log"
        target = "." if project else "index.rs"
        with log.open("w") as out:
            child = subprocess.Popen([self.binary, "serve", target, "--port", str(self.PORT), *options], cwd=site, stdout=out, stderr=subprocess.STDOUT,
                                     env=dict(environment, RUSTERPRET_CACHE=str(self.work / "cache"), RUSTERPRET_TOKEN="tok"))
        try:
            deadline = time.time() + 300
            while time.time() < deadline and "http://" not in log.read_text() and child.poll() is None:
                time.sleep(0.1)
            told = subprocess.run(["curl", "-sS", "-m", "300", "-w", "status=%{http_code}", f"http://127.0.0.1:{self.PORT}/"], capture_output=True, text=True).stdout
            return told
        finally:
            child.terminate()
            child.wait()

    def read(self, text):
        found = dict(line.split("=", 1) for line in text.splitlines() if "=" in line and not line.startswith("status"))
        status = text.rsplit("status=", 1)[-1] if "status=" in text else "native"
        return found, status, text

    def all(self):
        version = subprocess.run([self.binary, "--version"], capture_output=True, text=True).stdout.strip()
        print(version)
        for project in (True, False):
            for filled in (False, True):
                name = f"{'project' if project else 'file'}-{'filled' if filled else 'empty'}"
                site = self.laid(name, project)
                environment = self.environment(filled, site)
                columns = {}
                if project:
                    columns["native"] = self.read(self.native(site, environment))
                for label, options in (("plain", []), ("api", ["--api"]), ("plain+memory", ["--analysis-memory", "4096"]), ("api+memory", ["--api", "--analysis-memory", "4096"])):
                    columns[label] = self.read(self.served(site, environment, options, project))
                print(f"\n== {name}: " + ", ".join(f"{label} {value[1]}" for label, value in columns.items()))
                for label, value in columns.items():
                    if not value[0]:
                        print(f"   {label}: {' '.join(value[2].split())[:300]}")
                for variable in self.NAMES:
                    cells = [columns[label][0].get(variable, "?") for label in columns]
                    if len(set(cells)) > 1 or cells[0] == "set":
                        print(f"{variable:28}" + "  ".join(f"{label}:{cell}" for label, cell in zip(columns, cells)))
                sys.stdout.flush()


if __name__ == "__main__":
    Seen(sys.argv[1], sys.argv[2]).all()
