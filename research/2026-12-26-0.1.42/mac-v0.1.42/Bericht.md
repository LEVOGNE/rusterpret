# Rusterpret v0.1.42 auf macOS

Die Release-Abnahme auf macOS 27.3 und nativem Darwin arm64 ist bestanden. Der offizielle annotierte Tag hat das Objekt `ce7c1231b47676b876eca49b6191933d0a5ec1e7`. Er zeigt auf `ae2426d6680fddc95c758a6c193dbdae9144838e`. Das ist auch der Wert von `git.sha1` in der veröffentlichten Crate und im Cargo-Quellcache der Installation. Die Git-Bäume für `src/` und `tests/` sind gegenüber `7c9f64ba231e6838916555208444cddc868f4d81` identisch. Der private Checkout blieb sauber. Der Lauf erzeugte keinen Commit und änderte keine veröffentlichten Referenzen oder Pakete.

## Installation

| Weg | Dauer | Installer-Exit | Versionsausgabe (Exit 0) |
| --- | ---: | ---: | --- |
| `sh ./install.sh` aus v0.1.42 | 17,080 s | 0 | `rusterpret 0.1.42` |
| `cargo install rusterpret@0.1.42 --locked` | 17,056 s | 0 | `rusterpret 0.1.42` |
| README-Einzeiler für `main/install.sh` | 18,650 s | 0 | `rusterpret 0.1.42` |

Jeder Weg startete mit eigenem frisch angelegten Cargo-Home, Buildordner und leerem Installationsziel. Die drei Programme sind native Mach-O-arm64-Dateien. Der README-Installer entsprach bei der Prüfung vor und nach dem Aufruf bytegenau dem Installer vom Tag. `main` zeigte bei beiden Referenzabfragen auf den Release-Commit. Die Abrufzeiten und Skriptprüfsummen stehen in den Belegen. Einzelne Installationsläufe überlappten mit dem Bau des Dokumentationstests.

Die Zielpfade wurden über `CARGO_HOME`, `CARGO_TARGET_DIR` und `CARGO_INSTALL_ROOT` gesetzt. Xcode, Rustup 1.29.3 und die benötigten Komponenten der Repo-Toolchain `nightly-2026-11-14-aarch64-apple-darwin` waren vorhanden. Beide Skripte riefen Rustup mit `--no-self-update` auf und meldeten die Toolchain als unverändert. Rustup-Version, Toolchainliste, installierte Komponenten je Toolchain sowie die SHA-256-Werte von Rustup und seiner Einstellungsdatei waren je Weg vorher und nachher gleich.

## Update, Kaltstart und Edit

Das Update von 0.1.41 auf 0.1.42 erfolgte mit `cargo install --locked` im selben privaten Installationsziel und mit demselben privaten Cachepfad. Beide Versionen antworteten auf `GET /` mit HTTP 200 und exakt `42`. Nach 0.1.41 lagen 61 Dateien im Cache. Beim Start legte 0.1.42 dort einen eigenen Versionsordner an und bereitete seine Standardbibliothek vor. Die Installation von 0.1.41 dauerte 16,675 s und das Update 15,540 s. Beide endeten mit Exit 0.

| Startprobe mit `--api` | Bis zur ausgegebenen Adresse | Bis zum vollständigen ersten HTTP-Body |
| --- | ---: | ---: |
| 0.1.41, leerer Update-Cache | 7,484 s | 7,609 s |
| 0.1.42, derselbe Update-Cache mit Daten von 0.1.41 | 7,427 s | 7,550 s |
| Installiertes 0.1.42, separater leerer Cache | 7,455 s | 7,594 s |

Die Zeiten beginnen mit dem Start des Serverprozesses und stammen aus je einem Einzelstart. Der erste HTTP-Aufruf im separaten Kaltlauf dauerte ab Anfrage 0,123 s bis zum vollständigen Body. API-Schreibaufruf und beide Seitenaufrufe lieferten HTTP 200. Vor und nach dem Edit antwortete derselbe Prozess (PID 27730) mit Seite Version 1 und 2. Die Bodies `42` und `48` stimmten bytegenau mit je einem nativen `cargo run --quiet` überein.

Der erste Anlauf der Updateprobe endete vor dem ersten HTTP-Aufruf. Die Auswertung hatte die Dateideskriptorzeile von `lsof` als Abweichung gewertet. Der korrigierte Prüflauf filterte diese Zeile und begann erneut mit einem leeren Update-Cache.

## Speicheroption

Das installierte 0.1.42 startete mit `--analysis-memory 4096 --api`. Seite und `/.rusterpret/api/about` lieferten HTTP 200. Die Antwort enthielt `analysis_memory_mib: 4096` und `analysis_memory_enforced: false`. Die Startzeile lautete wörtlich

> rusterpret: `--analysis-memory 4096` is taken, and macOS has no limit of address space to set: an analysis process is not bounded here

Der Umfang der Speicherprobe war Start, HTTP-Antwort und API-Auskunft.

## Dokumentation und Prüfgrundlage

`cargo test --release --locked --test acceptance documents_and_installer_stay_in_step -- --exact --nocapture` endete auf dem unveränderten Tag mit Exit 0. Ein Test bestand, 529 wurden herausgefiltert. Der Test prüfte alle fünf Übersetzungen von README, CHANGELOG und BENCHMARKS mit Codeblöcken, Überschriften und Tabellenzeilen. Er prüfte außerdem Platzhalter und erreichte alle vier abschließenden Assertions zu Version und Toolchain in Installer und README. Der Test liest lokale Dateien und startet keine Listener. `lsof` bestätigte alle vier HTTP-Server anhand ihrer Prozessnummer an `127.0.0.1:23540`. Nach Abschluss gab es im Bereich 23540–23559 keine TCP-Listener, und alle 20 Loopback-Ports ließen sich binden.

Übernommene Ergebnisse aus den verifizierten Vorlaufarchiven:

- `6e00004eacbe58c1a2aa8f6573eeec12f7a852af`, Team-ID `01a2b277-79af-7078-82d9-bb571e794790`. Suite mit 530 eindeutigen Fällen: 366 vollständig bestanden, 13 teilweise bestanden, 115 per Testbedingung ausgelassen, 35 ignoriert und ein Dokumentationstest fehlgeschlagen. Das Archiv enthält die macOS-Belege zur Speicherkorrektur, unter anderem den Originaltest für die Wiederaufnahme nach einem Analyseabbruch und den separaten MCP-Test.
- `7c9f64ba231e6838916555208444cddc868f4d81`, Team-ID `01a2b33d-ad26-778a-ae74-2e004aade050`. Dokumentationstest und separater Installer-Originaltest mit rustup-Testersatz bestanden. Der Dokumentationstest wurde für diese Abnahme am Release-Tag wiederholt. Der Installer-Originaltest mit Testersatz bleibt dem Vorlauf zugeordnet.

Der aktuelle Lauf war eine gezielte Release-Abnahme. Die vollständige Suite stammt aus dem genannten Vorlauf. Die Bereinigung ersetzt private Pfade und Identitätsmerkmale durch Platzhalter. In der gespeicherten API-Antwort wurde dafür der Wert von `serving` ersetzt.
