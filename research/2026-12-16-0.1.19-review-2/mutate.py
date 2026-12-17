import subprocess
import sys
from pathlib import Path


class Mutations:
    CASES = {
        "no-key-check-outside": (
            '                        if key == Self::SOURCE {\n',
            '                        if key == "never-this-name" {\n',
            {"PROBE_CASES": "table"},
        ),
        "no-key-check-through-the-sources": (
            '                        if key == Self::SOURCE {\n',
            '                        if key == "never-this-name" {\n',
            {"PROBE_CASES": "table", "PROBE_MOVED": "through"},
        ),
    }

    def __init__(self, checkout):
        self.checkout = checkout
        self.source = Path(checkout) / "src/main.rs"
        self.original = self.source.read_text()

    def run(self):
        import os
        try:
            for name, (old, new, settings) in self.CASES.items():
                if self.original.count(old) != 1:
                    print(f"{name}: the text to change is there {self.original.count(old)} times")
                    continue
                self.source.write_text(self.original.replace(old, new))
                ran = subprocess.run(
                    ["cargo", "test", "-j", "4", "--test", "acceptance", "--", "probe_a_", "--nocapture", "--test-threads", "1"],
                    cwd=self.checkout, capture_output=True, text=True, timeout=1800, env=dict(os.environ, **settings),
                )
                print(f"{name}: exit {ran.returncode}")
                for line in ran.stdout.splitlines():
                    if line.startswith("PROBE") or "FAILED" in line or line.startswith("test result"):
                        print(f"  {line[:400]}")
        finally:
            self.source.write_text(self.original)


Mutations(sys.argv[1]).run()
