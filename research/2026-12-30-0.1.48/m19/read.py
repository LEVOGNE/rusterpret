import json
import statistics
import sys
from collections import defaultdict


class Read:
    def __init__(self, path):
        self.entries = [json.loads(line) for line in open(path)]
        self.rounds = [self.entries[index:index + 5] for index in range(0, len(self.entries), 5)]

    def median(self, entry):
        return statistics.median(entry["ms"])

    def report(self):
        print(f"{len(self.rounds)} rounds, {len(self.entries)} servers, {len(self.entries[0]['ms'])} requests each; ms, less is better")
        ratios = defaultdict(list)
        for entries in self.rounds:
            by = {entry["arm"]: self.median(entry) for entry in entries}
            for arm, value in by.items():
                if arm != "base":
                    ratios[arm].append((value / by["base"] - 1) * 100)
        for arm, values in ratios.items():
            above = sum(value > 0 for value in values)
            print(f"{arm} against base in the same round, percent: median {statistics.median(values):+.2f}, {min(values):+.2f} to {max(values):+.2f}, above base in {above} of {len(values)} rounds")
        positions = defaultdict(list)
        for entries in self.rounds:
            middle = statistics.mean(self.median(entry) for entry in entries)
            for entry in entries:
                positions[entry["position"]].append((self.median(entry) / middle - 1) * 100)
        for position in sorted(positions):
            print(f"position {position} against the mean of its round, percent: median {statistics.median(positions[position]):+.2f}")
        thirds = len(self.rounds) // 3
        for index in range(3):
            part = [self.median(entry) for entries in self.rounds[index * thirds:(index + 1) * thirds] for entry in entries]
            print(f"rounds {index * thirds + 1} to {(index + 1) * thirds}: median of the medians {statistics.median(part):.3f}, {min(part):.3f} to {max(part):.3f}")
        cores = defaultdict(list)
        for entry in self.entries:
            cores[entry["khz"] is not None and round(entry["khz"] / 100000) / 10].append(self.median(entry))
        for ghz in sorted(cores, key=str):
            print(f"core at {ghz} GHz at the end of the server: {len(cores[ghz])} servers, median {statistics.median(cores[ghz]):.3f}")
        firsts = [statistics.median(entry["ms"][:20]) / statistics.median(entry["ms"][80:]) for entry in self.entries]
        print(f"first 20 requests against the last 20 of a server, ratio: median {statistics.median(firsts):.3f}")


Read(sys.argv[1]).report()
