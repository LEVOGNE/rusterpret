import os, re, socket, subprocess
from pathlib import Path
d = Path(os.environ["D"])
raw = d/"raw"
assert "PASS:" in (raw/"product-driver.log").read_text()
assert len(list(raw.glob("*.http.json")))==16
for name in ["above","feature","k4","quote"]:
    assert re.search(r"test result: ok\. 1 passed; 0 failed;.*\n[\s\S]*exit=0", (raw/f"test-{name}.log").read_text())
assert not (raw/"ground-skips.log").read_text()
rows = (raw/"port-launch.log").read_text().splitlines()
assert len(rows) == 39 and all(re.fullmatch(r"pid=\d+ port=23920 original=0", row) for row in rows)
build = [line for line in (raw/"build.log").read_text().splitlines()
         if line.lstrip().startswith("Running") and "--crate-name rusterpret " in line]
assert len(build)==1 and "align-loops" not in build[0]
result = subprocess.run(["lsof","-nP","-iTCP:23920-23939","-sTCP:LISTEN"],capture_output=True,check=False)
assert result.returncode==1 and not result.stdout and not result.stderr,result
with (raw/"ports-final.log").open("w") as log:
    log.write("lsof: no TCP listeners on 23920–23939\n")
    for port in range(23920,23940):
        for kind in (socket.SOCK_STREAM,socket.SOCK_DGRAM):
            with socket.socket(socket.AF_INET,kind) as sock:
                if kind==socket.SOCK_STREAM:
                    sock.setsockopt(socket.SOL_SOCKET,socket.SO_REUSEADDR,1)
                sock.bind(("127.0.0.1",port))
                if kind==socket.SOCK_STREAM:
                    sock.listen()
        log.write(f"127.0.0.1:{port} TCP/UDP ready to bind, closed again\n")
with (raw/"integrity.log").open("w") as log:
    for binary in [d/"build/release/rusterpret",d/"locked/bin/rusterpret",d/"unlocked/bin/rusterpret"]:
        data=subprocess.check_output(["shasum","-a","256",str(binary)],text=True)
        log.write(f"{binary.relative_to(d)} {binary.stat().st_size} bytes {data.split()[0]}\n")
    assert not subprocess.check_output(["git","-C",str(d/"src"),"status","--porcelain"])
    log.write("clean checkout; release rustc invocation count=1; align-loops absent\n")
