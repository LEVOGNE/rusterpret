import json
from pathlib import Path

rows = [json.loads(line) for line in Path(__file__).with_name("b10.jsonl").read_text().splitlines()]
print("Nr\tHTTP\tBody\tDauer_ms\tAnfragenfenster_rel_ms\tAbgedeckte_Others_Scans_rel_ms\tVollstaendige_Stichproben\tNachher\tWorker_PID\tCPU_vorher_s\tCPU_nachher_s\tCPU_nachher_Delta_s")
for answer in (row for row in rows if row["event"] == "answer"):
    number = answer["request"]
    start, end = answer["start"], answer["end"]
    samples = [row for row in rows if row["event"] == "sample" and row["request"] == number]
    active = [row for row in samples if start <= row["others_start"] <= row["others_end"] <= end]
    full = [row for row in active if start <= row["before"]["start"] <= row["analysers_end"] <= end]
    after = [row for row in samples if row["phase"] == "after" and end <= row["before"]["start"]]
    before = [row for row in samples if row["phase"] == "before" and row["analysers_end"] < start]
    assert len(full) >= 1 and len(after) == 3 and len(before) == 1
    worker, = full[0]["analysers"]
    for row in before + active + after:
        assert row["analysers"] == [worker]
        assert row["before"]["rows"][str(worker)]["role"] == "worker"
        membership = row["membership"][str(worker)]
        assert membership["same_identity_in_both_ps"] and membership["excluded_group"]
        assert membership["listed_ticks"] is None and membership["contributed_ticks"] is None
    def cpu(row, phase):
        mins, seconds = row[phase]["rows"][str(worker)]["cpu_time"].split(":")
        return int(mins) * 60 + float(seconds)
    duration = (end - start) / 1e6
    intervals = ",".join(f'{(row["others_start"]-start)/1e6:.1f}–{(row["others_end"]-start)/1e6:.1f}'
                         for row in active)
    prior_cpu = cpu(before[0], "before")
    after_cpu = cpu(after[0], "after")
    delta = cpu(after[-1], "after") - after_cpu
    assert after_cpu > prior_cpu
    print(f'{number}\t{answer["status"]}\t{answer["body"]}\t{duration:.1f}\t0–{duration:.1f}\t{intervals}'
          f"\t{len(full)}\t{len(after)}\t{worker}\t{prior_cpu:.2f}\t{after_cpu:.2f}\t{delta:.2f}")
