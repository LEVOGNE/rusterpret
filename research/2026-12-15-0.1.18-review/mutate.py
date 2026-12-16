import pathlib
import shutil
import subprocess
import sys


class Mutations:
    BASE = pathlib.Path("/srv/az5-runner/.az5-runner/tmp/b2aa38d08329476493a21fe83149f83f")
    SOURCE = BASE / "review/src/main.rs"
    ORIGINAL = BASE / "rv/main.rs.orig"
    LOGS = BASE / "rv/mutations"
    CASES = {
        "system": (
            'const SYSTEM: [&\'static str; 2] = ["pthread", "dl"];',
            'const SYSTEM: [&\'static str; 2] = ["pthread", "util"];',
            "the_names_the_system_library_of_macos",
        ),
        "env-flags": (
            "if Self::FLAGS.contains(&name.as_str()) || targeted {",
            "if false && (Self::FLAGS.contains(&name.as_str()) || targeted) {",
            "flags_for_the_compiler_in_the_environment",
        ),
        "env-targeted": (
            "if Self::FLAGS.contains(&name.as_str()) || targeted {",
            "if Self::FLAGS.contains(&name.as_str()) {",
            "flags_for_the_compiler_in_the_environment",
        ),
        "config-build-flags": (
            'if Self::set(build.and_then(|build| build.get("rustflags"))) {',
            'if false && Self::set(build.and_then(|build| build.get("rustflags"))) {',
            "flags_for_the_compiler_in_a_configuration",
        ),
        "config-target-flags": (
            'if Self::set(table.get("rustflags")) {',
            'if false && Self::set(table.get("rustflags")) {',
            "flags_for_the_compiler_in_a_configuration",
        ),
        "config-patch": (
            "if settings.get(table).is_some() {",
            "if false && settings.get(table).is_some() {",
            "patch",
        ),
        "manifest-patch": (
            'for table in Manifest::names(&inputs.manifest, &[&["patch"], &["replace"]]) {',
            'for table in Manifest::names(&inputs.manifest, &[&["replace"]]) {',
            "patch",
        ),
        "traced": (
            "if let Err((trouble, report)) = self.traced(root, &place, inputs, serial) {",
            "if let Err((trouble, report)) = Ok::<(), (Trouble, String)>(()) {",
            "a_link_to_a_library_outside",
        ),
        "linted": (
            "let linted = self.linted(&files, &real);",
            "let linted: Vec<String> = Vec::new();",
            "lints",
        ),
        "reached-any-kind": (
            "let built = Self::kinds(dependency).any(|kind| kind.is_none());\n                let found",
            "let built = true;\n                let found",
            "local_dependency_used_only_for_tests",
        ),
        "allowed-features": (
            'const ALLOWED: [&\'static str; 1] = ["-Zallow-features="];\n    const OPTIONS',
            'const ALLOWED: [&\'static str; 1] = ["-Zallow-features=x"];\n    const OPTIONS',
            "unstable_feature",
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
                    ["cargo", "test", "-j", "4", "--test", "acceptance", "--", tests,
                     "--test-threads", "3"],
                    cwd=self.BASE / "review", capture_output=True, text=True)
            finally:
                shutil.copyfile(self.ORIGINAL, self.SOURCE)
            (self.LOGS / f"{name}.txt").write_text(done.stdout + done.stderr)
            lines = [line for line in done.stdout.splitlines()
                     if line.startswith("test result") or " ... FAILED" in line]
            print(f"{name}: exit {done.returncode}", *lines, sep="\n  ", flush=True)


Mutations().run(sys.argv[1:])
