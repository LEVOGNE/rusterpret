import statistics
import sys
from pathlib import Path


class Pairs:
    def __init__(self, folder, first, second):
        self.folder, self.first, self.second = Path(folder), first, second

    def medians(self, stem):
        rows = {}
        for run in (1, 2, 3):
            for line in (self.folder / f"{stem}-{run}.txt").read_text().splitlines():
                cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
                if len(cells) == 6 and cells[1].isdigit():
                    rows.setdefault(cells[0], []).append(float(cells[3]))
                if len(cells) == 7 and cells[1].isdigit() and cells[2].isdigit():
                    rows.setdefault(cells[0], []).append(float(cells[3]))
        return rows

    def run(self):
        first, second = self.medians(self.first), self.medians(self.second)
        print(f"{self.first} against {self.second}: median of the three runs, span, distance of the medians, overlap")
        for name in first:
            a, b = first[name], second[name]
            ma, mb = statistics.median(a), statistics.median(b)
            apart = (mb - ma) / ma * 100.0
            overlap = max(min(a), min(b)) <= min(max(a), max(b))
            print(f"{name[:58]:58} {ma:9.3f} ({min(a):.3f}-{max(a):.3f}) {mb:9.3f} ({min(b):.3f}-{max(b):.3f}) {apart:+6.1f} % {'overlap' if overlap else 'APART'}{'' if abs(apart) <= 2.0 and overlap else '  <-- not carried'}")


Pairs(sys.argv[1], sys.argv[2], sys.argv[3]).run()
