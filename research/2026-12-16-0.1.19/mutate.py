import pathlib, shutil, subprocess, sys


class Mutations:
    BASE = pathlib.Path("$TMPDIR")
    SOURCE = BASE / "w019/src/main.rs"
    ORIGINAL = BASE / "rv/w019-main.rs.orig"
    LOGS = BASE / "rv/w019-mutations"
    CASES = {
        "lock-always-written": ("        if fresh == stale {\n            return Ok(None);\n        }", "", "lockfile"),
        "lock-not-atomic-leftover": ("            .and_then(|()| fs::rename(&beside, &lock));", "            .and_then(|()| fs::copy(&beside, &lock).map(|_| ()));", "lockfile"),
        "lock-frozen": ('            "1",\n            "--offline",\n            "--filter-platform",', '            "1",\n            "--frozen",\n            "--filter-platform",', "lockfile"),
        "written-not-told": ("                built.written.push(String::from(Self::LOCK));", "", "lockfile"),
        "limit-never": ("if waited.recv_timeout(self.limit) == Err(mpsc::RecvTimeoutError::Timeout) {", "if false && waited.recv_timeout(self.limit) == Err(mpsc::RecvTimeoutError::Timeout) {", "a_cargo_that_hangs_ends_at"),
        "limit-result-kept": ("            if yard.lapsed && !waited {", "            if false && yard.lapsed && !waited {", "a_cargo_that_hangs_ends_at"),
        "include-not-asked": ("            odd = self.included(root);", "", "a_configuration_of_cargo_that_takes_in"),
        "largest-unbounded": ("    const LARGEST: u64 = 16 * 1024 * 1024;", "    const LARGEST: u64 = u64::MAX / 2;", "a_file_of_cargo_larger"),
        "source-not-asked": ("            flagged = self.sourced(&settings, root);", "", "a_directory_source"),
        "source-only-manifest": ("                    read.push(entry.path().join(Self::CHECKSUMS));\n", "", "a_directory_source"),
    }

    def run(self, names):
        self.LOGS.mkdir(exist_ok=True)
        shutil.copyfile(self.SOURCE, self.ORIGINAL)
        text = self.ORIGINAL.read_text()
        for name in names or list(self.CASES):
            before, after, tests = self.CASES[name]
            if text.count(before) != 1:
                print(f"{name}: the place is there {text.count(before)} times, left out", flush=True)
                continue
            self.SOURCE.write_text(text.replace(before, after))
            try:
                done = subprocess.run(["cargo", "test", "-j", "4", "--test", "acceptance", "--", tests, "--test-threads", "3"], cwd=self.BASE / "w019", capture_output=True, text=True)
            finally:
                shutil.copyfile(self.ORIGINAL, self.SOURCE)
            (self.LOGS / f"{name}.txt").write_text(done.stdout + done.stderr)
            lines = [line for line in done.stdout.splitlines() if line.startswith("test result") or " ... FAILED" in line]
            if not lines:
                lines = [line for line in done.stderr.splitlines() if line.startswith("error")][:3]
            print(f"{name}: exit {done.returncode}", *lines, sep="\n  ", flush=True)


Mutations().run(sys.argv[1:])
