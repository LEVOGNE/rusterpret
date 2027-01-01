import json
import statistics
import sys


class Levels:
    ARMS = ("base", "twin", "prog", "site", "cach")

    def __init__(self, path, cut):
        self.entries = [json.loads(line) for line in open(path)]
        self.rounds = [self.entries[index:index + 5] for index in range(0, len(self.entries), 5)]
        self.cut = cut

    def report(self):
        print(f"{len(self.entries)} servers; a level is below or from {self.cut} ms; percent of the median of a round, less is better")
        for arm in self.ARMS[1:]:
            apart = []
            for entries in self.rounds:
                by = {entry["arm"]: statistics.median(entry["ms"]) for entry in entries}
                if (by["base"] < self.cut) == (by[arm] < self.cut):
                    apart.append((by[arm] / by["base"] - 1) * 100)
            print(f"{arm} against base in the {len(apart)} rounds where both are on one level: median {statistics.median(apart):+.2f} percent, above base in {sum(value > 0 for value in apart)}")
        for arm in self.ARMS:
            own = [entry for entry in self.entries if entry["arm"] == arm]
            high = sum(statistics.median(entry["ms"]) >= self.cut for entry in own)
            print(f"{arm}: {high} of {len(own)} servers on the upper level, median of the fastest request of each server {statistics.median(min(entry['ms']) for entry in own):.3f} ms")
        moved = sum(abs(statistics.median(entry["ms"][:30]) - statistics.median(entry["ms"][70:])) > 2 for entry in self.entries)
        print(f"servers whose first 30 and last 30 requests lie more than 2 ms apart: {moved}")


Levels(sys.argv[1], float(sys.argv[2])).report()
