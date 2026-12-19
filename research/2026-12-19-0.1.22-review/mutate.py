import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "2026-12-17-0.1.22"))
from mutate import Mutations

PATTERNS = ['a_pattern_for_members_meets_the_folders_cargo_meets', 'workspace_patterns_with_a_set_and_a_question_mark']
CHECKS = ['a_member_of_a_workspace_passes_the_checks_of_a_path_dependency_before_its_manifest_is_read']
EXCLUDED = ['a_folder_that_exclude_names_is_neither_checked_nor_read', 'workspace_a_glob_with_an_excluded_folder_whose_manifest_is_broken']
REFUSED = ['a_workspace_that_cargo_run_does_not_take_at_its_root_is_refused_and_no_lockfile_is_written']
WATCHED = ['a_manifest_of_a_member_nobody_builds_that_changes_with_the_same_length_and_time_is_seen', 'a_member_that_arrives_below_a_pattern_or_through_the_interface_joins_the_workspace_and_leaves_it_again', 'workspace_a_folder_below_a_glob_gets_its_manifest_later']


class Review(Mutations):
    LIST = [
        ('Graph::fits, ? also meets nothing',
         "            Some(('?', rest)) => !name.is_empty() && Self::fits(rest, &name[1..]),",
         "            Some(('?', rest)) => Self::fits(rest, name) || (!name.is_empty() && Self::fits(rest, &name[1..])),",
         PATTERNS),
        ('Graph::fits, a range leaves its last sign out',
         '                        held |= (set[at]..=set[at + 2]).contains(sign);',
         '                        held |= (set[at]..set[at + 2]).contains(sign);',
         PATTERNS),
        ('Graph::fits, a set that is negated meets as one that is not',
         '                held != negated && Self::fits(after, left)',
         '                held && Self::fits(after, left)',
         PATTERNS),
        ('Graph::matched, a link on the way of a pattern is listed',
         '                if let Some(finding) = Crates::strayed(ground, &folder) {\n                    return Err(finding);',
         '                if let Some(finding) = Crates::strayed(ground, &folder).filter(|_| read > Self::READ) {\n                    return Err(finding);',
         CHECKS),
        ('Crates::followed, a folder that members name by itself is left out when exclude names it',
         '                && !members.iter().any(|named| folder.starts_with(named))',
         '',
         EXCLUDED + PATTERNS),
        ('Crates::followed, cargo is asked about the copy although a member was refused',
         '            false => folders.len(),\n        };\n        let mut told',
         '            false => 0,\n        };\n        let mut told',
         CHECKS),
        ('Crates::inputs, the manifests of the members are watched by their state and not by their bytes',
         '        for path in noticed.iter().filter(|path| path.ends_with(Self::MANIFEST)) {\n            path.hash(&mut hasher);\n            Self::sorted(path, &mut hasher);\n        }\n        let stated = noticed\n            .iter()\n            .filter(|path| !path.ends_with(Self::MANIFEST));',
         '        let stated = noticed.iter();',
         WATCHED),
        ('Crates::sorted, the time of a folder is not hashed',
         '        if sort == Self::FOLDER {',
         '        if sort == Self::FOLDER && failure != 0 {',
         WATCHED),
        ('Crates::followed, a folder that exclude names is not laid into the copy',
         '                        false => scratch.hollow(&folder),\n                    }\n                    .map_err(unwritten)?;',
         '                        false => Ok(()),\n                    }\n                    .map_err(unwritten)?;',
         EXCLUDED),
        ('Crates::build, what is no member is not laid into the second copy',
         '            hollow.iter().try_for_each(|(inner, folder)| match folder {',
         '            hollow.iter().take(0).try_for_each(|(inner, folder)| match folder {',
         EXCLUDED + PATTERNS),
        ('Crates::followed, only the paths of the manifest that was asked about are followed',
         '                    if own != manifest && !own.starts_with(&inner) {',
         '                    if own != manifest {',
         ['workspace_members_by_a_glob', 'workspace_members_with_crates_of_the_registry_one_used_by_nobody', 'a_member_of_a_workspace_passes_the_checks_of_a_path_dependency_before_its_manifest_is_read']),
        ('Graph::chosen, a default member counts as a rival only with a library',
         '            .any(|kind| kind.as_text() == Some("bin"));',
         '            .any(|kind| kind.as_text() == Some("proc-macro"));',
         REFUSED),
        ('Crates::taken, a manifest that is no regular file is not named',
         '            if Self::special(&real) && Self::strayed(ground, &file).is_none() {',
         '            if Self::special(&real) && Self::strayed(ground, &file).is_some() {',
         CHECKS),
    ]

    def run(self):
        report = []
        for number, (what, old, new, tests) in enumerate(self.LIST, 1):
            if self.clean.count(old) != 1:
                report.append(f"{number}. {what}: the place was found {self.clean.count(old)} times, NOT RUN")
                print(report[-1], flush=True)
                continue
            self.source.write_text(self.clean.replace(old, new))
            lines = []
            try:
                for test in tests:
                    done = subprocess.run(["cargo", "test", "-j", "4", "--test", "acceptance", "--", test, "--exact"], cwd=self.tree, capture_output=True, text=True)
                    result = next((line for line in done.stdout.splitlines() if line.startswith("test result")), "no result: " + done.stderr[-300:])
                    said = next((line for line in done.stdout.splitlines() if ": the lockfile" in line or "assertion" in line or "is not" in line), "")
                    lines.append(f"   {test}: {'FAILED' if 'FAILED' in result else 'passed' if ' 1 passed' in result else result} {said[:160]}")
            finally:
                self.source.write_text(self.clean)
            report.append(f"{number}. {what}:\n" + "\n".join(lines))
            print(report[-1], flush=True)
        self.out.write_text("\n".join(report) + "\n")


if __name__ == "__main__":
    Review(sys.argv[1], sys.argv[2]).run()
