import subprocess
import sys
from pathlib import Path

ROOT = Path("<tmp>/docs")


class Mutant:
    PLACES = (
        "        if seat.born.elapsed() >= self.life {",
        "            .min(self.life.saturating_sub(seat.born.elapsed()))",
    )

    def __init__(self, name, factor):
        self.name = name
        self.factor = factor
        self.source = ROOT / "src" / "main.rs"

    def changed(self, text):
        first, second = self.PLACES
        for place in self.PLACES:
            if text.count(place) != 1:
                raise SystemExit(f"{self.name}: {text.count(place)} places for {place.strip()!r}")
        text = text.replace(first, first.replace("self.life", f"(self.life{self.factor})"))
        return text.replace(second, second.replace("self.life", f"(self.life{self.factor})"))

    def run(self):
        original = self.source.read_text()
        try:
            self.source.write_text(self.changed(original))
            built = subprocess.run(["cargo", "test", "--test", "acceptance", "--no-run"], cwd=ROOT, capture_output=True, text=True)
            if built.returncode != 0:
                raise SystemExit(f"{self.name}: build failed\n{built.stderr[-2000:]}")
            binary = built.stderr.strip().splitlines()[-1].split("(")[1].rstrip(")")
            print(f"{self.name}: built, {subprocess.run(['git', 'diff', '--stat', 'src'], cwd=ROOT, capture_output=True, text=True).stdout.strip()}")
            for name, program in (("new", ROOT / binary), ("old 506b90e", ROOT.parent / "lifetime" / "acceptance-506b90e")):
              for run in range(3):
                result = subprocess.run([str(program), "a_session_ends_at_its_longest_lifetime", "--exact"], cwd=ROOT, capture_output=True, text=True)
                lines = [line for line in (result.stdout + result.stderr).splitlines() if "test result" in line or "the session ended" in line or "the first preview" in line]
                print(f"  {name} run {run + 1}: " + " | ".join(line.strip()[:160] for line in lines))
        finally:
            self.source.write_text(original)
            print(f"{self.name}: src restored, diff {subprocess.run(['git', 'diff', '--stat', 'src'], cwd=ROOT, capture_output=True, text=True).stdout.strip() or 'empty'}")


for mutant in (Mutant("ends at half the lifetime", " / 2"), Mutant("ends at twice the lifetime", " * 2")):
    mutant.run()
sys.exit(0)
