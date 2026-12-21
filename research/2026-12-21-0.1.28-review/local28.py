import os
import subprocess
import sys
import time
import urllib.request
from pathlib import Path


class Local:
    MANIFEST = '[package]\nname = "localed"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nmylib = { path = "mylib" }\n'
    LIBRARY = '[package]\nname = "mylib"\nversion = "0.1.0"\nedition = "2024"\n'
    PAGE = 'pub fn run(x: i32) -> String {\n    let mut kept: Vec<i32> = (0..x).collect();\n    kept.sort_by(|a, b| b.cmp(a));\n    format!("{:?} {}", kept, mylib::next(x))\n}\n'
    OTHER = 'pub fn run(x: i32) -> String {\n    format!("{:>6}|{:?}", x, Some(x))\n}\n'

    def __init__(self, work, binary, port, rounds):
        self.work, self.binary, self.port, self.rounds = Path(work), binary, port, rounds
        self.site = self.work / "site"

    def put(self, name, text):
        (self.site / name).parent.mkdir(parents=True, exist_ok=True)
        (self.site / name).write_text(text)

    def library(self, step):
        self.put("mylib/src/lib.rs", f"pub fn next(start: i32) -> i32 {{\n    start + {step}\n}}\n")

    def get(self, page):
        begun = time.perf_counter()
        with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/{page}?x=5", timeout=300) as reply:
            body = reply.read().decode()
        return body, (time.perf_counter() - begun) * 1000

    def run(self):
        self.put("Cargo.toml", self.MANIFEST)
        self.put("index.rs", self.PAGE)
        self.put("other.rs", self.OTHER)
        self.put("mylib/Cargo.toml", self.LIBRARY)
        self.put("src/main.rs", "fn main() {}\n")
        self.library(1)
        environment = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        environment["RUSTERPRET_CACHE"] = str(self.work / "cache")
        log = self.work / "server.txt"
        with open(log, "w") as output:
            server = subprocess.Popen([self.binary, "serve", ".", "--port", str(self.port)], cwd=self.site, stdout=output, stderr=subprocess.STDOUT, env=environment, start_new_session=True)
        try:
            while "\nhttp://" not in log.read_text():
                time.sleep(0.05)
            self.get("")
            self.get("other")
            wrong = 0
            for step in range(2, 2 + self.rounds):
                self.library(step)
                body, _ = self.get("")
                wrong += not body.endswith(f" {5 + step}")
                self.get("other")
                self.put("other.rs", self.OTHER.replace("{:>6}", "{:>%d}" % (6 + step % 3)))
                self.get("other")
        finally:
            import signal
            os.killpg(server.pid, signal.SIGTERM)
            server.wait(30)
        lines = [line for line in log.read_text().splitlines() if line.startswith("prepared index.rs") or line.startswith("prepared other.rs")]
        index = [line for line in lines if "index.rs" in line][1:]
        other = [line for line in lines if "other.rs" in line][1:]
        ms = lambda chosen: sorted(int(line.split(" in ")[1].split(" ms")[0]) for line in chosen)
        kept = lambda chosen: sorted({line.split("(ready, ")[1].split(" library")[0] for line in chosen})
        print(f"{Path(self.binary).name}: wrong {wrong}; index.rs after a save of the library: median {ms(index)[len(index)//2]} ms, kept {kept(index)}; other.rs saved: median {ms(other)[len(other)//2]} ms, kept {kept(other)}")


Local(sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])).run()
