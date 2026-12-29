from collections import Counter, defaultdict
from pathlib import Path
import re
import sys

r = Path(sys.argv[1])
inventory = [l[:-6] for l in (r / "inventory.log").read_text().splitlines() if l.endswith(": test")]
compiled_ignored = {l[:-6] for l in (r / "ignored.log").read_text().splitlines() if l.endswith(": test")}
filters = dict(line.split("\t", 1) for line in (r / "filters.tsv").read_text().splitlines())
assert len(inventory) == len(set(inventory)) and filters.keys() <= set(inventory)
assert not filters.keys() & compiled_ignored
gates = defaultdict(list)
rows = {}
summaries = []
index = r / "gruppen-index.tsv"
for line in index.read_text().splitlines() if index.exists() else []:
    label, count, exit_code, summary = line.split("\t", 3)
    count, exit_code = int(count), int(exit_code)
    path = r / "gruppen" / label
    pending = None
    local_rows = {}
    for entry in path.with_suffix(".log").read_text().splitlines():
        new = re.match(r"^test (\w+) \.\.\. (.*)$", entry)
        if new:
            pending, entry = new.groups()
        if pending is None:
            continue
        result = re.fullmatch(r"(ok|FAILED|ignored)(?:, (.*))?", entry)
        if result:
            assert pending not in local_rows and pending not in rows
            local_rows[pending] = result.groups()
            pending = None
    observed = Counter(status for status, _ in local_rows.values())
    matched = re.search(
        r"(\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out", summary
    )
    assert matched and tuple(map(int, matched.groups())) == (
        observed["ok"], observed["FAILED"], observed["ignored"], 0, len(inventory) - count
    ), (label, summary, observed)
    assert len(local_rows) == count
    assert (exit_code == 0) == (observed["FAILED"] == 0)
    rows.update(local_rows)
    summaries.append((label, count, exit_code, summary))
    for skipped in path.with_suffix(".tsv").read_text().splitlines():
        name, kind, reason = skipped.split("\t", 2)
        assert name in local_rows, (label, name)
        gates[name].append((kind, reason))

print("Gruppen:", len(summaries), "Fälle:", len(rows), "von", len(inventory) - len(filters))
for name, (status, _) in rows.items():
    if status == "FAILED":
        print(name, status)
if len(rows) < len(inventory) - len(filters):
    sys.exit(0)

assert set(rows) == set(inventory) - filters.keys()
assert {name for name, (status, _) in rows.items() if status == "ignored"} == compiled_ignored
platform = {
    "a_page_never_reads_a_variable_rusterpret_sets_or_reads_for_itself": "HTTP in vier Kombinationen. /proc-Prüfung nur unter Linux.",
    "a_limit_of_memory_bounds_an_analysis_process_and_the_server_keeps_serving": "Startweg und Erholung geprüft. Speichergrenze und großer Allokationsfall nur unter Linux.",
    "with_a_snapshot_of_its_configuration_cargo_plans_the_units_it_plans_without_it": "Variante list nur auf x86_64-unknown-linux-gnu.",
}
for name, kinds in sorted(gates.items()):
    for kind, reason in kinds:
        assert "\t" not in name
debug = {}
debug_summaries = []
for log in sorted(r.glob("*-debug.log")):
    content = log.read_text()
    debug_summaries.extend(
        f"{log.name}: {line}" for line in content.splitlines() if line.startswith("test result:")
    )
    for match in re.finditer(r"^test (\w+) \.\.\. (ok|FAILED)$", content, re.M):
        name, result = match.groups()
        debug[name] = result

tallies = Counter()
output = ["Test\tCargo Release\tAusführung im Release-Lauf\tDebug-Gegenprobe\tBeleg"]
for name in inventory:
    status, note = rows.get(name, ("filtered", filters.get(name)))
    listed = gates.get(name, [])
    reasons = " | ".join(f"{kind}: {reason}" for kind, reason in dict.fromkeys(listed))
    if status == "ignored":
        category = "ignoriert"
    elif status == "filtered":
        category = "nicht ausgeführt (Filter)"
    elif status == "FAILED":
        category = "fehlgeschlagen"
    elif listed and all(reason.startswith("the test not run") for _, reason in listed):
        category = "nicht ausgeführt (Gate)"
    elif listed or name in platform:
        category = "teilweise bestanden"
    else:
        category = "bestanden im macOS-Testzweig"
    notes = " | ".join(x for x in [note, reasons, platform.get(name)] if x)
    output.append(f"{name}\t{status}\t{category}\t{debug.get(name, '')}\t{notes}")
    tallies[category] += 1
(r / "testausfuehrung.tsv").write_text("\n".join(output) + "\n")

observed = Counter(status for status, _ in rows.values())
assert sum(tallies.values()) == len(inventory)
combined = (
    f"Summierte Gruppenbilanz ({len(summaries)} Cargo-Läufe): "
    f"{observed['ok']} passed; {observed['FAILED']} failed; "
    f"{observed['ignored']} ignored; 0 measured; {len(filters)} scoped exclusions."
)
summary_text = combined + "\n" + "\n".join(f"{k}\t{v}" for k,v in tallies.items()) + "\n"
failed = {name for name, (status, _) in rows.items() if status == "FAILED"}
if failed:
    passed_debug = {name for name in failed if debug.get(name) == "ok"}
    summary_text += f"Release-Fehler im Debug-Gegenlauf bestanden\t{len(passed_debug)}\n"
    if failed - passed_debug:
        summary_text += "Offene Fälle\t" + ", ".join(sorted(failed - passed_debug)) + "\n"
(r / "gruppenbilanz.txt").write_text(summary_text)
(r / "vollstaendige-summaries.txt").write_text(
    "\n".join(l for l in (r / "targeted.log").read_text().splitlines() if l.startswith("test result:")) + "\n"
    + "\n".join(f"Gruppe {label} (Exit {code}): {summary}" for label, _, code, summary in summaries) + "\n"
    + "\n".join(debug_summaries) + "\n"
)
print(summary_text, end="")
