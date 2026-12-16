import os
import re
import signal
import subprocess
import sys
import threading
import time


class Guard:
    SOURCE = "$TMPDIR/delta/src/main.rs"

    def __init__(self):
        text = open(self.SOURCE).read()
        found = re.search(r'const GUARD: &\'static str = "((?:[^"\\]|\\.)*)";', text)
        self.script = found.group(1).replace('\\"', '"').replace("\\\\", "\\")

    def start(self, arguments):
        return subprocess.Popen(
            ["/bin/sh", "-c", self.script, "rusterpret-cargo", *arguments],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
            process_group=0)

    @staticmethod
    def group(leader):
        listed = subprocess.run(["ps", "-eo", "pid,pgid,args"], capture_output=True, text=True).stdout
        return [line.strip() for line in listed.splitlines() if line.split()[1:2] == [str(leader)]]

    @staticmethod
    def named(part):
        listed = subprocess.run(["ps", "-eo", "pid,pgid,args"], capture_output=True, text=True).stdout
        return [line.split() for line in listed.splitlines() if part in line and "ps -eo" not in line]

    def run(self):
        print("GUARD:", self.script, flush=True)
        process = self.start(["/bin/sh", "-c", "echo out; echo err >&2; exit 7"])
        out, err = process.stdout.read(), process.stderr.read()
        process.wait()
        print("exit code", process.returncode, out, err, flush=True)

        process = self.start(["/bin/sh", "-c", "kill -SEGV $$"])
        process.stdout.read()
        process.wait()
        print("program ended by SIGSEGV ->", process.returncode, flush=True)

        process = self.start(["/bin/sh", "-c", "head -c 50000000 /dev/zero; head -c 20000000 /dev/zero >&2; exit 3"])
        sizes = {}
        readers = [threading.Thread(target=lambda name=name, pipe=pipe: sizes.__setitem__(name, len(pipe.read())))
                   for name, pipe in (("out", process.stdout), ("err", process.stderr))]
        [reader.start() for reader in readers]
        [reader.join() for reader in readers]
        process.wait()
        print("large output", process.returncode, sizes, flush=True)

        process = self.start(["/bin/sh", "-c", "ls -l /proc/$$/fd | awk '{print $9,$10,$11}' | tr '\\n' ';'"])
        out = process.stdout.read()
        process.wait()
        print("descriptors of the program:", out.decode(), flush=True)

        process = self.start(["/bin/sh", "-c", "sleep 300 & sleep 301 & setsid sleep 302 & wait"])
        time.sleep(0.5)
        print("group before the end of the pipe:", len(self.group(process.pid)), flush=True)
        began = time.time()
        process.stdin.close()
        process.wait()
        print("after the end of the pipe: returncode", process.returncode, "in %.3f s" % (time.time() - began))
        time.sleep(0.3)
        print("group afterwards:", self.group(process.pid))
        escaped = self.named("sleep 302")
        print("a grandchild with setsid escaped:", escaped, flush=True)
        for line in escaped:
            os.kill(int(line[0]), signal.SIGKILL)

        process = self.start(["/bin/sh", "-c", "cat; echo read-ended"])
        out = process.stdout.read()
        process.wait()
        print("a program that reads its standard input:", process.returncode, out, flush=True)

        process = self.start(["/bin/true"])
        process.stdout.read()
        process.wait()
        time.sleep(0.2)
        print("normal end", process.returncode, "left:", self.group(process.pid), flush=True)

        process = self.start(["sleep", "303"])
        time.sleep(0.3)
        os.kill(process.pid, signal.SIGTERM)
        process.wait()
        time.sleep(0.3)
        left = self.named("sleep 303")
        print("the shell itself ended by SIGTERM:", process.returncode, "left:", left, flush=True)
        for line in left:
            os.kill(int(line[0]), signal.SIGKILL)

        process = self.start(["sleep", "304"])
        time.sleep(0.3)
        os.kill(process.pid, signal.SIGKILL)
        process.wait()
        time.sleep(0.5)
        left = self.named("sleep 304")
        print("the shell itself ended by SIGKILL, pipe still open:", process.returncode, "left:", left, flush=True)
        process.stdin.close()
        time.sleep(0.5)
        left = self.named("sleep 304")
        print("then the pipe closes: left:", left, flush=True)
        for line in left:
            os.kill(int(line[0]), signal.SIGKILL)


Guard().run()
