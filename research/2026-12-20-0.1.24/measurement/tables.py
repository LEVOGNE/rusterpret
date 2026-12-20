import re
import sys
from pathlib import Path


class Report:
    PAGES = ("doubled.rs", "waiting.rs", "vorgaenge.rs with records.rs", "abstractions.rs", "shapes.rs", "numbers.rs", "system.rs", "details.rs", "collections.rs", "math.rs", "integers.rs")
    REQUESTS = (0, 1, 2, 3, 4, 5, 9, 10, 6, 7, 8)

    def __init__(self, folder):
        self.folder = Path(folder)
        self.blocks = self.read((self.folder / "report.txt").read_text())

    @staticmethod
    def read(text):
        blocks, title, rows = [], "", []
        for line in text.splitlines() + [""]:
            if line.startswith("|"):
                cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
                if not set(cells[0]) <= set("-: "):
                    rows.append(cells)
            else:
                if rows:
                    blocks.append((title, rows))
                    rows = []
                if line.strip():
                    title = line.strip()
        return blocks

    def named(self, title, nth=0):
        found = [rows for name, rows in self.blocks if name.startswith(title)]
        return found[nth][1:]

    @staticmethod
    def spread(values, suffix=""):
        decimals = max(len(value.partition(".")[2]) for value in values)
        numbers = sorted(float(value) for value in values)
        low, high = (f"{number:.{decimals}f}" for number in (numbers[0], numbers[-1]))
        return f"{low}{suffix}" if low == high else f"{low} to {high}{suffix}"

    @staticmethod
    def rounded(values, decimals, suffix):
        return Report.spread([f"{float(value):.{decimals}f}" for value in values], suffix)

    def across(self, title, column, count=3):
        runs = [self.named(title, run) for run in range(count)]
        return [[run[row][column] for run in runs] for row in range(len(runs[0]))]

    def requests(self):
        rows = self.named("the older program against this one")
        first = [rows[index][1:6] for index in self.REQUESTS]
        forms = [rows[index][1:7] for index in (11, 12, 13)]
        return first, forms

    def pauses(self):
        rows = self.named("pause.txt")
        table = []
        for pause in ("0.0", "0.2", "0.5", "1.0"):
            cells = []
            for program in ("older", "newer"):
                row = next(row for row in rows if row[0] == program and row[1] == pause)
                cells += [row[4], f"{row[3]} to {row[5]}"]
            table.append(cells)
        return table

    def pages(self):
        rows = [rows for _, rows in self.blocks if rows[0][0] == "program" and rows[0][1] == "lines"][0][1:]
        return [next(row for row in rows if row[0] == name)[1:] for name in self.PAGES]

    def interface(self):
        unchanged = [[self.spread(values) for values in columns] for columns in zip(*(self.across("an unchanged page", column) for column in (4, 5, 6)))]
        change = self.across("the first request after a change", 4)
        save = self.across("of it the save alone", 4)
        highest = self.across("of it the save alone", 6)
        request = self.across("of it the request after the save", 4)
        changed = [[self.spread(cells) for cells in row] for row in zip(change, save, highest, request)]
        return unchanged, changed

    def playground(self):
        times = [[rows[0]] + [self.spread(values) for values in rows[1:]] for rows in zip(
            [run[0] for run in self.across("times", 3)],
            self.across("times", 4), self.across("times", 5), self.across("times", 6))]
        memory = [[samples[0], self.rounded(values, 1, " MiB")] for samples, values in zip(self.across("resident memory", 3), self.across("resident memory", 4))]
        return times, memory

    def crates(self):
        runs = [self.read((self.folder / f"crates-{run}.txt").read_text())[0][1][1:] for run in (1, 2, 3)]
        return [[runs[0][row][1]] + [self.spread([run[row][column] for run in runs]) for column in (2, 3, 4)] for row in range(len(runs[0]))]

    def install(self):
        blocks = self.read((self.folder / "install.txt").read_text())
        setup, requests, starts = (next(rows for title, rows in blocks if title.startswith(name))[1:] for name in ("one-time setup", "requests", "starts and memory"))
        size = lambda value: f"{int(value):,} bytes"
        first = [
            [f"{row[2]} s" for row in setup],
            [f"{row[3]} s" for row in setup],
            [size(row[4]) for row in setup],
            [f"{row[5]} s" for row in setup],
            [size(row[6]) for row in setup],
            [f"{row[7]} s" for row in setup],
            [f"{row[8]} s" for row in setup],
            [size(row[9]) for row in setup],
            [f"{row[10]} ms" for row in setup],
        ]
        calculator = [row for row in requests if row[1] == "/calculator"]
        records = [row for row in requests if row[1] != "/calculator"]
        both = lambda columns: [self.spread([row[column] for row in page]) for page in (calculator, records) for column in columns]
        second = [
            [calculator[0][3]] + both((4, 5)),
            [calculator[0][6]] + both((7, 8)),
            [calculator[0][9]] + both((14, 15)),
            [calculator[0][9]] + both((12, 13)),
            [calculator[0][9]] + both((10, 11)),
        ]
        milli = lambda column: self.spread([f"{float(row[column]) * 1000:.0f}" for row in starts], " ms")
        third = [
            [starts[0][1], milli(2), milli(3)],
            ["1", self.spread([row[4] for row in starts], " MiB"), ""],
            ["1", self.spread([row[5] for row in starts], " MiB"), ""],
        ]
        return first, second, third

    def memory(self):
        older, newer = self.named("pages-older.txt"), self.named("pages.txt")
        table = []
        for run, page in (("1", "1"), ("1", "24"), ("2", "24"), ("3", "24")):
            pick = lambda rows, column: next(row for row in rows if row[0] == run and row[1] == page)[column] + " MiB"
            table.append([pick(older, 4), pick(newer, 4), pick(older, 3), pick(newer, 3)])
        return table

    def tables(self):
        requests, forms = self.requests()
        unchanged, changed = self.interface()
        times, memory = self.playground()
        first, second, third = self.install()
        return [(1, requests), (1, forms), (1, self.pauses()), (1, self.pages()), (4, unchanged), (2, changed), (1, times), (1, memory), (1, self.crates()), (1, first), (1, second), (1, third), (1, self.memory())]


class Section:
    NUMBER = re.compile(r"\d[\d,.]*\d|\d")

    def __init__(self, path, older, newer):
        self.path = Path(path)
        self.text = self.path.read_text()
        self.older, self.newer = older, newer

    def cut(self, version):
        start = self.text.index(f"\n## {version}")
        end = self.text.index("\n## ", start + 1)
        return start + 1, end + 1

    def groups(self, section):
        lines = section.split("\n")
        groups, current = [], []
        for index, line in enumerate(lines):
            if line.startswith("|"):
                current.append(index)
            elif current:
                groups.append(current)
                current = []
        return lines, groups

    @classmethod
    def worded(cls, old, new):
        if not new:
            return ""
        was, now = cls.NUMBER.findall(old), cls.NUMBER.findall(new)
        if len(was) == len(now) and was:
            parts = iter(now)
            return cls.NUMBER.sub(lambda _: next(parts), old)
        word = re.search(r"\d (\S+) \d", old)
        joined = new if word is None else new.replace(" to ", f" {word.group(1)} ")
        unit_old, unit_new = cls.NUMBER.split(old)[-1], cls.NUMBER.split(new)[-1]
        if unit_new and unit_old and joined.endswith(unit_new):
            joined = joined[: -len(unit_new)] + unit_old
        return joined

    def filled(self, section, tables, language_word):
        lines, groups = self.groups(section)
        for (kept, rows), group in zip(tables, groups[1:]):
            body = group[2:]
            if len(body) != len(rows):
                raise RuntimeError(f"{self.path}: a table of {len(body)} rows for {len(rows)} measured rows")
            for index, cells in zip(body, rows):
                old = [cell.strip() for cell in lines[index].strip().strip("|").split("|")]
                if len(old) != kept + len(cells):
                    raise RuntimeError(f"{self.path}: {lines[index]} against {cells}")
                new = old[:kept] + [self.worded(before, after.replace(" to ", f" {language_word} ") if " to " not in before and language_word != "to" else after) for before, after in zip(old[kept:], cells)]
                lines[index] = "| " + " | ".join(new) + " |"
        return "\n".join(lines)


class Tables:
    WORDS = {"": "to", "de": "bis", "es": "a", "fr": "à", "tr": "ila", "ar": "إلى"}

    @classmethod
    def main(cls):
        mode, folder, version = sys.argv[1], sys.argv[2], sys.argv[3]
        tables = Report(folder).tables()
        for language, word in cls.WORDS.items():
            path = Path("BENCHMARKS.md") if not language else Path("docs") / language / "BENCHMARKS.md"
            section = Section(path, "", "")
            start, end = section.cut(version)
            old = section.text[start:end]
            new = section.filled(old, tables, word)
            if mode == "check":
                differing = [(before, after) for before, after in zip(old.split("\n"), new.split("\n")) if before != after]
                print(f"{path}: {len(differing)} lines differ")
                for before, after in differing[:6]:
                    print(f"  - {before[:230]}\n  + {after[:230]}")
            else:
                path.write_text(section.text[:start] + new + section.text[end:])


Tables.main()
