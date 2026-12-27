import hashlib
import os
import subprocess
import sys
import time
from pathlib import Path


class Flagged:
    SETS = {
        "aligned": "-C llvm-args=-align-all-functions=6 -C llvm-args=-align-loops=64",
        "functions": "-C llvm-args=-align-all-functions=6",
        "loops": "-C llvm-args=-align-loops=64",
        "hot": "",
        "loops32": "-C llvm-args=-align-loops=32",
        "loops16": "-C llvm-args=-align-loops=16",
    }
    HOT = "    fn execute(&mut self) -> Result<(), Fault> {\n"
    GATE = "#![feature(rustc_private)]\n"

    def __init__(self, source, work, flags, names):
        self.source, self.work = Path(source), Path(work)
        self.flags, self.names = flags, names

    def built(self, name):
        root = self.work / f"root-{self.flags}-{name}"
        binary = root / "bin/rusterpret"
        if binary.exists():
            return
        subprocess.run(["git", "checkout", "--", "src/main.rs"], cwd=self.source, check=True)
        if name != "control":
            subprocess.run(["git", "apply", str(self.work / f"{name}.diff")], cwd=self.source, check=True)
        if self.flags == "hot":
            main = self.source / "src/main.rs"
            text = main.read_text()
            if text.count(self.HOT) != 1 or text.count(self.GATE) != 1:
                raise SystemExit(f"{name}: the place of the attribute is not unique")
            text = text.replace(self.GATE, self.GATE + "#![feature(fn_align)]\n")
            main.write_text(text.replace(self.HOT, "    #[rustc_align(64)]\n" + self.HOT))
            diff = subprocess.run(["git", "diff", "--", "src/main.rs"], cwd=self.source, capture_output=True, text=True).stdout
            (self.work / f"hot-{name}.diff").write_text(diff)
        began = time.time()
        done = subprocess.run(
            ["cargo", "install", "--locked", "--path", ".", "--root", str(root)],
            env=dict(os.environ, RUSTFLAGS=self.SETS[self.flags], CARGO_TARGET_DIR=str(self.work / f"target-{self.flags}")),
            capture_output=True, text=True, cwd=self.source)
        if done.returncode != 0:
            raise SystemExit(f"{name}: exit {done.returncode}\n{done.stderr[-2000:]}")
        data = binary.read_bytes()
        sizes = subprocess.run(["size", str(binary)], capture_output=True, text=True).stdout.splitlines()[-1].split()
        line = f"{self.flags}-{name}\t{len(data)} bytes\ttext {sizes[0]}\tsha256 {hashlib.sha256(data).hexdigest()[:16]}\tbuilt in {time.time() - began:.1f} s\tRUSTFLAGS={self.SETS[self.flags]}"
        print(line, flush=True)
        with (self.work / f"builds-{self.flags}.txt").open("a") as out:
            out.write(line + "\n")

    def all(self):
        for name in self.names:
            self.built(name)
        subprocess.run(["git", "checkout", "--", "src/main.rs"], cwd=self.source, check=True)


Flagged(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]).all()
