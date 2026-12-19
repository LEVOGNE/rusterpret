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
        ('Graph::chosen, default members beside the root are taken',
         '        let beside = defaults.iter().any(|member| member != top);',
         '        let beside = defaults.iter().any(|member| member != top) && defaults.is_empty();',
         ['a_workspace_that_cargo_run_does_not_take_at_its_root_is_refused_and_no_lockfile_is_written', 'default_members_beside_the_root_are_refused_because_cargo_run_builds_them_and_unites_their_features']),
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
         '        let mark = self.noticing(&Noticed::default(), serial).unwrap_or(mark);',
         ['a_member_that_arrives_below_a_pattern_or_through_the_interface_joins_the_workspace_and_leaves_it_again', 'workspace_a_folder_below_a_glob_gets_its_manifest_later']),
        ('Crates::followed, the folder of the sources of a member is not watched',
         '                        real.join(Self::SOURCES),\n',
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
         '                    .filter(|manifest| !noticed.held.contains(manifest)),',
         '                    .filter(|manifest| !noticed.held.contains(manifest) || !manifest.as_os_str().is_empty()),',
         ['workspace_members_by_a_glob', 'a_member_that_arrives_below_a_pattern_or_through_the_interface_joins_the_workspace_and_leaves_it_again']),
        ('Graph::read, a workspace without a package at its root is taken',
         '            return Err(vec![String::from(Self::VIRTUAL)]);',
         '            return Ok(Graph { direct: Vec::new(), shipped: Vec::new(), packages: Vec::new(), owned: Vec::new(), spare: Vec::new() });',
         ['a_workspace_that_cargo_run_does_not_take_at_its_root_is_refused_and_no_lockfile_is_written']),
        ('Crates::inputs, the manifest of a member is watched by its length and time, not by its bytes',
         '        for path in noticed.iter().filter(|path| path.ends_with(Self::MANIFEST)) {\n            path.hash(&mut hasher);\n            Self::sorted(path, &mut hasher);\n        }',
         '        for path in noticed.iter().filter(|path| path.ends_with(Self::MANIFEST)) {\n            path.hash(&mut hasher);\n            fs::metadata(path).ok().map(|found| (found.len(), found.modified().ok())).hash(&mut hasher);\n        }',
         ['a_manifest_of_a_member_nobody_builds_that_changes_with_the_same_length_and_time_is_seen']),
        ('Crates::taken, a manifest of any size is read',
         '        if heavy {\n            findings.push(format!(',
         '        if heavy && bytes.is_empty() {\n            findings.push(format!(',
         ['a_manifest_of_a_member_or_a_path_dependency_over_16_mib_is_refused_unread_and_no_lockfile_is_written', 'a_library_named_for_another_target_passes_the_checks_of_one_that_is_built']),
        ('Crates::followed, a member that was refused is watched as one that was taken, through its link',
         '                    noticed.shunned.push(real.join(Self::MANIFEST));',
         '                    noticed.held.push(real.join(Self::MANIFEST));',
         ['a_member_that_is_refused_is_watched_without_following_a_link_and_runs_when_the_link_is_gone']),
        ('Crates::followed, a member that was refused is not watched at all',
         '                    noticed.shunned.push(real.join(Self::MANIFEST));',
         '',
         ['a_member_that_is_refused_is_watched_without_following_a_link_and_runs_when_the_link_is_gone']),
        ('Crates::followed, a path dependency that was refused is not watched',
         '                    noticed\n                        .shunned\n                        .push(ground.join(named).join(Self::MANIFEST));',
         '',
         ['a_manifest_of_a_member_or_a_path_dependency_over_16_mib_is_refused_unread_and_no_lockfile_is_written']),
        ('Crates::followed, cargo is asked in the real folder for the workspace above also when a member was refused',
         '            && !shut\n',
         '',
         ['a_member_that_is_refused_is_watched_without_following_a_link_and_runs_when_the_link_is_gone']),
        ('Crates::unfollowed, the place behind a link is not part of the state',
         '                    fs::read_link(&reached).ok().hash(hasher);\n',
         '',
         ['a_member_that_is_refused_is_watched_without_following_a_link_and_runs_when_the_link_is_gone']),
        ('Graph::matched, no limit for the stars and the length of a part of a pattern',
         '            if part.chars().count() > Self::LONGEST || stars > Self::STARS {',
         '            if part.chars().count() > usize::MAX - 1 {',
         ['a_pattern_of_many_stars_is_met_in_time_and_one_beyond_the_limits_is_refused']),
        ('Graph::fits, after a star that failed the next try starts where the last one started',
         '                    star = Some((after, held + 1));\n                    at = after;\n                    on = held + 1;',
         '                    star = None;\n                    at = after;\n                    on = held + 1;',
         ['a_pattern_of_many_stars_is_met_in_time_and_one_beyond_the_limits_is_refused', 'a_pattern_for_members_meets_the_folders_cargo_meets']),
        ('Graph::tidy, a dot before a path stays',
         '            .filter(|part| !part.is_empty() && *part != ".")',
         '            .filter(|part| !part.is_empty())',
         ['members_and_exclude_written_with_a_dot_before_the_path_are_taken_as_cargo_takes_them']),
        ('Crates::inputs, the folder a pattern lists is watched by its time, not by its names',
         '            Self::named(path, &mut hasher);',
         '            fs::metadata(path).and_then(|found| found.modified()).ok().hash(&mut hasher);',
         ['a_member_that_arrives_below_a_pattern_is_seen_also_when_the_time_of_the_folder_is_set_back', 'a_member_that_arrives_below_a_pattern_or_through_the_interface_joins_the_workspace_and_leaves_it_again']),
        ('Graph::linked, a name in another case is called a link (shows only on a file system that does not tell the cases apart)',
         '            None => Self::RENAMED,',
         '            None => Self::LINKED,',
         ['a_pattern_for_members_meets_the_folders_cargo_meets']),
        ('Crates::followed, a member named by an absolute path is left to cargo',
         '            if pattern.starts_with(\'/\') {',
         '            if pattern.starts_with(\'/\') && pattern.is_empty() {',
         ['behind_the_interface_a_pattern_tells_whether_a_name_with_a_dot_is_there_and_nothing_else']),
        ('Crates::followed, a member named by a path that leads up is left to cargo',
         '            if Path::new(pattern).starts_with("..") {',
         '            if Path::new(pattern).starts_with("..") && pattern.is_empty() {',
         ['behind_the_interface_a_pattern_tells_whether_a_name_with_a_dot_is_there_and_nothing_else', 'a_member_of_a_workspace_passes_the_checks_of_a_path_dependency_before_its_manifest_is_read']),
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
