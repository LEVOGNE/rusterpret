import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import time
import urllib.error
import urllib.request

root = Path(sys.argv[1])
case = root / "f27-repeat"
author = case / "author"
(author / "src").mkdir(parents=True, exist_ok=True)
(author / "Cargo.toml").write_text('[package]\nname="rusterpret-test-f27-probe"\nversion="0.1.0"\nedition="2024"\n')
names = ("RUSTERPRET_CALLS", "RUSTERPRET_CALLS_STOOD", "RUSTERPRET_GATE")
queries = ",\n".join(f'option_env!("{name}").map_or("-", |_| "set")' for name in names)
(author / "src/lib.rs").write_text(f'pub fn asked() -> String {{ [{queries}].join(" ") }}\n')
packed_target = case / "pack-target"
subprocess.run(
    ["cargo", "package", "--offline", "--allow-dirty", "--target-dir", str(packed_target)],
    cwd=author, check=True, stdout=sys.stdout, stderr=sys.stderr,
)
name = "rusterpret-test-f27-probe-0.1.0"
package = (packed_target / f"package/{name}.crate").read_bytes()
vendor = case / "home/vendor"
crate = vendor / name
with tarfile.open(fileobj=io.BytesIO(package), mode="r:gz") as opened:
    opened.extractall(vendor, filter="data")
files = {str(f.relative_to(crate)): hashlib.sha256(f.read_bytes()).hexdigest() for f in crate.rglob("*") if f.is_file()}
(crate / ".cargo-checksum.json").write_text(json.dumps({"files": files, "package": hashlib.sha256(package).hexdigest()}))
print(f"Cargo-Paket und {len(files)} enthaltene Dateien mit echten SHA-256-Prüfsummen.", flush=True)

project = case / "site"
(project / "src").mkdir(parents=True, exist_ok=True)
(project / "Cargo.toml").write_text(
    '[package]\nname="f27-project"\nversion="0.1.0"\nedition="2024"\n'
    '[lib]\npath="index.rs"\n[dependencies]\nrusterpret-test-f27-probe="=0.1.0"\n'
)
(project / "index.rs").write_text("pub fn run() -> String { rusterpret_test_f27_probe::asked() }\n")
(project / "src/main.rs").write_text('fn main() { print!("{}", f27_project::run()); }\n')
(case / "home/config.toml").write_text(f'[source.crates-io]\nreplace-with="vendored"\n[source.vendored]\ndirectory="{vendor}"\n')
environment = dict(os.environ, CARGO_HOME=str(case / "home"), HOME=str(case), PWD=str(project), RUSTERPRET_CACHE=str(case / "server-cache"))
subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=project, env=environment, check=True)
native = subprocess.check_output(
    ["cargo", "run", "--locked", "--offline", "--quiet", "--target-dir", str(case / "native-target")],
    cwd=project, env=environment, text=True,
)
assert native == "- - -", native
print("cargo run, nur Präsenzwerte:", native, flush=True)
env = dict(environment, DYLD_INSERT_LIBRARIES=str(root / "ports.dylib"), RUSTERPRET_TOKEN="synthetic-f27-local", RUSTERPRET_GATE="")
env.pop("CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER", None)
binary = root / "target/release/rusterpret"
for options in ([], ["--api"]):
    command = [str(binary), "serve", str(project), "--port", "27759", *options]
    with subprocess.Popen(command, cwd=project, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True) as process:
        try:
            deadline = time.monotonic() + 180
            while True:
                try:
                    with urllib.request.urlopen("http://127.0.0.1:27759/", timeout=120) as response:
                        printed = response.read().decode()
                        print("Optionen:", options, "HTTP:", response.status, "nur Präsenzwerte:", printed, flush=True)
                        assert response.status == 200 and printed == native
                    break
                except urllib.error.URLError as error:
                    if isinstance(error, urllib.error.HTTPError) or process.poll() is not None or time.monotonic() > deadline:
                        raise
                    time.sleep(0.1)
        finally:
            process.terminate()
            try:
                stdout, stderr = process.communicate(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                stdout, stderr = process.communicate(timeout=10)
            print(stdout, end="")
            print(stderr, end="")
