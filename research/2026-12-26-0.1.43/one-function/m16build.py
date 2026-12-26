import hashlib
import os
import subprocess
import sys
import time
from pathlib import Path


class Variant:
    SMALL = """struct {name};

impl {name} {{
    #[inline(never)]
    fn weigh(seed: usize) -> usize {{
        seed.wrapping_mul(31).rotate_left(7) ^ 0x5bd1_e995
    }}
}}

"""
    LARGE = """struct {name};

impl {name} {{
    #[inline(never)]
    fn weigh(seed: usize) -> usize {{
        let mut kept = String::new();
        for round in 0..seed.min(8) {{
            match round % 5 {{
                0 => kept.push_str(&format!("{{round:08x}}")),
                1 => kept.extend(std::iter::repeat_n('m', round)),
                2 => kept.push_str(&format!("{{:?}}", kept.len().checked_div(round))),
                3 => kept = kept.chars().rev().collect(),
                _ => kept.push_str(&format!("{{seed}}/{{round}}")),
            }}
        }}
        kept.len() ^ seed
    }}
}}

"""
    CALL = "fn main() -> ExitCode {\n    Cli::run()\n}\n"
    PLACES = {
        "before-machine": "struct Machine<'p> {\n",
        "before-workers": "struct Workers {\n",
        "before-crates": "struct Crates {\n",
        "before-cli": "struct Cli;\n",
        "at-the-end": CALL,
    }

    def __init__(self, place, body):
        self.place, self.body = place, body
        self.name = f"{body}-{place}"

    def applied(self, text):
        anchor = self.PLACES[self.place]
        if text.count(anchor) != 1 or text.count(self.CALL) != 1:
            raise SystemExit(f"{self.name}: anchor not unique")
        added = (self.SMALL if self.body == "small" else self.LARGE).format(name="Ballast")
        text = text.replace(self.CALL, "fn main() -> ExitCode {\n    std::hint::black_box(Ballast::weigh(std::env::args_os().count()));\n    Cli::run()\n}\n")
        if self.place == "at-the-end":
            return text + "\n" + added.rstrip("\n") + "\n"
        return text.replace(anchor, added + anchor)


class Builds:
    def __init__(self, source, work):
        self.source, self.work = Path(source), Path(work)
        self.work.mkdir(parents=True, exist_ok=True)
        self.main = self.source / "src/main.rs"

    def built(self, name):
        root = self.work / f"root-{name}"
        began = time.time()
        done = subprocess.run(
            ["cargo", "install", "--locked", "--path", str(self.source), "--root", str(root)],
            env=dict(os.environ, CARGO_TARGET_DIR=str(self.work / "target")),
            capture_output=True, text=True, cwd=self.source)
        binary = root / "bin/rusterpret"
        if done.returncode != 0:
            raise SystemExit(f"{name}: exit {done.returncode}\n{done.stderr[-3000:]}")
        data = binary.read_bytes()
        sizes = subprocess.run(["size", str(binary)], capture_output=True, text=True).stdout.splitlines()[-1].split()
        line = f"{name}\t{len(data)} bytes\ttext {sizes[0]}\tsha256 {hashlib.sha256(data).hexdigest()[:16]}\tbuilt in {time.time() - began:.1f} s"
        print(line, flush=True)
        with (self.work / "builds.txt").open("a") as out:
            out.write(line + "\n")

    def all(self):
        subprocess.run(["git", "checkout", "--", "src/main.rs"], cwd=self.source, check=True)
        original = self.main.read_text()
        self.built("control")
        for place in Variant.PLACES:
            for body in ("small", "large"):
                variant = Variant(place, body)
                self.main.write_text(variant.applied(original))
                diff = subprocess.run(["git", "diff", "--", "src/main.rs"], cwd=self.source, capture_output=True, text=True).stdout
                (self.work / f"{variant.name}.diff").write_text(diff)
                self.built(variant.name)
        subprocess.run(["git", "checkout", "--", "src/main.rs"], cwd=self.source, check=True)
        self.built("control-again")


Builds(sys.argv[1], sys.argv[2]).all()
