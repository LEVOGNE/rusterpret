import os
import socket
import subprocess
import sys
import threading
import time
import urllib.request


class HeldDelivery:
    def __init__(self, binary, site, port, gate_port):
        self.binary = binary
        self.site = site
        self.port = port
        self.gate_port = gate_port
        self.held = []
        self.answer = {}

    def gate(self, listener):
        while True:
            connection, _ = listener.accept()
            line = connection.makefile().readline().strip()
            if line.startswith("read ") and "pub/geheim.txt" in line and not self.held:
                self.held.append((line, connection))
            else:
                connection.sendall(b"go\n")
                connection.close()

    def get(self, path):
        address = f"http://127.0.0.1:{self.port}{path}"
        return urllib.request.urlopen(address, timeout=60).read().decode()

    def fetch(self):
        try:
            self.answer["file"] = self.get("/pub/geheim.txt")
        except Exception as error:
            self.answer["file"] = repr(error)

    def run(self):
        listener = socket.socket()
        listener.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        listener.bind(("127.0.0.1", self.gate_port))
        listener.listen(64)
        threading.Thread(target=self.gate, args=(listener,), daemon=True).start()
        environment = dict(
            os.environ,
            RUSTERPRET_GATE=f"127.0.0.1:{self.gate_port}",
            RUSTERPRET_GATE_READS="1",
            RUSTERPRET_CACHE=os.environ["TMPDIR"] + "/cache-race",
        )
        server = subprocess.Popen(
            [self.binary, "serve", ".", "--port", str(self.port)],
            cwd=self.site,
            env=environment,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
        )
        for line in server.stdout:
            if line.startswith("http://"):
                break
        reader = threading.Thread(target=self.fetch)
        reader.start()
        while not self.held:
            time.sleep(0.01)
        print("held:", self.held[0][0])
        print("page:", self.get("/umbau"))
        self.held[0][1].sendall(b"go\n")
        self.held[0][1].close()
        reader.join()
        print("answer of /pub/geheim.txt:", self.answer["file"])
        server.send_signal(2)
        server.wait(timeout=20)


if __name__ == "__main__":
    HeldDelivery(sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])).run()
