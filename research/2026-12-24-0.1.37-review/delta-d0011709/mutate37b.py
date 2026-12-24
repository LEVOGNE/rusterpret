import subprocess, sys
from pathlib import Path

ALL = {
    'baseline': ('    const STOOD: &\'static str = "RUSTERPRET_CALLS_STOOD";', '    const STOOD: &\'static str = "RUSTERPRET_CALLS_STOOD";'),
    'f12-origin-of-relative': ('                    .find(|(other, _, _, _)| *other == valued)', '                    .find(|(other, _, _, _)| *other == format!("{name}.relative"))'),
    'f14-canonical': ('            (false, true) => self.given.clone().into_os_string(),', '            (false, true) => fs::canonicalize(root).unwrap_or_default().into_os_string(),'),
    'f14-logical-ignores-pwd': ('            .filter(|here| here.is_absolute() && same(here, Path::new(".")))', '            .filter(|_| false)'),
    'f15-always-replaced': ('                Some(stood) if name == Self::STANDING && shelled(&value) => stood.clone(),', '                Some(stood) if name == Self::STANDING => stood.clone(),'),
    'f13-no-cleanup': ('            if number == own || !number.bytes().all(|digit| digit.is_ascii_digit()) {', '            if true {'),
    'f13-clean-locked-too': ('            if !file.metadata().is_ok_and(|found| found.is_file()) || file.try_lock().is_err() {', '            if !file.metadata().is_ok_and(|found| found.is_file()) {'),
    'f13-snapshot-kept': ('        let _ = fs::remove_file(self.calls(&place, serial).join(Frozen::FILE));', '        let _ = self.calls(&place, serial).join(Frozen::FILE);'),
    'f13-mode-open': ('            .mode(0o600)\n            .open(calls.join(Frozen::FILE))', '            .mode(0o644)\n            .open(calls.join(Frozen::FILE))'),
    's3-unchecked-none': ('        if self.bare\n            && let Some(finding) = self.unchecked(root, &origins, included)', '        if false\n            && let Some(finding) = self.unchecked(root, &origins, included)'),
    's3-unchecked-form-skipped': ('                if !lone {\n                    return Some(String::from(Self::INCLUDED_FORM));', '                if !lone && false {\n                    return Some(String::from(Self::INCLUDED_FORM));'),
    's3-unchecked-unknown-allowed': ('            if !known.contains(&found) {\n                return Some(String::from(Self::UNCHECKED));', '            if !known.contains(&found) && false {\n                return Some(String::from(Self::UNCHECKED));'),
    's3-lone-always': ('                    if self.bare && inward && !Self::lone(&target) {', '                    if self.bare && inward && !Self::lone(&target) && false {'),
    's3-outward-allowed': ('                    if self.bare && own && !inward {', '                    if self.bare && own && !inward && false {'),
    's3-lone-ignores-links': ('            && fs::canonicalize(&plain).is_ok_and(|real| real == plain)\n    }', '            && fs::canonicalize(&plain).is_ok()\n    }'),
    's3-lone-ignores-nlink': ('        kind.is_file()\n            && kind.nlink() == 1', '        kind.is_file()\n            && kind.nlink() >= 1'),
}
TESTS = [
    'a_change_of_an_included_file_is_taken_at_the_next_request',
    'a_change_of_the_manifest_keeps_the_analysis_running_and_the_folder_a_page_reads_as_its_own',
    'a_cycle_of_includes_and_more_than_64_included_files_end_with_their_reason_at_once',
    'a_relative_value_under_env_is_joined_to_the_folder_of_the_file_that_sets_the_value_as_cargo_run',
    'a_second_name_given_to_a_configuration_while_cargo_waits_is_refused_at_the_next_request',
    'a_secret_of_the_configuration_of_cargo_stays_out_of_answers_logs_and_what_is_left_in_the_cache',
    'a_snapshot_is_for_its_owner_alone_and_the_next_start_removes_what_a_killed_server_left',
    'a_variable_written_under_env_while_cargo_waits_reaches_no_process_cargo_starts',
    'an_included_file_of_the_cargo_home_is_taken_and_its_place_reaches_no_answer',
    'behind_the_interface_a_configuration_with_a_second_name_in_the_served_folder_is_refused',
    'behind_the_interface_an_include_of_the_cargo_home_into_the_served_folder_is_taken_as_cargo_run',
    'behind_the_interface_an_included_file_outside_or_through_a_link_is_refused_by_its_form_alone',
    'behind_the_interface_an_included_file_swapped_for_a_link_before_cargo_reads_it_is_refused',
    'every_rule_for_a_configuration_of_cargo_holds_alike_in_a_file_it_includes',
    'flags_and_variables_of_a_configuration_in_the_project_above_it_and_in_the_cargo_home_answer_as_cargo_run',
    'no_variable_a_page_can_ask_for_names_the_folder_cargo_runs_in',
    'pwd_of_a_page_is_what_cargo_run_gives_through_a_link_and_with_a_value_of_env',
    'with_a_snapshot_of_its_configuration_cargo_plans_the_units_it_plans_without_it',
]


class Mutate:
    def __init__(self, tree, original, out):
        self.tree, self.original, self.out = Path(tree), Path(original), Path(out)

    def one(self, name):
        text = self.original.read_text()
        old, new = ALL[name]
        if text.count(old) != 1:
            return f"{name}: text found {text.count(old)} times"
        (self.tree / "src/main.rs").write_text(text.replace(old, new))
        done = subprocess.run(["cargo", "test", "-j", "4", "--test", "acceptance", "--no-run"], cwd=self.tree, capture_output=True, text=True)
        if done.returncode != 0:
            return f"{name}: build fails {done.stderr[-600:]}"
        binary = self.tree / [l for l in done.stderr.splitlines() if "Executable tests/acceptance.rs" in l][0].split("(")[1].rstrip(")")
        run = subprocess.run([str(binary), "--exact", *TESTS, "--test-threads", "3"], cwd=self.tree, capture_output=True, text=True, env={**__import__("os").environ, "RUSTERPRET_BINARY": str(self.tree / "target/debug/rusterpret")})
        (self.out / f"{name}.log").write_text(run.stdout + run.stderr)
        failed = [l.split()[1] for l in run.stdout.splitlines() if l.startswith("test ") and l.endswith("FAILED")]
        return f"{name}: {'KILLED by ' + ', '.join(failed) if failed else 'SURVIVED'}"

    def run(self, names):
        try:
            for name in names:
                print(self.one(name), flush=True)
        finally:
            (self.tree / "src/main.rs").write_text(self.original.read_text())


if __name__ == "__main__":
    Mutate(sys.argv[1], sys.argv[2], sys.argv[3]).run(sys.argv[4:] or list(ALL))
