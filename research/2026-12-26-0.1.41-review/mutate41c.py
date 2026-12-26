import subprocess, sys
from pathlib import Path

ALL = {
    'baseline': ('    const CLOSING: u64 = 1_000_000;', '    const CLOSING: u64 = 1_000_000;'),
    'second-close-succeeds': ('            if *shut {\n                return Err(Mishap::Code(Self::BAD));\n            }', '            if *shut && false {\n                return Err(Mishap::Code(Self::BAD));\n            }'),
    'read-of-closed-input-refused': ('                if stream == 0 && self.files.shut[0] {', '                if stream == 0 && self.files.shut[0] && false {'),
    'no-closing-after-a-time-limit': ('                | Fault::Hidden(_)\n                | Fault::Waited(_))', '                | Fault::Hidden(_))'),
    'control-on-a-closed-stream-answers': ('        if self.shut(stream) {\n            return Some(Err(Mishap::Code(Self::BAD)));\n        }', '        if self.shut(stream) && false {\n            return Some(Err(Mishap::Code(Self::BAD)));\n        }'),
    'copy-of-a-standard-stream-taken': ('            _ if command == duplicate && standard => Some(Err(Mishap::Standard(stream))),', '            _ if command == duplicate && standard && false => Some(Err(Mishap::Standard(stream))),'),
    'terminal-question-on-a-closed-stream': ('                if self.files.shut(stream) {\n                    return self.answered(target, 4, Err(Mishap::Code(Files::BAD)), 0);', '                if self.files.shut(stream) && false {\n                    return self.answered(target, 4, Err(Mishap::Code(Files::BAD)), 0);'),
    'write-to-the-input-answers-ebadf': ('                        false => Mishap::Standard(0),', '                        false => Mishap::Code(Files::BAD),'),
}
TESTS = [
    'a_closed_standard_stream_answers_calls_on_it_as_the_native_program',
    'a_crate_behind_the_interface_answers_through_mcp_over_standard_input_and_is_refused_in_the_playground',
    'a_file_lock_ends_a_request_at_its_limit_and_a_lock_the_page_holds_itself_is_reported',
    'a_file_opened_after_standard_output_was_closed_is_refused_where_natively_it_takes_its_number',
    'a_page_that_closes_standard_output_prints_nothing_more_and_ends_as_natively',
    'a_standard_library_that_another_process_prepares_is_waited_for_with_a_line_and_a_limit',
    'the_closing_after_a_stop_is_bounded_where_code_of_the_page_runs_in_it',
    'what_stands_in_the_buffer_of_standard_output_is_logged_when_the_interpreter_stops_a_page',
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
