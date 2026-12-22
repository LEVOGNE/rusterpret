from collections import Counter, defaultdict
from pathlib import Path
import json
import os
import re
import subprocess as sp
import tarfile

root = Path.cwd()
out = root / "out"
export = root / "export"
logs = root / "logs"
commit = "dda578ce02f08645c424c8cf94e44d4d5d72e13d"
start = int(os.environ["AZ5_PORT_FIRST"])
end = int(os.environ["AZ5_PORT_LAST"])

def tagged(*args):
    return sp.check_output(["git", "-C", root / "tag", *args], text=True).strip()

def read_json(path):
    return json.loads(path.read_text())

assert tagged("rev-parse", "HEAD") == tagged("rev-parse", "refs/tags/v0.1.32^{commit}") == commit
assert read_json(logs / "vcs.json")["git"]["sha1"] == commit
assert not tagged("status", "--porcelain")
assert "rusterpret 0.1.32" in (logs / "provenance").read_text().splitlines()
rows = [line.split("\t") for line in (out / "suite.tsv").read_text().splitlines()]
inventoried = {(kind, name) for kind in ("rusterpret", "acceptance") for name in
               re.findall(r"^(.+): test$", (out / f"{kind}.list").read_text(), re.M)}
assert len(rows) == len(inventoried) == 432
assert {(kind, name) for kind, name, verdict in rows} == inventoried
counts = Counter(verdict for kind, name, verdict in rows)
doc = next(verdict for _, name, verdict in rows if name == "documents_and_installer_stay_in_step")

skip_lines = []
kinds = defaultdict(set)
for path in sorted((out / "skips").glob("*.tsv")):
    for line in path.read_text().splitlines():
        name, kind, reason = line.split("\t", 2)
        assert name == path.stem
        kinds[kind].add(name)
        skip_lines.append((name, kind, reason))
(export / "skipzeilen.tsv").write_text("".join("\t".join(line) + "\n" for line in skip_lines))
with (export / "namen-je-art.tsv").open("w") as stream:
    for kind, names in sorted(kinds.items()):
        print(kind, len(names), ", ".join(sorted(names)), sep="\t", file=stream)

bindings = Counter()
for line in (logs / "binds.log").read_text().splitlines():
    pid, asked, actual, status = map(int, re.fullmatch(r"(\d+) requested=(\d+) actual=(\d+) result=(\d+)", line).groups())
    assert asked == 0 or start <= asked <= end
    if status == 0:
        assert start <= actual <= end
        assert asked in (0, actual)
        bindings[pid, actual] += 1
listeners = Counter()
for line in (root / "data/listener.log").read_text().splitlines():
    pid, asked, address = line.split()
    host, port = address.split(":")
    port = int(port)
    assert host == "127.0.0.1" and start <= port <= end
    listeners[int(pid), port] += 1
assert all(bindings[pair] >= count for pair, count in listeners.items())

for port in range(start, end + 1):
    check = sp.run(["lsof", "-nP", f"-iTCP:{port}", "-sTCP:LISTEN"], text=True, capture_output=True)
    assert check.returncode == 1 and not check.stdout and not check.stderr, (port, check.stdout, check.stderr)
active = sp.check_output(["ps", "-axo", "pid=,command="], text=True)
assert not any(f"{root}/" in line and any(name in line for name in
    ("/bin/rusterpret ", "/debug/rusterpret ", "/bin/candidate ", "/debug/build/rusterpret/")) for line in active.splitlines())

same = read_json(out / "same.json")
mixed = read_json(out / "mixed.json")
assert (same["prepares"], same["waits"], len(same["inventory"])) == (1, 1, 1)
assert (mixed["prepares"], mixed["waits"], len(mixed["inventory"])) == (2, 0, 2)
for probe in (same, mixed):
    assert [(item["status"], item["body"]) for item in probe["replies"]] == [(200, "42")] * 2
assert (same["edit"]["status"], same["edit"]["body"]) == (200, "43")
plain, api = [read_json(out / f"held-{mode}.json") for mode in ("plain", "api")]
for held in (plain, api):
    assert held["pid"] != held["lock_pid"]
    assert held["tcp"] < 2 and 3 <= held["start_notice"] < 6
    assert held["http"]["status"] == 503 and 3 <= held["http"]["elapsed"] < 6
    assert (held["final"]["status"], held["final"]["body"]) == (200, "42")
assert (api["api"]["status"], api["api"]["body"]["status"], api["api"]["body"]["error"]["kind"]) == (200,503,"compiler")
assert plain["prepared_by"] == api["prepared_by"] == "auxiliary"
assert plain["http"]["body"] != api["http"]["body"] and api["http"]["body"] == api["api"]["body"]["body"]

result = dict(commit=commit, package="rusterpret@0.1.32", tests=len(rows), verdicts=counts,
              bind_successes=sum(bindings.values()), doc=doc, pair=[same["prepares"], same["waits"]],
              held_http_seconds=[plain["http"]["elapsed"],api["http"]["elapsed"]],
              held_api_seconds=api["api"]["elapsed"], skipped_lines=len(skip_lines), open_listeners=0)
(export / "abschluss.json").write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n")
table = "\n".join(f"- {verdict} · {counts[verdict]}" for verdict in (
    "bestanden", "teilweise ausgelassen", "ganz ausgelassen", "ignoriert", "fehlgeschlagen"))
failed = [name for _, name, verdict in rows if verdict == "fehlgeschlagen"]
report = f"""# Rusterpret v0.1.32 auf macOS arm64

Tag-Commit und git.sha1 des Pakets stimmen überein: `{commit}`. Installiert mit `cargo install rusterpret@0.1.32 --locked` in ein frisches Cargo-Home mit separatem Installationspräfix. Die CLI meldete `rusterpret 0.1.32`. Die Tests liefen auf macOS 27.3 mit Rust nightly-2026-11-14 und natürlichem Ziel aarch64-apple-darwin.

Der Produktcode unter src stimmt mit Kandidat d2a08c3c überein.

Zwei Prozesse am selben frischen Cache im gleichen Modus. Über beide Logs zusammen eine Vorbereitung und eine Wartezeile. Beide Prozesse lieferten HTTP 200 mit `42`. Nach Änderung lieferte der erste im selben Prozess HTTP 200 mit `43`. Im separaten Mischlauf mit und ohne API entstanden zwei Bibliotheksordner, davon einer mit Suffix `-placed`. Beide Prozesse antworteten 200, jeder bereitete seine Variante vor.

### Von einem eigenen Fremdprozess gehaltene Sperre

| Modus | TCP erreichbar ab Start | Startmeldung ab Start | HTTP-Anfrage nach Startmeldung |
|---|---:|---:|---:|
| Ohne API | {plain["tcp"]:.3f} s | {plain["start_notice"]:.3f} s | 503 nach {plain["http"]["elapsed"]:.3f} s |
| Mit API | {api["tcp"]:.3f} s | {api["start_notice"]:.3f} s | 503 nach {api["http"]["elapsed"]:.3f} s |

Der zusätzliche API-Aufruf `run` lieferte nach {api["api"]["elapsed"]:.3f} s außen HTTP 200 und im JSON Seitenstatus 503, Fehlerklasse compiler. Mit API enthielten Body und Fehlertext die allgemeine Meldung zur fehlgeschlagenen Vorbereitung. Die Wartefrist der gehaltenen Sperre stand im Betreiberlog. Ohne API war der konkrete Grund auch in der Antwort sichtbar. Das Betreiberlog enthielt unter der gehaltenen Sperre keine Vorbereitungsmeldung. Der erste Sperrlauf brach bei einem case-sensitiven HTTP-Headervergleich im Prüfstarter ab. Der Wiederholungslauf verglich Headernamen nach HTTP-Regeln unabhängig von Groß- und Kleinschreibung. Das Erstprotokoll liegt bei.

Nach der Freigabe wurde der jeweilige Originalprozess erneut angefragt. Beide kalten Vorbereitungen überschritten das kurze Limit. Je ein Hilfsserver mit längerem Limit füllte den Cache. Beide ursprünglichen Server lieferten danach ohne Neustart HTTP 200 mit `42`.

## Suite

{len(rows)} Originaltests aus `cargo test --locked --no-run`, mit `--list` und `--ignored --list` inventarisiert. Jeder aktive Name wurde in einem eigenen libtest-Prozess ausgeführt. Der Dokumententest am unveränderten Checkout war {doc}. Die übrigen aktiven Tests liefen an einer Kopie desselben Tag-Commits mit Portbegrenzung und privaten Bibliothekskopien. Das archivierte Diff hält diese Änderungen fest.

`RUSTERPRET_TEST_SKIP=fifo,isolation-probe,guest-network,compiler-redirect,limit-memory,device-files,fs-links,case-folding,limit-time,process-control,native-hooks,fs-race`. Das entspricht der Kandidatenprüfung auf d2a08c3c. Dauerprüfungen liefen. Es wurden sämtliche Ergebnisse auf dem Tag neu erhoben. Native Cargo-Unterläufe wurden direkt von den Tests gestartet.

{table}
- ungeprüft · 0

Fehlschläge: {", ".join(failed) if failed else "keine"}.

Der Festport-Vortest belegte Testprozess und Serverkind. Alle {sum(bindings.values())} protokollierten Bindungen der Suite lagen auf Loopback in {start}–{end}. Für die installierten Produktproben liegen separate Listener-Belege vor. Am Ende war der Tag-Checkout sauber. Die Abschlussprüfung fand keinen Listener im Bereich und keinen Prozess dieses Laufs.
"""
(export / "Bericht.md").write_text(report)

files = [*logs.glob("*"), *(root/"raw").glob("*.txt"), *(root/"data").glob("*.log"),
         *out.glob("*.tsv"), *out.glob("*.json"), *out.glob("*.list"), *out.glob("*.ignored"),
         out/"child-toolchain", *(out/"skips").glob("*.tsv"),
         *out.glob("*.listener"), *root.glob("*.py"), root/"ports.c",
         root/"pages/index.rs", *export.glob("*")]
stage = root / "archiv"
for source in files:
    assert source.is_file()
    target = stage / source.relative_to(root)
    target.parent.mkdir(parents=True, exist_ok=True)
    content = source.read_text(errors="replace").replace(str(root), "<lauf>").replace(os.environ["HOME"], "<home>")
    content = re.sub(r"(?im)(Authorization: Bearer <fixture-token> r"\1<fixture-token>", content)
    target.write_text(content)
archive = root / "rusterpret-v0.1.32-macos-abnahme.tar.gz"
with tarfile.open(archive, "w:gz") as packed:
    for path in sorted(stage.rglob("*")):
        if path.is_file():
            packed.add(path, arcname=path.relative_to(stage))
with tarfile.open(archive) as packed:
    assert all(member.isfile() and ".." not in Path(member.name).parts
               and not Path(member.name).is_absolute() for member in packed.getmembers())
    assert json.load(packed.extractfile("export/abschluss.json")) == result
print(report)
