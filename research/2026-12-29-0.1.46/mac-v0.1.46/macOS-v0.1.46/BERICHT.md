# Rusterpret v0.1.46 auf macOS

**Bestanden.** 30. Dezember 2026, macOS 27.3 (26C62), arm64, `nightly-2026-11-14`.

## Herkunft

- Annotiertes Tag-Objekt `806cda308db74fc92c65e64dac3adaf533473d09` und Release-Commit `a566e9a27d89abea4185ddd552a5de90a0e9a67e`. Der unabhängig geholte Kandidat `7661f8388b111944a871312b7c702f0639a13978` aus `refs/heads/dev-0.1.46` hat denselben vollständigen Baum `1f52cd0769cb2591805d59370408b339cd46f0ca`. Der vollständige Git-Diff ist leer.
- Die von crates.io heruntergeladene `.crate` ist mit SHA-256 `e3dc7189bf2716081d9516d45cf06618ba18f6841f7a7f76f519b68cfc49128e` identisch mit allen drei vom Installer bzw. Cargo bezogenen Paketarchiven. `.cargo_vcs_info.json` nennt den Release-Commit.
- Die öffentlich ausgelieferte install.sh war vor und nach dem README-Lauf bytegleich mit der Tag-Datei. SHA-256 `981460767c4dcfc7e6e8914c758665446972994ff831affd374520b5e5e3bcc0`. Öffentlicher Tag und main wurden danach erneut abgefragt und zeigten weiterhin auf den Release-Commit.

## Installation

| Weg | Dauer in s | Exit Installation / Versionsabfrage | Versionsausgabe |
| --- | ---: | --- | --- |
| Installer aus dem Tag | 19,965 | 0 / 0 | rusterpret 0.1.46 |
| `cargo install --locked rusterpret --version 0.1.46` | 24,703 | 0 / 0 | rusterpret 0.1.46 |
| README-Einzeiler wörtlich aus dem Tag | 21,291 | 0 / 0 | rusterpret 0.1.46 |

Die drei Installationen liefen nacheinander, in der Reihenfolge Cargo, Tag-Installer, README. Jeder Lauf nutzte ein eigenes Home, Cargo-Home, Rustup-Home mit Kopie der vorhandenen Nightly-Toolchain, Build-Verzeichnis, Zielverzeichnis und `RUSTERPRET_CACHE`. Gemessen wurde der jeweilige Installationsbefehl nach dem Kopieren der Toolchain bis zum Prozessende. Der README-Befehl lief wörtlich mit dem privaten Standard-Installationsziel. Die archivierte Abschrift enthält einen Platzhalter für die URL. Das Binary aus dem Cargo-Lauf hat SHA-256 `fda25ea1a76509bbd126d83ca244290f3e86588cb004f5609ffee4c942a5a3eb`. Dieses Binary wurde in allen HTTP-Proben verwendet.

## Kaltstarts

Je Lauf neuer leerer Rusterpret-Cache und die gleiche Seite. Die Uhr lief ab unmittelbar vor dem Serverstart. Nach der beobachteten Adresszeile wurde die vollständige HTTP-Antwort gelesen.

| Lauf | Adresse in s | HTTP 200 mit exakt `42` in s | Vorherige Toolchain-Lesezugriffe |
| --- | ---: | ---: | --- |
| 1 | 7,824 | 7,975 | Paketbuilds und `rustc -Vv` |
| 2 | 7,724 | 7,874 | Paketbuilds, `rustc -Vv` und Lauf 1 |

Der macOS-Dateicache blieb im bestehenden Zustand. Die gepaarte frühere A/B-Messung mit v0.1.45 lag bei 9,081/9,252 s im Median der Hauptreihe und 8,824/8,991 s mit privater Toolchain. Die zwei Abnahmestarts sind kürzer. Ein direkter paarweiser Vergleich unter denselben Bedingungen war nicht Teil der Abnahme.

## Laufzeitproben

| Probe | Natives Rust | Seite ohne API | Seite mit API |
| --- | --- | --- | --- |
| smallvec 1.13.2, `may_dangle` | Exit 0, `42` | 501 `unsupported`, nennt smallvec | 501 `unsupported`, nennt smallvec |
| smallvec 1.13.2, `specialization` | Exit 0, `42` | 501 `unsupported`, nennt smallvec | 501 `unsupported`, nennt smallvec |
| traitobject 0.1.0, inerter SPECIAL-Satz als privater Cargo-Home-Ordnername | Exit 101, 3× `E0119` | 500 `diagnostic` | 500 `diagnostic` |
| Dateiöffnungen unter `ulimit -S -n 256` | Exit 0, `253 Some(24)` | 200, exakt `253 Some(24)` | |
| `--analysis-memory 1024` | | | Seite 200, exakt `42`; about 200, `analysis_memory_mib=1024`, `analysis_memory_enforced=false` |

Die Registry-Archive stimmen mit ihren Cargo.lock-Prüfsummen überein. Nach den HTTP-Proben waren alle 18 bzw. 6 Paketdateien in den ausgepackten Crates bytegleich mit dem jeweiligen Archiv. Die Serverumgebung wurde explizit aufgebaut und enthielt keine geerbten Cargo-Runner-Einstellungen. Der reguläre Start mit Speicheroption meldete: `rusterpret: \`--analysis-memory 1024\` is taken, and macOS has no limit of address space to set: an analysis process is not bounded here`.

Alle Server liefen auf IPv4-Loopback in 28240–28259. Vor und nach den Laufzeitproben gab es in diesem Bereich keine Listener. Die Testserver wurden nach jeder Probe beendet. Der private Checkout blieb am Release-Commit und laut `git status --porcelain` sauber. Die gemeinsame Arbeitskopie meldete am Ende ebenfalls einen leeren Status. Vollsuite, Dauerlast und weitere Plattformen waren außerhalb des Prüfblocks.

## Inhalt

`raw/` enthält Versionsdaten, Exitcodes, Zeitmessungen, HTTP-Köpfe und -Körper sowie Diagnosen. `projects/` enthält nur die Prüfquellen mit Manifesten und Locks. Die Python-Prüfmittel erwarten den privaten Checkout in `src/`, die Installationsverzeichnisse neben `projects/`, die bezogene Crate als `rusterpret.crate` und für die HTTP-Proben ein zugewiesenes Loopback-Portintervall. Private Heimpfade, Benutzer- und Rechnernamen sowie URLs mit Repository-Konto wurden in allen Archivbestandteilen redigiert.
