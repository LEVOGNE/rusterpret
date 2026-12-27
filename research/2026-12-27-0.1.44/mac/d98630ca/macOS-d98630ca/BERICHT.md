# Mac-Handabnahme Rusterpret 0.1.44

Die freigegebenen Handläufe bestanden.

27. Dezember 2026, macOS 27.3 (26C62), arm64, Repo-Toolchain `nightly-2026-11-14`.
Der fixierte Checkout `bbb6a62aabc32a5aec159ae87d08284da9037645` entsprach dem Branch `dev-0.1.44` beim Abruf.
Die Git-Baumobjekte von `src` und `tests` stimmten mit `d98630caa1e82352a6628633cf01f157d6ce09d1` überein. `git diff --exit-code` bestätigte die Gleichheit.

## Ausgeführt

| Befehl | Exit | Dauer (s) | Binary (Byte) | Version |
| --- | ---: | ---: | ---: | --- |
| `cargo build --release --locked` | 0 | 17.460 | 2408528 | rusterpret 0.1.44 |
| `cargo package --locked` mit Verifikation | 0 | 7.923 | — | — |
| `cargo install --path . --locked` | 0 | 17.074 | 2408528 | rusterpret 0.1.44 |
| `cargo install --path .` | 0 | 17.112 | 2408528 | rusterpret 0.1.44 |

Das Paket enthält 356 Dateien und umfasst 4.538.118 Byte. Seine SHA-256 ist `ed9c1d10c83f1cbc929cd8700ec1c910d3a7a7a56241db3ef76d14e1686f30b6`.
Die Paketprovenienz nennt den Checkout-Commit. Das paketierte `Cargo.lock` ist bytegleich mit dem Checkout.
Beide Installationen liefen aus dem entpackten Paket mit jeweils eigenem Installations- und Zielverzeichnis.

Die Produktproben verwenden das mit `--locked` aus dem Paket installierte Binary. Pro Fall und Modus lief ein eigener Server mit privatem Cache und einem `GET /` über Loopback. Für die native Gegenprobe lief `cargo run --locked --offline --bin native-reference` mit derselben Rust-Quelldatei.
Die Abhängigkeiten wurden mit Cargo direkt von crates.io bezogen. Die SHA-256 aller drei heruntergeladenen Archive stimmt jeweils mit dem neu erzeugten Lockfile überein. Der reguläre Cargo-Home-Ordner für `traitobject` trägt den Namen `the file is a named pipe, a socket or a device and no file the compiler can read`.

| Probe | Nativ | HTTP ohne API | HTTP mit API |
| --- | --- | --- | --- |
| smallvec 1.13.2, `may_dangle` | Exit 0, Ausgabe `42` | 501 `unsupported` (8.635 s) | 501 `unsupported` (8.769 s) |
| smallvec 1.13.2, `specialization` | Exit 0, Ausgabe `42` | 501 `unsupported` (8.002 s) | 501 `unsupported` (8.268 s) |
| traitobject 0.1.0 | Exit 101, 3× `E0119` | 500 `diagnostic` (8.268 s) | 500 `diagnostic` (8.229 s) |

Der privat mit `cargo build --release --locked` gebaute Vergleichsstand `512420fd58a6485248b84faace8262686f3a7845` ergab für `specialization` ohne API 500 `diagnostic` (8.039 s) und mit API 500 `diagnostic` (8.001 s).

Alle vier Kandidatenantworten für `smallvec` nennen das Crate im Antworttext.

Die Compilerdiagnose für `specialization` enthält auf beiden Ständen `E0725`, `E0658` und `E0119`. Beim Kandidaten führt die Feature-Diagnose für dieses Crate zu HTTP 501.

Die Listener wurden am eigenen Serverprozess als `127.0.0.1` verifiziert und nach jeder Probe geschlossen. Vor und nach den Handläufen waren alle 20 zugewiesenen TCP-Ports (25640–25659) frei von Listenern. Der Checkout blieb sauber.

## Übernommen

Die Projektquellen und das Versuchsrezept stammen aus dem byte- und prüfsummenverifizierten Vorlaufarchiv `01a2b6c3-7a18-7286-88df-3ce8835bd1c7` (13.611 Byte, SHA-256 `b08e7e6d8f1f979c39d7cf1d5511cfe61e407f4fec65538cd6afd540a78c980a`). Für `specialization` wurde das Feature im Testmanifest gewechselt. Alle hier berichteten Messergebnisse wurden in diesem Lauf neu erhoben.

## Übersprungen

Testsuite, vier Fixture-Tests und gezielte interne Wrappervermerkprobe gemäß Freigabe.

## Nicht ausführbar

Keine freigegebene Probe blieb unausführbar.

Die Rohbelege enthalten anonymisierte Pfade und Nutzernamen. HTTP-Header wie `Content-Length` geben die ursprünglich übertragenen Werte an.
