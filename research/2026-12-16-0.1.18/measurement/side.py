import argparse
import sys
from pathlib import Path

sys.dont_write_bytecode = True
tree, results, port, rounds, phase = Path(sys.argv[1]), Path(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), sys.argv[5]
sys.path.insert(0, str(tree))
import measure

measure.Measurement.LOAD = 2.0


class Side:
    def __init__(self, label, binary):
        given = argparse.Namespace(
            results=str(results / label), older=binary, port=port, runs=rounds, pages=24, blocks=25, older_blocks=5,
            published="", rustup="present", starts=measure.Measurement.STARTS, calls=measure.Measurement.CALLS,
            changes=measure.Measurement.CHANGES, load=measure.Measurement.LOAD,
        )
        self.measurement = measure.Measurement(given)
        self.measurement.NEWER = Path(binary).resolve()
        measure.Port.free(port)
        with measure.Server(self.measurement.NEWER, measure.Measurement.EXAMPLE, port, measure.Measurement.CACHE) as server:
            self.measurement.note(f"{label}: {self.measurement.NEWER} is version {server.version}, started in {server.taken:.2f} s")

    def run(self, round):
        measure.Port.free(port)
        {"interface": self.measurement.interfaced, "crates": self.measurement.crated}[phase](f"{phase}-{round}")


class Sides:
    def __init__(self, given):
        self.sides = [Side(*pair.split("=", 1)) for pair in given]

    def main(self):
        for round in range(1, rounds + 1):
            for side in self.sides:
                side.run(round)


Sides(sys.argv[6:]).main()
