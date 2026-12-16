import pathlib
import shutil
import subprocess
import sys


class Mutations:
    BASE = pathlib.Path("/srv/az5-runner/.az5-runner/tmp/b2aa38d08329476493a21fe83149f83f")
    SOURCE = BASE / "delta/src/main.rs"
    ORIGINAL = BASE / "rv/delta-main.rs.orig"
    LOGS = BASE / "rv/delta-mutations"
    CASES = {
        "paths-untaken": (
            """const TAKEN: [&'static str; 3] = ["patch", "replace", "paths"];""",
            """const TAKEN: [&'static str; 3] = ["patch", "replace", "replace"];""",
            "paths_in_a_configuration",
        ),
        "guard-never-kills": (
            """done <&3; kill -KILL 0)""",
            """done <&3; :)""",
            "cargo",
        ),
        "guard-outside-a-group": (
            """            .process_group(0)\n""",
            """""",
            "cargo",
        ),
        "stop-keeps-the-pipe": (
            """        drop(process);""",
            """        std::mem::forget(process);""",
            "cargo",
        ),
        "pipe-not-kept": (
            """self.owns(serial, move |running| running.process = Some(pipe));""",
            """std::mem::forget(pipe);""",
            "cargo",
        ),
        "version-short-flag": (
            """const VERSION: [&'static str; 2] = ["--version", "-V"];""",
            """const VERSION: [&'static str; 2] = ["--version", "--version"];""",
            "the_version_is_told",
        ),
    }

    def run(self, names):
        self.LOGS.mkdir(exist_ok=True)
        if not self.ORIGINAL.exists():
            shutil.copyfile(self.SOURCE, self.ORIGINAL)
        text = self.ORIGINAL.read_text()
        for name in names or list(self.CASES):
            before, after, tests = self.CASES[name]
            if text.count(before) != 1:
                print(f"{name}: the place is there {text.count(before)} times, left out")
                continue
            self.SOURCE.write_text(text.replace(before, after))
            try:
                done = subprocess.run(
                    ["cargo", "test", "-j", "4", "--test", "acceptance", "--", tests, "--skip", "probe_",
                     "--test-threads", "3"],
                    cwd=self.BASE / "delta", capture_output=True, text=True)
            finally:
                shutil.copyfile(self.ORIGINAL, self.SOURCE)
            (self.LOGS / f"{name}.txt").write_text(done.stdout + done.stderr)
            lines = [line for line in done.stdout.splitlines()
                     if line.startswith("test result") or " ... FAILED" in line]
            print(f"{name}: exit {done.returncode}", *lines, sep="\n  ", flush=True)


if __name__ == "__main__":
    Mutations().run(sys.argv[1:])
