from pathlib import Path
import re
import sys
import tarfile

base = Path(sys.argv[1])
short = Path((base / "short").read_text().strip())
raw = base / "raw"
stage = base / "export"
stage.mkdir(exist_ok=True)
originals = {
    "rohausgaben": sorted(p for p in raw.rglob("*") if p.is_file()),
    "pruefmittel": [base / f for f in (
        "ports.c", "run", "suite", "direct.py", "native-f27.py",
        "account.py", "ports-end.py", "export.py", "batches.py",
    )],
    ".": [base / "BERICHT.md"],
}
replacements = [
    (str(base / "src"), "<checkout>"),
    (str(base), "<prüfordner>"),
    (str(short), "<pruefpfad>"),
    (str(short).removeprefix("/private"), "<pruefpfad>"),
    (str(Path.home()), "<home>"),
]
assert (raw / "ps-probe.log").read_text().count("PROBE_X=1") == 2

pids = {line.split("\t", 1)[0]: f"PID-{n}" for n, line in enumerate(dict.fromkeys(l.split("\t", 1)[0] for l in (raw / "bindings.tsv").read_text().splitlines()), start=1)}

def anonymized(value, name):
    for path, marker in replacements:
        value = value.replace(path, marker)
    value = re.sub(r"(?:/private)?<system-temp>:,\"']+", "<system-temp>", value)
    value = re.sub(r"<home>/\s:]+", "<home>", value)
    if name == "bindings.tsv":
        value = "\n".join(f"{pids[l.split(chr(9), 1)[0]]}\t{l.split(chr(9), 1)[1]}" for l in value.splitlines()) + "\n"
    else:
        value = re.sub(r"\b(pid=|parent |child )(\d+)(?= (?:requested|bound))", lambda m: m[1]+pids.get(m[2], "<pid>"), value)
    return value

with tarfile.open(base / "macOS-6e0aea7a.tar.gz", "w:gz", compresslevel=9) as tar:
    for folder, files in originals.items():
        dest = stage / folder
        dest.mkdir(exist_ok=True)
        for source in files:
            relative = source.relative_to(raw) if folder == "rohausgaben" else Path(source.name)
            clean = dest / relative
            clean.parent.mkdir(parents=True, exist_ok=True)
            data = anonymized(source.read_text(errors="replace"), source.name)
            clean.write_text(data)
            info = tar.gettarinfo(str(clean), arcname=str(Path("macOS-6e0aea7a") / folder / relative))
            info.uid = info.gid = 0
            info.uname = info.gname = ""
            with clean.open("rb") as stream:
                tar.addfile(info, stream)
