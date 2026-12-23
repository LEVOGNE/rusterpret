import shutil
import socket
import sys


class Gate:
    def __init__(self, port, kind, swapped, target, log):
        self.kind = kind
        self.swapped = swapped
        self.target = target
        self.log = log
        self.done = False
        self.server = socket.socket()
        self.server.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self.server.bind(("127.0.0.1", port))
        self.server.listen(16)

    def note(self, text):
        with open(self.log, "a") as file:
            file.write(text + "\n")

    def run(self):
        while True:
            stream, _ = self.server.accept()
            line = stream.makefile("r").readline().strip()
            if line.startswith(self.kind) and not self.done:
                shutil.copyfile(self.swapped, self.target)
                self.done = True
                self.note(line + "  -> getauscht")
            else:
                self.note(line)
            stream.sendall(b"go\n")
            stream.close()


Gate(int(sys.argv[1]), sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5]).run()
