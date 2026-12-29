from pathlib import Path
import re
import subprocess
import sys
import os

base = Path(sys.argv[1])
raw = base / "raw"
logs = raw / "gruppen-neulauf"
inventory = [line[:-6] for line in (raw / "inventory.log").read_text().splitlines() if line.endswith(": test")]
filtered = {line.split("\t")[0] for line in (raw / "filters.tsv").read_text().splitlines()}
assert len(inventory) == len(set(inventory)) == 565
assert filtered <= set(inventory)
names = [name for name in inventory if name not in filtered]
size = 8
logs.mkdir(exist_ok=True)

def run(group, label):
    path = logs / f"{label}.log"
    skips = logs / f"{label}.tsv"
    env = dict(os.environ, RUSTERPRET_TEST_SKIPS=str(skips))
    args = ["cargo", "test", "--locked", "--test", "acceptance", "--", "--exact", "--test-threads=1", *group]
    skips.touch()
    with path.open("wb") as file:
        rc = subprocess.run(args, cwd=base / "src", env=env, stdout=file, stderr=subprocess.STDOUT).returncode
    result = path.read_text(errors="replace")
    matches = re.findall(r"^test result:.*$", result, re.M)
    summary = matches[-1] if matches else "(kein Cargo-Summary)"
    with (raw / "gruppen-neulauf-index.tsv").open("a") as out:
        print(label, len(group), rc, summary, sep="\t", file=out)
    print(label, rc, summary, flush=True)
    if rc and not matches:
        raise RuntimeError(f"Gruppe {label}, Exit {rc}")

for i in range(0, 18 * size, size):
    run(names[i:i + size], f"{i // size + 1:02}")
