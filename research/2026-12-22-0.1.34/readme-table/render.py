import json
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

from rt import Paths


class Report:
    RELEASE = "ausgelassen: gehört zu Schritt 11 des Releases (Installation, Bau, Paket, Stable, erster Start mit leerem Cache), laut Auftrag nicht hier"
    README_SAYS = "ausgelassen: das README sagt selbst, dass diese Zeile nicht auf der Linux-Testmaschine läuft"
    HEAVY = "ausgelassen: Testlauf des Release-Verfahrens (cargo test, testctl full, measure.py); der koordinierende Thread lässt die Suite im Worktree wt34 gerade selbst laufen, ein Doppellauf hätte nur die Last verdoppelt und die Messungen verfälscht"
    @classmethod
    def skipped(cls, number):
        if number in (3, 4):
            return "ausgelassen: liegt vor dem Auftragsumfang (ab der Zeile hello.rs) und braucht den Release-Bau aus target/release; gehört zu Schritt 11 des Releases"
        if number <= 8:
            return cls.RELEASE
        if number in (45, 46, 58, 59):
            return cls.README_SAYS
        if number >= 60:
            return cls.HEAVY
        return "ausgelassen: nicht ausgeführt"

    def rows(self):
        lines = (Paths.TREE / "README.md").read_text().splitlines()
        start = lines.index("## What was actually run")
        table = []
        for line in lines[start:]:
            if line.startswith("| ") and not line.startswith("| Command") and not line.startswith("| ---"):
                cells = [cell.strip() for cell in line.strip("|").split(" | ")]
                table.append((cells[0], " | ".join(cells[1:])))
            elif table and not line.startswith("|"):
                break
        return table

    def results(self):
        found = {}
        for line in Paths.RESULTS.read_text().splitlines():
            entry = json.loads(line)
            found[entry["row"]] = entry
        return found

    def write(self):
        table = self.rows()
        found = self.results()
        counts = {"gleich": 0, "abweichend": 0, "ausgelassen": 0}
        out = [
            "P17: Tabelle \"What was actually run\" des README, ausgeführt gegen den Kandidaten 0.1.34 (Commit b995b12c, meldet 0.1.33)",
            f"Programm: {Paths.hide(Paths.BINARY)}, Stand: {Paths.hide(Paths.TREE)}",
            "Maschine: towerserver, Linux x86_64; Ports 22560 bis 22564; RUSTERPRET_CACHE=<tmp>/p17/cache für alle Server außer Zeile 30; jedes Beispiel in einer eigenen Kopie unter <tmp>/p17/work",
            "Skripte: <tmp>/p17/rt.py (Server, HTTP, MCP), pages.py, files.py, crates.py, api.py, mcp.py, client.mjs, playground.py, timing.py, render.py; Logs: <tmp>/p17/logs",
            "",
        ]
        for number, (command, expected) in enumerate(table, start=1):
            entry = found.get(number)
            if entry:
                verdict = entry["verdict"]
                body = [f"  ausgeführt: {entry['command']}", f"  ergebnis:   {entry['result']}"]
                if entry["note"]:
                    body.append(f"  anmerkung:  {entry['note']}")
            else:
                verdict = self.skipped(number)
                body = []
            counts[verdict.split(":")[0].split()[0]] += 1
            out.append(f"Zeile {number}: {command}")
            out.append(f"  README:     {expected}")
            out.extend(body)
            out.append(f"  urteil:     {verdict}")
            out.append("")
        out.insert(4, f"Summe: {len(table)} Zeilen, gleich {counts['gleich']}, abweichend {counts['abweichend']}, ausgelassen {counts['ausgelassen']}")
        target = Paths.TMP / "readme-table.txt"
        target.write_text("\n".join(out) + "\n")
        print(target, counts)


if __name__ == "__main__":
    Report().write()
