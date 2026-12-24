# Mac-Abnahme von Rusterpret v0.1.37

Tag-Objekt 44359e5ec5c555d085206a2c5cf15ba162580510, Commit 90fd28fddb8de13eda55d1955d6f0cd190063a43. Die veröffentlichte Paketfassung aller drei Installationswege nennt denselben Git-Commit. Privater detached Checkout vor und nach der Suite sauber. Gegenüber 3760904c ändern sich Dokumentation, Messbelege und zwei Stellen in tests/acceptance.rs (Apple-Zielsystem und Zeitlimit). Produktquellen, Manifest, Lockdatei, Toolchain und Installer sind identisch. macOS 27.3, Apple Silicon, nightly-2026-11-14 aus rust-toolchain.toml.

## Installation und Update

| Weg | Version | Exit | Dauer |
|---|---|---:|---:|
| README-Einzeiler | 0.1.37 | 0 | 48,85 s |
| cargo install rusterpret@0.1.37 --locked | 0.1.37 | 0 | 19,91 s |
| Ausgangsversion im eigenen Update-Verzeichnis | 0.1.36 | 0 | 19,91 s |
| Update mit --locked im selben Verzeichnis | 0.1.37 | 0 | 11,84 s |

README und Cargo hatten jeweils ein frisches privates Cargo-Home, Buildziel und Installationsverzeichnis. Das vom README referenzierte Skript stimmte beim Vorabvergleich bytegenau mit install.sh am Tag überein. Für den README-Lauf waren auch HOME und RUSTUP_HOME privat. Rustup brach beim ersten Versuch nach 31,00 s mit Exit 1 ab, weil im privaten Cargo-Home die zur Selbstaktualisierung erwartete Rustup-Datei fehlte. Ein frisch eingerichteter Lauf mit privater Kopie des vorhandenen Rustup endete erfolgreich. Die getrennte --locked-Installation nutzte die bereits installierte gepinnte Toolchain.

0.1.36 bereitete mit einer HTTP-Anfrage einen leeren Cache vor. Nach dem Update startete 0.1.37 mit demselben, nun gefüllten Cache. Beide Server antworteten mit HTTP 200 und dem Inhalt „Update“. Im bisherigen Cacheordner lagen danach beide versionsspezifischen Unterordner mit ready-Markierung.

## Kaltstart, Reload und F14

Der installierte 0.1.37-Server meldete seine Adresse nach 13,868 s. Die erste HTTP-Antwort war nach 14,026 s vollständig. Einzelmessung mit leerem Produktcache bei gleichzeitig laufenden Prüfungen. Vor und nach der Änderung antwortete PID 44731 mit HTTP 200. „Erste Seite“ und „Geänderte Seite“ waren jeweils bytegleich zur Ausgabe von cargo run.

F14 bestand in beiden Startordnern. Für das logische PWD unter /var/tmp und für den lokalen Verzeichnisalias lieferte option_env!("PWD") bei Cargo und HTTP dieselbe wörtliche Pfadangabe. Release/cold.jsonl enthält die getrennten logischen und kanonischen Pfade und Antworttexte.

## Defensive Testsuite

494 eindeutige Integrationsfälle, davon 331 vollständig bestanden, 14 teilweise bestanden, 115 durch Schalter ausgelassen, 34 von libtest ignoriert und 0 fehlgeschlagen. Unit-Testprogramm mit null Fällen. Fehlerliste: leer. Alle Ergebnisse wurden frisch erhoben. Dokument-Eingaben samt Git-Objekt-IDs stehen unter Release/dokument-eingaben. Der Dokumentations- und Installertest bestand einschließlich der letzten Assertions zu Version und Toolchain. Er zählt einmal. Der Quellstand und sämtliche Eingabedateien dieses Tests entsprechen dem Tag.

cargo test --locked -- --show-output lief mit den 14 Schaltern des Vorlaufs. Der Starter ermittelte die Fälle mit --list und führte jeden aktiven Fall genau einmal im eigenen Testprozess aus. Die Liste, das Inventar und 131 wirksame Skipzeilen liegen unter Suite. P28, P29 und P30 blieben durch isolation-probe, fs-links und fs-race vor der jeweiligen Fixture ausgeklammert. Weitere zurückgestellte Zweige sind im Inventar und in den Skipzeilen ausgewiesen. Beim Snapshot-Test entfällt auf diesem Host außerdem der Linux-spezifische Fall list.

Festportprobe vor der Suite erfolgreich auf 24838 im Testelternprozess und 24839 im Serverkind. Die native Cargo-Probe reichte „probe abc“ und Exit 17 durch. 940 erfolgreiche protokollierte Bindungen des Portstarters lagen im Bereich 24820–24839. Der abschließende Bind- und Listen-Test bestätigte alle 20 Ports auf beiden Loopback-Adressen. Die Produktproben nutzten die festen Ports 24835 und 24836.

Die Einzelausgaben wurden auf Testname, Status und Ergebniszeile reduziert. Persönliche Verzeichnispfade sind ersetzt. Es wurde kein Commit erstellt.
