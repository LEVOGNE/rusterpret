import subprocess
import sys
from pathlib import Path


class Mutations:
    CASES = {
        "no-trigger": ("kill -KILL 0)", ":)", "a_cargo_that_hangs"),
        "cat-from-path": ("(while read -r line; do :; done <&3; kill -KILL 0)", "(cat <&3; kill -KILL 0)", "a_cargo_that_hangs"),
        "input-of-a-background-job": ("done <&3; kill -KILL 0)", "done; kill -KILL 0)", "paths_in_a_configuration"),
        "pipe-kept-by-cargo": ('</dev/null 3<&- & cargo=$!', '</dev/null & cargo=$!', "a_cargo_that_hangs"),
        "stop-keeps-the-pipe": ("        drop(process);\n", "        std::mem::forget(process);\n", "crate"),
    }

    def __init__(self, checkout):
        self.source = Path(checkout) / "src/main.rs"
        self.checkout = checkout
        self.original = self.source.read_text()

    def run(self):
        try:
            for name, (old, new, test) in self.CASES.items():
                if self.original.count(old) != 1:
                    print(f"{name}: the text to change is there {self.original.count(old)} times")
                    continue
                self.source.write_text(self.original.replace(old, new))
                ran = subprocess.run(
                    ["cargo", "test", "--test", "acceptance", "--", test],
                    cwd=self.checkout, capture_output=True, text=True, timeout=900,
                )
                lines = [line for line in ran.stdout.splitlines() if "FAILED" in line or line.startswith("test result")]
                print(f"{name}: exit {ran.returncode}")
                for line in lines:
                    print(f"  {line}")
        finally:
            self.source.write_text(self.original)


Mutations(sys.argv[1]).run()
