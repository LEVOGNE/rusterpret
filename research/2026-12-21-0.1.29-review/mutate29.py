import subprocess
import sys
from pathlib import Path


class Mutation:
    ALL = {
        "plain-behind": ("            placed: guarded,", "            placed: false,"),
        "plain-folder": ("        let (_, library, _) = Library::places(&cache, guarded);", "        let (_, library, _) = Library::places(&cache, false);"),
        "real-path-read": ("        !self.own && path.is_absolute() && (text || !inside)", "        !self.own\n            && path.is_absolute()\n            && match text {\n                true => !plain.starts_with(Library::TOOLCHAIN),\n                false => !inside,\n            }"),
        "no-placeholder-read": ("            .chain(\n                fs::canonicalize(Library::TOOLCHAIN)\n                    .ok()\n                    .map(|real| (String::from(Stock::TOOLCHAIN.trim_end_matches('/')), real)),\n            )", ""),
        "placed-plain": ("        if !placed {\n            return Self::FLAGS.replace(' ', \"\\u{1f}\");\n        }", "        if placed {\n            return Self::FLAGS.replace(' ', \"\\u{1f}\");\n        }"),
        "remap-off": ("        for spelling in spellings {\n            flags.push(format!(", "        for spelling in spellings.into_iter().filter(|_| false) {\n            flags.push(format!("),
        "mcp-plain-folder": ("        let (_, library, _) = Library::places(&cache, guarded);", "        let (_, library, _) = Library::places(&cache, options.api);"),
        "mcp-plain-prepared": ("            placed: guarded,", "            placed: options.api,"),
        "playground-plain": ("        if let Err((_, report)) = Library::prepare(&cache, &journal, limit, true) {", "        if let Err((_, report)) = Library::prepare(&cache, &journal, limit, false) {"),
    }

    def __init__(self, tree, original):
        self.tree, self.original = Path(tree), Path(original)

    def apply(self, names):
        text = self.original.read_text()
        for name in names.split("+"):
            old, new = self.ALL[name]
            if text.count(old) != 1:
                raise SystemExit(f"{name}: found {text.count(old)} times")
            text = text.replace(old, new)
        (self.tree / "src/main.rs").write_text(text)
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
