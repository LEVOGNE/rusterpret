import os, socket, subprocess, sys
first = int(os.environ["AZ5_PORT_FIRST"])
last = int(os.environ["AZ5_PORT_LAST"])
assert (first, last) == (21660, 21679)
failed = False
for port in range(first, last + 1):
    p = subprocess.run(["/usr/sbin/lsof", "-nP", f"-iTCP:{port}", "-sTCP:LISTEN"],
                       capture_output=True, text=True)
    try:
        with socket.socket() as sock:
            sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            sock.bind(("127.0.0.1", port))
        bind = "frei"
    except OSError as exc:
        bind = str(exc)
    print(sys.argv[1], port, "lsof", p.returncode, "loopback", bind)
    failed |= p.returncode != 1 or bool(p.stdout or p.stderr) or bind != "frei"
sys.exit(int(failed))
