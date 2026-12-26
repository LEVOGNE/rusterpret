import subprocess, sys
from pathlib import Path

ALL = {
    'baseline': ('    const CLOSING: u64 = 1_000_000;', '    const CLOSING: u64 = 1_000_000;'),
    'copy-of-a-standard-stream-taken': ('            _ if command == duplicate && standard => Some(Err(Mishap::Standard(stream))),', '            _ if command == duplicate && standard && false => Some(Err(Mishap::Standard(stream))),'),
    'terminal-question-on-a-closed-stream': ('                if self.files.shut(stream) {\n                    return self.answered(target, 4, Err(Mishap::Code(Files::BAD)), 0);', '                if self.files.shut(stream) && false {\n                    return self.answered(target, 4, Err(Mishap::Code(Files::BAD)), 0);'),
    'write-to-the-input-answers-ebadf': ('                        false => Mishap::Standard(0),', '                        false => Mishap::Code(Files::BAD),'),
    'loader-variable-not-refused': ('            if Environment::loading(name) {\n                findings.push(format!(', '            if Environment::loading(name) && false {\n                findings.push(format!('),
    'loader-variable-handed-on': ('            .filter(|(name, _)| !Self::PLUMBING.contains(name) && !Self::loading(name))', '            .filter(|(name, _)| !Self::PLUMBING.contains(name))'),
    'only-ld-preload': ('    const LOADERS: [&\'static str; 3] = ["LD_", "DYLD_", "BASH_FUNC_"];', '    const LOADERS: [&\'static str; 3] = ["LD_PRELOAD", "DYLD_", "BASH_FUNC_"];'),
    'no-shell-names': ('        Self::LOADERS.iter().any(|loader| name.starts_with(loader)) || Self::STARTED.contains(&name)', '        Self::LOADERS.iter().any(|loader| name.starts_with(loader))'),
    'names-as-prefixes': ('|| Self::STARTED.contains(&name)', '|| Self::STARTED.iter().any(|started| name.starts_with(started))'),
    'hint-at-every-end': ('        let bound = self.memory.filter(|_| end.starts_with("signal"));', '        let bound = self.memory;'),
}
TESTS = [
    'a_closed_standard_stream_answers_calls_on_it_as_the_native_program',
    'a_library_named_for_the_loader_under_env_of_a_project_is_loaded_into_no_process',
    'a_limit_of_memory_bounds_an_analysis_process_and_the_server_keeps_serving',
    'a_limit_of_memory_the_system_refuses_ends_the_start_and_no_server_runs_without_it',
    'a_project_cannot_hand_the_settings_of_rusterpret_to_its_processes',
    'a_variable_of_a_loader_or_a_shell_under_env_of_a_project_is_refused_and_starts_nothing',
    'what_is_not_built_for_a_standard_stream_is_refused_and_the_rest_is_as_natively',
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
