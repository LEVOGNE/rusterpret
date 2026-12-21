import re
import statistics
import sys


class Phases:
    ORDER = ("config", "parsed", "expanded", "resolved", "analysed", "conflicts", "lowered", "left")

    @classmethod
    def main(cls):
        runs, current = [], {}
        for line in open(sys.argv[1]).read().splitlines():
            mark = re.match(r"LAB (\w+) (\d+)", line)
            if mark:
                current[mark.group(1)] = int(mark.group(2))
            done = re.match(r"prepared (\S+) version \d+ in (\d+) ms", line)
            if done and current:
                runs.append((done.group(1), current))
                current = {}
        for page in ("small.rs", "large.rs"):
            kept = [marks for name, marks in runs if name == page and all(step in marks for step in cls.ORDER)][5:]
            total = statistics.median(marks["left"] for marks in kept)
            print(f"{page}: {len(kept)} preparations, median inside the compiler {total:.0f} µs")
            before = None
            for step in cls.ORDER:
                spans = sorted(marks[step] - (marks[before] if before else 0) for marks in kept)
                print(f"  {(before or 'start') + ' -> ' + step:24s} median {statistics.median(spans):7.0f} µs  p95 {spans[int(len(spans) * 0.95) - 1]:7.0f}  {100 * statistics.median(spans) / total:5.1f} %")
                before = step


Phases.main()
