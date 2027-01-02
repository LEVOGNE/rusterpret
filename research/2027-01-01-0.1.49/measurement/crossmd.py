import re
import sys
from pathlib import Path


class Crossed:
    PAGES = [
        ("doubled", "7 lines"),
        ("scope", "59 lines"),
        ("abstractions", "196 lines"),
        ("module", "a module, page and module of 101 lines"),
        ("crate", "the page of a project with a crate"),
    ]

    def __init__(self, file):
        self.arms = {}
        self.seats = {}
        for line in Path(file).read_text().splitlines():
            arm = re.match(r"^(\w+)\t([vc]\d+)\t([\d.]+) to ([\d.]+), median of the rounds ([\d.]+)", line)
            if arm:
                self.arms[(arm.group(1), arm.group(2))] = arm.groups()[2:]
            seat = re.match(r"^(\w+)\tseat (\d)\t.*programs ([\d.]+)", line)
            if seat:
                self.seats[(seat.group(1), int(seat.group(2)))] = float(seat.group(3))

    def run(self):
        for page, name in self.PAGES:
            cells = ["%s (%s to %s)" % (self.arms[(page, arm)][2], *self.arms[(page, arm)][:2]) for arm in ("v048", "c048", "v049", "c049")]
            print(f"| {name} | " + " | ".join(cells) + " |")
        print()
        for page, name in self.PAGES:
            value = lambda arm: float(self.arms[(page, arm)][2])
            pairs = (("v048", "c048"), ("v049", "c049"), ("v048", "v049"), ("c048", "c049"), ("v048", "c049"), ("c048", "v049"))
            print(f"| {name} | " + " | ".join("%+.2f" % ((value(b) / value(a) - 1) * 100) for a, b in pairs) + " |")
        print()
        for page, name in self.PAGES:
            seats = [self.seats[(page, seat)] for seat in range(4)]
            print(f"| {name} | " + " | ".join("%.3f" % seat for seat in seats) + " | %.2f |" % ((max(seats) / min(seats) - 1) * 100))


Crossed(sys.argv[1]).run()
