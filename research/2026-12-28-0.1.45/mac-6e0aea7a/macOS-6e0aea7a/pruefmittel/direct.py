import os
from pathlib import Path
import subprocess
import sys
import urllib.request
from contextlib import contextmanager

root = Path(sys.argv[1])
project = root / "f26-project"
server_cwd = root / "f26-server"
for folder in [project / ".cargo", project / "src", server_cwd]:
    folder.mkdir(parents=True, exist_ok=True)
manifest = project / "Cargo.toml"
manifest.write_text('[package]\nname="pwd-control"\nversion="0.1.0"\nedition="2024"\n[lib]\npath="index.rs"\n')
(project / "index.rs").write_text('pub fn run() -> String { option_env!("PWD").unwrap_or("-").to_owned() }\n')
(project / "src/main.rs").write_text('fn main() { print!("{}", pwd_control::run()); }\n')
(project / ".cargo/config.toml").write_text(f'[env]\nPWD = {{ value = "{project}", force = true }}\n')

env = dict(os.environ, PWD=str(server_cwd), RUSTERPRET_CACHE=str(root / "direct-cache"))
native = subprocess.check_output(["cargo", "run", "--offline", "--quiet", "--target-dir", str(root / "direct-target")], cwd=project, env=env, text=True)
assert native == str(project), (native, project)
print("Startordner und Server-PWD:", server_cwd, flush=True)
print("Manifest:", manifest)
print("cargo run PWD:", native)

@contextmanager
def serve(options):
    local_env = dict(env, DYLD_INSERT_LIBRARIES=str(root / "ports.dylib"))
    local_env.pop("CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER", None)
    binary = root / "target/release/rusterpret"
    command = [str(binary), "serve", str(project), "--port", "27759", *options]
    with subprocess.Popen(command, cwd=server_cwd, env=local_env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True) as process:
        try:
            yield process
        finally:
            process.terminate()
            try:
                stdout, stderr = process.communicate(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                stdout, stderr = process.communicate(timeout=10)
            print(stdout, end="")
            print(stderr, end="")

for options in ([], ["--analysis-memory", "4096"]):
    with serve(options) as process:
        import time
        deadline = time.monotonic() + 180
        while True:
            try:
                response = urllib.request.urlopen("http://127.0.0.1:27759/", timeout=120)
                break
            except OSError:
                if process.poll() is not None or time.monotonic() > deadline:
                    raise
                time.sleep(0.1)
        with response:
            shown = response.read().decode()
            print("Optionen:", options, "HTTP:", response.status, "PWD:", shown, flush=True)
            assert response.status == 200 and shown == native
