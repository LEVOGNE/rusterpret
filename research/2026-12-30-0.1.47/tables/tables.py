import http.client
import os
import shutil
import signal
import subprocess
import sys
import time
from pathlib import Path


class Probe:
    PORT = 29735
    FLAGS = ["--edition", "2024", "-C", "overflow-checks=on", "-C", "debug-assertions=on", "-A", "warnings"]
    WRAPPER = "\npub fn run() -> i32 {\n    let _ = main();\n    0\n}\n"
    MAIN = "\nfn main() {\n    let x: i32 = std::env::args().nth(1).and_then(|text| text.parse().ok()).unwrap_or(0);\n    let answer = run(x).to_string();\n    let _ = std::fs::write(std::env::args().nth(2).unwrap_or_default(), answer);\n}\n"
    INPUTS = [-7, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 39]

    def __init__(self, root, work, binary, label):
        self.root, self.work, self.binary, self.label = Path(root), Path(work), binary, label
        shutil.rmtree(self.work, ignore_errors=True)
        (self.work / "site").mkdir(parents=True)
        (self.work / "native").mkdir()

    def asked(self, path):
        connection = http.client.HTTPConnection("127.0.0.1", self.PORT, timeout=120)
        connection.request("GET", path)
        reply = connection.getresponse()
        body = reply.read().decode(errors="replace")
        connection.close()
        return reply.status, reply.getheader("x-rusterpret-error") or "", body

    def built(self, source, name):
        binary = self.work / "native" / name
        subprocess.run(["rustc", *self.FLAGS, str(source), "-o", str(binary)], cwd=self.root, check=True, capture_output=True)
        return binary

    def run(self):
        site = self.work / "site"
        (site / "index.rs").write_text("pub fn run(x: i32) -> i32 {\n    x * 2\n}\n")
        suite = {}
        for case in ("int-abs-overflow.rs", "issue-8460.rs"):
            source = next(self.root.glob(f"tests/**/{case}"))
            suite[case] = source
            (site / case).write_text(source.read_text() + self.WRAPPER)
        page = self.root / "tests/review/pages/d02-environment.rs"
        (site / "d02-environment.rs").write_text(page.read_text())
        whole = self.work / "native" / "d02-main.rs"
        whole.write_text(page.read_text() + self.MAIN)
        with (self.work / "server.log").open("w") as log:
            server = subprocess.Popen([self.binary, "serve", str(site), "--port", str(self.PORT)], env=dict(os.environ, RUSTERPRET_CACHE=str(self.work / "cache")), stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
        try:
            while "http://" not in (self.work / "server.log").read_text():
                time.sleep(0.1)
            print(f"== {self.label}")
            for case, source in suite.items():
                native = subprocess.run([str(self.built(source, case[:-3]))], capture_output=True, text=True, cwd=self.work / "native")
                status, kind, body = self.asked(f"/{case[:-3]}")
                print(f"{case}: native exit {native.returncode}, stdout {native.stdout!r}, panics on stderr {native.stderr.count('panicked at')}; interpreted {status} {kind} {body[:160]!r}")
            binary = self.built(whole, "d02")
            for x in self.INPUTS:
                answer = self.work / "native" / "answer"
                answer.unlink(missing_ok=True)
                ran = subprocess.run([str(binary), str(x), str(answer)], capture_output=True, text=True, stdin=subprocess.DEVNULL, cwd=self.work / "native")
                native = answer.read_text() if answer.exists() else f"exit {ran.returncode}"
                status, kind, body = self.asked(f"/d02-environment?x={x}")
                print(f"d02 x={x}: native {native!r}; interpreted {status} {kind} {body[:150]!r}; {'same' if (status, body) == (200, native) else 'DIFFERENT'}")
        finally:
            os.killpg(server.pid, signal.SIGTERM)
            server.wait()


Probe(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]).run()
