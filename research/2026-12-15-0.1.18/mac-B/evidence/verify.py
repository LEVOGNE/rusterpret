from collections import Counter
import re
from pathlib import Path

root = Path(__file__).resolve().parent
log = (root / "suite.log").read_text()
cases = [line.removesuffix(": test") for line in (root / "suite-inventory.txt").read_text().splitlines() if line.endswith(": test")]
results = re.findall(r"^test (\S+) \.\.\. (ok|FAILED|ignored\b)", log, re.M)
assert Counter(cases) == Counter(name for name, state in results)
counts = Counter(state for name, state in results)
summaries = [tuple(map(int, row)) for row in re.findall(
    r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;", log)]
assert tuple(map(sum, zip(*summaries))) == (counts["ok"], counts["FAILED"], counts["ignored"])
print("Inventar:", len(cases))
print("Ausgeführt:", len(cases) - counts["ignored"])
print("Bestanden:", counts["ok"], "Fehlgeschlagen:", counts["FAILED"], "Ignoriert:", counts["ignored"])
print("Cargo-Exit:", (root / "suite.exit").read_text().strip())
for name, state in results:
    if state != "ok":
        print(state, name)

records = (root / "binds.log").read_text().splitlines()
parsed = [re.fullmatch(r"(\d+) (\S+) requested=(\d+) bound=(\d+)", line) for line in records]
assert parsed and all(parsed)
assert all(row[2] == "success" and 25181 <= int(row[4]) <= 25199 for row in parsed)
ports = sorted({int(row[4]) for row in parsed})
print("Erfolgreiche TCP-Bindungen der Suite:", len(parsed))
print("Ports:", *ports)
assert (root / "status-after.txt").read_bytes() == b""
assert all((root / (step + ".exit")).read_text().strip() == "0"
    for step in ("checkout", "install", "provenance", "reload"))
for phase, expected in (("before", b"1"), ("after", b"3")):
    assert (root / (phase + ".http-headers")).read_bytes().startswith(b"HTTP 200\n")
    assert (root / (phase + ".http-body")).read_bytes() == expected
    assert (root / (phase + ".native")).read_bytes() == expected + b"\n"
print("Checkout sauber; Herkunft, Installation und Reload bestätigt.")
