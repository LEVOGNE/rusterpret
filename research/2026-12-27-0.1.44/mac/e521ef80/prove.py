import os, subprocess, select
from pathlib import Path
d = Path(os.environ["D"])
env = dict(os.environ, RUSTERPRET_CACHE=str(d/"proof-cache"))
page = d/"proof.rs"
page.write_text("pub fn run() -> i32 { 42 }\n")
p = subprocess.Popen([os.environ["RUSTERPRET_BINARY"], "serve", str(page), "--port", "0"], env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, start_new_session=True)
try:
    output = b""
    while b"http://127.0.0.1:23920/" not in output:
        if not select.select([p.stdout], [], [], 90)[0]:
            raise TimeoutError("no announcement")
        chunk = os.read(p.stdout.fileno(), 4096)
        if not chunk:
            raise RuntimeError(output)
        output += chunk
    with (d/"raw/proof.log").open("wb") as file:
        file.write(output)
        file.write(subprocess.check_output(["lsof","-a","-p",str(p.pid),"-nP","-iTCP:23920","-sTCP:LISTEN"]))
finally:
    p.terminate()
    p.wait(timeout=10)
