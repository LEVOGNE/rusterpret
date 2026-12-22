import subprocess
import sys
from pathlib import Path


class Mutation:
    ALL = {
        "placed-raw": ("        within(&place.join(Self::COPIES), \"<copy>\", 1)\n            .or_else(|| within(&written, \"<cache>\", 0))\n            .or_else(|| within(kept, \"<cache>\", 0))\n            .or_else(|| within(&self.home, \"<cargo-home>\", 0))\n            .unwrap_or_else(|| path.display().to_string())", "        let _ = (within, written, kept);\n        path.display().to_string()"),
        "argued-as-given": ("                true => self.argued(&place, argument),\n                false => argument.clone(),\n            })\n            .collect();", "                true => argument.clone(),\n                false => argument.clone(),\n            })\n            .collect();"),
        "argued-as-given-library": ("                        true => self.argued(&place, argument),", "                        true => argument.clone(),"),
        "api-placed-absolute": ("        match file.starts_with('<') {\n            true => file.to_owned(),\n            false => String::from(Self::OUTSIDE),\n        }", "        file.to_owned()"),
        "above-named": ("                match self.bare {\n                    true => String::from(\"a Cargo.toml in a folder above the cache folder\"),\n                    false => above.display().to_string(),\n                }", "                above.display().to_string()"),
        "no-cargo-home": ("            .or_else(|| within(&self.home, \"<cargo-home>\", 0))\n", ""),
        "no-copy": ("        within(&place.join(Self::COPIES), \"<copy>\", 1)\n            .or_else(|| within(&written, \"<cache>\", 0))", "        within(&written, \"<cache>\", 0)"),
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
            raise SystemExit(done.stderr[-1800:])
        line = [line for line in done.stderr.splitlines() if "Executable tests/acceptance.rs" in line][0]
        return self.tree / line.split("(")[1].rstrip(")")


if __name__ == "__main__":
    mutation = Mutation(sys.argv[1], sys.argv[2])
    if sys.argv[3] == "restore":
        (mutation.tree / "src/main.rs").write_text(mutation.original.read_text())
    else:
        print(mutation.apply(sys.argv[3]))
