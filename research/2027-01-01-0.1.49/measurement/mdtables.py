import re
import sys
from pathlib import Path


class Rounds:
    NAMES = [
        ("v040", "0.1.40 as installed"),
        ("v048", "0.1.48 as installed"),
        ("c048", "0.1.48, a copy of the same file"),
        ("v049", "0.1.49 from its packaged crate"),
        ("c049", "0.1.49, a copy of the same file"),
    ]
    LINE = re.compile(
        r"^(\w+)\tfib\(27\) ([\d.]+) to ([\d.]+), median of the rounds ([\d.]+)\t"
        r"step limit \(500\) [\d.]+ to [\d.]+, median of the rounds ([\d.]+)\t"
        r"vorgaenge \(steps 9957\) [\d.]+ to [\d.]+, median of the rounds ([\d.]+)"
    )

    def __init__(self, files):
        self.runs = [self.read(Path(file)) for file in files]

    def read(self, file):
        found = {}
        for line in file.read_text().splitlines():
            match = self.LINE.match(line)
            if match:
                found[match.group(1)] = match.groups()[1:]
        loads = [float(x) for x in re.findall(r"load ([\d.]+),", file.read_text())]
        pressure = [float(x) for x in re.findall(r"avg300=([\d.]+)", file.read_text())]
        found["load"] = (min(loads), max(loads), min(pressure), max(pressure))
        return found

    def table(self):
        out = []
        for key, name in self.NAMES:
            a, b = self.runs[0][key], self.runs[1][key]
            out.append(
                f"| {name} | {a[2]} ({a[0]} to {a[1]}) | {b[2]} ({b[0]} to {b[1]}) | {a[3]} | {b[3]} | {a[4]} | {b[4]} |"
            )
        for run in self.runs:
            out.append("load %.1f to %.1f, pressure over 300 s %.1f to %.1f" % run["load"])
            for one, two in (("v048", "c048"), ("v049", "c049"), ("v048", "v049"), ("v040", "v049")):
                parts = [
                    "%+.2f" % ((float(run[two][i]) / float(run[one][i]) - 1) * 100) for i in (2, 3, 4)
                ]
                out.append(f"{two} against {one}: fib {parts[0]}, limit {parts[1]}, vorgaenge {parts[2]}")
        return "\n".join(out)


class Edits:
    PAGES = [
        ("doubled", "7 lines"),
        ("scope", "59 lines"),
        ("abstractions", "196 lines"),
        ("module", "a module, page and module of 101 lines"),
        ("crate", "the page of a project with a crate"),
    ]
    ARMS = ["v048", "c048", "v049", "c049"]
    LINE = re.compile(r"^(\w+)\t(\w+)\t([\d.]+) to ([\d.]+), median of the rounds ([\d.]+)")

    def __init__(self, file):
        text = Path(file).read_text()
        self.found = {}
        for line in text.splitlines():
            match = self.LINE.match(line)
            if match:
                self.found[(match.group(1), match.group(2))] = match.groups()[2:]
        loads = [float(x) for x in re.findall(r"load ([\d.]+)", text)]
        short = [float(x) for x in re.findall(r"avg60=([\d.]+)", text)]
        long = [float(x) for x in re.findall(r"avg300=([\d.]+)", text)]
        self.machine = (min(loads), max(loads), min(short), max(short), min(long), max(long))

    def table(self):
        out = ["load %.1f to %.1f, pressure over 60 s %.1f to %.1f, over 300 s %.1f to %.1f" % self.machine]
        for page, name in self.PAGES:
            cells = []
            for arm in self.ARMS:
                low, high, median = self.found[(page, arm)]
                cells.append(f"{median} ({low} to {high})")
            out.append(f"| {name} | " + " | ".join(cells) + " |")
        return "\n".join(out)

    def distance(self, page, one, two):
        return (float(self.found[(page, two)][2]) / float(self.found[(page, one)][2]) - 1) * 100


class Distances:
    def __init__(self, runs):
        self.runs = runs

    def table(self):
        out = []
        for page, name in Edits.PAGES:
            cells = []
            for one, two in (("v048", "c048"), ("v049", "c049"), ("v048", "v049"), ("c048", "v049")):
                cells.append(" and ".join("%+.2f" % run.distance(page, one, two) for run in self.runs))
            out.append(f"| {name} | " + " | ".join(cells) + " |")
        return "\n".join(out)


if sys.argv[1] == "rounds":
    print(Rounds(sys.argv[2:4]).table())
else:
    runs = [Edits(file) for file in sys.argv[2:]]
    for run in runs:
        print(run.table())
        print()
    print(Distances(runs).table())
