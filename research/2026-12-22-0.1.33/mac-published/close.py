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
commit = "1fd1771c3aa69c785805451f9b65f53a8129168b"
start = int(os.environ["AZ5_PORT_FIRST"])
end = int(os.environ["AZ5_PORT_LAST"])

def tagged(*args):
    return sp.check_output(["git", "-C", root / "tag", *args], text=True).strip()

def read_json(path):
    return json.loads(path.read_text())

assert tagged("rev-parse", "HEAD") == tagged("rev-parse", "refs/tags/v0.1.33^{commit}") == commit
assert read_json(logs / "vcs.json")["git"]["sha1"] == commit
assert not tagged("status", "--porcelain")
assert "rusterpret 0.1.33" in (logs / "provenance").read_text().splitlines()
rows = [line.split("\t") for line in (out / "suite.tsv").read_text().splitlines()]
inventoried = {(kind, name) for kind in ("rusterpret", "acceptance") for name in
               re.findall(r"^(.+): test$", (out / f"{kind}.list").read_text(), re.M)}
assert len(rows) == len(inventoried) == 433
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

probe = read_json(out / "product.json")
expected = {
    "/src/lib": ("through", "tag_check"),
    "/src/main": ("tag-check", "tag_check"),
    "/src/bin/x": ("x", "x"),
}
assert len(probe["cases"]) == len(expected)
names = {}
for row in probe["cases"]:
    target, name = expected[row["page"]]
    assert row["target"] == target
    assert row["native"]["command"][-2:] == ["--bin", target]
    assert row["native"]["status"] == 0 and row["native"]["stdout"] == name + "\n"
    assert row["http"] == {"status": 200, "body": name}
    names[row["page"]] = name
assert probe["edit"]["http"] == {"status": 200, "body": "tag_check:edited"}
assert probe["edit"]["native"]["status"] == 0 and probe["edit"]["native"]["stdout"] == "tag_check:edited\n"

result = dict(commit=commit, package="rusterpret@0.1.33", tests=len(rows), verdicts=counts,
              bind_successes=sum(bindings.values()), doc=doc, native_module_paths=names,
              edited_page=probe["edit"]["http"]["body"], skipped_lines=len(skip_lines), open_listeners=0)
(export / "abschluss.json").write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n")
table = "\n".join(f"- {verdict} · {counts[verdict]}" for verdict in (
    "bestanden", "teilweise ausgelassen", "ganz ausgelassen", "ignoriert", "fehlgeschlagen"))
failed = [name for _, name, verdict in rows if verdict == "fehlgeschlagen"]
report = f"""# Rusterpret v0.1.33 auf macOS arm64

Tag-Commit und git.sha1 des Pakets stimmen überein: `{commit}`. Installiert mit `cargo install rusterpret@0.1.33 --locked` in ein frisches Cargo-Home mit separatem Installationspräfix. Die CLI meldete `rusterpret 0.1.33`. Die Tests liefen auf macOS 27.3 mit Rust nightly-2026-11-14 und natürlichem Ziel aarch64-apple-darwin.

Der Produktcode unter src stimmt mit Kandidat 8c51c100 überein.

Im Paket `tag-check` lieferte das installierte Binary für alle drei angefragten Seiten HTTP 200. Der Body stimmte jeweils mit der Ausgabe von `module_path!()` unter `cargo run --locked --offline --bin …` überein.

| Quelldatei | Cargo-Binary | Antwort |
|---|---|---|
| `src/lib.rs` | `through` ruft die Bibliothek auf | `tag_check` |
| `src/main.rs` | `tag-check` | `tag_check` |
| `src/bin/x.rs` | `x` | `x` |

Nach Änderung von `src/main.rs` lieferte derselbe Serverprozess HTTP 200 mit `tag_check:edited`. Die neue native Ausgabe war bytegleich bis auf den von `println!` angehängten Zeilenumbruch. Das erste Prüfskript überschrieb den Modulnamen des HTTP-Clients durch eine Antwortvariable. Nach Umbenennung der Variable lief die vollständige Probe erneut. Beide Protokolle liegen bei.

## Suite

{len(rows)} Originaltests aus `cargo test --locked --no-run`, mit `--list` und `--ignored --list` inventarisiert. Jeder aktive Name wurde in einem eigenen libtest-Prozess ausgeführt. Der Dokumententest am unveränderten Checkout war {doc}. Die übrigen aktiven Tests liefen an einer Kopie desselben Tag-Commits mit Portbegrenzung und privaten Bibliothekskopien. Das archivierte Diff hält diese Änderungen fest.

`RUSTERPRET_TEST_SKIP=fifo,isolation-probe,guest-network,compiler-redirect,limit-memory,device-files,fs-links,case-folding,limit-time,process-control,native-hooks,fs-race`. Das entspricht der Kandidatenprüfung auf 8c51c100. Dauerprüfungen liefen. Es wurden sämtliche Ergebnisse auf dem Tag neu erhoben. Native Cargo-Unterläufe wurden direkt von den Tests gestartet.

{table}
- ungeprüft · 0

Fehlschläge: {", ".join(failed) if failed else "keine"}.

Der Festport-Vortest belegte Testprozess und Serverkind. Alle {sum(bindings.values())} protokollierten Bindungen der Suite lagen auf Loopback in {start}–{end}. Für die Probe am installierten Binary liegt ein eigener Listener-Beleg vor. Am Ende war der Tag-Checkout sauber. Die Abschlussprüfung fand keinen Listener im Bereich und keinen Prozess dieses Laufs.
"""
(export / "Bericht.md").write_text(report)

files = [*logs.glob("*"), *(root/"raw").glob("*.txt"), *(root/"data").glob("*.log"),
         *out.glob("*.tsv"), *out.glob("*.json"), *out.glob("*.list"), *out.glob("*.ignored"),
         out/"child-toolchain", *(out/"skips").glob("*.tsv"),
         *out.glob("*.listener"), out/"main-before.rs", *root.glob("*.py"), root/"ports.c",
         *(path for path in (root/"project").rglob("*") if path.suffix in (".rs", ".toml", ".lock")),
         *export.glob("*")]
stage = root / "archiv"
for source in files:
    assert source.is_file()
    target = stage / source.relative_to(root)
    target.parent.mkdir(parents=True, exist_ok=True)
    content = source.read_text(errors="replace").replace(str(root), "<lauf>").replace(os.environ["HOME"], "<home>")
    content = re.sub(r"(?im)(Authorization: Bearer <fixture-token> r"\1<fixture-token>", content)
    target.write_text(content)
archive = root / "rusterpret-v0.1.33-macos-abnahme.tar.gz"
with tarfile.open(archive, "w:gz") as packed:
    for path in sorted(stage.rglob("*")):
        if path.is_file():
            packed.add(path, arcname=path.relative_to(stage))
with tarfile.open(archive) as packed:
    assert all(member.isfile() and ".." not in Path(member.name).parts
               and not Path(member.name).is_absolute() for member in packed.getmembers())
    assert json.load(packed.extractfile("export/abschluss.json")) == result
print(report)
