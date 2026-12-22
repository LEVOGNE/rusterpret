import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

from rt import Paths, Server


class Timing:
    def measure(self, rounds):
        values = []
        for number in range(rounds):
            folder = Paths.fresh(f"first-crate-time-{number}", Paths.TREE / "research/2026-12-04-first-crate/project")
            server = Server(f"first-crate-time-{number}", ["serve", "--port", "22560"], folder).start()
            found = re.search(r"in (\d+) ms \(ready", server.text())
            server.stop()
            values.append((int(found.group(1)) if found else None, server.load_at_start))
        print(values)


if __name__ == "__main__":
    Timing().measure(int(sys.argv[1]))
