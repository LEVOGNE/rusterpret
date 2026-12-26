from collections import Counter
import json
from pathlib import Path
import re
import sys

root = Path(__file__).resolve().parent
raw = root / "raw"
first, last = 26800, 26819
cargo = (raw / "cargo-acceptance.log").read_text()
names = {
    "a_copy_of_a_file_is_what_the_native_program_makes_of_it",
    "a_name_outside_ascii_is_reached_as_natively",
    "a_page_reaches_files_only_inside_its_folder",
    "a_path_over_many_links_or_of_many_bytes_ends_where_the_system_of_the_target_ends_it",
    "files_answer_like_native_rust",
}
found = re.findall(r"^test (\w+) \.\.\. ok$", cargo, re.M)
assert set(found) == names and len(found) == 5
assert "test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured;" in cargo
assert cargo.rstrip().endswith("cargo exit 0")
gates = Counter(tuple(row.split("\t")[:2]) for row in (raw / "cargo-gates.tsv").read_text().splitlines())
assert gates == {
    ("a_copy_of_a_file_is_what_the_native_program_makes_of_it", "copy-staging"): 2,
    ("a_page_reaches_files_only_inside_its_folder", "fifo"): 1,
}
def bindings(name, count):
    rows = (raw / name).read_text().splitlines()
    assert len(rows) == count, (name, rows)
    for row in rows:
        parsed = re.fullmatch(r"bound-loopback pid=\d+ process=\S+ port=(\d+)", row)
        assert parsed and first <= int(parsed[1]) <= last, row
    print(name, count)

bindings("port-proof-bind.log", 2)
bindings("cargo-binds.log", 5)
bindings("external-binds.log", 3)
for prefix in ("cargo", "final"):
    rows = (raw / f"{prefix}-ports.log").read_text().splitlines()
    for phase in ("vorher", "nachher") if prefix == "cargo" else ("abschluss",):
        assert [row for row in rows if row.startswith(f"{prefix}-{phase} ")] == [
            f"{prefix}-{phase} {port} lsof 1 loopback frei" for port in range(first, last + 1)
        ]
assert (raw / "names-exit.txt").read_text().strip() == "0"
print("Cargo, Gates, Namensproben und Portabschluss bestätigt")
