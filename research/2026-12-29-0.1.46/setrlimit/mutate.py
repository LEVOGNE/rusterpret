import subprocess
import sys
import time
from pathlib import Path


class Mutations:
    GUARD = "the_program_holds_one_unsafe_block_the_two_calls_for_the_limit_of_open_files"
    EQUAL = "a_page_opens_as_many_files_as_the_native_program_and_the_server_keeps_a_reserve"
    HARD = "a_hard_limit_of_open_files_that_leaves_no_reserve_is_said_at_the_start"
    CARGO = "cargo_and_the_analysis_process_run_under_the_soft_limit_raised_by_the_reserve"
    UNIT = "limits::the_second_request_for_the_limit_of_open_files_never_lowers_it"
    MEMORY = "a_limit_of_memory_the_system_refuses_ends_the_start_and_no_server_runs_without_it"
    SAID = "        if let Some(note) = &Descriptors::raised().note {\n            journal.note(note);\n        }\n"
    JOURNAL = "        let journal = Arc::new(Journal::new(served));\n"
    SESSION = "a_page_of_a_session_of_the_playground_opens_as_many_files_as_the_native_program"
    LEFT = "a_run_an_ended_server_of_the_same_process_number_left_is_not_read"
    PARTED = "        let arguments = Self::parted(arguments);\n"
    READING = "limits::reading_the_limit_of_open_files_never_raises_it"
    BLOCK = "    safe fn setrlimit(resource: i32, limit: &Limit) -> i32;\n}\n"
    REACHED = "        let wanted = soft.saturating_add(Self::RESERVE).min(hard);"
    CASES = [
        ("none", [], [GUARD, EQUAL, HARD, CARGO, UNIT, MEMORY, SESSION, LEFT, READING]),
        ("a-second-block-with-its-own-allow", [(BLOCK, BLOCK + "\n#[allow(unsafe_code)]\nunsafe extern \"C\" {\n    safe fn getpid() -> i32;\n}\n")], [GUARD]),
        ("a-second-block-without-allow", [(BLOCK, BLOCK + "\nunsafe extern \"C\" {\n    safe fn getpid() -> i32;\n}\n")], [GUARD]),
        ("a-third-function-in-the-block", [(BLOCK, "    safe fn setrlimit(resource: i32, limit: &Limit) -> i32;\n    safe fn getpid() -> i32;\n}\n")], [GUARD]),
        ("no-deny-at-the-head", [("#![deny(unsafe_code)]\n", "")], [GUARD]),
        ("the-limit-not-raised", [(REACHED, "        let wanted = soft;")], [EQUAL, HARD, CARGO]),
        ("the-bound-of-a-page-not-from-the-soft-limit", [("            most: usize::try_from(soft)\n                .unwrap_or(usize::MAX)\n                .min(Self::FIXED)", "            most: usize::try_from(soft)\n                .unwrap_or(usize::MAX)\n                .max(Self::FIXED)\n                .min(Self::FIXED)")], [EQUAL]),
        ("a-missing-reserve-not-said", [("        let note = (spare < Self::RESERVE).then(|| {", "        let note = (spare > Self::RESERVE).then(|| {")], [HARD]),
        ("the-second-request-without-its-check", [("                .filter(|asked| *asked > soft && *asked < wanted),", "                .filter(|asked| *asked < wanted),")], [UNIT]),
        ("the-second-request-above-the-ceiling", [("                .map(|ceiling| wanted.min(ceiling))", "                .map(|ceiling| wanted.max(ceiling))")], [UNIT]),
        ("a-missing-reserve-said-above-the-fixed-bound", [("        let note = (spare < Self::RESERVE).then(|| {", "        let note = (reserve < Self::RESERVE).then(|| {")], [HARD]),
        ("the-line-before-the-refusal-of-the-limit-of-memory", [(SAID, ""), (JOURNAL, JOURNAL + SAID)], [MEMORY]),
        ("the-playground-raises-the-limit-its-sessions-inherit", [(PARTED, "        Descriptors::raised();\n" + PARTED)], [SESSION]),
        ("the-runs-of-the-own-number-stay", [("        left(&own);\n", "")], [LEFT]),
        ("reading-the-limit-raises-it", [("        RAISED.get().unwrap_or_else(|| READ.get_or_init(Self::read))", "        READ.get_or_init(Self::read);\n        Self::raised()")], [READING, SESSION]),
        ("the-copy-for-cargo-is-laid-over-what-stands-there", [("        let _ = fs::remove_dir_all(&copy);\n", "")], [LEFT]),
        ("raised-beyond-the-hard-limit", [(REACHED, "        let wanted = soft.saturating_add(Self::RESERVE);")], [HARD]),
    ]

    def __init__(self, root, out):
        self.root, self.out = Path(root), Path(out)
        self.source = self.root / "src/main.rs"
        self.original = self.source.read_text()
        self.lines = []

    def said(self, line):
        self.lines.append(line)
        print(line, flush=True)

    def case(self, name, changes, tests):
        text = self.original
        for old, new in changes:
            if text.count(old) != 1:
                raise SystemExit(f"{name}: pattern found {text.count(old)} times")
            text = text.replace(old, new)
        self.source.write_text(text)
        build = subprocess.run(["cargo", "build", "--locked"], cwd=self.root, capture_output=True, text=True)
        if build.returncode:
            refused = [line for line in build.stderr.splitlines() if line.startswith("error")]
            self.said(f"{name}: the build fails: {' | '.join(refused)[:400]}")
            return
        for test in tests:
            began = time.monotonic()
            run = subprocess.run(["cargo", "test", "--locked", *(["--bin", "rusterpret"] if test.startswith("limits::") else ["--test", "acceptance"]), "--", "--exact", test], cwd=self.root, capture_output=True, text=True)
            told = [line for line in (run.stdout + run.stderr).splitlines() if "panicked at" in line or line.startswith("test result")]
            verdict = "green" if run.returncode == 0 else "red"
            self.said(f"{name} against {test}: {verdict} ({time.monotonic() - began:.2f} s) {' | '.join(told)[:500]}")

    def run(self):
        try:
            for name, changes, tests in self.CASES:
                self.case(name, changes, tests)
        finally:
            self.source.write_text(self.original)
            self.out.write_text("\n".join(self.lines) + "\n")


Mutations(sys.argv[1], sys.argv[2]).run()
