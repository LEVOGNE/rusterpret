import re
import sys
from pathlib import Path


class Single:
    def __init__(self, runs):
        self.runs = [Path(run) / "main" for run in runs]

    def cells(self, stem, label, column):
        found = []
        for folder in self.runs:
            for file in sorted(folder.glob(f"{stem}*.txt")):
                for line in file.read_text().splitlines():
                    parts = [part.strip() for part in line.strip().strip("|").split("|")]
                    if parts and parts[0] == label and len(parts) > column:
                        found.append((folder.parent.name, file.name, parts[column]))
        return found

    def span(self, stem, label, column, pick=None):
        values = [float(value) for _, _, value in self.cells(stem, label, column)]
        if pick is not None:
            values = [values[index] for index in pick(values)]
        return f"{stem} | {label} | column {column}: {min(values)} to {max(values)} ({len(values)} values)"

    def print(self):
        for label in (
            "first preparation of a fresh analysis process, 196-line program",
            "preparation, one client, quiet machine",
            "preparation, four clients on four pages, quiet machine",
            "preparation, one client, every processor busy",
            "preparation, four clients on four pages, every processor busy",
        ):
            print(self.span("endurance-", label, 3))
        for label in ("5001", "20004"):
            print(self.span("endurance-", label, 6))
        for stem in ("pages-older", "pages"):
            for folder in self.runs:
                last = [line for line in (folder / f"{stem}.txt").read_text().splitlines() if line.startswith("| 3 | 24 ")]
                print(folder.parent.name, stem, last[-1])
        for stem in ("long-older", "long"):
            for folder in self.runs:
                rows = [line for line in (folder / f"{stem}.txt").read_text().splitlines() if re.match(r"\| \d+ \| \d+ \|", line)]
                peak = max(rows, key=lambda row: float(row.strip("|").split("|")[-1]))
                print(folder.parent.name, stem, "rows", len(rows), "last", rows[-1])
                print(folder.parent.name, stem, "at 20000", [row for row in rows if row.startswith("| 20000 ")])
                print(folder.parent.name, stem, "highest", peak)
        for label in ("browser: save and GET", "api: write and run", "mcp over http: write and run", "mcp over stdio: write and run"):
            for page in ("/small", "/large"):
                values = [float(value) for run, file, value in self.cells("interface-", label, 4) for _ in [0]]
                rows = []
                for folder in self.runs:
                    for file in sorted(folder.glob("interface-*.txt")):
                        for line in file.read_text().splitlines():
                            parts = [part.strip() for part in line.strip().strip("|").split("|")]
                            if len(parts) == 7 and parts[0] == label and parts[1] == page:
                                rows.append(float(parts[4]))
                print(f"interface {label} {page}: {min(rows)} to {max(rows)} ({len(rows)} values)")
        for label in (
            "the start of a session",
            "the first preview of a session",
            "an unchanged preview",
            "a save until the preview shows it",
            "both processes of a session after its first preview",
        ):
            print(self.span("playground-", label, 4))
        for label in (
            "first start on the project, until the address is printed",
            "its preparation of the dependencies, as logged",
            "later starts on the same project",
            "save and GET, the first request after a change of the page",
            "save and GET, the first request after a change of Cargo.toml",
        ):
            for stem, name in (("crates-", "one profile"), ("instances-", "a package of other overflow checks")):
                part = [float(value) for _, _, value in self.cells(stem, label, 2)]
                print(f"crates {name} | {label}: {min(part)} to {max(part)} ({len(part)} values)")
        for folder in self.runs:
            log = (folder / "log.txt").read_text().splitlines()
            used = [float(match.group(1)) for line in log if (match := re.search(r"other processes used ([\d.]+) processors", line))]
            loads = [float(match.group(1)) for line in log if (match := re.match(r"\d\d:\d\d:\d\d load ([\d.]+)", line))]
            print(folder.parent.name, "main: other processes", min(used), "to", max(used), "in", len(used), "runs; load", min(loads), "to", max(loads), "; from", log[0][:8], "to", log[-1][:8])
            log = (folder.parent / "control" / "log.txt").read_text().splitlines()
            used = [float(match.group(1)) for line in log if (match := re.search(r"other processes used ([\d.]+) processors", line))]
            print(folder.parent.name, "control: other processes", min(used), "to", max(used), "in", len(used), "runs; from", log[0][:8], "to", log[-1][:8])


Single(sys.argv[1:]).print()
