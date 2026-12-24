import subprocess, sys
from pathlib import Path

ALL = {
    'baseline': ('    const KEPT: &\'static str = "incremental";', '    const KEPT: &\'static str = "incremental";'),
    'maker-always-caller': ('        let generic = instance.args.non_erasable_generics().next().is_some();\n        let linked', '        if true {\n            return caller;\n        }\n        let generic = instance.args.non_erasable_generics().next().is_some();\n        let linked'),
    'page-never-shares': ('            true => tcx.sess.opts.share_generics(),', '            true => false,'),
    'libraries-always-share': ('                .is_some_and(|(_, shares, _)| *shares),', '                .is_some(),'),
    'runtime-checks-of-the-session': ('                    mir::RuntimeChecks::OverflowChecks => self.owner.checks(),', '                    mir::RuntimeChecks::OverflowChecks => self.owner.tcx.sess.overflow_checks(),'),
    'asserts-of-the-session': ('                if msg.is_optional_overflow_check() && !self.owner.checks() =>', '                if msg.is_optional_overflow_check() && !self.owner.tcx.sess.overflow_checks() =>'),
    'split-never': ('        if settings.windows(2).any(|pair| pair[0] != pair[1]) {\n            self.split = true;', '        if settings.windows(2).any(|pair| pair[0] != pair[1]) {\n            self.split = false;'),
    'other-target-allowed': ('        if shared && Library::target() != Library::HOST {', '        if shared && Library::target() != Library::HOST && false {'),
    'no-emit-mir-for-crates': ('            if self.shared && !asking {', '            if self.shared && !asking && false {'),
    'no-own-build-folder': ('            true => place.join(Self::SHARED).display().to_string(),', '            true => place.display().to_string(),'),
    'kept-without-maker': ('            false => format!(" made by {}", self.tcx.crate_name(maker)),', '            false => String::new(),'),
    'never-rule-dropped': ('        if !self.shares(tcx, caller) && !never {', '        if !self.shares(tcx, caller) {'),
    'reaches-always': ('                below.contains(&other) || !self.settings.contains_key(&other)', '                true'),
    'no-emit-mir-for-locals': ('        if shared {\n            arguments.push(String::from(Shim::LISTED));', '        if shared && false {\n            arguments.push(String::from(Shim::LISTED));'),
}
TESTS = [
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
