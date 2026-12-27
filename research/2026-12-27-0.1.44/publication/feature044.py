import os
import subprocess
import sys
import time
from pathlib import Path


class Probe:
    PORT = 29737

    def __init__(self, work, programs):
        self.work, self.programs = Path(work), programs

    def served(self, binary, site, home, options):
        log = self.work / "feature.log"
        with log.open("w") as out:
            child = subprocess.Popen([binary, "serve", ".", "--port", str(self.PORT), *options], cwd=site, stdout=out, stderr=subprocess.STDOUT,
                                     env=dict(os.environ, CARGO_HOME=str(home), RUSTERPRET_CACHE=str(self.work / "cache"), RUSTERPRET_TOKEN="tok"))
        try:
            deadline = time.time() + 300
            while time.time() < deadline and "http://" not in log.read_text() and child.poll() is None:
                time.sleep(0.1)
            if child.poll() is not None:
                return f"the server ended: {log.read_text().strip()[-200:]}"
            body = self.work / "body.txt"
            told = subprocess.run(["curl", "-sS", "-m", "300", "-o", str(body), "-w", "%{http_code} %header{x-rusterpret-error-kind}", f"http://127.0.0.1:{self.PORT}/"],
                                  capture_output=True, text=True).stdout.strip()
            text = " ".join(body.read_text(errors="replace").split())
            kind = text.split("Kind: ", 1)[1].split(". ", 1)[0] if "Kind: " in text else text[:60]
            return f"{told}: {kind[:140]}"
        finally:
            child.terminate()
            child.wait()

    def all(self, cases):
        for name, site, home in cases:
            native = subprocess.run(["cargo", "run", "-q", "--offline", "--target-dir", str(Path(site).parent / "native")], cwd=site, capture_output=True, text=True,
                                    env=dict(os.environ, CARGO_HOME=home))
            print(f"== {name}: natively exit {native.returncode}, prints {native.stdout!r}")
            for binary in self.programs:
                version = subprocess.run([binary, "--version"], capture_output=True, text=True).stdout.strip()
                for options in ([], ["--api"]):
                    print(f"{version} {' '.join(options) or 'plain'}: {self.served(binary, site, home, options)}", flush=True)


T = os.environ["TMPDIR"]
quote = f"{T}/realquote/the file is a named pipe, a socket or a device and no file the compiler can read"
Probe(sys.argv[1], sys.argv[2:]).all([
    ("smallvec 1.13.2 with may_dangle", f"{T}/realtable2/smallvec-may_dangle/site", f"{T}/realtable2/smallvec-may_dangle/home"),
    ("smallvec 1.13.2 with specialization", f"{T}/realtable2/smallvec-specialization/site", f"{T}/realtable2/smallvec-specialization/home"),
    ("traitobject 0.1.0 in a cargo home named like the sentence about a special file", f"{T}/realquote/site", quote),
])
