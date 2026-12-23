import subprocess, sys
from pathlib import Path
ALL = {
    "in-use-ignored": ("                .and_then(|lock| Ok((lock, shelf.held(Tenancy::FILE)?)));", "                .and_then(|lock| Ok((lock, None::<fs::File>)));"),
    "own-removed": ("            if shelf.own() {\n                println!(\"kept {}: this version\", shelf.shown());", "            if shelf.own() && false {\n                println!(\"kept {}: this version\", shelf.shown());"),
    "links-taken": ("        (kind.is_dir() && marked).then(|| Shelf {", "        (marked || kind.is_symlink()).then(|| Shelf {"),
    "early-without-all": ("            if shelf.early() && !all {", "            if shelf.early() && false {"),
    "lock-ignored": ("            let held = shelf\n                .held(Self::LOCK)\n                .and_then(|lock| Ok((lock, shelf.held(Tenancy::FILE)?)));", "            let held = shelf\n                .held(Tenancy::FILE)\n                .and_then(|lock| Ok((lock, None::<fs::File>)));"),
    "server-no-tenancy": ("            *held = Tenancy::taken(&folder);", "            *held = None;"),
    "no-heal": ("        if !self.stock.vanished(&found.0) {", "        if true {"),
    "sweep-ignores-lock": ("            if file.try_lock().is_ok() {\n                if !alone {", "            if true {\n                if !alone {"),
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
    done = subprocess.run(["cargo", "test", "-j", "6", "--test", "acceptance", "--no-run"], cwd=tree, capture_output=True, text=True)
    if done.returncode != 0:
        raise SystemExit(done.stderr[-1200:])
    print(tree / [l for l in done.stderr.splitlines() if "Executable tests/acceptance.rs" in l][0].split("(")[1].rstrip(")"))
