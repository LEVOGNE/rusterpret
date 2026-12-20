import json
import os
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path


class Same:
    TOKEN = "same-token"
    PAGES = {
        "plain.rs": "pub fn run(x: i32) -> i32 {\n    x * 2\n}\n",
        "warned.rs": "pub fn run(x: i32) -> i32 {\n    let unused = 4;\n    x * 2\n}\n",
        "wrong.rs": "pub fn run(x: i32) -> i32 {\n    let text: &str = x;\n    x\n}\n",
        "beyond.rs": "pub async fn later() -> i32 {\n    1\n}\n\npub fn run(x: i32) -> i32 {\n    let _ = later();\n    x\n}\n",
        "moduled.rs": "mod helper;\n\npub fn run(x: i32) -> i32 {\n    helper::twice(x)\n}\n",
        "helper.rs": "pub fn twice(x: i32) -> i32 {\n    let spare = 1;\n    x * 2\n}\n",
        "panics.rs": "pub fn run(x: i32) -> i32 {\n    let values = [1, 2, 3];\n    values[x as usize]\n}\n",
        "dead.rs": "fn never() {}\n\n#[deprecated]\nfn old() -> i32 {\n    1\n}\n\npub fn run(x: i32) -> i32 {\n    old() + x\n}\n",
    }
    ASKED = [("plain", 3), ("warned", 3), ("wrong", 3), ("beyond", 3), ("moduled", 3), ("panics", 7), ("panics", 1), ("dead", 2)]

    def __init__(self, work, port, programs):
        self.work, self.port = Path(work).resolve(), int(port)
        self.programs = [pair.split("=", 1) for pair in programs]

    def call(self, operation, given):
        request = urllib.request.Request(
            f"http://127.0.0.1:{self.port}/.rusterpret/api/{operation}",
            data=json.dumps(given).encode(),
            headers={"Authorization": f"Bearer {self.TOKEN}", "Content-Type": "application/json"},
        )
        try:
            with urllib.request.urlopen(request, timeout=120) as reply:
                return json.loads(reply.read())
        except urllib.error.HTTPError as error:
            return {"http": error.code, "body": error.read().decode(errors="replace")}

    @staticmethod
    def cleaned(value):
        if isinstance(value, dict):
            return {key: Same.cleaned(item) for key, item in value.items() if key.lower() not in ("x-rusterpret-time", "date", "elapsed", "took", "spent", "ms")}
        if isinstance(value, list):
            return [Same.cleaned(item) for item in value]
        return value

    def answers(self, tag, program):
        site = self.work / f"site-{tag}"
        site.mkdir(parents=True, exist_ok=True)
        for name, text in self.PAGES.items():
            (site / name).write_text(text)
        log = self.work / f"server-{tag}.txt"
        environment = {name: value for name, value in os.environ.items() if not name.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        environment.update(RUSTERPRET_CACHE=str(self.work / f"cache-{tag}"), RUSTERPRET_TOKEN=self.TOKEN)
        with open(log, "w") as output:
            server = subprocess.Popen([program, "serve", ".", "--port", str(self.port), "--api"], cwd=site, stdout=output, stderr=subprocess.STDOUT, env=environment)
        while "\nhttp://" not in log.read_text() and server.poll() is None:
            time.sleep(0.05)
        found = []
        try:
            for page, x in self.ASKED:
                found.append((page, x, self.cleaned(self.call("run", {"page": f"/{page}", "arguments": {"x": x}}))))
            self.call("write", {"file": "helper.rs", "content": self.PAGES["helper.rs"].replace("x * 2", "x * 3")})
            found.append(("moduled after a save", 3, self.cleaned(self.call("run", {"page": "/moduled", "arguments": {"x": 3}}))))
            self.call("write", {"file": "wrong.rs", "content": self.PAGES["plain.rs"]})
            found.append(("wrong corrected", 3, self.cleaned(self.call("run", {"page": "/wrong", "arguments": {"x": 3}}))))
            found.append(("check warned", 0, self.cleaned(self.call("check", {"page": "/warned"}))))
        finally:
            server.terminate()
            server.wait()
        return found, log.read_text()

    def run(self):
        results = [(tag, *self.answers(tag, program)) for tag, program in self.programs]
        (first_tag, first, first_log), (second_tag, second, second_log) = results
        differing = 0
        for (page, x, left), (_, _, right) in zip(first, second):
            same = left == right
            differing += not same
            print(f"{page} x={x}: {'same' if same else 'DIFFERENT'}; {json.dumps(left)[:300]}", flush=True)
            if not same:
                print(f"  {second_tag}: {json.dumps(right)[:600]}", flush=True)
        strip = lambda text: [line for line in text.splitlines() if " ms" not in line and not line.startswith("http://")]
        print(f"server log lines without times the same: {strip(first_log) == strip(second_log)}")
        if strip(first_log) != strip(second_log):
            print("--", first_tag, *strip(first_log), sep="\n")
            print("--", second_tag, *strip(second_log), sep="\n")
        print(f"differing answers: {differing} of {len(first)}")


Same(sys.argv[1], sys.argv[2], sys.argv[3:]).run()
