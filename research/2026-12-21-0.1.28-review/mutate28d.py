import subprocess
import sys
from pathlib import Path


class Mutation:
    ALL = {
        "opened-no-stat": ("                fs::metadata(path).map_or(Ok(()), |found| Self::kind(&found))?;\n", ""),
        "read-no-stat": ("                    if let Ok(found) = reach.folder.symlink_metadata(&reach.name)\n                        && Sources::kind(&found).is_err()", "                    if let Ok(found) = reach.folder.symlink_metadata(&reach.name)\n                        && Sources::kind(&found).is_err() && false"),
        "read-file-err": ("                    .is_some_and(|inner| inner.to_string() == Self::SPECIAL) =>", "                    .is_some_and(|inner| inner.to_string() == Self::SPECIAL && false) =>"),
        "kind-links-special": ("        match kind.is_file() || kind.is_dir() || kind.is_symlink() {", "        match kind.is_file() || kind.is_dir() {"),
    }

    def __init__(self, tree, original):
        self.tree, self.original = Path(tree), Path(original)

    def apply(self, name):
        text = self.original.read_text()
        old, new = self.ALL[name]
        if text.count(old) != 1:
            raise SystemExit(f"{name}: found {text.count(old)} times")
        (self.tree / "src/main.rs").write_text(text.replace(old, new))
        done = subprocess.run(["cargo", "test", "-j", "6", "--test", "acceptance", "--no-run"], cwd=self.tree, capture_output=True, text=True)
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
