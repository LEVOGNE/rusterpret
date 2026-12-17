import subprocess
import sys
from pathlib import Path


class Mutations:
    LIST = [
        ("Crates::build, the manifests of the path dependencies that are not built are not laid into the copy",
         "        for folder in &unbuilt {\n            let mut bytes = Vec::new();",
         "        for folder in unbuilt.iter().take(0) {\n            let mut bytes = Vec::new();",
         ["tangle_a_library_named_for_another_target_is_not_built_and_not_missed", "tangle_a_library_for_macos_with_a_library_of_its_own_and_one_for_linux"]),
        ("Crates::owning, the manifests of the libraries that are not built are not watched",
         "            .chain(\n                unbuilt\n                    .iter()\n                    .map(|folder| ground.join(folder).join(Self::MANIFEST)),\n            )",
         "            .chain(\n                unbuilt\n                    .iter()\n                    .take(0)\n                    .map(|folder| ground.join(folder).join(Self::MANIFEST)),\n            )",
         ["tangle_a_library_for_macos_with_a_library_of_its_own_and_one_for_linux"]),
        ("Crates::spare never asks cargo",
         "    fn spare(lock: &[u8], seen: &Json) -> bool {\n",
         "    fn spare(lock: &[u8], seen: &Json) -> bool {\n        if !lock.is_empty() || seen == &Json::Null {\n            return false;\n        }\n",
         ["tangle_a_library_begins_to_use_another_and_stops_and_the_lockfile_follows", "a_lockfile_with_a_package_no_longer_needed_that_may_not_be_written_fails_as_cargo_run_and_is_written_once_it_may"]),
        ("Crates::spare takes a local package the plan does not hold for one from a registry",
         "            if !sourced && !planned {",
         "            if !sourced && sourced && !planned {",
         ["tangle_a_library_for_macos_with_a_library_of_its_own_and_one_for_linux", "tangle_a_library_begins_to_use_another_and_stops_and_the_lockfile_follows"]),
        ("Crates::spare asks cargo also for a crate from a registry the plan does not hold (correct, and one call of cargo more; no test can tell)",
         "            if !sourced && !planned {",
         "            if !planned {",
         ["a_lockfile_that_names_a_package_for_another_target_is_not_written_anew", "tangle_a_crate_named_for_another_target_with_a_crate_of_its_own_leaves_the_lockfile_when_it_goes"]),
        ("Crates::build, a lockfile with a package the plan does not hold is taken for one that does not fit (the guards run before cargo is asked)",
         "self.relocked(root, &place, &copy, Some(lock.as_slice()), false, serial)",
         "self.relocked(root, &place, &copy, Some(lock.as_slice()), true, serial)",
         ["a_lockfile_that_names_a_package_for_another_target_is_not_written_anew"]),
        ("Crates::relocked writes also when cargo did not change the lockfile",
         "        if Some(fresh.as_slice()) == stale {\n            return failure.map_or(Ok(None), Err);\n        }",
         "        if Some(fresh.as_slice()) == stale && failure.is_some() {\n            return failure.map_or(Ok(None), Err);\n        }",
         ["a_lockfile_that_names_a_package_for_another_target_is_not_written_anew"]),
        ("Crates::relocked, a lockfile cargo wrote before it failed is not taken over",
         "            (Ok(fresh), _) => fresh,\n            (Err(_), Some(failure)) => return Err(failure),",
         "            (Ok(_), Some(failure)) => return Err(failure),\n            (Ok(fresh), _) => fresh,\n            (Err(_), Some(failure)) => return Err(failure),",
         ["tangle_one_library_under_two_names_fails_as_cargo_fails"]),
        ("Crates::traced, a library named by an absolute and by a relative path is not refused",
         "        if ways[1].iter().any(|named| ways[0].contains(named)) {",
         "        if ways[1].iter().any(|named| ways[0].contains(named)) && findings.len() > usize::MAX - 1 {",
         ["tangle_one_library_by_a_relative_and_by_an_absolute_path_is_refused_with_the_reason"]),
    ]

    def __init__(self, tree, out):
        self.tree = Path(tree)
        self.source = self.tree / "src/main.rs"
        self.out = Path(out)
        self.clean = self.source.read_text()

    def run(self):
        report = []
        for number, (what, old, new, tests) in enumerate(self.LIST, 1):
            if self.clean.count(old) != 1:
                report.append(f"{number}. {what}: the place was found {self.clean.count(old)} times, NOT RUN")
                continue
            self.source.write_text(self.clean.replace(old, new))
            lines = []
            for test in tests:
                done = subprocess.run(["cargo", "test", "--test", "acceptance", "--", test, "--exact"], cwd=self.tree, capture_output=True, text=True)
                result = next((line for line in done.stdout.splitlines() if line.startswith("test result")), "no result: " + done.stderr[-300:])
                said = next((line for line in done.stdout.splitlines() if ": the lockfile" in line or "assertion" in line or "is not" in line), "")
                lines.append(f"   {test}: {'FAILED' if 'FAILED' in result else 'passed' if ' 1 passed' in result else result} {said[:160]}")
            self.source.write_text(self.clean)
            report.append(f"{number}. {what}:\n" + "\n".join(lines))
            print(report[-1], flush=True)
        self.out.write_text("\n".join(report) + "\n")


if __name__ == "__main__":
    Mutations(sys.argv[1], sys.argv[2]).run()
