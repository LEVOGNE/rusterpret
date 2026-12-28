"""Cross-check each completed series independently of the workload driver."""
from collections import Counter
import csv
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parent

def read(path):
    return json.loads(path.read_text())

def verify(path):
    sample = [json.loads(s) for s in (path / "samples.jsonl").read_text().splitlines()]
    progress = [s["preparations"] for s in sample]
    assert progress == list(range(0,100001,4000)), progress
    counts = [0] * 4
    request_pairs = set()
    for page in range(4):
        with (path / f"p{page}.csv").open() as stream:
            for index, row in enumerate(csv.DictReader(stream), 1):
                assert row["round"] == row["version"] == str(index), row
                assert (row["status"],row["prepared"],row["advances"]) == ("200","fresh","1"), row
                assert int(row["response_bytes"]) > 0 and not row["error"], row
                assert 0 < float(row["request_s"]) < float(row["complete_s"]), row
                request_pairs.add((page,index))
                counts[page] += 1
    assert counts == [25000]*4, counts
    pattern = re.compile(r'^prepared p([0123])\.rs version (\d+) in .* \(ready,')
    with (path / "server.log").open() as stream:
        journal = Counter((int(m[1]), int(m[2])) for line in stream if (m := pattern.match(line)))
    assert journal == dict.fromkeys(request_pairs,1)
    groups = []
    metrics = Counter()
    for row in sample[1:]:
        assert sum(p["kind"] == "server" for p in row["processes"].values()) == 1
        workers = [p for p in row["processes"].values() if p["kind"] == "worker"]
        groups.append(tuple(sorted((p["pid"],p["start"]) for p in workers)))
        metrics.update(p["footprint_method"] for p in workers)
        assert all(p["rss_kib"] > 0 for p in row["processes"].values())
    assert len(set(groups)) == 1 and len(groups[0]) == 4, groups
    assert metrics == {"footprint":100}, metrics
    assert all(p["footprint_bytes"] > 0 for row in sample[1:] for p in row["processes"].values())
    cleanup = read(path / "cleanup.json")
    assert cleanup["remaining_group_pids"] == [] and cleanup["listener"] is False
    return {"checkpoints":len(groups), "requests":sum(counts),"server_ready":sum(journal.values()),
            "workers_pid_start":groups[0],"footprint_worker_samples":dict(metrics), "cleanup":cleanup}

if __name__ == "__main__":
    result = {name:verify(ROOT/name) for name in sys.argv[1:]}
    print(json.dumps(result, indent=2))
