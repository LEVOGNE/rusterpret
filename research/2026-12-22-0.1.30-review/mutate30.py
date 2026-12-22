import subprocess
import sys
from pathlib import Path


class Mutation:
    ALL = {
        "outermost-frame": ("        let frame = self.frames.iter().rev().find(|frame| {\n            self.program\n                .function(frame.function)\n                .name\n                .starts_with(Self::THROWER)", "        let frame = self.frames.iter().find(|frame| {\n            self.program\n                .function(frame.function)\n                .name\n                .starts_with(Self::THROWER)"),
        "own-from-trace": ("                    let place = match resumed {", "                    let place = match resumed || own {"),
        "place-when-resumed": ("                    let place = match resumed {\n                        true => 0,\n                        false => self.thrown().unwrap_or(0),\n                    };", "                    let place = self.thrown().unwrap_or(0);"),
        "old-starts-gone": ("            false if named(Self::OLD_STARTS) => Some(Self::OLD_BEFORE),\n", ""),
        "old-ends-gone": ("            false if named(Self::OLD_ENDS) => Some(Self::OLD_AFTER),\n", ""),
        "first-parameter": ("        let (offset, size) = *self.program.function(frame.function).parameters.get(1)?;", "        let (offset, size) = *self.program.function(frame.function).parameters.get(0)?;"),
        "place-never": ("                        false => self.thrown().unwrap_or(0),", "                        false => 0,"),
    }

    def __init__(self, tree, original):
        self.tree, self.original = Path(tree), Path(original)

    def apply(self, name):
        text = self.original.read_text()
        old, new = self.ALL[name]
        if text.count(old) != 1:
            raise SystemExit(f"{name}: found {text.count(old)} times")
        (self.tree / "src/main.rs").write_text(text.replace(old, new))
        done = subprocess.run(["cargo", "test", "-j", "4", "--test", "acceptance", "--no-run"], cwd=self.tree, capture_output=True, text=True)
        if done.returncode != 0:
            raise SystemExit(done.stderr[-2500:])
        line = [line for line in done.stderr.splitlines() if "Executable tests/acceptance.rs" in line][0]
        return self.tree / line.split("(")[1].rstrip(")")


if __name__ == "__main__":
    mutation = Mutation(sys.argv[1], sys.argv[2])
    if sys.argv[3] == "restore":
        (mutation.tree / "src/main.rs").write_text(mutation.original.read_text())
    else:
        print(mutation.apply(sys.argv[3]))
