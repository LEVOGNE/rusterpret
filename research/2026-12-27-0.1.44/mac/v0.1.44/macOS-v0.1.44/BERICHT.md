# Rusterpret v0.1.44 auf macOS

**Bestanden.** 27. Dezember 2026, macOS 27.3 (26C62), arm64, `nightly-2026-11-14`.

## Ausgeführt

- Das annotierte Tag-Objekt `63e17cd66c0093cfe8004240b48f4dd4bf28429c` und `.cargo_vcs_info.json` aus dem veröffentlichten crates.io-Paket verweisen auf `138774934faa0d72ad84482c33a97918a5e07696`. Die Paket-SHA-256 `62518284c8e5ee51ee1abd7d9d7dbc72a4f28b0abb8243afc57095d333fbc116` stimmt mit dem öffentlichen crates.io-Index überein. `git diff --exit-code d98630ca..HEAD -- src tests` ergab Exit 0 und leere Ausgabe.
- `documents_and_installer_stay_in_step` lief vollständig auf dem unveränderten Tag per `cargo test --locked --test acceptance documents_and_installer_stay_in_step -- --exact --nocapture`. Ein Test bestanden, 549 herausgefiltert, 13,042 s einschließlich Build. Der Test liest Dateien und öffnet keinen Listener. Git meldete danach keine Änderungen.
- Alle Installationen nutzten private Cargo-Homes und den vorhandenen gemeinsamen Rustup. Rustup 1.29.3, SHA-256 des Rustup-Binaries, Toolchains, installierte Komponenten aller vorhandenen Toolchains und der SHA-256-Hash der Einstellungen waren bei allen Vorher-nachher-Vergleichen identisch. Das nach den Läufen über `main` abgerufene Installationsskript war bytegleich mit dem Skript am Tag. `main` zeigte bei beiden Git-Abfragen auf den Release-Commit.

| Installationsweg | Exit | Dauer | Version |
| --- | ---: | ---: | --- |
| `install.sh` aus dem Tag | 0 | 25,902 s | 0.1.44 |
| `cargo install rusterpret@0.1.44 --locked` | 0 | 18,869 s | 0.1.44 |
| README-Einzeiler über `main` | 0 | 19,102 s | 0.1.44 |
| Ausgangsinstallation per Cargo mit `--locked` | 0 | 16,416 s | 0.1.43 |
| Update am selben Installationsort per Cargo mit `--locked` | 0 | 17,127 s | 0.1.44 |

- Update mit demselben Cache-Verzeichnis. Vorher und nachher HTTP 200 mit `42`. Der bestehende Cache enthielt danach Einträge beider Versionen.
- Das aus crates.io mit `--locked` installierte Binary meldete beim Kaltstart mit leerem Cache nach 7,872 s seine Adresse in der CLI. Die erste HTTP-200-Antwort war nach 8,015 s vollständig gelesen. Nach der Dateiänderung antwortete derselbe Prozess in 0,006 s ab Anfrage erneut mit HTTP 200. Die beiden HTTP-Bodies `42` und `48` stimmten jeweils bytegleich mit einem nativen `cargo run --offline --bin native-reference` aus derselben Rust-Quelle überein.
- Die drei Crate-Proben liefen mit demselben veröffentlichten Binary in beiden HTTP-Modi. Jeder Modus startete in einem eigenen Prozess mit privatem Cache. Jede Probe nutzte ein reguläres Projekt mit eigenem Cargo-Home sowie native Referenzläufe per `cargo run --locked --offline --bin native-reference`. Das Cargo-Home für `traitobject` hieß `the file is a named pipe, a socket or a device and no file the compiler can read`. Cargo lud die Originalarchive von crates.io, deren SHA-256 jeweils mit dem neu erzeugten Lockfile und dem Teamarchiv übereinstimmt. Nach den HTTP-Proben waren alle Dateien des jeweils entpackten Crates bytegleich mit dem heruntergeladenen Crate-Archiv. Zeiten in der Tabelle laufen ab Serverstart bis zum vollständigen Antwortbody.

| Probe | Nativ | HTTP ohne API | HTTP mit API |
| --- | --- | --- | --- |
| smallvec 1.13.2, `may_dangle` | Exit 0, `42` | 501 `unsupported` (8,221 s) | 501 `unsupported` (8,080 s) |
| smallvec 1.13.2, `specialization` | Exit 0, `42` | 501 `unsupported` (7,919 s) | 501 `unsupported` (8,018 s) |
| traitobject 0.1.0 | Exit 101, 3× `E0119` | 500 `diagnostic` (8,034 s) | 500 `diagnostic` (7,966 s) |

Alle vier 501-Antworten nennen `smallvec`. Alle Serverlistener gehörten zum gestarteten Prozess und banden auf `127.0.0.1` innerhalb 24160–24179. Vor und nach den Läufen waren alle 20 zugewiesenen TCP-Ports laut `lsof` frei von Listenern.

## Übernommen

Projektquellen und Versuchsaufbau aus Teamarchiv `01a2b6db-2417-71d9-b4c9-5a68f80335e3`, 14.794 Byte, SHA-256 `b1b17d53aaff49aeecc8123fe0b15e8bc9a5f21e853122470f357780f047aa18`. Alle Ergebnisse in diesem Bericht wurden neu erhoben.

## Übersprungen

Vollsuite und gezielte Sicherheitsproben gemäß Freigabe.

## Abweichend oder nicht ausführbar

Alle freigegebenen Proben bestanden im vollständigen Lauf. Im ersten API-Lauf hatte der Prüfstarter `CARGO_BUILD_JOBS` gesetzt. Diese Serverkonfiguration führte vor der Abhängigkeitsprüfung zu HTTP 501. Deshalb wurde der HTTP-Block ohne die zusätzlichen Cargo-Build-Optionen wiederholt. Beim Wechsel der privaten Test-Caches wurde der erste Updateversuch vor der zweiten HTTP-Anfrage unterbrochen. Der vollständige Updateversuch wurde anschließend mit frischen privaten Verzeichnissen wiederholt.

Pfade, Repository-URLs mit Kontonamen und temporäre API-Tokens sind in den Rohbelegen anonymisiert. Übertragene Header wie `Content-Length` behalten ihren ursprünglichen Wert.
