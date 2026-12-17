import os
import shutil
import statistics
import subprocess
import sys
import time
import urllib.request
from pathlib import Path


class Members:
    LIBRARIES = ["a", "b", "c", "d", "e"]
    SHAPES = {
        "paths": "five local libraries in a chain as path dependencies, no [workspace]",
        "members": "the same five libraries named as members of the workspace of the page",
        "pattern": "the same five libraries, and 200 folders with a package each below m/, members by the pattern m/*",
    }

    def __init__(self, work, port, rounds, programs):
        self.work = Path(work)
        self.port = int(port)
        self.rounds = int(rounds)
        self.programs = [triple.split("=", 2) for triple in programs]
        self.rows = []

    def environment(self, name):
        kept = {key: value for key, value in os.environ.items() if not key.startswith(("CARGO_", "RUST", "RUSTERPRET_"))}
        return kept | {"CARGO_HOME": str(self.work / "cargo-home"), "RUSTERPRET_CACHE": str(self.work / f"cache-{name}")}

    def package(self, name, needs=""):
        return f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n{needs}'

    def top(self, shape, extra):
        listed = {"paths": None, "members": [f'"{name}"' for name in self.LIBRARIES] + extra, "pattern": [f'"{name}"' for name in self.LIBRARIES] + ['"m/*"']}[shape]
        table = "" if listed is None else f'\n[workspace]\nmembers = [{", ".join(listed)}]\n'
        return self.package("page", f'\n[lib]\npath = "index.rs"\n{table}\n[dependencies]\na = {{ path = "a" }}\n')

    def lay(self, name, shape):
        site = self.work / f"site-{name}"
        (site / "src").mkdir(parents=True)
        (site / "Cargo.toml").write_text(self.top(shape, []))
        (site / "index.rs").write_text('pub fn run() -> String {\n    format!("{}", a::value())\n}\n')
        (site / "src/main.rs").write_text('fn main() {\n    println!("{}", page::run());\n}\n')
        (site / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "nightly-2026-11-14"\n')
        for index, library in enumerate(self.LIBRARIES):
            following = self.LIBRARIES[index + 1] if index + 1 < len(self.LIBRARIES) else None
            needs = f'\n[dependencies]\n{following} = {{ path = "../{following}" }}\n' if following else ""
            self.member(site, library, library, needs, f"{following}::value() + 1" if following else "1")
        self.member(site, "spare", "spare", "", "1")
        if shape == "pattern":
            for number in range(200):
                self.member(site, f"m/p{number:03d}", f"p{number:03d}", "", "1")
        done = subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=site, env=self.environment("native"), capture_output=True, text=True)
        if done.returncode != 0:
            raise SystemExit(done.stderr)
        return site

    def member(self, site, folder, name, needs, body):
        (site / folder / "src").mkdir(parents=True, exist_ok=True)
        (site / folder / "Cargo.toml").write_text(self.package(name, needs))
        (site / folder / "src/lib.rs").write_text(f"pub fn value() -> i32 {{\n    {body}\n}}\n")

    def get(self):
        began = time.perf_counter()
        with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/", timeout=120) as answer:
            body = answer.read().decode().strip()
        return (time.perf_counter() - began) * 1000, body

    def asked(self, name, expected):
        took, body = self.get()
        if body != expected:
            raise SystemExit(f"{name} answered {body!r} where {expected} is expected")
        return took

    def once(self, name, program, shape, site, round_number, kept):
        (site / "e/src/lib.rs").write_text("pub fn value() -> i32 {\n    1\n}\n")
        (site / "Cargo.toml").write_text(self.top(shape, []))
        extra = site / "m/extra"
        if extra.exists():
            shutil.rmtree(extra)
        subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=site, env=self.environment("native"), capture_output=True, text=True)
        log = self.work / f"serve-{name}.log"
        began = time.perf_counter()
        with open(log, "w") as out:
            child = subprocess.Popen([program, "serve", "--port", str(self.port)], cwd=site, env=self.environment(name), stdout=out, stderr=subprocess.STDOUT)
        try:
            while not any(line.startswith("http://") for line in log.read_text().splitlines()):
                if child.poll() is not None:
                    raise SystemExit(f"{name} ended: {log.read_text()}")
                time.sleep(0.002)
            started = (time.perf_counter() - began) * 1000
            first = self.asked(name, "5")
            same = [self.asked(name, "5") for _ in range(50)]
            (site / "e/src/lib.rs").write_text(f"pub fn value() -> i32 {{\n    {100 + round_number}\n}}\n")
            changed = self.asked(name, str(104 + round_number))
            joined = float("nan")
            if shape == "members":
                (site / "Cargo.toml").write_text(self.top(shape, ['"spare"']))
                joined = self.asked(name, str(104 + round_number))
            if shape == "pattern":
                self.member(site, "m/extra", "extra", "", "1")
                joined = self.asked(name, str(104 + round_number))
            if shape != "paths" and "name = \"spare\"" not in (site / "Cargo.lock").read_text() and "name = \"extra\"" not in (site / "Cargo.lock").read_text():
                raise SystemExit(f"{name}: the lockfile does not name the member that arrived")
        finally:
            child.terminate()
            child.wait(timeout=30)
        if kept:
            self.rows.append((name, round_number, started, first, statistics.median(same), changed, joined))

    def run(self):
        if self.work.exists():
            shutil.rmtree(self.work)
        (self.work / "cargo-home").mkdir(parents=True)
        sites = {name: self.lay(name, shape) for name, _, shape in self.programs}
        for name, program, shape in self.programs:
            self.once(name, program, shape, sites[name], 0, False)
        for round_number in range(1, self.rounds + 1):
            order = self.programs if round_number % 2 else list(reversed(self.programs))
            for name, program, shape in order:
                self.once(name, program, shape, sites[name], round_number, True)
        load = Path("/proc/loadavg").read_text().split()[0]
        lines = [f"a page and five local libraries in a chain (a uses b, b uses c, c uses d, d uses e), {self.rounds} rounds, the programs in turn, the order reversed every round; load at the end {load}"]
        lines += [f"{name}: {self.SHAPES[shape]}" for name, _, shape in self.programs]
        lines.append("program\tmeasure\tmedian ms\tp95 ms\tmin ms\tmax ms")
        labels = ["a start with the prepared standard library, until the address is printed", "the first request after it", "an unchanged request (median of 50 per round)", "the first request after a change in the leaf e", "the first request after a member arrived (in members, or as a folder below the pattern)"]
        for name, _, shape in self.programs:
            for column, label in enumerate(labels, 2):
                values = sorted(row[column] for row in self.rows if row[0] == name)
                if values[0] != values[0]:
                    continue
                p95 = values[min(len(values) - 1, round(0.95 * (len(values) - 1)))]
                lines.append(f"{name}\t{label}\t{statistics.median(values):.2f}\t{p95:.2f}\t{values[0]:.2f}\t{values[-1]:.2f}")
        (self.work / "report.txt").write_text("\n".join(lines) + "\n")
        (self.work / "raw.tsv").write_text("program\tround\tstart ms\tfirst request ms\tunchanged ms\tafter change ms\tafter a member arrived ms\n" + "".join("\t".join(str(round(value, 3)) if isinstance(value, float) else str(value) for value in row) + "\n" for row in self.rows))
        print("\n".join(lines))


if __name__ == "__main__":
    Members(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]).run()
