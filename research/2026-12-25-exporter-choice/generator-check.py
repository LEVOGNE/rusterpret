import os
import subprocess
import sys
import time
from pathlib import Path


class Mutation:
    def __init__(self, name, pairs):
        self.name = name
        self.pairs = pairs

    def apply(self, text):
        for old, new in self.pairs:
            if text.count(old) != 1:
                raise SystemExit(f"{self.name}: {text.count(old)} matches of {old[:60]!r}")
            text = text.replace(old, new)
        return text


class Run:
    ROOT = Path(os.environ["TMPDIR"]) / "wtgen"
    LOG = Path(os.environ["TMPDIR"]) / "mutgen"
    MUTATIONS = [
        Mutation("F22", [(
            "if value == name {\n                    found = Some(true);\n                } else if",
            "if false {\n                    found = Some(true);\n                } else if",
        )]),
        Mutation("seed-11", [(
            "let forced = valued(\"debug-assertions\");",
            "let forced: Option<bool> = None;",
        )]),
        Mutation("F18", [(
            "if valued(\"overflow-checks\").is_some() {",
            "if false && valued(\"overflow-checks\").is_some() {",
        )]),
        Mutation("F21", [(
            "                let Some(value) = value else {\n                    continue;\n                };\n                if value == name {",
            "                if value.is_none() && word.contains(name) {\n                    found = Some(true);\n                    continue;\n                }\n                let Some(value) = value else {\n                    continue;\n                };\n                if value == name {",
        )]),
        Mutation("F17", [(
            "if levels.windows(2).any(|pair| pair[0] != pair[1]) {",
            "if false && levels.windows(2).any(|pair| pair[0] != pair[1]) {",
        )]),
        Mutation("F19", [(
            "\" made by {} under {:016x}\",\n                self.tcx.crate_name(maker),\n                self.makers.mark\n",
            "\" made by {}\",\n                self.tcx.crate_name(maker)\n",
        )]),
        Mutation("by-name", [(
            "                Some((_, taken)) => return taken,\n",
            "                Some(_) => {}\n",
        )]),
        Mutation("all-members", [(
            'let asked = [Self::DRY, "--frozen", "--lib", "--manifest-path", copied];',
            'let asked = [Self::DRY, "--frozen", "--lib", "--workspace", "--manifest-path", copied];',
        )]),
        Mutation("F20", [
            ("                if hidden {\n                    self.found = true;", "                if false && hidden {\n                    self.found = true;"),
            ("if pointed || (dynamic && matches!(coercion, ty::adjustment::PointerCoercion::Unsize)) {",
             "if false && (pointed || (dynamic && matches!(coercion, ty::adjustment::PointerCoercion::Unsize))) {"),
        ]),
    ]

    def __init__(self, names):
        self.chosen = [m for m in self.MUTATIONS if not names or m.name in names]
        self.LOG.mkdir(exist_ok=True)

    def one(self, mutation):
        source = self.ROOT / "src/main.rs"
        subprocess.run(["git", "checkout", "--", "src/main.rs"], cwd=self.ROOT, check=True)
        source.write_text(mutation.apply(source.read_text()))
        env = dict(os.environ, RUSTERPRET_SEED=os.environ.get("SEED", "20261224"), RUSTERPRET_CASES=os.environ.get("CASES", "150"),
                   RUSTERPRET_BUDGET="7200", RUSTERPRET_STOP_AT_THIRD="1")
        started = time.time()
        log = self.LOG / f"{mutation.name}-{os.environ.get('SEED', '20261224')}.log"
        with log.open("w") as out:
            code = subprocess.run(
                ["cargo", "test", "--test", "acceptance", "deep_random_overflow_checks", "--",
                 "--ignored", "--nocapture", "--test-threads=1"],
                cwd=self.ROOT, env=env, stdout=out, stderr=subprocess.STDOUT).returncode
        summary = [line for line in log.read_text().splitlines() if "deep38:" in line]
        line = f"{mutation.name}\t{os.environ.get('SEED', '20261224')}\texit {code}\t{int(time.time() - started)} s\t{summary[-1].split("deep38:")[-1] if summary else 'no summary'}"
        with (self.LOG / "RESULT.txt").open("a") as out:
            out.write(line + "\n")
        print(line, flush=True)

    def all(self):
        for mutation in self.chosen:
            self.one(mutation)
        subprocess.run(["git", "checkout", "--", "src/main.rs"], cwd=self.ROOT, check=True)


Run(sys.argv[1:]).all()
