import json
import os
import re
import shutil
import subprocess
import sys
import time
import urllib.request
from pathlib import Path


class Inventory:
    CASES = range(1, 61)
    TOKEN = "inventory-token"
    DIAGNOSTICS = (
        ("crate", "pub fn run(x: i32) -> String {\n    probe_paths::third(x).to_string()\n}\n"),
        ("library", "pub fn run(x: i32) -> String {\n    let mut kept: Vec<i32> = Vec::new();\n    kept.push(\"a\");\n    x.to_string()\n}\n"),
    )

    def __init__(self, work, port):
        self.here = Path(__file__).resolve().parent
        self.work = Path(work).resolve()
        self.port = int(port)
        self.site = self.work / "site"
        self.home = self.work / "home"
        self.out = self.work / "out"

    def lay(self):
        if self.site.exists():
            return
        self.out.mkdir(parents=True)
        shutil.copytree(self.here / "project", self.site)
        shutil.copytree(self.here / "vendor", self.home / "vendor")
        (self.home / "config.toml").write_text(
            f'[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "{self.home}/vendor"\n'
        )
        os.symlink("/etc/hostname", self.site / "leads-out")
        subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=self.site, env=self.environment(), check=True)

    def environment(self, **more):
        kept = {name: value for name, value in os.environ.items() if not name.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        kept.update({"CARGO_HOME": str(self.home), "SECRET_PROBE": "geheim"})
        kept.update(more)
        return kept

    def restore(self):
        shutil.copy(self.here / "project" / "index.rs", self.site / "index.rs")
        shutil.copy(self.here / "project" / "mylib" / "src" / "lib.rs", self.site / "mylib" / "src" / "lib.rs")

    def native(self):
        self.restore()
        target = str(self.work / "native")
        lines = []
        for x in self.CASES:
            ran = subprocess.run(
                ["cargo", "run", "--locked", "--offline", "-q", "--target-dir", target, "--", str(x)],
                cwd=self.site, env=self.environment(), capture_output=True, text=True,
            )
            lines.append(f"{x}\t{ran.returncode}\t{json.dumps(ran.stdout[:1500])}")
        (self.out / "native.tsv").write_text("\n".join(lines) + "\n")

    def asked(self, mode, x):
        if mode == "plain":
            request = urllib.request.Request(f"http://127.0.0.1:{self.port}/?x={x}")
        else:
            request = urllib.request.Request(
                f"http://127.0.0.1:{self.port}/.rusterpret/api/run",
                data=json.dumps({"page": "/", "arguments": {"x": x}}).encode(),
                headers={"Authorization": f"Bearer {self.TOKEN}", "Content-Type": "application/json"},
            )
        try:
            with urllib.request.urlopen(request, timeout=120) as reply:
                status, body = reply.status, reply.read().decode("utf-8", "replace")
        except urllib.error.HTTPError as error:
            status, body = error.code, error.read().decode("utf-8", "replace")
        if mode == "plain":
            return status, body, "", None
        answer = json.loads(body)
        return answer["status"], answer["body"], answer.get("printed", ""), answer.get("error")

    def operated(self, operation, arguments):
        request = urllib.request.Request(
            f"http://127.0.0.1:{self.port}/.rusterpret/api/{operation}",
            data=json.dumps(arguments).encode(),
            headers={"Authorization": f"Bearer {self.TOKEN}", "Content-Type": "application/json"},
        )
        with urllib.request.urlopen(request, timeout=120) as reply:
            return reply.read().decode("utf-8", "replace")

    def served(self, name, binary, mode):
        self.restore()
        log = self.out / f"{name}-{mode}-server.txt"
        options = ["--api"] if mode == "api" else []
        with open(log, "w") as output:
            server = subprocess.Popen(
                [binary, "serve", ".", "--port", str(self.port), *options],
                cwd=self.site, stdout=output, stderr=subprocess.STDOUT,
                env=self.environment(RUSTERPRET_CACHE=str(self.work / f"cache-{name}"), RUSTERPRET_TOKEN=self.TOKEN),
            )
        try:
            deadline = time.time() + 600
            while "\nhttp://" not in log.read_text() and server.poll() is None and time.time() < deadline:
                time.sleep(0.2)
            refused = []
            for _ in range(12):
                status, body, _, _ = self.asked(mode, 0)
                found = re.search(r"Not supported yet:\n(.*?)\n\n", body, re.S)
                named = re.search(r"for ([A-Z_]+),", found.group(1)) if status == 501 and found else None
                if not named:
                    break
                refused.append(found.group(1).strip())
                for file in (self.site / "index.rs", self.site / "mylib" / "src" / "lib.rs"):
                    text = file.read_text()
                    text = text.replace(f'option_env!("{named.group(1)}")', 'Some("refused")').replace(f'env!("{named.group(1)}")', '"refused"')
                    file.write_text(text)
                time.sleep(0.3)
            (self.out / f"{name}-{mode}-refused.txt").write_text("\n".join(refused) + ("\n" if refused else ""))
            lines = []
            for x in self.CASES:
                status, body, printed, error = self.asked(mode, x)
                lines.append(f"{x}\t{status}\t{json.dumps(body[:1500])}\t{json.dumps(printed[:1500])}\t{json.dumps(error)}")
            for label, page in self.DIAGNOSTICS:
                (self.site / "index.rs").write_text(page)
                status, body, printed, error = self.asked(mode, 1)
                lines.append(f"diagnostic-{label}\t{status}\t{json.dumps(body[:3000])}\t{json.dumps(printed)}\t{json.dumps(error)}")
                if mode == "api":
                    lines.append(f"describe-{label}\t200\t{json.dumps(self.operated('describe', {'page': '/'}))}\t\"\"\tnull")
            (self.out / f"{name}-{mode}.tsv").write_text("\n".join(lines) + "\n")
            if mode == "api":
                (self.out / f"{name}-api-log.json").write_text(self.operated("log", {}))
        finally:
            server.terminate()
            server.wait()
            self.restore()

    def spellings(self, place):
        return [place, place.encode().hex(), place.replace("/", "|"), place[::-1]]

    def report(self, names):
        sysroot = subprocess.run(["rustc", "--print", "sysroot"], cwd=self.site, capture_output=True, text=True).stdout.strip()
        rows = lambda file: {line.split("\t")[0]: line for line in (self.out / file).read_text().splitlines()}
        native = rows("native.tsv")
        for name in names:
            plain = rows(f"{name}-plain.tsv")
            differing = [x for x in map(str, self.CASES) if json.loads(plain[x].split("\t")[2]).rstrip("\n") != json.loads(native[x].split("\t")[2]).rstrip("\n")]
            print(f"{name} without the interface: {len(self.CASES) - len(differing)} of {len(self.CASES)} bodies are those of cargo run; differing: {' '.join(differing)}")
            places = [("cargo home", str(self.home)), ("toolchain", sysroot), ("cache", str(self.work / f"cache-{name}"))]
            for part in (f"{name}-api.tsv", f"{name}-api-log.json"):
                text = (self.out / part).read_text()
                for label, place in places:
                    held = [x.split("\t")[0] for x in text.splitlines() if any(spelling in x or spelling in x.replace("\\\\", "\\") for spelling in self.spellings(place))]
                    print(f"{name} behind the interface, {part}: the {label} in {len(held)} lines: {' '.join(held[:70]) if part.endswith('tsv') else ''}")
        if len(names) == 2:
            first, second = (rows(f"{name}-plain.tsv") for name in names)
            changed = [x for x in first if first[x] != second.get(x)]
            print(f"without the interface, {names[0]} beside {names[1]}: {len(first) - len(changed)} of {len(first)} lines are the same bytes; differing: {' '.join(changed)}")

    @classmethod
    def main(cls):
        work, port, step = sys.argv[1], sys.argv[2], sys.argv[3]
        inventory = cls(work, port)
        inventory.lay()
        if step == "native":
            inventory.native()
        elif step == "serve":
            name, binary = sys.argv[4], sys.argv[5]
            for mode in ("plain", "api"):
                inventory.served(name, binary, mode)
        elif step == "report":
            inventory.report(sys.argv[4:])


Inventory.main()
