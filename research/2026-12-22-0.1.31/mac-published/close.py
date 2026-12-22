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
commit = "38e089f7c64a7e3c60c04dcd756bd1e75f7a4c6b"
start = int(os.environ["AZ5_PORT_FIRST"])
end = int(os.environ["AZ5_PORT_LAST"])

def tagged(*args):
    return sp.check_output(["git", "-C", root / "tag", *args], text=True).strip()

def read_json(path):
    return json.loads(path.read_text())

assert tagged("rev-parse", "HEAD") == tagged("rev-parse", "refs/tags/v0.1.31^{commit}") == commit
assert read_json(logs / "vcs.json")["git"]["sha1"] == commit
assert not tagged("status", "--porcelain")
assert "rusterpret 0.1.31" in (logs / "provenance").read_text().splitlines()
rows = [line.split("\t") for line in (out / "suite.tsv").read_text().splitlines()]
inventoried = {(kind, name) for kind in ("rusterpret", "acceptance") for name in
               re.findall(r"^(.+): test$", (out / f"{kind}.list").read_text(), re.M)}
assert len(rows) == len(inventoried) == 428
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

smoke = read_json(out / "smoke.json")
assert all((smoke[phase]["status"], smoke[phase]["body"]) == (200, body)
           for phase, body in (("first", "41"), ("second", "42")))
assert (read_json(out / "warm.json")["status"], read_json(out / "warm.json")["body"]) == (200, "1")
for label, folder in (("cache", "libcache"), ("cargo-home", "cargo-home")):
    probe = read_json(out / f"diagnostic-{label}.json")
    assert probe["status"] == 200 and probe["body"]["status"] == 500
    assert f"error: {label} fixture [{root / folder}]" in probe["body"]["body"].splitlines()
    assert f"{label} fixture [<{label}>]" not in probe["body"]["body"]
probe = read_json(out / "describe.json")
assert probe["status"] == 200
units = probe["body"]["dependencies"]
page_args = units["page"]
assert any(arg.startswith("strsim=<cache>/") for arg in page_args)
assert any(arg.startswith("dependency=<cache>/") for arg in page_args)
all_args = page_args + [arg for library in units["libraries"] for arg in library["arguments"]]
assert all(str(root / folder) not in arg for folder in ("libcache", "cargo-home") for arg in all_args)

result = dict(commit=commit, package="rusterpret@0.1.31", tests=len(rows), verdicts=counts,
              bind_successes=sum(bindings.values()), doc=doc, compile_error_literals=2,
              describe_with_crate="strsim", skipped_lines=len(skip_lines), open_listeners=0)
(export / "abschluss.json").write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n")
table = "\n".join(f"- {verdict} · {counts[verdict]}" for verdict in (
    "bestanden", "teilweise ausgelassen", "ganz ausgelassen", "ignoriert", "fehlgeschlagen"))
failed = [name for _, name, verdict in rows if verdict == "fehlgeschlagen"]
report = f"""# Rusterpret v0.1.31 auf macOS arm64

Tag-Commit und git.sha1 des Pakets stimmen überein: `{commit}`. Installiert mit `cargo install rusterpret@0.1.31 --locked` in ein frisches Cargo-Home mit separatem Installationspräfix. Die CLI meldete `rusterpret 0.1.31`. Die Tests liefen auf macOS 27.3 mit Rust nightly-2026-11-14 und natürlichem Ziel aarch64-apple-darwin.

Der Produktcode unter src stimmt mit Kandidat bdb15625 überein. Das installierte Binary lieferte HTTP 200 mit `41`, nach der Änderung im selben Prozess HTTP 200 mit `42`.

Das API-Projekt verwendete die Registry-Crate strsim 0.11.1. Die Seite lieferte HTTP 200 mit `1`. Zwei `compile_error!`-Meldungen enthielten die zuvor eigens gesetzten absoluten Pfade von RUSTERPRET_CACHE und CARGO_HOME. Der API-Aufruf lieferte HTTP 200 mit Seitenstatus 500. In der jeweiligen Fehlermeldung stand der vorgegebene Text exakt auf der error-Zeile. Die exportierten Protokolle markieren das gemeinsame temporäre Präfix als <lauf>. Der Vergleich lief auf dem ursprünglichen Text.

`describe` lieferte die tatsächlichen Compilerargumente für die Seite. Sowohl `strsim=<cache>/…` als auch `dependency=<cache>/…` waren enthalten. In den Compilerargumenten stand keiner der beiden absoluten Prüfpfade.

## Suite

{len(rows)} Originaltests aus `cargo test --locked --no-run`, mit `--list` und `--ignored --list` inventarisiert. Jeder aktive Name wurde in einem eigenen libtest-Prozess ausgeführt. Der Dokumententest am unveränderten Checkout war {doc}. Die übrigen aktiven Tests liefen an einer Kopie desselben Tag-Commits mit Portbegrenzung und privaten Bibliothekskopien. Das archivierte Diff hält zusätzliche frühe Rücksprünge in zwei gemischten Tests fest. Der Tag hat den `isolation-probe`-Schalter für den separaten Test der Pfadmeldung bereits selbst. Die Prüfkopie enthält dort einen identischen vorangestellten Rücksprung.

`RUSTERPRET_TEST_SKIP=fifo,isolation-probe,guest-network,compiler-redirect,limit-memory,duration,device-files,fs-links,case-folding,limit-time,process-control,native-hooks,fs-race`. Das entspricht der Kandidatenprüfung auf bdb15625. Es wurden sämtliche Ergebnisse auf dem Tag neu erhoben. Native Cargo-Unterläufe wurden direkt von den Tests gestartet.

{table}
- ungeprüft · 0

Fehlschläge: {", ".join(failed) if failed else "keine"}.

Der Festport-Vortest belegte Testprozess und Serverkind. Alle {sum(bindings.values())} protokollierten Bindungen der Suite lagen auf Loopback in {start}–{end}. Für die installierten Produktproben liegen separate Listener-Belege vor. Am Ende war der Tag-Checkout sauber. Die Abschlussprüfung fand keinen Listener im Bereich und keinen Prozess dieses Laufs.
"""
(export / "Bericht.md").write_text(report)

files = [*logs.glob("*"), *(root/"raw").glob("*.txt"), *(root/"data").glob("*.log"),
         *out.glob("*.tsv"), *out.glob("*.json"), *out.glob("*.list"), *out.glob("*.ignored"),
         out/"child-toolchain", *(out/"skips").glob("*.tsv"),
         *out.glob("listener-*.txt"), *root.glob("*.py"), root/"ports.c",
         *(path for path in (root/"api-site").glob("*") if path.suffix in (".rs", ".toml", ".lock")),
         root/"pages/index.rs", *export.glob("*")]
stage = root / "archiv"
for source in files:
    assert source.is_file()
    target = stage / source.relative_to(root)
    target.parent.mkdir(parents=True, exist_ok=True)
    content = source.read_text(errors="replace").replace(str(root), "<lauf>").replace(os.environ["HOME"], "<home>")
    content = re.sub(r"(?im)(Authorization: Bearer <fixture-token> r"\1<fixture-token>", content)
    target.write_text(content)
archive = root / "rusterpret-v0.1.31-macos-abnahme.tar.gz"
with tarfile.open(archive, "w:gz") as packed:
    for path in sorted(stage.rglob("*")):
        if path.is_file():
            packed.add(path, arcname=path.relative_to(stage))
with tarfile.open(archive) as packed:
    assert all(member.isfile() and ".." not in Path(member.name).parts
               and not Path(member.name).is_absolute() for member in packed.getmembers())
    assert json.load(packed.extractfile("export/abschluss.json")) == result
print(report)
