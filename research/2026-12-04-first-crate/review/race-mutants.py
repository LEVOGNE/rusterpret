import re
import subprocess
from pathlib import Path

ROOT = Path("<tmp>/crate")
TESTS = ["a_manifest_written_by_the_interface_while_cargo_waits_to_check", "a_manifest_written_by_a_running_page_while_cargo_waits_to_check"]


class Mutant:
    COPY = ("                \"--manifest-path\",\n                &copied,\n", "                \"--manifest-path\",\n                &shown,\n")
    LINKER = ("            .env(linker, Self::UNLINKED)\n", "")

    def __init__(self, name, changes):
        self.name = name
        self.changes = changes
        self.source = ROOT / "src" / "main.rs"

    def run(self):
        original = self.source.read_text()
        try:
            text = original
            for old, new in self.changes:
                if text.count(old) != 1:
                    raise SystemExit(f"{self.name}: {text.count(old)} places for {old.strip()[:50]!r}")
                text = text.replace(old, new)
            self.source.write_text(text)
            built = subprocess.run(["cargo", "test", "--test", "acceptance", "--no-run"], cwd=ROOT, capture_output=True, text=True)
            if built.returncode != 0:
                raise SystemExit(f"{self.name}: build failed\n{built.stderr[-2000:]}")
            binary = ROOT / built.stderr.strip().splitlines()[-1].split("(")[1].rstrip(")")
            diff = subprocess.run(["git", "diff", "--stat", "src"], cwd=ROOT, capture_output=True, text=True).stdout.strip()
            print(f"== {self.name}: {diff or 'src unchanged'}")
            for test in TESTS:
                result = subprocess.run([str(binary), test, "--test-threads=1"], cwd=ROOT, capture_output=True, text=True)
                output = result.stdout + result.stderr
                lines = [line.strip() for line in output.splitlines() if re.search(r"test result|native code of a dependency ran|left: |right: |linker|rusterpret-links-no-native-code", line)]
                print(f"  {test}:")
                for line in lines[:8]:
                    print(f"    {line[:200]}")
        finally:
            self.source.write_text(original)
            diff = subprocess.run(["git", "diff", "--stat", "src"], cwd=ROOT, capture_output=True, text=True).stdout.strip()
            print(f"  {self.name}: src restored, {diff or 'equal to the commit'}")


for mutant in (
    Mutant("without the copy and without the linker", [Mutant.COPY, Mutant.LINKER]),
    Mutant("without the copy, with the linker", [Mutant.COPY]),
    Mutant("with the copy, without the linker", [Mutant.LINKER]),
):
    mutant.run()
