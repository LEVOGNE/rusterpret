import subprocess, sys
from pathlib import Path

ALL = {
    'baseline': ('    const KEPT: &\'static str = "incremental";', '    const KEPT: &\'static str = "incremental";'),
    'dry-call-runs-the-compiler': ('            if self.marks.is_some() {\n                return ExitCode::SUCCESS;\n            }', '            if self.marks.is_some() && false {\n                return ExitCode::SUCCESS;\n            }'),
    'formula-never-checked': ('                    proved &= filed || seen;', '                    proved &= true;'),
    'choice-by-name-only': ('            match known\n                .filter(|_| self.proved)\n                .and_then(|known| known.into_iter().min())\n            {\n                Some((_, taken)) => return taken,', '            match known\n                .filter(|_| self.proved)\n                .and_then(|known| known.into_iter().min_by_key(|(_, krate)| tcx.crate_name(*krate).to_string()))\n            {\n                Some((_, taken)) => return taken,'),
    'largest-instead-of-smallest': ('                .and_then(|known| known.into_iter().min())\n            {\n                Some((_, taken)) => return taken,', '                .and_then(|known| known.into_iter().max())\n            {\n                Some((_, taken)) => return taken,'),
    'failed-call-taken': ('        if !output.status.success() {\n            return Err(refusal(String::from(\n                "a package of the project has other overflow checks than the page, and cargo did not name', '        if !output.status.success() && false {\n            return Err(refusal(String::from(\n                "a package of the project has other overflow checks than the page, and cargo did not name'),
    'crate-named-twice-taken': ('            let [own] = native.get(name).map(Vec::as_slice).unwrap_or_default() else {', '            let [own, ..] = native.get(name).map(Vec::as_slice).unwrap_or_default() else {'),
    'forced-version-allowed': ('        if std::env::var_os("RUSTC_FORCE_RUSTC_VERSION").is_some() {', '        if std::env::var_os("RUSTC_FORCE_RUSTC_VERSION").is_some() && false {'),
    'marks-of-the-check-calls-as-native': ('                    native.insert(*krate, identity(listed(own)));', '                    native.insert(*krate, actual);'),
    'stage-one-undone': ('                (\n                    tcx.crate_name(*exporter).to_string(),\n                    tcx.stable_crate_id(*exporter),\n                )', '                (\n                    String::new(),\n                    tcx.stable_crate_id(*exporter),\n                )'),
    'build-folder-not-removed-before': ('            let _ = fs::remove_dir_all(marked.with_extension("built"));\n            let _ = fs::remove_file(&marked);', '            let _ = fs::remove_file(&marked);'),
}
TESTS = [
    'a_project_cannot_hand_the_settings_of_rusterpret_to_its_processes',
    'a_running_server_follows_a_change_between_two_states_with_other_overflow_checks',
    'a_running_server_follows_the_overflow_checks_of_a_crate_when_they_change_and_change_back',
    'a_running_server_follows_the_overflow_checks_of_a_library_when_they_change_and_change_back',
    'a_shared_instance_answers_the_same_at_a_second_start_and_after_a_change_that_compiles_nothing',
    'an_instance_two_libraries_share_that_hands_out_a_function_pointer_with_a_check_answers_as_cargo_run',
    'an_instance_two_libraries_share_that_reaches_a_method_through_a_vtable_answers_as_cargo_run',
    'an_instance_two_libraries_share_whose_vtable_has_a_check_answers_as_cargo_run',
    'an_instance_two_libraries_share_with_other_overflow_checks_answers_as_cargo_run',
    'overflow_checks_that_differ_beside_crates_rustflags_and_opt_levels_answer_as_cargo_run_or_are_refused',
    'the_marks_read_for_the_choice_of_a_shared_instance_are_those_of_cargo_build_in_the_project',
    'the_wrapper_asked_for_the_marks_writes_a_note_and_starts_no_compiler',
    'the_wrapper_of_rusterpret_starts_no_program_in_the_place_of_the_compiler',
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
        done = subprocess.run(["cargo", "test", "-j", "6", "--test", "acceptance", "--no-run"], cwd=self.tree, capture_output=True, text=True)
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
