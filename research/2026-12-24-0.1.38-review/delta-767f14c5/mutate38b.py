import subprocess, sys
from pathlib import Path

ALL = {
    'baseline': ('    const KEPT: &\'static str = "incremental";', '    const KEPT: &\'static str = "incremental";'),
    'libraries-always-share': ('                .is_some_and(|(_, shares, _)| *shares),', '                .is_some(),'),
    'reaches-always': ('                below.contains(&other) || !self.settings.contains_key(&other)', '                true'),
    'kept-without-maker': ('            false => format!(" made by {}", self.tcx.crate_name(maker)),', '            false => String::new(),'),
    'never-rule-dropped': ('        if !self.shares(tcx, caller) && !never {', '        if !self.shares(tcx, caller) {'),
    'no-emit-mir-for-crates': ('            if self.shared && !asking {', '            if self.shared && !asking && false {'),
    'no-own-build-folder': ('            true => place.join(Self::SHARED).display().to_string(),', '            true => place.display().to_string(),'),
    'rustflags-ignored': ('        if flagged("overflow-checks") {\n            return Ok(Vec::new());', '        if flagged("overflow-checks") && false {\n            return Ok(Vec::new());'),
    'debug-assertions-flag-allowed': ('        if flagged("debug-assertions") {', '        if flagged("debug-assertions") && false {'),
    'other-levels-allowed': ('        if levels.windows(2).any(|pair| pair[0] != pair[1]) {', '        if levels.windows(2).any(|pair| pair[0] != pair[1]) && false {'),
    'page-shares-by-its-session': ('                .map_or_else(|| tcx.sess.opts.share_generics(), |(_, shares, _)| *shares),', '                .map_or_else(|| tcx.sess.opts.share_generics(), |(_, _, _)| tcx.sess.opts.share_generics()),'),
    'every-shared-instance-refused': ('        if settings.windows(2).any(|pair| pair[0] != pair[1]) && self.overflowing(tcx, instance) {', '        if settings.windows(2).any(|pair| pair[0] != pair[1]) {'),
    'search-skips-calls': ('                                if !linked {\n                                    open.push(next);', '                                if !linked && false {\n                                    open.push(next);'),
    'search-skips-runtime-checks': ('            if optional.found {\n                found = true;\n                continue;', '            if optional.found && false {\n                found = true;\n                continue;'),
    'search-skips-drops': ('                        open.push(Instance::resolve_drop_glue(tcx, dropped));', '                        let _ = Instance::resolve_drop_glue(tcx, dropped);'),
    'search-takes-virtual-as-quiet': ('                ty::InstanceKind::Virtual(..) => {\n                    found = true;\n                    continue;', '                ty::InstanceKind::Virtual(..) => {\n                    continue;'),
}
TESTS = [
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
