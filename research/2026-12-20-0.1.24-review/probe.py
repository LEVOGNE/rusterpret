import argparse
import json
import os
import subprocess
import time
import urllib.error
import urllib.request
from pathlib import Path


class Probe:
    TOKEN = "review-token"
    SECRET = "geheim-4711"

    def __init__(self, given):
        self.given = given
        self.site = Path(given.site).resolve()
        self.out = Path(given.out)
        self.port = int(given.port)
        self.api = given.mode == "api"

    def environment(self):
        kept = {
            name: value
            for name, value in os.environ.items()
            if not name.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS", "GITHUB", "AZ5"))
        }
        kept.update(
            {
                "CARGO_HOME": self.given.home,
                "SECRET_PROBE": self.SECRET,
                "RUSTERPRET_CACHE": str(Path(self.given.cache).resolve()),
                "RUSTERPRET_TOKEN": self.TOKEN,
            }
        )
        for pair in self.given.env:
            name, _, value = pair.partition("=")
            kept[name] = value
        return kept

    def posted(self, operation, arguments):
        request = urllib.request.Request(
            f"http://127.0.0.1:{self.port}/.rusterpret/api/{operation}",
            data=json.dumps(arguments).encode(),
            headers={"Authorization": f"Bearer {self.TOKEN}", "Content-Type": "application/json"},
        )
        try:
            with urllib.request.urlopen(request, timeout=300) as reply:
                return reply.status, reply.read().decode("utf-8", "replace")
        except urllib.error.HTTPError as error:
            return error.code, error.read().decode("utf-8", "replace")

    def asked(self, x):
        if self.api:
            return self.posted("run", {"page": self.given.page, "arguments": {"x": x}})
        request = urllib.request.Request(f"http://127.0.0.1:{self.port}{self.given.page}?x={x}")
        try:
            with urllib.request.urlopen(request, timeout=300) as reply:
                return reply.status, reply.read().decode("utf-8", "replace")
        except urllib.error.HTTPError as error:
            return error.code, error.read().decode("utf-8", "replace")

    def spellings(self, needle):
        return {
            "plain": needle,
            "hex": needle.encode().hex(),
            "reversed": needle[::-1],
            "escaped": json.dumps(needle)[1:-1],
        }

    def run(self):
        log = self.out.with_suffix(".server.txt")
        options = ["--api"] if self.api else []
        started = time.time()
        with open(log, "w") as output:
            server = subprocess.Popen(
                [self.given.binary, "serve", self.given.served, "--port", str(self.port), *options],
                cwd=self.site,
                stdout=output,
                stderr=subprocess.STDOUT,
                env=self.environment(),
            )
        lines = []
        try:
            deadline = time.time() + 900
            while "\nhttp://" not in log.read_text() and server.poll() is None and time.time() < deadline:
                time.sleep(0.1)
            lines.append(f"started\t{server.pid}\t{round(time.time() - started, 2)} s")
            for x in range(1, self.given.cases + 1):
                began = time.time()
                status, body = self.asked(x)
                lines.append(f"{x}\t{status}\t{round((time.time() - began) * 1000)} ms\t{json.dumps(body[:6000])}")
            if self.api:
                for operation, arguments in (("describe", {"page": self.given.page}), ("log", {}), ("status", {})):
                    status, body = self.posted(operation, arguments)
                    lines.append(f"{operation}\t{status}\t-\t{json.dumps(body[:200000])}")
            if self.given.hold:
                Path(self.given.hold).write_text(str(server.pid))
                while Path(self.given.hold).exists() and server.poll() is None:
                    time.sleep(0.2)
        finally:
            server.terminate()
            try:
                server.wait(30)
            except subprocess.TimeoutExpired:
                server.kill()
                server.wait()
        self.out.write_text("\n".join(lines) + "\n")
        texts = {"answers": self.out.read_text()}
        if self.api:
            texts["server"] = log.read_text()
        found = []
        for label_needle in self.given.needle:
            label, _, needle = label_needle.partition("=")
            for where, text in texts.items():
                for spelling, wanted in self.spellings(needle).items():
                    rows = [row.split("\t")[0] for row in text.splitlines() if wanted in row or wanted in row.replace("\\\\", "\\")]
                    if rows:
                        found.append(f"FOUND\t{label}\t{spelling}\t{where}\t{' '.join(rows[:40])}")
        report = found or ["no needle found"]
        self.out.with_suffix(".found.txt").write_text("\n".join(report) + "\n")
        print("\n".join(report))

    @classmethod
    def main(cls):
        parser = argparse.ArgumentParser()
        for name in ("site", "home", "cache", "port", "binary", "mode", "out"):
            parser.add_argument(f"--{name}", required=True)
        parser.add_argument("--cases", type=int, default=0)
        parser.add_argument("--page", default="/")
        parser.add_argument("--served", default=".")
        parser.add_argument("--hold", default="")
        parser.add_argument("--env", action="append", default=[])
        parser.add_argument("--needle", action="append", default=[])
        cls(parser.parse_args()).run()


Probe.main()
