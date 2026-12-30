import os, subprocess, sys, time
from pathlib import Path

class Mutations:
    TREE = Path(os.environ["TMPDIR"]) / "wt43"
    KEEP = Path(os.environ["TMPDIR"]) / "arenas-main.keep"
    CASES = [
        ("nothing set when the operator sets nothing", "            None => command\n                .env(Self::NAME, Self::BOUND)\n                .env(Self::MARK, Self::BOUND),\n", "            None => command,\n"),
        ("the value of the operator replaced by 2", "            Some(operated) => command.env(Self::NAME, operated).env_remove(Self::MARK),\n", "            Some(_) => command.env(Self::NAME, Self::BOUND).env_remove(Self::MARK),\n"),
        ("the value of the operator dropped behind the interface", "            Some(operated) if bare => command\n                .env(Self::NAME, operated)\n", "            Some(_) if bare => command\n"),
        ("the page reads the number Rusterpret set", "        name == Self::NAME && std::env::var_os(Self::MARK).is_some()\n", "        name == Self::NAME && std::env::var_os(Self::MARK).is_none()\n"),
        ("no mark behind the interface for a value of the operator", "                .env(Self::NAME, operated)\n                .env(Self::MARK, Self::BOUND),\n", "                .env(Self::NAME, operated)\n                .env_remove(Self::MARK),\n"),
        ("set outside Linux too (killed on a Mac only)", '        if !cfg!(target_os = "linux") {\n            return;\n        }\n        match std::env::var_os(Self::NAME) {', '        match std::env::var_os(Self::NAME) {'),
    ]

    def run(self):
        source = self.KEEP.read_text()
        target = self.TREE / "src/main.rs"
        try:
            for name, old, new in self.CASES:
                assert source.count(old) == 1, name
                target.write_text(source.replace(old, new))
                done = subprocess.run(["cargo", "test", "--release", "--locked", "--test", "acceptance", "--", "arenas", "a_page_never_reads"],
                                      cwd=self.TREE, capture_output=True, text=True, env=dict(os.environ, CARGO_TARGET_DIR=os.environ["TMPDIR"] + "/t47"))
                lines = [line for line in done.stdout.splitlines() if line.startswith("test ") or line.startswith("test result")]
                print(f"## {name}: exit {done.returncode}", *lines, sep="\n", flush=True)
        finally:
            target.write_text(source)
        print("restored", time.strftime("%H:%M:%S"), flush=True)

Mutations().run()
