import os
import shutil
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path


class Compare:
    CASES = range(20)
    INPUTS = (0, 1, 3, 6)

    def __init__(self, binary, port, place, source):
        self.binary = binary
        self.port = port
        self.place = Path(place)
        self.source = Path(source)
        shutil.rmtree(self.place, ignore_errors=True)
        (self.place / "site").mkdir(parents=True)
        shutil.copy(self.source, self.place / "site" / "threads.rs")

    def native(self):
        main = self.place / "native.rs"
        main.write_text(
            '#[path = "site/threads.rs"]\nmod threads;\n\nfn main() {\n'
            "    let mut arguments = std::env::args().skip(1);\n"
            "    let case: i32 = arguments.next().and_then(|text| text.parse().ok()).unwrap_or(0);\n"
            "    let x: i32 = arguments.next().and_then(|text| text.parse().ok()).unwrap_or(0);\n"
            '    print!("{}", threads::run(case, x));\n}\n'
        )
        built = subprocess.run(
            ["rustc", "--edition", "2024", "-C", "overflow-checks=on", "-C", "debug-assertions=on",
             "-o", str(self.place / "native"), str(main)],
            cwd=self.source.parent.parent.parent, capture_output=True, text=True,
        )
        if built.returncode != 0:
            sys.exit(built.stderr)
        answers = {}
        for case in self.CASES:
            for x in self.INPUTS:
                ran = subprocess.run([str(self.place / "native"), str(case), str(x)],
                                     capture_output=True, text=True, timeout=60)
                answers[(case, x)] = ran.stdout
        return answers

    def get(self, path):
        request = urllib.request.Request(f"http://127.0.0.1:{self.port}{path}")
        try:
            with urllib.request.urlopen(request, timeout=900) as answer:
                return answer.status, answer.headers.get("X-Rusterpret-Steps"), answer.read().decode()
        except urllib.error.HTTPError as error:
            return error.code, error.headers.get("X-Rusterpret-Error-Kind"), error.read().decode()

    def run(self, only):
        native = self.native()
        env = dict(os.environ, RUSTERPRET_CACHE=str(self.place / "cache"))
        log = open(self.place / "server.log", "w")
        child = subprocess.Popen([self.binary, "serve", str(self.place / "site"), "--port", str(self.port)],
                                 env=env, stdout=log, stderr=subprocess.STDOUT)
        different = 0
        try:
            for _ in range(200):
                try:
                    self.get("/")
                    break
                except OSError:
                    time.sleep(0.3)
            for (case, x), expected in native.items():
                if only and case not in only:
                    continue
                status, note, body = self.get(f"/threads?case={case}&x={x}")
                again = self.get(f"/threads?case={case}&x={x}")
                same = status == 200 and body == expected and again == (status, note, body)
                different += not same
                mark = "same" if same else "DIFFERENT"
                print(f"{mark} case {case} x {x}: {status} {note} {body[:300]!r}"
                      + ("" if same else f" native {expected!r}"))
        finally:
            child.terminate()
            child.wait()
        print(f"{different} different")


Compare(sys.argv[1], int(sys.argv[2]), sys.argv[3], sys.argv[4]).run(
    {int(case) for case in sys.argv[5:]}
)
