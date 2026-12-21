import subprocess
import sys
from pathlib import Path


class Mutation:
    ALL = {
        "reset-off": [("        if changed || stock.image.len() > Gate::stock() {", "        if (changed && false) || stock.image.len() > Gate::stock() {")],
        "map-not-in-seed": [("        let mut bytes = Packet::of(self).0;\n        let mark = Sources::mark(&bytes);", "        let mut bytes = Packet::of(&Stock { crates: HashMap::new(), ..self.clone() }).0;\n        let mark = Sources::mark(&bytes);")],
        "blocking-open": [("            .custom_flags(Platform::HOST.nonblock)\n", "            .custom_flags(0)\n")],
        "no-type-check-plain": [("            .open(path)?;\n        Self::regular(&file)?;\n", "            .open(path)?;\n")],
        "no-type-check-handle": [("            if Sources::regular(&opened).is_err() {\n                return Err(Mishap::Code(Sources::SPECIAL));\n            }\n", "")],
        "local-library-unnamed": [("            Craft::DIAGNOSED if seen.iter().any(|seen| seen.special) => Err(Unbuilt::new(", "            Craft::DIAGNOSED if false && seen.iter().any(|seen| seen.special) => Err(Unbuilt::new(")],
        "told-ignored": [("                if !report.is_empty() && !job.told {", "                if !report.is_empty() {"), ("        if !report.is_empty() && !self.told {", "        if !report.is_empty() {")],
        "feature-unnamed": [("        if !message.contains(\"error[E0725]\") {\n            return None;", "        if true {\n            return None;")],
    }

    def __init__(self, tree, original):
        self.tree, self.original = Path(tree), Path(original)

    def apply(self, name):
        text = self.original.read_text()
        for old, new in self.ALL[name]:
            if text.count(old) != 1:
                raise SystemExit(f"{name}: found {text.count(old)} times")
            text = text.replace(old, new)
        (self.tree / "src/main.rs").write_text(text)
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
