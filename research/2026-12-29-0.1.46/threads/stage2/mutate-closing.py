import pathlib
import subprocess
import sys


class Mutations:
    CASES = [
        (
            "the end after an error does not go home and drops no thread",
            "        if outcome.is_err()\n            && let Err(fault) = machine.home(",
            "        if outcome.is_err()\n            && machine.strands.len() == usize::MAX\n            && let Err(fault) = machine.home(",
        ),
        (
            "going home keeps the threads",
            "        self.strands.clear();\n        self.strands.extend(kept);\n        self.queue.clear();\n        self.waiting.clear();\n",
            "        self.strands.extend(kept);\n",
        ),
        (
            "an exit goes home to the first thread",
            "        let kept = match (stays, self.current) {\n",
            "        let kept = match (stays && self.steps == u64::MAX, self.current) {\n",
        ),
        (
            "the thread that stays keeps the bound of its own stack",
            "                self.ceiling = ceiling;\n",
            "",
        ),
    ]
    LIMIT = 1200
    TESTS = [
        "the_end_of_a_request_that_needs",
        "the_limits_of_threads",
        "a_page_whose_threads_all_wait",
        "threads_give_what",
        "requests_with_threads",
        "an_exit_in_any_thread",
    ]

    def __init__(self, root):
        self.root = pathlib.Path(root)
        self.source = self.root / "src" / "main.rs"

    def test(self):
        done = subprocess.run(
            ["cargo", "test", "--test", "acceptance", "--", *self.TESTS],
            cwd=self.root,
            capture_output=True,
            text=True,
            timeout=self.LIMIT,
        )
        lines = [line for line in (done.stdout + done.stderr).splitlines() if "FAILED" in line or line.startswith("test result") or line.startswith("error")]
        return " | ".join(lines)

    def run(self):
        original = self.source.read_text()
        try:
            for number, (name, old, new) in enumerate(self.CASES):
                if original.count(old) != 1:
                    print(f"{number} {name}: pattern found {original.count(old)} times", flush=True)
                    continue
                self.source.write_text(original.replace(old, new))
                print(f"{number} {name}: {self.test()}", flush=True)
        finally:
            self.source.write_text(original)


Mutations(sys.argv[1]).run()
