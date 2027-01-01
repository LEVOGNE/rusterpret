import statistics
import sys
from pathlib import Path


class Table:
    NAMES = {
        "first request of a fresh process (includes first preparation)": "first request of a fresh process",
        "request on a reused version, 7-line program, x=7": "request on a reused version, 7 lines",
        "request after an edit, 7-line program": "request after an edit, 7 lines",
        "request after an edit, 59-line program": "request after an edit, 59 lines",
        "request after an edit, type error (diagnostic)": "request after an edit, type error",
        "fib(27) native Rust, same file, in process, after 300 ms of warming": "fib(27) native Rust, in process",
        "request stopped by the step limit (100,000,000 steps)": "request stopped by the step limit",
        "request after an edit, 196-line program": "request after an edit, 196 lines",
        "request after an edit of a module, page and module of 101 lines": "request after an edit of a module, 101 lines",
        "form that stores a case: lock, new file, sync_all, rename (examples/ablage)": "form that stores a case (`sync_all`)",
        "form for a case that is stored already: lock and read": "form for a case that is stored already",
        "list read from the store (examples/ablage)": "list read from the store",
        "vorgaenge.rs with records.rs": "`vorgaenge.rs` with `records.rs`",
    }

    def __init__(self, run, first, second):
        self.run, self.first, self.second = Path(run), first, second

    @staticmethod
    def medians(folder, stem):
        rows, samples = {}, {}
        for run in (1, 2, 3):
            for line in (folder / f"{stem}-{run}.txt").read_text().splitlines():
                cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
                if len(cells) == 6 and cells[1].isdigit():
                    rows.setdefault(cells[0], []).append(float(cells[3]))
                    samples[cells[0]] = int(cells[1])
                if len(cells) == 7 and cells[1].isdigit() and cells[2].isdigit():
                    rows.setdefault(cells[0], []).append(float(cells[3]))
                    samples[cells[0]] = 2000
        return rows, samples

    @staticmethod
    def apart(a, b):
        distance = (statistics.median(b) - statistics.median(a)) / statistics.median(a) * 100.0
        overlap = max(min(a), min(b)) <= min(max(a), max(b))
        return distance, overlap

    @staticmethod
    def shown(values):
        return f"{statistics.median(values):.3f} ({min(values):.3f} to {max(values):.3f})"

    def named(self, name):
        if name in self.NAMES:
            return self.NAMES[name]
        return f"`{name}`" if name.endswith(".rs") else name

    def print(self):
        older, samples = self.medians(self.run / "main", self.first)
        newer, _ = self.medians(self.run / "main", self.second)
        once, _ = self.medians(self.run / "control", self.first)
        twice, _ = self.medians(self.run / "control", self.second)
        held = 0
        print("| Measurement | Samples | 0.1.47, median of three runs | 0.1.48, median of three runs | 0.1.48 against 0.1.47, percent | the same program twice, percent | counts as |")
        print("| --- | ---: | ---: | ---: | ---: | ---: | --- |")
        for name in older:
            distance, overlap = self.apart(older[name], newer[name])
            control, together = self.apart(once[name], twice[name])
            holds = abs(control) <= 2.0 and together
            held += holds
            print(f"| {self.named(name)} | {samples[name]:,} | {self.shown(older[name])} | {self.shown(newer[name])} | {distance:+.1f}{'' if overlap else ', ranges apart'} | {control:+.1f}{'' if together else ', ranges apart'} | {'evidence' if holds else 'search run'} |")
        print(f"the control holds for {held} of {len(older)} rows")


Table(sys.argv[1], sys.argv[2], sys.argv[3]).print()
