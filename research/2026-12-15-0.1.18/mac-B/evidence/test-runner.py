#!/usr/bin/env python3
"""Run every acceptance case. Free retained gate listeners between groups."""
import os
from pathlib import Path
import re
import subprocess
import sys

evidence = Path(__file__).resolve().parent
env = dict(os.environ, DYLD_INSERT_LIBRARIES=str(evidence.parent / "limit-ports.dylib"),
           AZ5_BIND_LOG=str(evidence / "binds.log"))
binary, *arguments = sys.argv[1:]
if not Path(binary).name.startswith("acceptance-") or arguments:
    sys.exit(subprocess.call([binary, *arguments], env=env))

entries = subprocess.check_output([binary, "--list"], text=True, env=env)
(evidence / "suite-inventory.txt").write_text(entries)
cases = [line.removesuffix(": test") for line in entries.splitlines() if line.endswith(": test")]
assert cases and len(set(cases)) == len(cases)
selected = set()
print(f"Running all {len(cases)} acceptance cases, in sequential groups of 5", flush=True)
failed = False
for index in range(0, len(cases), 5):
    group = cases[index:index + 5]
    print(f"Acceptance group {index // 5 + 1} of {(len(cases) + 4) // 5}", flush=True)
    result = subprocess.run([binary, "--test-threads=1", "--exact", *group],
                            env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    print(result.stdout, end="", flush=True)
    observed = set(re.findall(r"^test (\S+) \.\.\. (?:ok|FAILED|ignored\b)", result.stdout, re.M))
    if observed != set(group):
        print(f"ERROR: libtest did not report all selected cases: {set(group) - observed}", flush=True)
        failed = True
    selected.update(observed)
    failed |= result.returncode != 0
assert selected == set(cases), "Incomplete acceptance run"
sys.exit(int(failed))
