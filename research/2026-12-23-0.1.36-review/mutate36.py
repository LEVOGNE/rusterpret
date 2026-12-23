import subprocess, sys
from pathlib import Path
ALL = {
    "shim-any-compiler": ("            (Ok(own), Ok(named)) if own == named => own,", "            (Ok(_), Ok(named)) => named,"),
    "outward-allowed": ("            if set {\n                findings.push(format!(\n                    \"{} sets `{table}.{key}`", "            if set && false {\n                findings.push(format!(\n                    \"{} sets `{table}.{key}`"),
    "not-pinned": ("            false => vec![\n                format!(\"build.build-dir={placed:?}\"),\n                format!(\"resolver.lockfile-path={lockfile:?}\"),\n            ],", "            false => Vec::new(),"),
    "advanced-env-left": ("        \"unstable.advanced-env=false\",\n", "        \"unstable.codegen-backend=false\",\n"),
    "second-name-allowed": ("            if folded || linked {\n                let finding = format!(", "            if (folded || linked) && false {\n                let finding = format!("),
    "flags-not-passed": ("            .unwrap_or_else(PoisonError::into_inner) = self.effective(&settings);", "            .unwrap_or_else(PoisonError::into_inner) = None;"),
    "predicate-never": ("        held.filter(|_| at == tokens.len()).unwrap_or(false)", "        held.filter(|_| at == tokens.len()).unwrap_or(false) && false"),
    "stock-key-without-checks": ("        let key = format!(\"{}{declared}{checks}\", self.tcx.symbol_name(instance).name);", "        let _ = checks;\n        let key = format!(\"{}{declared}\", self.tcx.symbol_name(instance).name);"),
    "differing-package-allowed": ("                && page != own\n                && id != top", "                && page != own\n                && id != top\n                && false"),
    "include-inside-allowed": ("                    if self.bare && (own || inward) {", "                    if self.bare && (own || inward) && false {"),
}
tree, original, name = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3]
text = original.read_text()
if name != "restore":
    old, new = ALL[name]
    if text.count(old) != 1:
        raise SystemExit(f"{name}: found {text.count(old)} times")
    text = text.replace(old, new)
    if name == "advanced-env-left":
        text = text.replace("const SWITCHED: [&'static str; 14]", "const SWITCHED: [&'static str; 14]")
(tree / "src/main.rs").write_text(text)
if name != "restore":
    done = subprocess.run(["cargo", "test", "-j", "6", "--test", "acceptance", "--no-run"], cwd=tree, capture_output=True, text=True)
    if done.returncode != 0:
        raise SystemExit(done.stderr[-900:])
    print(tree / [l for l in done.stderr.splitlines() if "Executable tests/acceptance.rs" in l][0].split("(")[1].rstrip(")"))
