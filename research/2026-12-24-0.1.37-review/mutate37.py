import subprocess, sys
from pathlib import Path

ALL = {
    "baseline": ("    const STOOD: &'static str = \"RUSTERPRET_CALLS_STOOD\";", "    const STOOD: &'static str = \"RUSTERPRET_CALLS_STOOD\";"),
    "stood-ignored": ("                Some(stood) if name == Self::STANDING => stood.clone(),", "                Some(stood) if name == Self::STANDING && false => stood.clone(),"),
    "snapshot-not-passed": ("            false => (apart.as_path(), &[\"--config\", snapshot.as_str()]),", "            false => (apart.as_path(), &[]),"),
    "not-apart": ("            false => (apart.as_path(), &[\"--config\", snapshot.as_str()]),", "            false => (root, &[\"--config\", snapshot.as_str()]),"),
    "mode-open": ("            .mode(0o600)\n            .open(calls.join(Frozen::FILE))", "            .mode(0o644)\n            .open(calls.join(Frozen::FILE))"),
    "environment-kept": ("        let given = move |name: &str| !bare && std::env::var_os(name).is_some();", "        let given = move |name: &str| !bare && std::env::var_os(name).is_some() && false;"),
    "relative-left": ("            Some((_, base)) => base.clone(),", "            Some((_, _)) => None,"),
    "stray-unchecked": ("            .find(|path| real(path).is_none_or(|found| !known.contains(&found)));", "            .find(|path| real(path).is_none_or(|found| !known.contains(&found)))\n            .filter(|_| false);"),
    "prune-lock-ignored": ("        if number == std::process::id().to_string() {\n            return false;", "        if true {\n            return false;"),
    "differing-package-allowed": ("                && page != own\n                && id != top", "                && page != own\n                && id != top\n                && false"),
}
TESTS = [
    "flags_and_variables_of_a_configuration_in_the_project_above_it_and_in_the_cargo_home_answer_as_cargo_run",
    "a_change_of_the_manifest_keeps_the_analysis_running_and_the_folder_a_page_reads_as_its_own",
    "with_a_snapshot_of_its_configuration_cargo_plans_the_units_it_plans_without_it",
    "a_variable_written_under_env_while_cargo_waits_reaches_no_process_cargo_starts",
    "a_secret_of_the_configuration_of_cargo_stays_out_of_answers_logs_and_what_is_left_in_the_cache",
    "cold_start_a_configuration_above_the_cache_and_not_above_the_project_refuses_the_project",
    "a_prune_leaves_the_folder_another_prune_is_removing",
    "no_variable_a_page_can_ask_for_names_the_folder_cargo_runs_in",
    "overflow_checks_that_differ_between_a_page_and_its_library_are_refused_where_each_instance_would_follow_its_own_crate",
    "a_project_cannot_hand_the_settings_of_rusterpret_to_its_processes",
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
