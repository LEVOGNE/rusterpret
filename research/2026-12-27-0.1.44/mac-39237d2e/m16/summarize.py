import csv
import json
import math
import statistics
import sys
from pathlib import Path

root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent
builds = {item["label"]: item for item in map(json.loads,(root/"builds.jsonl").read_text().splitlines())}
with (root/"benchmark-http.csv").open() as source:
    replies = list(csv.DictReader(source))
assert len(builds) == 15
assert all(data["exit"] == 0 and data["bytes"] for data in builds.values())
assert len(replies) == 14850
assert all(reply["http"] == "200" and reply["body"] == "196418" for reply in replies)
kinds = ["normal","loops32","loops64"]
names = ["control","small-before-machine","large-before-workers","small-before-cli","large-at-the-end"]
stat = statistics.median

def p95(values):
    return sorted(values)[math.ceil(.95 * len(values))-1]

summary = {}
with (root/"arm-summary.csv").open("w") as out:
    table = csv.writer(out)
    table.writerow(["direction","kind","source","rounds","requests","median_of_round_medians_ms",
                    "p95_request_ms","p95_round_median_ms","min_round_median_ms","max_round_median_ms","bytes"])
    for direction in ["forward","reverse"]:
        for kind in kinds:
            stats = []
            for name in names:
                label = f"{kind}-{name}"
                rows = [r for r in replies if r["direction"]==direction and r["binary"]==label]
                values = []
                for n in range(1,16):
                    group = {int(r["request"]):float(r["ms"]) for r in rows if int(r["round"])==n}
                    assert set(group) == set(range(-2,31))
                    assert sum(int(r["round"])==n for r in rows) == 33
                    values.append([group[i] for i in range(1,31)])
                medians = [stat(group) for group in values]
                pooled = [v for group in values for v in group]
                ms = stat(medians)
                stats.append((ms, p95(pooled), builds[label]["bytes"]))
                table.writerow([direction,kind,name,len(values),len(pooled),ms,p95(pooled),p95(medians),
                                min(medians),max(medians),builds[label]["bytes"]])
            summary[direction,kind] = stats

with (root/"direction-summary.csv").open("w") as out:
    table = csv.writer(out)
    table.writerow(["direction","kind","control_ms","min_source_ms","max_source_ms","span_ms",
                    "span_pct_of_same_direction_normal_control","span_pct_of_own_control",
                    "median_of_5_source_medians_ms","median_delta_vs_normal_pct",
                    "pooled_request_p95_ms","min_source_p95_ms","max_source_p95_ms","min_bytes",
                    "max_bytes","control_bytes_delta_vs_normal","spread_rule","median_rule"])
    for direction in ["forward","reverse"]:
        baseline = summary[direction,"normal"]
        normal = [v[0] for v in baseline]
        wider = max(normal)-min(normal)
        for kind in kinds:
            stats = summary[direction,kind]
            medians, p95s, sizes = zip(*stats)
            spread = max(medians)-min(medians)
            shift = stat(medians)-stat(normal)
            values = [float(r["ms"]) for r in replies
                      if r["direction"]==direction and r["binary"].startswith(kind+"-") and int(r["request"])>0]
            table.writerow([direction,kind,medians[0],min(medians),max(medians),spread,
                            100*spread/normal[0],100*spread/medians[0],stat(medians),100*shift/stat(normal),
                            p95(values),min(p95s),max(p95s),min(sizes),max(sizes),sizes[0]-baseline[0][2],
                            spread<=wider,shift<=wider])
with (root/"direction-comparison.csv").open("w") as out:
    table = csv.writer(out)
    table.writerow(["kind","source","reverse_minus_forward_median_ms","reverse_minus_forward_median_pct"])
    for kind in kinds:
        for index,name in enumerate(names):
            forward = summary["forward",kind][index][0]
            reverse = summary["reverse",kind][index][0]
            table.writerow([kind,name,reverse-forward,100*(reverse-forward)/forward])
