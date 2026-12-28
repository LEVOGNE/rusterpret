from pathlib import Path
import re
import subprocess
import sys
import time

base = Path(sys.argv[1])
raw = base / "raw"
logs = raw / "gruppen"
logs.mkdir(exist_ok=True)
inventory = [l[:-6] for l in (raw / "inventory.log").read_text().splitlines() if l.endswith(": test")]
filtered = {l.split("\t")[0] for l in (raw / "filters.tsv").read_text().splitlines()}
names = [n for n in inventory if n not in filtered]
assert len(names) == 549
size = 12

def run(group, label):
    path = logs / f"{label}.log"
    skips = logs / f"{label}.tsv"
    args = [
        str(base / "run"), "/usr/bin/env", f"RUSTERPRET_TEST_SKIPS={skips}", "cargo", "test",
        "--release", "--locked", "--test", "acceptance", "--", "--exact", *group,
    ]
    assert not path.exists()
    with path.open("wb") as file:
        rc = subprocess.run(args, cwd=base / "src", stdout=file, stderr=subprocess.STDOUT).returncode
    result = path.read_text(errors="replace")
    matches = re.findall(r"^test result:.*$", result, re.M)
    infrastructure = ("Address already in use" in result or "AddrInUse" in result)
    if infrastructure and len(group) > 1:
        with (raw / "gruppen-portengpass.tsv").open("a") as out:
            print(label, len(group), rc, "erneut in kleineren Gruppen", sep="\t", file=out)
        cut = len(group) // 2
        run(group[:cut], label + "a")
        run(group[cut:], label + "b")
        return
    if not matches:
        raise RuntimeError(f"{label}: kein Cargo-Summary, Exit {rc}")
    summary = matches[-1]
    skips.touch(exist_ok=True)
    with (raw / "gruppen-index.tsv").open("a") as index:
        print(label, len(group), rc, summary, sep="\t", file=index)
    print(label, summary, flush=True)

for i in range(0, len(names), size):
    run(names[i:i+size], f"{i//size+1:02}")
