import re
import subprocess
import sys
from pathlib import Path

ROOT = Path("<tmp>/crate")


class Mutant:
    def __init__(self, name, changes, tests):
        self.name = name
        self.changes = changes
        self.tests = tests
        self.source = ROOT / "src" / "main.rs"

    def run(self):
        original = self.source.read_text()
        try:
            text = original
            for old, new in self.changes:
                if text.count(old) != 1:
                    raise SystemExit(f"{self.name}: {text.count(old)} places for {old.strip()[:60]!r}")
                text = text.replace(old, new)
            self.source.write_text(text)
            built = subprocess.run(["cargo", "test", "--test", "acceptance", "--no-run"], cwd=ROOT, capture_output=True, text=True)
            if built.returncode != 0:
                raise SystemExit(f"{self.name}: build failed\n{built.stderr[-2000:]}")
            binary = ROOT / built.stderr.strip().splitlines()[-1].split("(")[1].rstrip(")")
            diff = subprocess.run(["git", "diff", "--stat", "src"], cwd=ROOT, capture_output=True, text=True).stdout.strip()
            print(f"== {self.name}: {diff or 'src unchanged'}")
            for test in self.tests:
                result = subprocess.run([str(binary), test, "--exact", "--test-threads=1"], cwd=ROOT, capture_output=True, text=True)
                output = result.stdout + result.stderr
                keep = [line.strip() for line in output.splitlines() if re.search(r"test result|panicked at|left: |right: |assertion|would run|comes from|GET / ->|lies inside|<copy>|ran$", line)]
                print(f"  {test}:")
                for line in keep[:9]:
                    print(f"    {line[:220]}")
        finally:
            self.source.write_text(original)
            diff = subprocess.run(["git", "diff", "--stat", "src"], cwd=ROOT, capture_output=True, text=True).stdout.strip()
            print(f"  {self.name}: src restored, {diff or 'equal to the commit'}")


LAYERS = (
    Mutant(
        "without the check of crates.io as the source",
        [
            ("                Some(source) if !Self::CRATES_IO.contains(&source) => {", "                Some(source) if false && !Self::CRATES_IO.contains(&source) => {"),
            ("            if !Graph::CRATES_IO.contains(&source) {", "            if false && !Graph::CRATES_IO.contains(&source) {"),
        ],
        ["a_dependency_from_git_that_the_cargo_home_already_holds_is_refused_by_its_source"],
    ),
    Mutant(
        "without the refusals of Graph::read, so that only units() refuses",
        [("        if !findings.is_empty() {", "        if false && !findings.is_empty() {")],
        [
            "a_dependency_with_a_build_script_is_refused_before_cargo_checks_anything",
            "a_procedural_macro_among_the_dependencies_is_refused_before_cargo_checks_anything",
            "a_dependency_from_git_that_the_cargo_home_already_holds_is_refused_by_its_source",
        ],
    ),
    Mutant(
        "without the check of the place of the cache",
        [("            (true, _) => Some(format!(\n                \"the cache folder {} lies inside the served folder {}\",\n                home.display(),\n                folder.display()\n            )),", "            (true, _) => None,")],
        ["while_the_interface_is_on_a_cache_folder_inside_the_served_folder_is_refused_at_the_start"],
    ),
    Mutant(
        "without the placeholders",
        [("                Built::failed(built.mark, *trouble, self.masked(&self.place(root), report))", "                Built::failed(built.mark, *trouble, report.clone())")],
        ["a_cache_folder_below_a_workspace_is_named_and_the_answer_hides_its_paths"],
    ),
)

SMALL = (
    Mutant(
        "without the refusal of a served folder inside the cache folder",
        [("            (false, true) => Some(format!(\n                \"the served folder {} lies inside the cache folder {}\",\n                folder.display(),\n                home.display()\n            )),", "            (false, true) => None,")],
        ["while_the_interface_is_on_a_served_folder_inside_the_cache_folder_is_refused_at_the_start"],
    ),
    Mutant(
        "with the targets of a package checked before its source",
        [("            if *id != top_id && source.is_none() && !inside {", "            if false && *id != top_id && source.is_none() && !inside {")],
        ["while_the_interface_is_on_a_refusal_names_no_package_of_a_path_outside_the_served_folder"],
    ),
    Mutant(
        "with one text for the terminal and for the log",
        [("        self.journal.parted(&noted, &self.masked(place, &noted));", "        self.journal.note(&noted);")],
        ["a_cache_folder_below_a_workspace_is_named_and_the_answer_hides_its_paths"],
    ),
)

for mutant in {"layers": LAYERS, "small": SMALL}[sys.argv[1]]:
    mutant.run()
