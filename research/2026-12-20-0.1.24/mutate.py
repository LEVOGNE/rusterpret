import subprocess
import sys
from pathlib import Path


class Mutations:
    SOURCE = Path("src/main.rs")
    PLACES = "behind_the_interface_a_page_and_a_local_library_read_no_place"
    PLAIN = "without_the_interface_the_places_of_a_crate"
    KEPT = "the_kept_library_functions_behind_the_interface"
    LIBRARY = "behind_the_interface_a_place_in_the_library"
    CASES = (
        ("a place is lowered as the compiler names it", "        let location = match self.stock.veiled(&file) {", "        let location = match self.stock.veiled(&file).filter(|_| false) {", PLACES),
        ("the toolchain is not among the places", "        let mut veil = spelled(Library::TOOLCHAIN, Self::TOOLCHAIN);", "        let mut veil = spelled(\"\", Self::TOOLCHAIN);", PLACES),
        ("a place nobody knows keeps its path", "        Some(known.unwrap_or_else(|| String::from(Self::OUTSIDE)))", "        known", PLACES),
        ("the places are tried in the order they were found", "        veil.sort_by_key(|(prefix, _)| std::cmp::Reverse(prefix.len()));\n        veil\n", "        veil\n", PLACES),
        ("the analysis process is not told the places", "        if bare {\n            command.arg(within).arg(home);\n        }", "        if bare && within.as_os_str().is_empty() {\n            command.arg(within).arg(home);\n        }", PLACES),
        ("the wrapper maps no cargo home", "            command.arg(format!(\"{}={spelling}={veiled}\", Self::REMAP));\n", "            let _ = (spelling, veiled);\n", PLACES),
        ("the wrapper maps no folder outside the cargo home", "                command.arg(format!(\"{}={spelling}={shown}\", Self::REMAP));", "                let _ = &spelling;", "behind_the_interface_a_crate_of_a_source_outside"),
        ("only the given spelling of the cargo home is mapped", "            let homes = [Some(self.home.clone()), fs::canonicalize(&self.home).ok()]", "            let homes = [Some(self.home.clone()), None]", "behind_the_interface_a_cargo_home_named_through_a_link"),
        ("the folder of cargo is one for both modes", "                        if self.bare { Self::VEILED } else { &[] }", "                        if self.bare { &[] } else { &[] }", PLAIN),
        ("the wrapper veils also without the interface", "        if self.bare && !member && !asking && self.veil(&mut command).is_none() {", "        if !member && !asking && self.veil(&mut command).is_none() {", PLAIN),
        ("a member is veiled like a crate", "        if self.bare && !member && !asking && self.veil(&mut command).is_none() {", "        if self.bare && !asking && self.veil(&mut command).is_none() {", "behind_the_interface_the_text_of_a_diagnostic"),
        ("the environment of the compiler of a crate is not emptied", "        command.env_clear().envs(kept).env(Taken::PLACED, &shown);", "        command.envs(kept).env(Taken::PLACED, &shown);", PLACES),
        ("the folder of the manifest stays the real one", "        command.env_clear().envs(kept).env(Taken::PLACED, &shown);", "        command.env_clear().envs(kept).env(Taken::PLACED, &placed);", PLACES),
        ("the path of the manifest stays the real one", "            command.env(Self::MANIFEST, Path::new(&shown).join(file));", "            command.env(Self::MANIFEST, placed.join(file));", PLACES),
        ("the names of the package are emptied as well", "                    .is_some_and(|name| Self::spoken(name) && !Self::PLACES.contains(&name))", "                    .is_some_and(|name| Self::spoken(name) && Self::PLACES.contains(&name))", PLACES),
        ("one file of kept functions for both modes", "        Some(folder.join(match veil.is_empty() {", "        Some(folder.join(match true {", KEPT),
        ("the kept functions depend on the cargo home", "..Stock::seeded(library, Stock::veil(\"\", \"\"))", "..Stock::seeded(library, Stock::veil(\"\", home))", KEPT),
        ("the file of kept functions holds the table of paths", "        let veil = std::mem::take(&mut seed.veil);", "        let veil = seed.veil.clone();", KEPT),
        ("functions dropped at their limit lose the places", "                veil: std::mem::take(&mut stock.veil),\n", "", LIBRARY),
        ("a page with an allocator of its own loses the places", "            closed: true,\n            veil: stock.veil.clone(),", "            closed: true,", LIBRARY),
        ("the loader does not find a crate behind its placeholder", "        let real = self.unveiled(path).unwrap_or_else(|| self.root.join(path));", "        let real = self.root.join(path);", "while_the_interface_is_on_a_diagnostic_shows"),
        ("a file behind a placeholder is read without the check of the folders of crates", "        if self.shipped(&plain) {", "        if self.shipped(&plain) || path.starts_with(Stock::OUTSIDE) {", "behind_the_interface_a_placeholder_in_a_path"),
        ("the analysis is not told the cargo home", "                false => Crates::spelled(&self.crates.home)", "                false => Crates::spelled(Path::new(\"\"))", "behind_the_interface_a_cargo_home_named_through_a_link"),
        ("the analysis is told the given spelling of the cargo home only", "                false => Crates::spelled(&self.crates.home)", "                false => vec![self.crates.home.as_os_str().as_encoded_bytes().to_vec()]", "behind_the_interface_a_cargo_home_named_through_a_link"),
        ("the served folder is not among the places", "        veil.extend(spelled(within, \"\"));\n", "", "behind_the_interface_a_module_named_by_the_path_of_the_served_folder"),
        ("the text of a diagnostic keeps the paths", "                Outcome::Rejected(trouble, self.hidden(&report))", "                Outcome::Rejected(trouble, report)", "behind_the_interface_the_text_of_a_diagnostic"),
    )

    @classmethod
    def mutated(cls, file, cases, only):
        original = file.read_text()
        try:
            for name, old, new, test in cases:
                if only and only not in name:
                    continue
                if original.count(old) != 1:
                    print(f"NOT APPLIED ({original.count(old)} places)\t{name}", flush=True)
                    continue
                file.write_text(original.replace(old, new))
                ran = subprocess.run(["cargo", "test", "--test", "acceptance", "--", test], capture_output=True, text=True)
                built = "error: could not compile" not in ran.stderr
                verdict = "does not build" if not built else ("red" if ran.returncode != 0 else "GREEN")
                print(f"{verdict}\t{file}\t{name}\t{test}", flush=True)
        finally:
            file.write_text(original)

    @classmethod
    def main(cls):
        only = sys.argv[1] if len(sys.argv) > 1 else ""
        cls.mutated(cls.SOURCE, cls.CASES, only)


Mutations.main()
