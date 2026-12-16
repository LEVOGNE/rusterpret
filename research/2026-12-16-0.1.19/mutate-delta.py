import os, pathlib, shutil, subprocess, sys


class Mutations:
    BASE = pathlib.Path("$TMPDIR")
    SOURCE = BASE / "w019/src/main.rs"
    ORIGINAL = BASE / "rv/w019-main.rs.orig"
    KEY = ("                        if key == Self::SOURCE {", "                        if false && key == Self::SOURCE {")
    REAL = ("                !fs::canonicalize(source)\n                    .is_ok_and(|real| own.iter().any(|folder| real.starts_with(folder)))", "                !own.iter().any(|folder| Path::new(source).starts_with(folder))")
    CASES = {
        "key-check-off, the plan alone (expected green)": ([KEY], "", "cold_start_takes", True),
        "key-check-off and paths not resolved": ([KEY, REAL], "", "cold_start_takes", True),
        "helper project without a workspace": ([("[workspace]\\n\";\n\n    const CACHE", "\";\n\n    const CACHE")], "workspace-core,workspace-all", "cold_start_prepares", True),
        "copy of the project taken by a workspace above": ([("                if folder.as_os_str().is_empty() && Path::new(&workspace) != inner {", "                if false && folder.as_os_str().is_empty() && Path::new(&workspace) != inner {")], "", "a_workspace_above_the_cache", False),
        "lockfile not opened for writing": ([("            Ok(_) if fs::OpenOptions::new().write(true).open(&lock).is_err() => {", "            Ok(_) if false => {")], "", "a_lockfile_is_written_only", False),
    }

    def run(self, names):
        shutil.copyfile(self.SOURCE, self.ORIGINAL)
        text = self.ORIGINAL.read_text()
        for name in names or list(self.CASES):
            changes, case, tests, ignored = self.CASES[name]
            changed = text
            missing = [before[:50] for before, _ in changes if text.count(before) != 1]
            if missing:
                print(f"{name}: a place is not there exactly once, left out: {missing}", flush=True)
                continue
            for before, after in changes:
                changed = changed.replace(before, after)
            self.SOURCE.write_text(changed)
            command = ["timeout", "900", "cargo", "test", "-j", "6", "--test", "acceptance", tests, "--", "--test-threads", "1"]
            if ignored:
                command.append("--ignored")
            try:
                done = subprocess.run(command, cwd=self.BASE / "w019", capture_output=True, text=True, env={**os.environ, "RUSTERPRET_COLD_CASES": case})
            finally:
                shutil.copyfile(self.ORIGINAL, self.SOURCE)
            lines = [line[:230] for line in done.stdout.splitlines() if line.startswith("test result") or " ... FAILED" in line or "assertion" in line or "ran\n" in line or "the build script" in line][:5]
            if not lines:
                lines = [line for line in done.stderr.splitlines() if line.startswith("error")][:3]
            print(f"{name}: exit {done.returncode}", *lines, sep="\n  ", flush=True)


Mutations().run(sys.argv[1:])
