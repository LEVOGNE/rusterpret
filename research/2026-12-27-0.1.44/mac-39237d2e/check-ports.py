import os
import socket
import subprocess

first = int(os.environ["AZ5_PORT_FIRST"])
last = int(os.environ["AZ5_PORT_LAST"])
status = 0
for port in range(first,last+1):
    with socket.socket() as test:
        test.setsockopt(socket.SOL_SOCKET,socket.SO_REUSEADDR,1)
        try:
            test.bind(("127.0.0.1",port))
            test.listen(1)
        except OSError as error:
            status = 1
            print(f"127.0.0.1:{port} bind/listen failed, errno={error.errno}")
        else:
            print(f"127.0.0.1:{port} bind/listen OK")
check = subprocess.run(["lsof", "-nP", f"-iTCP:{first}-{last}", "-sTCP:LISTEN"],
                       capture_output=True,text=True)
if check.returncode == 0:
    status = 1
    print("lsof: a TCP listener remains")
elif check.returncode == 1 and not check.stdout and not check.stderr:
    print("lsof: no TCP listeners in assigned range")
else:
    status = 1
    print(f"lsof: error {check.returncode}")
raise SystemExit(status)
