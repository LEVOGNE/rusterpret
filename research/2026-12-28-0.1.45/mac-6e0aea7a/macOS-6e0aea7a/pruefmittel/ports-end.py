from collections import Counter
import socket
import sys
import time
from pathlib import Path

log = Path(sys.argv[1])
rows = [tuple(map(int, line.split("\t"))) for line in log.read_text().splitlines()]
expected = range(27740, 27760)
assert rows and all(len(row) == 3 and row[2] in expected and row[1] in (0, row[2]) for row in rows)
tested = Counter(port for _, _, port in rows)
print("Erfolgreiche AF_INET-Bindungen:", len(rows))
print("Beobachtete Ports:", ", ".join(f"{p} ({count})" for p, count in sorted(tested.items())))
print("Bindungen außerhalb der Zuweisung: 0")

def listen(port, kind):
    with socket.socket(socket.AF_INET, kind) as listener:
        listener.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        listener.bind(("127.0.0.1", port))
        if kind == socket.SOCK_STREAM:
            listener.listen(1)

for port in expected:
    deadline = time.monotonic() + 10
    while True:
        try:
            listen(port, socket.SOCK_STREAM)
            listen(port, socket.SOCK_DGRAM)
            break
        except OSError:
            if time.monotonic() >= deadline:
                raise
            time.sleep(0.1)
    print(f"127.0.0.1:{port} frei (TCP/UDP)")
