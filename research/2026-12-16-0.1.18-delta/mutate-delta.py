import pathlib
import shutil
import subprocess
import sys


class Mutations:
    BASE = pathlib.Path("$TMPDIR")
    SOURCE = BASE / "delta/src/main.rs"
    ORIGINAL = BASE / "rv/delta-main.rs.orig"
    LOGS = BASE / "rv/delta-mutations"
    CASES = {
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
        "odd-not-asked": (
            """        let odd = self.odd(root);""",
            """        let odd: Vec<String> = Vec::new();""",
            "a_named_pipe_in_the_place_of_a_file",
        ),
        "special-never": (
            """fs::metadata(path).is_ok_and(|found| !found.is_file() && !found.is_dir())""",
            """fs::metadata(path).is_ok_and(|found| false && !found.is_file())""",
            "a_named_pipe_in_the_place_of_a_file",
        ),
        "api-names-the-path": (
            """let finding = match self.bare && !inside {""",
            """let finding = match false && !inside {""",
            "a_named_pipe_in_the_place_of_a_file",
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
