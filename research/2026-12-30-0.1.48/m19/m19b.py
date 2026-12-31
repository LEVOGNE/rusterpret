import importlib.util
import itertools
import json
import os
import random
import statistics
import sys
import time
from pathlib import Path


class Crossed:
    def __init__(self, module, work, first, second, rounds, seed, out):
        self.module = module
        self.work = Path(work)
        self.rounds, self.order, self.out = rounds, random.Random(seed), Path(out)
        self.arms = [self.arm(first, second, choice) for choice in itertools.product((0, 1), repeat=3)]

    def arm(self, first, second, choice):
        names = (first, second)
        arm = object.__new__(self.module.Arm)
        arm.work = self.work
        arm.name = "".join(names[pick][0] for pick in choice)
        folders = [arm.folder(kind, names[pick], self.module.Arm.SHORT) for kind, pick in zip("psc", choice)]
        arm.binary = folders[0] / "rusterpret"
        arm.page = folders[1] / "page.rs"
        arm.text = arm.page.read_text().rstrip("\n") + "\n"
        arm.cache = folders[2]
        arm.rounds = []
        return arm

    def run(self):
        print(f"{time.strftime('%H:%M:%S')} load {os.getloadavg()[0]:.2f}, {self.rounds} rounds in a drawn order; an arm is named by whose program, page folder and cache folder it uses", flush=True)
        for arm in self.arms:
            arm.round(-1)
            arm.rounds = []
        with self.out.open("w") as out:
            for _ in range(self.rounds):
                arms = list(self.arms)
                self.order.shuffle(arms)
                for position, arm in enumerate(arms):
                    arm.round(position)
                    out.write(json.dumps(arm.rounds[-1]) + "\n")
                    out.flush()
                print(f"{time.strftime('%H:%M:%S')} round, " + " ".join(f"{arm.name}={statistics.median(arm.rounds[-1]['ms']):.2f}" for arm in sorted(arms, key=lambda arm: arm.name)) + f", load {os.getloadavg()[0]:.2f}", flush=True)
        for arm in self.arms:
            medians = [statistics.median(entry["ms"]) for entry in arm.rounds]
            print(f"{arm.name}\t{min(medians):.3f} to {max(medians):.3f} ms, median of the medians of the rounds {statistics.median(medians):.3f} ms (less is better)")
        for index, kind in enumerate(("program", "page folder", "cache folder")):
            sides = [[statistics.median(statistics.median(entry["ms"]) for entry in arm.rounds) for arm in self.arms if arm.name[index] == letter] for letter in (self.arms[0].name[0], self.arms[-1].name[0])]
            print(f"{kind}: the four arms of the first {statistics.mean(sides[0]):.3f} ms, of the second {statistics.mean(sides[1]):.3f} ms (mean of four medians)")
        print(f"{time.strftime('%H:%M:%S')} load {os.getloadavg()[0]:.2f} at the end", flush=True)


class Loaded:
    @staticmethod
    def module(path):
        source = Path(path).read_text().rsplit("\n\n\nVaried(", 1)[0]
        spec = importlib.util.spec_from_loader("m19", loader=None)
        module = importlib.util.module_from_spec(spec)
        exec(compile(source, path, "exec"), module.__dict__)
        return module


Crossed(Loaded.module(sys.argv[1]), sys.argv[2], sys.argv[3], sys.argv[4], int(sys.argv[5]), int(sys.argv[6]), sys.argv[7]).run()
