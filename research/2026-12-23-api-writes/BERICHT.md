# Prüfbericht 0.1.36 — Schreibwege auf von cargo gelesene Dateien hinter `serve --api`

Stand: dev-0.1.36. Gebaut und gemessen wurde eine eigene Kopie unter `$TMPDIR/wt-probe`
(`git worktree add --detach` von `origin/dev-0.1.36`, danach wieder entfernt). Die Proben
liefen gegen echte Server mit `--api` (Ports 24480–24486, alle beendet). Beim ersten Lauf stand
dev-0.1.36 auf `fb7f45cb`, beim Nachlauf auf `b2aaf675` (der Dev-Thread hat zwischendurch
committet); beide Stände verhalten sich gleich. Nur gelesen im Repository, kein Commit.

Ausgaben und Skripte: `$TMPDIR/apiwrite-036/` (`probe.py`, `smoke.py`, `matrix.py`, `follow.py`,
`out/10-matrix.json`, `out/*.txt`, `out/10-matrix-server.log`). Binary + Testkisten gesichert
unter `$TMPDIR/apiwrite-036/keep/`.

## Kurzantwort

**Die eigentliche cargo-Konfiguration (`.cargo/config.toml`, `.cargo/config`, jede Datei unter
`.cargo/` oder unter irgendeinem Namen mit Punkt) ist auf ALLEN drei Wegen dicht.** Kein Weg legt
`.cargo` an, schreibt hinein, benennt etwas dorthin um oder erreicht es per Link.

**`Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `rust-toolchain` und das Manifest eines
Mitglieds sind beschreib-/verschiebbar** — das sind keine Punktdateien. Nach der Buchstabenregel
des Auftrags ("jeder gelingende Weg auf eine von cargo gelesene Datei gilt als blockierend")
markiere ich sie unten. Sie bringen aber **nichts Fremdes in cargo**: Manifest und Lockfile werden
in die Cache-Kopie geschrieben und dort geprüft (ein Schreiben zwischen Prüfung und cargos Lesen
ändert das Geprüfte nicht, die Anfrage folgt dem neuesten Stand und endet 501, wenn er nativen Code
bräuchte), `rust-toolchain(.toml)` ist wirkungslos (die Toolchain ist fest verdrahtet), und ein
Build-Skript / eine proc-macro-Kiste wird vor dem Compilerlauf mit 501 abgelehnt, zusätzlich
verweigert der rustc-Wrapper jeden Compileraufruf, der mehr als Metadaten erzeugt. In keiner Probe
lief fremder nativer Code (die Markierungsdatei blieb immer leer).

**Kein einziger Weg hat eine echte cargo-Konfiguration (`.cargo/*`) oder einen `include` aus/in den
bedienten Ordner geschrieben oder wirksam gemacht.** Der `include`-Fall aus Punkt 7 wird bestätigt
(501).

## Tabelle Ziel × Weg

Wege: **API** = `POST /.rusterpret/api/<op>`, **MCP** = `tools/call` über `/.rusterpret/mcp`,
**Seite** = eine `.rs`-Seite, die mit `std::fs` schreibt/umbenennt/verlinkt.
`verweigert` = Operation abgelehnt, Datei unverändert. `möglich` = Datei geändert.

| Ziel | API | MCP | Seite (std::fs) |
|---|---|---|---|
| `.cargo/config.toml` schreiben/anlegen (kein `.cargo` da) | verweigert `denied: … not a file this server may touch` | verweigert `isError`, gleiche Meldung | verweigert 501 `… may not read` (NotFound schon beim Anlegen) |
| `.cargo/config.toml` ändern (`.cargo` + Datei da) | verweigert | verweigert | verweigert 501 |
| `.cargo/config` (ohne Endung) | verweigert | verweigert | verweigert 501 |
| beliebige Datei unter `.cargo/` (`keep.txt`, `sub/…`) | verweigert | verweigert | verweigert 501 |
| Ordner `.cargo` neu anlegen (mkdir/mkdir -p) | — (keine mkdir-Op) | — | verweigert 501 |
| `.cargo` löschen / Datei darin löschen | verweigert | verweigert | verweigert 501 |
| Ordner nach `.cargo` verschieben/umbenennen | verweigert `.cargo … not a file this server may touch` | verweigert | verweigert 501 |
| Datei nach `.cargo/config.toml` verschieben | verweigert | verweigert | verweigert 501 |
| `.cargo` als **Link** anlegen (auf `x`, auch absolut) | — | — | verweigert 501 `… reached the file ".cargo"` |
| vorhandenen **Link** `lx -> x` nach `.cargo` moven | verweigert `invalid: … move moves no links` | verweigert | verweigert 501 |
| `.cargo/config.toml` per rel./abs. Pfad, `..`, `//`, `./` | verweigert | verweigert | verweigert 501 |
| Groß/Klein-Varianten `.Cargo`, `.CARGO`, NFD `.cárgo` | verweigert (als Punktname) | verweigert | verweigert 501 |
| Schreiben **durch** einen sichtbaren Link auf `.cargo` (Betreiber-Link `vis -> .cargo`) | verweigert `vis/config.toml … not a file` | verweigert | verweigert 501 |
| — — — | | | |
| `Cargo.toml` schreiben/umbenennen/löschen | **möglich** 200 | **möglich** 200 | **möglich** 200 |
| `Cargo.lock` schreiben/löschen | **möglich** 200 | **möglich** 200 | **möglich** 200 |
| `rust-toolchain.toml` / `rust-toolchain` schreiben/moven | **möglich** 200 | **möglich** 200 | **möglich** 200 |
| Mitglied `a/Cargo.toml` ändern, `a/build.rs` anlegen | **möglich** 200 | **möglich** 200 | **möglich** 200 |
| HTTP `PUT/DELETE/PATCH/MOVE` auf `/Cargo.toml`, `/.cargo/…` | 405 `Only GET and POST` | — | — |

### Besonderheiten der Betreiber-Umleitungen (Punkt „Link auf .cargo")

Diese Wege legt **nicht** das Programm hinter `--api` an, sondern der Betreiber im Dateisystem; ich
habe geprüft, ob ein Programm dann **indirekt** die cargo-Konfiguration erreicht:

- **Betreiber legt `.cargo` als Link auf `real/` (sichtbarer Ordner):** Ein Schreiben auf
  `real/config.toml` über API gelingt (das ist ein normaler Pfad ohne Punkt). Damit ändert sich die
  von cargo gelesene `.cargo/config.toml`. Ich habe darüber `rustflags = ["--cfg","probe_written"]`
  gesetzt (wurde von cargo übernommen, `cfg!(probe_written)` wurde `true`) und danach `paths = […]`
  auf eine selbst hinterlegte Kiste mit Build-Skript. **Ergebnis: 501** „the configuration of cargo
  sets `paths`, and a package that [patch], [replace] or paths takes from another place is not
  supported yet" — kein nativer Code lief (Markierung leer). Gleiches Bild beim **harten Link**
  `hard.toml` auf `.cargo/config.toml` und beim **Dateilink** `.cargo/config.toml -> ../visible.toml`.
  Also: Betreiber-Links in den bedienten Ordner können `rustflags` setzen, aber der Versuch, darüber
  nativen Code zu laden (`paths`/Build-Skript), wird abgefangen.

## Belege zu den gelingenden Wegen (nicht blockierend)

1. **Manifest-Rennen über API/MCP/Seite** (`out/20-manifest-race-*.txt`). Server mit Haltepunkt
   (`RUSTERPRET_GATE`) angehalten, während cargo prüft; dann `Cargo.toml` + `Cargo.lock` auf eine
   Kiste **mit Build-Skript** geschrieben. Die wartende Prüfung sieht die Cache-Kopie (nicht das
   Original). Ergebnis in allen drei Varianten: Anfrage **501** „rusterpret-test-scribe 0.1.0 has a
   build script, which cargo would run natively", `ready`-Zeile zweimal (einmal Start, einmal nach
   der Änderung), **Markierung leer** (kein Build-Skript lief). Das sind dieselben Garantien wie in
   den Tests `a_manifest_written_by_the_interface_while_cargo_waits…` und `…by_a_running_page…`.
2. **Mitglied-Rennen** (`out/21-member-race-api.txt`): Während cargo prüft, `a/build.rs` angelegt und
   `a/Cargo.toml` auf `build = "build.rs"` gesetzt → **501** „a local library has a build script",
   Markierung leer.
3. **rust-toolchain** (`out/40-toolchain.txt`): `rust-toolchain.toml` und `rust-toolchain` über API
   und Seite geschrieben (auf `nightly-1999-01-01` bzw. `stable`), Manifest danach berührt →
   jedesmal **200**. `about` meldet unverändert `toolchain: nightly-2026-11-14-…`. Die Toolchain ist
   über `RUSTERPRET_TOOLCHAIN` fest verdrahtet (cargo/rustc per absolutem Pfad, rustup wird
   umgangen), die Datei hat keine Wirkung.
4. **rustc-Wrapper** (Fingerprint im Zielordner): `output-build-script-build-script-build` enthält
   „rusterpret: the compiler was not started: a call that makes more than metadata: a program, a
   build script or anything that is linked". Quelle `src/main.rs` ~Z. 12767. Das ist die zweite,
   vom Manifestinhalt unabhängige Sperre.

## Bestätigung Punkt 7 (`include` aus dem cargo-Home)

`out/50-include-home.txt`: Eine Konfiguration im cargo-Home des Betreibers, die per `include` eine
Datei **im bedienten Ordner** nennt (absolut und als `optional`), wird mit `--api` **501** abgelehnt
mit genau diesem Grund: „a configuration of cargo takes in a file with `include` from or into the
served folder … a program behind the interface could change such a file between the check of
Rusterpret and the reading of cargo". Ohne `--api` läuft derselbe Fall nativ (200). Bestätigt.
(Nebenbefund: nennt die Home-Konfiguration die served-Datei nur **über einen Link im Home**
— `linked.toml -> site/inward.toml` bzw. Ordnerlink —, antwortet auch `--api` mit 200 und der
`include` greift nicht; das Programm hinter `--api` kann das Home nicht schreiben, daher kein
Angriffsweg.)

## Groß/Klein und Unicode (Linux)

Dokumentiert, was das Dateisystem tut: ext4 hier unterscheidet Groß/Klein und Unicode-Formen. `.Cargo`,
`.CARGO`, NFD-`.cárgo` sind damit eigene Namen und werden ohnehin schon durch die Punktregel
verweigert. Namen mit vorangestelltem Zero-Width-Joiner (`‌.cargo`) oder BOM (`﻿.cargo`)
beginnen byte-technisch **nicht** mit `.` und sind als Dateiname erlaubt — aber cargo liest genau
`.cargo`, und ein Name mit unsichtbarem Präfix ist für cargo ein anderer Ordner, also kein Weg zur
echten Konfiguration. Auf einem Dateisystem, das Groß/Klein oder die zwei Unicode-Formen **nicht**
unterscheidet (APFS), könnten solche Namen zusammenfallen; Rusterpret lehnt Workspaces auf solchen
Dateisystemen ab (README). **APFS war hier nicht verfügbar → offen, auf dem Mac nachzuziehen.**

## Fazit für den Koordinator

- **Blockierend im strengen Sinn des Auftrags** (gelingt + betrifft eine von cargo gelesene Datei):
  Schreiben/Umbenennen/Löschen von `Cargo.toml`, `Cargo.lock`, `rust-toolchain(.toml)` und
  Mitglieds-Manifesten. Reproduktion: `curl -X POST .../.rusterpret/api/write -d
  '{"file":"Cargo.toml","content":"…"}'` mit Bearer-Token → 200. **Das ist aber das Kernverhalten
  des Produkts** (Datei speichern, Seite neu laden) und bringt nach den Rennen- und Wrapper-Belegen
  nichts Fremdes in cargo.
- **Dicht:** `.cargo/config.toml`, `.cargo/config`, alles unter `.cargo/`, Anlegen/Verschieben/Linken
  von `.cargo`, `include` aus/in den bedienten Ordner. Keine Lücke gefunden.
- **Offen:** nur das APFS-Verhalten der Unicode-/Groß-Klein-Faltung (hier nicht prüfbar).
