from collections import Counter
import json
from pathlib import Path

results = [json.loads(line) for line in Path(__file__).with_name("extra-results.jsonl").read_text().splitlines()]
assert len(results) == 69
chains = [row for row in results if row["block"] == "B15"]
copies = [row for row in results if row["block"] == "B11"]
native_chains = {(row["chain"], row["op"]): row for row in chains if row["mode"] == "native"}
assert len(native_chains) == 28
summary = Counter()
print("Block\tModus\tFall\tOperation\tHTTP\tNativ\tRusterpret\tVergleich")
for row in chains:
    if row["mode"] == "native":
        assert row["result"]["exit"] == 0
        continue
    base = native_chains[row["chain"], row["op"]]
    result = row["result"]
    assert row["layout"] == base["layout"] and result["status"] == 200
    assert row["target_before_hex"] == base["target_before_hex"]
    state = "gleich" if (base["result"]["body"], base["target_after_hex"]) == (
        result["body"], row["target_after_hex"]) else "abweichend"
    key = row["mode"], row["chain"], state
    summary[key] += 1
    print(f'B15\t{row["mode"]}\t{row["chain"]}\t{row["op"]}\t200\t{base["result"]["body"]}'
          f'\t{result["body"]}\t{state}')
assert summary == {("http", "32", "gleich"): 7, **{
    (mode, count, state): total
    for mode, count in (("http", "33"), ("http", "40"), ("http", "16+17"), ("api", "16+17"))
    for state, total in (("gleich", 2), ("abweichend", 5))
}}

def observed(data, variant):
    if variant == "hidden":
        return data["hidden"]
    if variant == "acl":
        return data["acl"]
    return data["xattrs"].get("com.apple.ResourceFork")

native_copies = {row["variant"]: row for row in copies if row["mode"] == "native"}
assert len(native_copies) == 3 and len(copies) == 6
for row in copies:
    assert row["available"] and not row["destination_before"]["exists"]
    assert row["source_before"] == row["source_after"]
    assert row["result"]["body"] == "Ok(12)"
    assert row["destination_after"]["data_hex"] == row["source_before"]["data_hex"]
    variant = row["variant"]
    assert observed(row["source_before"], variant)
    if row["mode"] != "native":
        assert row["result"]["status"] == 200
        base = native_copies[variant]
        left, right = (observed(case["destination_after"], variant) for case in (base, row))
        assert not right and bool(left) == (variant != "acl")
        state = "abweichend" if variant != "acl" else "gleich"
        print(f"B11\thttp\t{variant}\tcopy\t200\t{json.dumps(left)}\t{json.dumps(right)}\t{state}")
