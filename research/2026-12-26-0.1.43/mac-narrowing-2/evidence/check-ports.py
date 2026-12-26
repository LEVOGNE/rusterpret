import os
import socket
import subprocess

first = int(os.environ["AZ5_PORT_FIRST"])
last = int(os.environ["AZ5_PORT_LAST"])
print(f"Assigned TCP port range: {first}-{last}")
result = subprocess.run(["/usr/sbin/lsof", "-nP", f"-iTCP:{first}-{last}", "-sTCP:LISTEN"],
                        capture_output=True, text=True)
assert result.returncode == 1 and not result.stdout and not result.stderr, result
print("lsof exit 1, empty output")
for port in range(first, last + 1):
    with socket.socket() as test:
        test.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        test.bind(("127.0.0.1", port))
        print(f"127.0.0.1:{port} bind available")
