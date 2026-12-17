import subprocess
import sys
from pathlib import Path


class Mutations:
    LIST = [
        ('Crates::followed, the members the manifest names are not laid into the copy',
         '        for pattern in &members {',
         '        for pattern in members.iter().take(0) {',
         ['workspace_members_by_a_glob', 'a_member_that_arrives_below_a_pattern_or_through_the_interface_joins_the_workspace_and_leaves_it_again']),
        ('Crates::followed, exclude is not looked at',
         '                if wild && (filed || left(&folder)) {',
         '                if wild && filed {',
         ['a_folder_that_exclude_names_is_neither_checked_nor_read', 'workspace_a_glob_with_an_excluded_folder_whose_manifest_is_broken']),
        ('Crates::followed, a member below a name with a dot is not refused',
         '                if Graph::hidden(&real, &grounds, self.bare) {\n                    findings.push(String::from(Graph::DOTTED));',
         '                if Graph::hidden(&real, &grounds, self.bare) && findings.len() > usize::MAX - 1 {\n                    findings.push(String::from(Graph::DOTTED));',
         ['a_member_of_a_workspace_passes_the_checks_of_a_path_dependency_before_its_manifest_is_read']),
        ('Graph::matched, a folder below a name with a dot is listed for a pattern',
         '                if Self::hidden(&ground.join(&folder), &grounds, bare) {',
         '                if Self::hidden(&ground.join(&folder), &grounds, bare) && read > Self::READ {',
         ['a_member_of_a_workspace_passes_the_checks_of_a_path_dependency_before_its_manifest_is_read']),
        ('Graph::matched, no limit for the folders a pattern meets',
         '            if next.len() > Self::MOST {',
         '            if next.len() > usize::MAX - 1 {',
         ['a_member_of_a_workspace_passes_the_checks_of_a_path_dependency_before_its_manifest_is_read']),
        ('Graph::matched, no limit for the entries that are read',
         '                    if read > Self::READ {',
         '                    if read > usize::MAX - 1 {',
         ['a_member_of_a_workspace_passes_the_checks_of_a_path_dependency_before_its_manifest_is_read']),
        ('Graph::matched, a pattern with ** is followed as one with *',
         '            if part.contains("**") {',
         '            if part.contains("****") {',
         ['a_pattern_for_members_meets_the_folders_cargo_meets', 'a_workspace_that_cargo_run_does_not_take_at_its_root_is_refused_and_no_lockfile_is_written']),
        ('Graph::matched, a part without a sign is kept where nothing lies',
         '                reached.retain(|folder| fs::symlink_metadata(ground.join(folder)).is_ok());',
         '                reached.retain(|folder| !folder.as_os_str().is_empty());',
         ['a_pattern_for_members_meets_the_folders_cargo_meets']),
        ('Graph::fits, ^ takes a set for its opposite as ! does',
         "                let negated = rest.first() == Some(&'!');",
         "                let negated = matches!(rest.first(), Some('!' | '^'));",
         ['a_pattern_for_members_meets_the_folders_cargo_meets']),
        ('Graph::chosen, default-members without the root are taken',
         '        if !defaults.iter().any(|member| member == top) {',
         '        if !defaults.iter().any(|member| member == top) && defaults.len() > usize::MAX - 1 {',
         ['a_workspace_that_cargo_run_does_not_take_at_its_root_is_refused_and_no_lockfile_is_written']),
        ('Graph::chosen, a default member with a binary beside the root is taken',
         '        rival.then(|| String::from(Self::RIVAL))',
         '        (rival && defaults.is_empty()).then(|| String::from(Self::RIVAL))',
         ['a_workspace_that_cargo_run_does_not_take_at_its_root_is_refused_and_no_lockfile_is_written']),
        ('Crates::followed, default-members are looked at only when the plan is read',
         '            && !chosen.is_empty()\n            && let Ok(Some(told)) = self.surveyed(root, place, serial)',
         '            && chosen.len() > usize::MAX - 1\n            && let Ok(Some(told)) = self.surveyed(root, place, serial)',
         ['a_workspace_that_cargo_run_does_not_take_at_its_root_is_refused_and_no_lockfile_is_written']),
        ('Crates::followed, a workspace without a package at its root is refused only when the plan is read',
         '                    if top.is_none() {\n                        let finding = String::from(Graph::VIRTUAL);',
         '                    if top.is_none() && folders.is_empty() {\n                        let finding = String::from(Graph::VIRTUAL);',
         ['a_workspace_that_cargo_run_does_not_take_at_its_root_is_refused_and_no_lockfile_is_written']),
        ('Crates::build, what a pattern met is not watched',
         '        let mark = self.noticing(&noticed, serial).unwrap_or(mark);',
         '        let mark = self.noticing(&[], serial).unwrap_or(mark);',
         ['a_member_that_arrives_below_a_pattern_or_through_the_interface_joins_the_workspace_and_leaves_it_again', 'workspace_a_folder_below_a_glob_gets_its_manifest_later']),
        ('Crates::followed, the folder of the sources of a member is not watched',
         '                    real.join(Self::SOURCES),\n',
         '',
         ['a_member_whose_source_arrives_after_its_manifest_runs_at_the_next_request']),
        ('Crates::followed, what a pattern meets that is no folder is not laid into the copy',
         '                        true => scratch.lay(&[(folder.as_path(), &[])]),\n                        false => scratch.hollow(&folder),\n                    }\n                    .map_err(unwritten)?;',
         '                        true => Ok(()),\n                        false => scratch.hollow(&folder),\n                    }\n                    .map_err(unwritten)?;',
         ['a_pattern_for_members_meets_the_folders_cargo_meets']),
        ('Crates::followed, the workspace above is not named as the reason',
         '            && findings.iter().any(|finding| finding == Graph::OUTSIDE)',
         '            && findings.iter().any(|finding| finding == Graph::DOTTED)',
         ['a_served_folder_that_is_a_member_of_a_workspace_above_is_refused_and_nothing_is_written']),
        ('Crates::followed, cargo is asked once for every member (correct, and slower; no test can tell)',
         '            if told.contains(&manifest) {',
         '            if told.contains(&manifest) && told.is_empty() {',
         ['workspace_members_by_a_glob', 'a_member_that_arrives_below_a_pattern_or_through_the_interface_joins_the_workspace_and_leaves_it_again']),
        ('Crates::owning, members nobody builds are read at every request (correct, and slower; no test can tell)',
         '                    .filter(|manifest| !noticed.contains(manifest)),',
         '                    .filter(|manifest| !noticed.contains(manifest) || !manifest.as_os_str().is_empty()),',
         ['workspace_members_by_a_glob', 'a_member_that_arrives_below_a_pattern_or_through_the_interface_joins_the_workspace_and_leaves_it_again']),
        ('Graph::read, a workspace without a package at its root is taken',
         '            return Err(vec![String::from(Self::VIRTUAL)]);',
         '            return Ok(Graph { direct: Vec::new(), shipped: Vec::new(), packages: Vec::new(), owned: Vec::new(), spare: Vec::new() });',
         ['a_workspace_that_cargo_run_does_not_take_at_its_root_is_refused_and_no_lockfile_is_written']),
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
