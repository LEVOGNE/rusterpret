import subprocess, sys
from pathlib import Path
ALL = {
    "name-not-passed": ("                false => job.name.as_str(),", "                false => Job::NAME,"),
    "autobins-unchecked": ("        match Manifest::names(manifest, &[&[\"package\", \"autobins\"]]).is_empty() {\n            true =>", "        match true {\n            true =>"),
    "dash-kept-named": ("                let name = Self::text(target.get(\"name\")).replace('-', \"_\");", "                let name = Self::text(target.get(\"name\"));"),
    "dash-kept-discovered": ("        Some(name.replace('-', \"_\"))", "        Some(name.to_owned())"),
    "no-discovery": ("                .or_else(|| Graph::discovered(path, &built.found))\n", ""),
    "no-metadata-names": ("                .find(|(file, _)| file == path)", "                .find(|(file, _)| file == path && false)"),
}
tree, original, name = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3]
text = original.read_text()
if name != "restore":
    old, new = ALL[name]
    if text.count(old) != 1:
        raise SystemExit(f"{name}: found {text.count(old)} times")
    text = text.replace(old, new)
(tree / "src/main.rs").write_text(text)
if name != "restore":
    done = subprocess.run(["cargo", "test", "-j", "4", "--test", "acceptance", "--no-run"], cwd=tree, capture_output=True, text=True)
    if done.returncode != 0:
        raise SystemExit(done.stderr[-1200:])
    print(tree / [l for l in done.stderr.splitlines() if "Executable tests/acceptance.rs" in l][0].split("(")[1].rstrip(")"))
