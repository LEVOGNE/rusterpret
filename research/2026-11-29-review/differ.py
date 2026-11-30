import base64
import http.client
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import time


class Differ:
    MAIN = (
        "\nfn main() {\n"
        "    let x: i32 = std::env::args().nth(1).and_then(|text| text.parse().ok()).unwrap_or(0);\n"
        "    let answer = run(x).to_string();\n"
        "    let _ = std::fs::write(std::env::args().nth(2).unwrap_or_default(), answer);\n"
        "}\n"
    )
    FLAGS = ["--edition", "2024", "-C", "overflow-checks=on", "-C", "debug-assertions=on", "-A", "warnings"]
    NOTE = "note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n"
    TOKEN = "differ-token"
    TOOLCHAIN = "+nightly-2026-11-14"

    def __init__(self, binary, port, work):
        self.binary = binary
        self.port = int(port)
        self.work = pathlib.Path(work)
        self.site = self.work / "site"
        self.native = self.work / "native"
        self.server = None
        self.width = 100000

    def prepare(self, pages):
        for folder in (self.site, self.native):
            folder.mkdir(parents=True, exist_ok=True)
        (self.site / "index.rs").write_text("pub fn run(x: i32) -> i32 {\n    x\n}\n")
        for page in pages:
            shutil.copy(page, self.site / page.name)
            for data in page.parent.iterdir():
                if data.is_file() and data.suffix != ".rs":
                    shutil.copy(data, self.site / data.name)
                    shutil.copy(data, self.native / data.name)

    def start(self):
        environment = dict(os.environ, RUSTERPRET_TOKEN=self.TOKEN, RUSTERPRET_CACHE=str(self.work / "cache"))
        log = open(self.work / "server.log", "w")
        self.server = subprocess.Popen(
            [self.binary, "serve", str(self.site), "--port", str(self.port), "--api"],
            stdout=log,
            stderr=log,
            env=environment,
        )
        for _ in range(600):
            try:
                connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=2)
                connection.request("GET", "/?x=1")
                connection.getresponse().read()
                return
            except OSError:
                time.sleep(0.1)
        raise SystemExit("the server did not start, see " + str(self.work / "server.log"))

    def stop(self):
        if self.server is not None:
            self.server.terminate()
            self.server.wait()

    def told(self, text):
        steady = re.sub(r"thread '([^']*)' \(\d+\) panicked at ", r"thread '\1' panicked at ", text)
        return steady.replace(self.NOTE, "")

    def built(self, page):
        source = self.native / page.name
        source.write_text(page.read_text() + self.MAIN)
        binary = self.native / page.stem
        done = subprocess.run(
            ["rustc", self.TOOLCHAIN, *self.FLAGS, page.name, "-o", str(binary)],
            cwd=self.native,
            capture_output=True,
            text=True,
        )
        return binary if done.returncode == 0 else done.stderr

    def natively(self, binary, x):
        answer = self.native / "answer"
        answer.unlink(missing_ok=True)
        with open(self.native / "output", "wb") as merged:
            try:
                done = subprocess.run([str(binary), str(x), str(answer)], stdout=merged, stderr=subprocess.STDOUT, timeout=60)
                code = done.returncode
            except subprocess.TimeoutExpired:
                code = "timeout"
        printed = (self.native / "output").read_bytes().decode("utf-8", "replace")
        body = answer.read_bytes().decode("utf-8", "replace") if answer.exists() else None
        return {"ended": "ok" if code == 0 else f"exit {code}", "body": body, "printed": self.told(printed)}

    def interpreted(self, page, x):
        connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=120)
        body = json.dumps({"page": "/" + page.stem, "arguments": {"x": x}})
        headers = {"Authorization": "Bearer " + self.TOKEN, "Content-Type": "application/json"}
        connection.request("POST", "/.rusterpret/api/run", body=body, headers=headers)
        answer = json.loads(connection.getresponse().read())
        if "status" not in answer:
            return {"ended": "no answer", "body": json.dumps(answer), "printed": ""}
        kind = answer["headers"].get("X-Rusterpret-Error")
        ended = "ok" if answer["status"] == 200 else f"{answer['status']} {kind}"
        text = answer["body"]
        if answer["encoding"] == "base64":
            text = base64.b64decode(text).decode("utf-8", "replace")
        return {
            "ended": ended,
            "body": text if answer["status"] == 200 else None,
            "detail": None if answer["status"] == 200 else text,
            "printed": self.told(answer["printed"]),
        }

    def same(self, native, interpreted):
        if native["ended"] == "ok":
            return interpreted["ended"] == "ok" and native["body"] == interpreted["body"] and native["printed"] == interpreted["printed"]
        if native["ended"] == "exit 101":
            return interpreted["ended"] == "500 runtime" and native["printed"] == interpreted["printed"]
        return False

    def compare(self, page, inputs):
        binary = self.built(page)
        if isinstance(binary, str):
            print(f"{page.name}: native Rust does not compile it\n{binary}")
            return 0
        differences = 0
        for x in inputs:
            native = self.natively(binary, x)
            interpreted = self.interpreted(page, x)
            if self.same(native, interpreted):
                print(f"{page.name} x={x}: same ({native['ended']}, {len(native['printed'])} bytes printed)")
            else:
                differences += 1
                print(f"{page.name} x={x}: DIFFERENT")
                print("  native:      " + json.dumps(native, ensure_ascii=False)[: self.width])
                print("  interpreted: " + json.dumps(interpreted, ensure_ascii=False)[: self.width])
        return differences

    @classmethod
    def main(cls, arguments):
        if len(arguments) < 4:
            raise SystemExit("usage: differ.py <rusterpret binary> <port> <work folder> <page.rs>... [--inputs=-7,0,1,39] [--width=400]")
        inputs = [-7, 0, 1, 39]
        pages = []
        width = 100000
        for argument in arguments[3:]:
            if argument.startswith("--inputs="):
                inputs = [int(text) for text in argument.split("=", 1)[1].split(",")]
            elif argument.startswith("--width="):
                width = int(argument.split("=", 1)[1])
            else:
                pages.append(pathlib.Path(argument).resolve())
        differ = cls(*arguments[:3])
        differ.width = width
        differ.prepare(pages)
        differ.start()
        try:
            differences = sum(differ.compare(page, inputs) for page in pages)
        finally:
            differ.stop()
        print(f"{differences} differences in {len(pages)} pages")
        return 1 if differences else 0


sys.exit(Differ.main(sys.argv[1:]))
