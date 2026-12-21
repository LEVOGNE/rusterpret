import subprocess
import sys
from pathlib import Path


class Mutation:
    ALL = {
        "closing-never": [("worker.closing = verdict.early;", "worker.closing = false;")],
        "settle-skipped": [("            if !worker.closing {\n                break worker;", "            if true {\n                break worker;")],
        "settle-ignored": [("                Ok(closing) if !closing.retire => break worker,", "                Ok(_) | Err(_) => break worker,\n                #[allow(unreachable_patterns)]")],
        "early-despite-errors": [("if dcx.emit_stashed_diagnostics().is_some() || dcx.has_errors_or_delayed_bugs().is_some() {", "if false {")],
        "early-never": [("early: early.then(|| crafted.clone()),", "early: None.filter(|_: &Vec<Seen>| early),")],
        "no-error-count": [("        dcx.print_error_count();\n        let report", "        let report")],
        "env-unchecked": [("if self.asked.is_some() || !matches!(self.lowered, Some(Ok(_))) {", "if !matches!(self.lowered, Some(Ok(_))) {")],
    }

    def __init__(self, tree, original):
        self.tree, self.original = Path(tree), Path(original)
        self.source = self.tree / "src" / "main.rs"

    def apply(self, name):
        text = self.original.read_text()
        for old, new in self.ALL[name]:
            if text.count(old) != 1:
                raise SystemExit(f"{name}: the text to replace is found {text.count(old)} times")
            text = text.replace(old, new)
        self.source.write_text(text)

    def restore(self):
        self.source.write_text(self.original.read_text())

    def build(self):
        done = subprocess.run(["cargo", "test", "-j", "4", "--test", "acceptance", "--no-run"], cwd=self.tree, capture_output=True, text=True)
        if done.returncode != 0:
            raise SystemExit(done.stderr[-3000:])
        for line in done.stderr.splitlines():
            if "Executable tests/acceptance.rs" in line:
                return self.tree / line.split("(")[1].rstrip(")")
        raise SystemExit(done.stderr)


if __name__ == "__main__":
    mutation = Mutation(sys.argv[1], sys.argv[2])
    if sys.argv[3] == "restore":
        mutation.restore()
    else:
        mutation.apply(sys.argv[3])
        print(mutation.build())
