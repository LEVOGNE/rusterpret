import subprocess, sys
from pathlib import Path
ALL = {
    "no-remap": ("        if self.within.is_some() {\n            let mut shown: Vec<&str> = self", "        if self.within.is_some() && false {\n            let mut shown: Vec<&str> = self"),
    "remap-without-api": ("        if self.within.is_some() {\n            let mut shown: Vec<&str> = self", "        if true {\n            let mut shown: Vec<&str> = self"),
    "utf8-dropped": ("            Err(argument) => {\n                eprintln!(\n                    \"rusterpret: the argument {} is not valid UTF-8", "            Err(argument) if false => {\n                eprintln!(\n                    \"rusterpret: the argument {} is not valid UTF-8"),
    "utf8-exit-zero": ("                return ExitCode::from(2);\n            }\n        };\n        if arguments == [Craft::FLAG] {", "                return ExitCode::SUCCESS;\n            }\n        };\n        if arguments == [Craft::FLAG] {"),
}
tree, original, name = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3]
text = original.read_text()
if name != "restore":
    old, new = ALL[name]
    if text.count(old) != 1:
        raise SystemExit(f"{name}: found {text.count(old)} times")
    text = text.replace(old, new)
    if name == "utf8-dropped":
        text = text.replace("            Err(argument) if false => {", "            Err(_) if true => std::env::args_os().skip(1).filter_map(|argument| argument.into_string().ok()).collect(),\n            Err(argument) => {")
(tree / "src/main.rs").write_text(text)
if name != "restore":
    done = subprocess.run(["cargo", "test", "-j", "4", "--test", "acceptance", "--no-run"], cwd=tree, capture_output=True, text=True)
    if done.returncode != 0:
        raise SystemExit(done.stderr[-1200:])
    print(tree / [l for l in done.stderr.splitlines() if "Executable tests/acceptance.rs" in l][0].split("(")[1].rstrip(")"))
