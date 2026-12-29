import re
import socket
import sys
from pathlib import Path

root = Path(sys.argv[1])
proof = {}
for name, expected in (("preflight.binds", 2), ("acceptance.binds", 7)):
    lines = (root / "log" / name).read_text().splitlines()
    actual = []
    for line in lines:
        match = re.fullmatch(r"\d+ loopback 127\.0\.0\.1 requested=(\d+) bound=(\d+)", line)
        assert match, line
        request, bound = map(int, match.groups())
        assert 27080 <= bound <= 27099 and request in (0, bound), line
        actual.append((request, bound))
    assert len(actual) == expected, (name, actual)
    proof[name] = actual
assert proof["preflight.binds"][0] == (27099, 27099)
assert proof["preflight.binds"][1][0] == 0
assert all(request == 0 for request, _ in proof["acceptance.binds"])
for name, pairs in proof.items():
    print(f"{name}: {len(pairs)} checked log entries")
for port in range(27080, 27100):
    with socket.socket() as sock:
        sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        sock.bind(("127.0.0.1", port))
        sock.listen()
    print(f"127.0.0.1:{port} bind+listen free")
