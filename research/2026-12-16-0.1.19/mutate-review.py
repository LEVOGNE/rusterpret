import os, pathlib, shutil, subprocess, sys


class Mutations:
    BASE = pathlib.Path("$TMPDIR")
    SOURCE = BASE / "w019/src/main.rs"
    ORIGINAL = BASE / "rv/w019-main.rs.orig"
    CASES = {
        "lock-through-a-link": ("            Ok(found) if found.is_symlink() => {\n                return Err((\n                    Trouble::Unsupported,\n                    Self::refusal(&[format!(\n                        \"{} is a link", "            Ok(found) if false && found.is_symlink() => {\n                return Err((\n                    Trouble::Unsupported,\n                    Self::refusal(&[format!(\n                        \"{} is a link", "", "a_lockfile_is_written_only"),
        "lock-against-the-rights": ("            Ok(found) if found.permissions().readonly() => {", "            Ok(found) if false && found.permissions().readonly() => {", "", "a_lockfile_is_written_only"),
        "lock-in-a-workspace-above": ("        self.rooted(root, place, serial)?;\n", "", "", "a_lockfile_is_written_only"),
        "lock-unreadable-as-missing": ("        if inputs.sort == Self::UNREAD_FILE {", "        if false && inputs.sort == Self::UNREAD_FILE {", "", "a_lockfile_is_written_only"),
        "written-lost-with-the-interface": ("                written: built.written.clone(),\n", "                written: Vec::new(),\n", "", "a_lockfile_is_written_only"),
        "syntax-error-refused-early": ("            if (named == Manifest::UNREAD) != unread {\n                continue;\n            }", "            if unread {\n                continue;\n            }", "", "a_configuration_of_cargo_that_cargo_cannot_read"),
        "own-source-taken": ("                        if key == Self::SOURCE {", "                        if false && key == Self::SOURCE {", "own-source", "cold_start_prepares"),
        "environment-kept": ("            .env_clear()\n            .envs(\n                Self::KEPT", "            .envs(\n                Self::KEPT", "environment", "cold_start_prepares"),
        "plan-not-read": ("        if units.is_empty() || foreign.is_some() {", "        if false && (units.is_empty() || foreign.is_some()) {", "own-source,environment", "cold_start_prepares"),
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
            lines = [line[:200] for line in done.stdout.splitlines() if line.startswith("test result") or " ... FAILED" in line or "assertion" in line][:4]
            if not lines:
                lines = [line for line in done.stderr.splitlines() if line.startswith("error")][:3]
            print(f"{name} (case {case or 'none'}): exit {done.returncode}", *lines, sep="\n  ", flush=True)


Mutations().run(sys.argv[1:])
