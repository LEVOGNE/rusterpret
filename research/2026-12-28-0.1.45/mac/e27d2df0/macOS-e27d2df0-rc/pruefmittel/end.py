from pathlib import Path
import re
import socket
import subprocess
import sys

base = Path(sys.argv[1])
raw = base / "raw"
for name in ("probe", "exact", "suite", "unix-recheck", "redo"):
    lines = (raw / f"{name}.binds").read_text().splitlines()
    assert len(lines) >= {"probe": 1, "exact": 5, "suite": 1, "unix-recheck": 4, "redo": 1}[name]
    for line in lines:
        match = re.fullmatch(r"\d+ loopback 127\.0\.0\.1 requested=(\d+) bound=(\d+)", line)
        assert match, line
        requested, port = (int(group) for group in match.groups())
        assert 23040 <= port <= 23059 and requested in {0, port}, line
    print(f"{name}: {len(lines)} Bindungen im Loopback-Bereich 23040–23059")
for arguments in (["-iTCP:23040-23059", "-sTCP:LISTEN"], ["-iUDP:23040-23059"]):
    listed = subprocess.run(["/usr/sbin/lsof", "-nP", *arguments], text=True, capture_output=True)
    assert listed.returncode == 1 and not listed.stdout and not listed.stderr, (listed.returncode, listed.stderr)
for kind in (socket.SOCK_STREAM, socket.SOCK_DGRAM):
    for port in range(23040, 23060):
        with socket.socket(socket.AF_INET, kind) as check:
            if kind == socket.SOCK_STREAM:
                check.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            check.bind(("127.0.0.1", port))
print("TCP und UDP: alle 20 zugewiesenen Loopback-Ports wieder bindbar.")
