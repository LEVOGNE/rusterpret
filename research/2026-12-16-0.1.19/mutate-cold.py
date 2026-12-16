import os, pathlib, shutil, subprocess, sys


class Mutations:
    BASE = pathlib.Path("$TMPDIR")
    SOURCE = BASE / "w019/src/main.rs"
    ORIGINAL = BASE / "rv/w019-main.rs.orig"
    CASES = {
        "wrappers-not-emptied": ("        for emptied in Crates::EMPTIED {\n            command.env(emptied, \"\");\n        }\n        for (key, value) in Self::PROFILE {", "        for (key, value) in Self::PROFILE {", "wrapper", "cold_start_prepares"),
        "profile-not-set": ("        for (key, value) in Self::PROFILE {\n            command.env(", "        for (key, value) in Self::PROFILE.iter().take(0) {\n            command.env(", "profile", "cold_start_prepares"),
        "linker-not-set": ("                Self::LINKER,\n            )", "                \"\",\n            )", "linker", "cold_start_prepares"),
        "env-taken": ("        \"alias\",\n        \"term\",", "        \"env\",\n        \"term\",", "env", "cold_start_prepares"),
        "source-of-the-user": ("\"source.crates-io.replace-with=\\\"rusterpret-std\\\"\",", "\"term.quiet=false\",", "source", "cold_start_prepares"),
        "package-profile-taken": ("                            if !known && !Self::SPARED.contains(&key.as_str()) {", "                            if false && !known && !Self::SPARED.contains(&key.as_str()) {", "package-profile", "cold_start_prepares"),
        "playground-goes-on": ("        if let Err((_, report)) = Library::prepare(&cache, &journal) {\n            eprint!(\"{report}\");\n            return ExitCode::FAILURE;", "        if let Err((_, report)) = Library::prepare(&cache, &journal) {\n            eprint!(\"{report}\");\n            return ExitCode::SUCCESS;", "", "a_playground_that_cannot"),
    }

    def run(self, names):
        shutil.copyfile(self.SOURCE, self.ORIGINAL)
        text = self.ORIGINAL.read_text()
        for name in names or list(self.CASES):
            before, after, case, tests = self.CASES[name]
            if text.count(before) != 1:
                print(f"{name}: the place is there {text.count(before)} times, left out", flush=True)
                continue
            self.SOURCE.write_text(text.replace(before, after))
            command = ["timeout", "600", "cargo", "test", "-j", "6", "--test", "acceptance", tests, "--", "--test-threads", "1"]
            if case:
                command.append("--ignored")
            try:
                done = subprocess.run(command, cwd=self.BASE / "w019", capture_output=True, text=True, env={**os.environ, "RUSTERPRET_COLD_CASES": case})
            finally:
                shutil.copyfile(self.ORIGINAL, self.SOURCE)
            lines = [line for line in done.stdout.splitlines() if line.startswith("test result") or " ... FAILED" in line or "assertion" in line][:4]
            if not lines:
                lines = [line for line in done.stderr.splitlines() if line.startswith("error")][:3]
            print(f"{name} (case {case or 'none'}): exit {done.returncode}", *lines, sep="\n  ", flush=True)


Mutations().run(sys.argv[1:])
