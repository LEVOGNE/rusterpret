import subprocess, sys
from pathlib import Path

ALL = {
    'baseline': ('    const KEPT: &\'static str = "incremental";', '    const KEPT: &\'static str = "incremental";'),
    'key-without-fingerprint': ('                " made by {} under {:016x}",\n                self.tcx.crate_name(maker),\n                self.makers.mark', '                " made by {} under {:016x}",\n                self.tcx.crate_name(maker),\n                0u64'),
    'unsize-not-a-check': ('            if pointed || (dynamic && matches!(coercion, ty::adjustment::PointerCoercion::Unsize)) {', '            if pointed {'),
    'reify-not-a-check': ('            if pointed || (dynamic && matches!(coercion, ty::adjustment::PointerCoercion::Unsize)) {', '            if dynamic && matches!(coercion, ty::adjustment::PointerCoercion::Unsize) {'),
    'constant-not-a-check': ('                if hidden {\n                    self.found = true;', '                if hidden && false {\n                    self.found = true;'),
    'flag-in-two-words-missed': ('                    || ((*word == "-C" || *word == "--codegen")\n                        && words.get(at + 1).is_some_and(|next| set(next)))', ''),
    'flag-in-one-word-missed': ('                word.strip_prefix("-C")\n                    .is_some_and(|rest| !rest.is_empty() && set(rest))\n                    || ', '                '),
    'any-word-with-the-name': ('                let set = |value: &str| value.starts_with(&format!("{name}="));', '                let set = |value: &str| value.contains(name);'),
}
TESTS = [
    'an_instance_two_libraries_share_that_reaches_a_method_through_a_vtable_answers_as_cargo_run_or_is_refused',
    'a_running_server_follows_a_change_between_two_states_with_other_overflow_checks',
    'overflow_checks_that_differ_beside_crates_rustflags_and_opt_levels_answer_as_cargo_run_or_are_refused',
    'a_running_server_follows_the_overflow_checks_of_a_crate_when_they_change_and_change_back',
    'overflow_checks_of_a_page_and_its_library_follow_each_instance_as_cargo_run',
    'a_running_server_follows_the_overflow_checks_of_a_library_when_they_change_and_change_back',
    'an_instance_two_libraries_share_with_other_overflow_checks_is_refused',
    'tangle_a_page_without_overflow_checks_and_a_library_with_them_answers_as_cargo_run',
    'tangle_a_profile_with_other_overflow_checks_for_one_package_of_the_chain_answers_as_cargo_run',
    'twenty_one_pages_of_one_server_follow_the_overflow_checks_of_the_profile_as_it_changes',
    'the_page_takes_overflow_checks_and_debug_assertions_from_its_profile_as_cargo_run',
    'functions_of_the_standard_library_that_inherit_overflow_checks_follow_the_settings_of_the_page_as_cargo_run',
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
        done = subprocess.run(["cargo", "test", "-j", "3", "--test", "acceptance", "--no-run"], cwd=self.tree, capture_output=True, text=True)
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
