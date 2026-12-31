import os
import shutil
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path


class Steps:
    PAGES = {
        "fib.rs": (
            "x=20",
            "fn fib(n: i32) -> i32 {\n    if n < 2 { n } else { fib(n - 1) + fib(n - 2) }\n}\n\n"
            "pub fn run(x: i32) -> i32 {\n    fib(x)\n}\n",
        ),
        "output.rs": (
            "x=7",
            "pub fn run(x: i32) -> String {\n    for round in 0..x {\n        println!(\"round {round}\");\n    }\n"
            "    eprintln!(\"done {x}\");\n    format!(\"{x}\")\n}\n",
        ),
        "local.rs": (
            "x=5",
            "use std::cell::{Cell, RefCell};\n\nstruct Loud(i32);\n\nimpl Drop for Loud {\n    fn drop(&mut self) {\n"
            "        println!(\"dropped {}\", self.0);\n    }\n}\n\nthread_local! {\n    static COUNT: Cell<i32> = const { Cell::new(0) };\n"
            "    static KEPT: RefCell<Vec<i32>> = RefCell::new(Vec::new());\n    static LOUD: Loud = Loud(3);\n}\n\n"
            "pub fn run(x: i32) -> String {\n    for round in 0..x {\n        COUNT.with(|count| count.set(count.get() + round));\n"
            "        KEPT.with(|kept| kept.borrow_mut().push(round));\n    }\n    let loud = LOUD.with(|loud| loud.0);\n"
            "    format!(\"{} {:?} {loud}\", COUNT.with(Cell::get), KEPT.with(|kept| kept.borrow().clone()))\n}\n",
        ),
    }

    def __init__(self, binary, port, place):
        self.port = port
        self.place = Path(place)
        shutil.rmtree(self.place, ignore_errors=True)
        (self.place / "site").mkdir(parents=True)
        for name, (_, source) in self.PAGES.items():
            (self.place / "site" / name).write_text(source)
        env = dict(os.environ, RUSTERPRET_CACHE=str(self.place / "cache"))
        self.log = open(self.place / "server.log", "w")
        self.child = subprocess.Popen(
            [binary, "serve", str(self.place / "site"), "--port", str(port)],
            env=env,
            stdout=self.log,
            stderr=subprocess.STDOUT,
        )

    def get(self, path):
        request = urllib.request.Request(f"http://127.0.0.1:{self.port}{path}")
        try:
            with urllib.request.urlopen(request, timeout=900) as answer:
                return answer.status, answer.headers.get("X-Rusterpret-Steps"), answer.read().decode()
        except urllib.error.HTTPError as error:
            return error.code, error.headers.get("X-Rusterpret-Steps"), error.read().decode()

    def run(self):
        try:
            for _ in range(200):
                try:
                    self.get("/")
                    break
                except OSError:
                    time.sleep(0.3)
            for name, (query, _) in self.PAGES.items():
                for turn in range(2):
                    status, steps, body = self.get(f"/{name[:-3]}?{query}")
                    print(name, turn, status, steps, repr(body[:200]))
        finally:
            self.child.terminate()
            self.child.wait()
            print(repr((self.place / "server.log").read_text()[-1500:]))


Steps(sys.argv[1], int(sys.argv[2]), sys.argv[3]).run()
