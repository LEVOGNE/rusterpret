import os
import shutil
import statistics
import subprocess
import sys
import time
import urllib.request
from pathlib import Path


class Five:
    LIBRARIES = ["a", "b", "c", "d", "e"]

    def __init__(self, work, port, rounds, vendor, programs):
        self.vendor = vendor
        self.work = Path(work)
        self.port = int(port)
        self.rounds = int(rounds)
        self.programs = [pair.split("=", 1) for pair in programs]
        self.site = self.work / "site"
        self.rows = []

    def environment(self, name):
        kept = {key: value for key, value in os.environ.items() if not key.startswith(("CARGO_", "RUST", "RUSTERPRET_"))}
        return kept | {"CARGO_HOME": str(self.work / "cargo-home"), "RUSTERPRET_CACHE": str(self.work / f"cache-{name}")}

    def leaf(self, value):
        (self.site / "e/src/lib.rs").write_text(f"pub fn value() -> i32 {{\n    {value}\n}}\n")

    def lay(self):
        if self.work.exists():
            shutil.rmtree(self.work)
        (self.work / "cargo-home").mkdir(parents=True)
        if self.vendor != "-":
            (self.work / "cargo-home/config.toml").write_text(f'[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "{self.vendor}"\n')
        (self.site / "src").mkdir(parents=True)
        dependencies = "".join(f'{name} = {{ path = "{name}" }}\n' for name in self.LIBRARIES[:1])
        if self.vendor != "-":
            dependencies += "\n[target.'cfg(windows)'.dependencies]\nrusterpret-test-inner = \"0.1\"\n"
        (self.site / "Cargo.toml").write_text(f'[package]\nname = "page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\n{dependencies}')
        (self.site / "index.rs").write_text('pub fn run() -> String {\n    format!("{}", a::value())\n}\n')
        (self.site / "src/main.rs").write_text('fn main() {\n    println!("{}", page::run());\n}\n')
        (self.site / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "nightly-2026-11-14"\n')
        for index, name in enumerate(self.LIBRARIES):
            folder = self.site / name / "src"
            folder.mkdir(parents=True)
            following = self.LIBRARIES[index + 1] if index + 1 < len(self.LIBRARIES) else None
            needs = f'\n[dependencies]\n{following} = {{ path = "../{following}" }}\n' if following else ""
            (self.site / name / "Cargo.toml").write_text(f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n{needs}')
            body = f"{following}::value() + 1" if following else "1"
            (folder / "lib.rs").write_text(f"pub fn value() -> i32 {{\n    {body}\n}}\n")
        done = subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=self.site, env=self.environment("native"), capture_output=True, text=True)
        if done.returncode != 0:
            raise SystemExit(done.stderr)

    def get(self):
        began = time.perf_counter()
        with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/", timeout=120) as answer:
            body = answer.read().decode().strip()
        return (time.perf_counter() - began) * 1000, body

    def once(self, name, program, round_number, kept):
        self.leaf(1)
        log = self.work / f"serve-{name}.log"
        began = time.perf_counter()
        with open(log, "w") as out:
            child = subprocess.Popen([program, "serve", "--port", str(self.port)], cwd=self.site, env=self.environment(name), stdout=out, stderr=subprocess.STDOUT)
        try:
            while not any(line.startswith("http://") for line in log.read_text().splitlines()):
                if child.poll() is not None:
                    raise SystemExit(f"{name} ended: {log.read_text()}")
                time.sleep(0.002)
            started = (time.perf_counter() - began) * 1000
            first, body = self.get()
            if body != "5":
                raise SystemExit(f"{name} answered {body!r} where 5 is expected")
            same = []
            for _ in range(50):
                took, body = self.get()
                if body != "5":
                    raise SystemExit(f"{name} answered {body!r} where 5 is expected")
                same.append(took)
            self.leaf(100 + round_number)
            changed, body = self.get()
            if body != str(104 + round_number):
                raise SystemExit(f"{name} answered {body!r} after the change, where {104 + round_number} is expected")
        finally:
            child.terminate()
            child.wait(timeout=30)
        if kept:
            self.rows.append((name, round_number, started, first, statistics.median(same), changed))

    def run(self):
        self.lay()
        for name, program in self.programs:
            self.once(name, program, 0, False)
        for round_number in range(1, self.rounds + 1):
            order = self.programs if round_number % 2 else list(reversed(self.programs))
            for name, program in order:
                self.once(name, program, round_number, True)
        load = Path("/proc/loadavg").read_text().split()[0]
        extra = "" if self.vendor == "-" else ", and a crate from a directory source named for cfg(windows) only, which the lockfile names and this target does not need"
        lines = [f"a page and five local libraries in a chain (a uses b, b uses c, c uses d, d uses e){extra}, {self.rounds} rounds, the programs in turn, the order reversed every round; load at the end {load}", "program\tmeasure\tmedian ms\tp95 ms\tmin ms\tmax ms"]
        labels = ["a start with the prepared standard library, until the address is printed", "the first request after it", "an unchanged request (median of 50 per round)", "the first request after a change in the leaf e"]
        for name, _ in self.programs:
            for column, label in enumerate(labels, 2):
                values = sorted(row[column] for row in self.rows if row[0] == name)
                p95 = values[min(len(values) - 1, round(0.95 * (len(values) - 1)))]
                lines.append(f"{name}\t{label}\t{statistics.median(values):.2f}\t{p95:.2f}\t{values[0]:.2f}\t{values[-1]:.2f}")
        (self.work / "report.txt").write_text("\n".join(lines) + "\n")
        (self.work / "raw.tsv").write_text("program\tround\tstart ms\tfirst request ms\tunchanged ms\tafter change ms\n" + "".join("\t".join(str(round(value, 3)) if isinstance(value, float) else str(value) for value in row) + "\n" for row in self.rows))
        print("\n".join(lines))


if __name__ == "__main__":
    Five(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5:]).run()
