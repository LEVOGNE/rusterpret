import json
from pathlib import Path

directory = Path(__file__).parent
rows = [json.loads(line) for line in (directory / "runs.jsonl").read_text().splitlines()]
summary = json.loads((directory / "summary.json").read_text())
ports = json.loads((directory / "ports.json").read_text())

def f(number, digits=3):
    return f"{number:.{digits}f}".replace(".", ",")

def span(values):
    return "–".join(f(number) for number in values)

lines = ["""# Rusterpret v0.1.44 / v0.1.45 – macOS-Kaltstart

Mac17,6 mit Apple M5 Max, 64 GiB RAM und macOS 27.3 (26C62), SDK 27.3.
Die beiden offiziellen annotierten Tags wurden über ihre vollständigen Tag-Referenzen
in ein eigenes flaches Repository geholt. Tag-Objekte und aufgelöste Commit-IDs stehen
in `tags.txt` (je Version zuerst Objekt, dann Commit). `source.txt` dokumentiert die
sauberen Checkouts. Installation je Version mit `cargo install --locked --path . --root …`
und eigenen Ordnern für Build und Installation. Alle Builds endeten vor der Messung.
Versionsausgaben und SHA-256 stehen in `binaries.txt`, Compiler und Cargo in
`environment.txt`. Die geprüften RPATHs stehen in `rpaths.tsv`.

Die Hauptreihe verwendet die gemeinsame bestehende Rustup-Toolchain.
Für die Zusatzreihe wurde dieselbe Toolchain lokal kopiert und mit den kopierten
Compiler- und Cargo-Binaries neu installiert. Die ausgeführten Compiler- und
Cargo-Dateien der beiden Toolchain-Standorte wurden byteweise verglichen.
Beide Versionen teilen sich je Reihe Toolchain-Pfad, Prüf-Home, Cargo-Home,
Arbeitsverzeichnis und Umgebung. Die lokal kopierte Toolchain hat ihren eigenen
Toolchain-Pfad, die Zusatzreihe ihr eigenes Prüf-Home. Toolchain- und Home-Aliase
stehen pro Start in `runs.jsonl`. Die Umgebung setzt Cargo offline und verwendet
den nativen Host. Beide Reihen verwenden bytegleich die Seite der v0.1.45-Abnahme
(`pub fn run() -> i32 { 6 * 7 }`).

Jeder Start erhält ein neu angelegtes leeres `RUSTERPRET_CACHE`. Systemcaches
bleiben im bestehenden Zustand. Zeitmessung mit monotoner Uhr unmittelbar vor
`Popen`. Messpunkt 1 ist das Lesen der vollständigen Adresszeile vom stdout-Pipe.
Erst danach geht das GET an dieselbe Loopback-Adresse. Messpunkt 2 endet nach
vollständig gelesenem Antwortkörper. Jeder tabellierte GET lieferte HTTP 200 und
genau zwei Bytes `42`. Die beiden Aufwärmläufe je Reihe zählen nicht zur Wertung.
Ein abgebrochener Vorlauf erreichte die Adressausgabe, blieb wegen einer vom
Python-HTTP-Client nicht unterstützten Context-Manager-Verwendung ohne GET und
liefert keinen Messwert. Das Skript wurde korrigiert und die Hauptreihe mit neuem
Prüf-Home und neuen Caches begonnen.

Vor jedem Start wurden die macOS-Lastmittel für 1/5/15 Minuten, die freie
VM-Seitenzahl multipliziert mit der Seitengröße, die CPU-Leerlaufquote aus dem zweiten
`top`-Intervall, disk0-Durchsatz aus dem Intervallwert von `iostat` sowie die
Stromquelle erfasst. Freie VM-Seiten sind freier RAM im engen Sinn.
Die Lastmittel sind systemweit. `ps` unmittelbar vor und nach jedem Start macht
konkurrierende Aktivitäten sichtbar. Als erkennbare Fremdlast wird ein
wiedererkennbarer aktiver Prozess aus den vorderen zwölf CPU-Einträgen vor dem Start
markiert, wenn er zu den beobachteten VM-, Python-, Integritätsprüfungs-, Build-
oder Browserprozessen zählt und nach dem Lauf weiter CPU-Last zeigt. Es gibt keine
CPU-Prozentschwelle. Kurze Prozesse zwischen den Stichproben und die Zuordnung von
Plattenaktivität zu einem Prozess lassen sich so nicht erfassen. Der Messlauf
änderte keine fremden Prozesse.

Die vorab vereinbarte Leseregel verwendet den Median je Version und die vollständige
Min–Max-Spanne. Bei erkennbarer Fremdlast in einem Wertungslauf lautet das Urteil
„nicht entschieden“. Ohne erkennbare Fremdlast gilt „Rückgang“ bei mehr als 5 %
Mediananstieg und getrennten Spannen. Bis 5 % gilt „kein Rückgang“. Bei einem
unentschiedenen Messpunkt nach fünf Paaren werden beide Endpunkte auf zehn Paare
erweitert. Die Wertungen der Reihen bleiben getrennt.

## Ergebnis je Messpunkt

| Reihe / Paare | Messpunkt | Median 44 (s) | Spanne 44 (s) | Median 45 (s) | Spanne 45 (s) | Änderung | Spannen überlappen | Fremdlast | Urteil |
|---|---|---:|---|---:|---|---:|---|---|---|"""]
for group, measures in summary.items():
    label = group.replace("haupt-", "Hauptreihe / ").replace("privat-", "Zusatzreihe / ")
    for key, result in measures.items():
        name = "Adresse" if key == "address_seconds" else "HTTP 200 + 42"
        yn = lambda value: "ja" if value else "nein"
        lines.append(f'| {label} | {name} | {f(result["median44"])} | {span(result["range44"])} | '
                     f'{f(result["median45"])} | {span(result["range45"])} | '
                     f'{f(result["percent"], 2)} % | {yn(result["overlap"])} | {yn(result["external_load"])} | {result["verdict"]} |')
for series, title, env in (("haupt", "Hauptreihe", "gemeinsames Rustup / gemeinsames Prüf-Home der Hauptreihe"),
                           ("privat", "Zusatzreihe", "kopierte Toolchain / gemeinsames privates Prüf-Home der Zusatzreihe")):
    subset = [row for row in rows if row["series"] == series]
    if not subset:
        continue
    lines += ["", f"## {title} – alle Starts", "",
              f"Toolchain je Tabellenzeile: `nightly-2026-11-14`, {env}.",
              "",
              "| Folge | Paar | Version | Adresse (s) | HTTP (s) | Last 1/5/15 min | CPU idle (%) | RAM frei (GiB) | disk0 (MB/s) | Strom | Erkennbare Fremdlast |",
              "|---:|---:|---|---:|---:|---|---:|---:|---:|---|---|"]
    for row in subset:
        tags = ", ".join(sorted(set(item["name"] for item in row["activity"]))) or "–"
        load = " / ".join(f(number, 2) for number in row["loadavg"])
        power = row["power"].removeprefix("Now drawing from ").strip("'")
        lines.append(f'| {row["ordinal"]} | {row["pair"] or "Anwärmen"} | {row["version"]} | '
                     f'{f(row["address_seconds"])} | {f(row["http_seconds"])} | {load} | '
                     f'{f(row["idle_pct"], 2)} | {f(row["free_bytes"] / 2**30, 2)} | '
                     f'{row["disk0_last"][-1].replace(".", ",")} | {power} | {tags} |')
lines += ["", "## Abschluss", "",
          f'Loopback-Port {ports["measured"]}. Belegte Ports im zugewiesenen Bereich '
          f'{ports["range"][0]}–{ports["range"][1]} laut Bind-Probe vor/nach der Reihe: '
          f'{ports["busy_before"]} / {ports["busy_after"]}.', ""]
(directory / "BERICHT.md").write_text("\n".join(lines))
