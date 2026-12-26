import subprocess, sys
from pathlib import Path

ALL = {
    'baseline': ('    const CLOSING: u64 = 1_000_000;', '    const CLOSING: u64 = 1_000_000;'),
    'limit-not-applied': ('        let mut command = match memory {\n            None => Command::new(own),', '        let mut command = match memory.filter(|_| false) {\n            None => Command::new(own),'),
    'start-without-the-probe': ('            if let Err(reason) = Workers::bounded(memory) {', '            if let Err(reason) = Workers::bounded(memory).or(Ok::<(), String>(())) {'),
    'limit-a-thousand-times-wider': ('        (memory * 1024).to_string()', '        (memory * 1024 * 1024).to_string()'),
    'hint-dropped': ('        self.memory.map_or_else(String::new, |memory| {', '        self.memory.filter(|_| false).map_or_else(String::new, |memory| {'),
    'about-without-the-limit': ('                    .memory\n                    .map_or(Json::Null, Json::whole),', '                    .memory\n                    .map_or(Json::Null, |_| Json::Null),'),
    'any-number-taken': ('                        .filter(|memory| (Workers::LEAST..=Workers::MOST).contains(memory))?;', '                        .filter(|memory| (0..=u64::MAX / 2048).contains(memory))?;'),
}
TESTS = [
    'a_limit_of_memory_bounds_an_analysis_process_and_the_server_keeps_serving',
    'a_limit_of_memory_the_system_refuses_ends_the_start_and_no_server_runs_without_it',
    'the_limit_of_memory_of_an_analysis_is_shown_through_the_interface',
    'command_line_rejects_bad_invocations',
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
