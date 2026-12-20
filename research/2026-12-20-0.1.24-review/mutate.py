import subprocess
import sys
from pathlib import Path


class Mutations:
    FILTERS = ["interface", "diagnostic", "places_of_a_crate", "kept_library_functions"]
    CASES = [
        (
            "a request of a page keeps the text of the compiler, only describe hides it",
            "            self.analysed(self.job(&page.name, &pending.source, &page.root, &built));",
            "            self.workers.analyse(self.job(&page.name, &pending.source, &page.root, &built));",
        ),
        (
            "describe and evaluate keep the text of the compiler, only a request hides it",
            "                let (outcome, _, notices) = server.workshop.analysed(job);",
            "                let (outcome, _, notices) = server.workshop.workers.analyse(job);",
        ),
        (
            "a file below the served folder keeps its absolute path as a place",
            '        veil.extend(spelled(within, ""));',
            "        let _ = within;",
        ),
        (
            "the loader knows a crate only by the given spelling of its folder",
            "                [Path::new(folder), real.as_path()]",
            "                [Path::new(folder)]",
        ),
        (
            "the text of a diagnostic keeps the toolchain",
            "        Crates::swapped(&text, &places)\n    }\n\n    fn analysed",
            "        let _ = places;\n        text\n    }\n\n    fn analysed",
        ),
        (
            "a placeholder is resolved against any folder, the check of the crates comes after",
            "        let real = self.unveiled(path).unwrap_or_else(|| self.root.join(path));\n        let plain = Self::plain(&real)?;\n        if self.shipped(&plain) {",
            "        let real = self.unveiled(path).unwrap_or_else(|| self.root.join(path));\n        let plain = Self::plain(&real)?;\n        if self.shipped(&plain) || self.unveiled(path).is_some() {",
        ),
        (
            "the compiler of a crate keeps HOME",
            "                    .is_some_and(|name| Self::spoken(name) && !Self::PLACES.contains(&name))",
            '                    .is_some_and(|name| name == "HOME" || (Self::spoken(name) && !Self::PLACES.contains(&name)))',
        ),
        (
            "the compiler of a crate keeps the variables that route the call",
            "                    .is_some_and(|name| Self::spoken(name) && !Self::PLACES.contains(&name))",
            '                    .is_some_and(|name| name.starts_with("RUSTERPRET_CALLS") || (Self::spoken(name) && !Self::PLACES.contains(&name)))',
        ),
        (
            "a crate outside the cargo home is named by its whole path",
            '            None => Some(format!(\n                "{}/{}",\n                Self::OUTSIDE,\n                placed.file_name()?.to_str()?\n            )),',
            '            None => Some(format!("{}{}", Self::OUTSIDE, placed.to_str()?)),',
        ),
        (
            "the place of a crate in the cache is the same with and without the interface for a root named alike",
            "                        if self.bare { Self::VEILED } else { &[] }",
            "                        if self.bare && false { Self::VEILED } else { &[] }",
        ),
        (
            "the wrapper veils a question of cargo to the compiler as well",
            "        if self.bare && !member && !asking && self.veil(&mut command).is_none() {",
            "        if self.bare && !member && self.veil(&mut command).is_none() {",
        ),
    ]

    def __init__(self, tree, out):
        self.tree = Path(tree)
        self.source = self.tree / "src" / "main.rs"
        self.out = Path(out)
        self.original = self.source.read_text()

    def tested(self):
        built = subprocess.run(
            ["cargo", "test", "-j", "4", "--test", "acceptance", "--no-run"],
            cwd=self.tree, capture_output=True, text=True,
        )
        if built.returncode != 0:
            return "DOES NOT BUILD", built.stderr[-600:]
        ran = subprocess.run(
            ["cargo", "test", "-j", "4", "--test", "acceptance", "--", *self.FILTERS, "--test-threads", "3"],
            cwd=self.tree, capture_output=True, text=True,
        )
        failed = sorted(
            line.split()[1] for line in ran.stdout.splitlines() if line.startswith("test ") and line.endswith("FAILED")
        )
        summary = [line for line in ran.stdout.splitlines() if line.startswith("test result")]
        return ("red" if failed else "GREEN"), " ".join(failed) + " | " + " ".join(summary)

    def run(self, chosen):
        try:
            for number, (label, old, new) in enumerate(self.CASES, 1):
                if chosen and number not in chosen:
                    continue
                if self.original.count(old) != 1:
                    line = f"{number}\tNOT APPLIED ({self.original.count(old)} places)\t{label}\t"
                else:
                    self.source.write_text(self.original.replace(old, new))
                    verdict, detail = self.tested()
                    line = f"{number}\t{verdict}\t{label}\t{detail}"
                print(line, flush=True)
                with open(self.out, "a") as output:
                    output.write(line + "\n")
        finally:
            self.source.write_text(self.original)

    @classmethod
    def main(cls):
        cls(sys.argv[1], sys.argv[2]).run([int(number) for number in sys.argv[3:]])


Mutations.main()
