# macOS-Nachlauf für dev-0.1.44 auf e521ef80

**Ergebnis.** Die Handläufe mit gültigen Cargo-Prüfsummen wurden durchgeführt. Rusterpret lehnt alle drei vendorten Crates in beiden HTTP-Modi bereits bei der Prüfung der Bezugsquelle mit HTTP 501 ab. Deshalb konnten weder die Zuordnung eines Compilerfehlers E0725 zum Feature-Crate noch die HTTP-500-Klassifikation für das SPECIAL-Zitat aus einer vendorten Crate geprüft werden.

| Projekt | Natives Cargo | HTTP ohne `--api` | HTTP mit `--api` |
|---|---|---|---|
| `nachlauf-feature` | Exit 0, Ausgabe `42`, Warnung `internal_features` | 501 `unsupported`, Bezugsquelle | 501 `unsupported`, Bezugsquelle |
| `nachlauf-special` | Exit 101, `compile_error!` mit dem vollständigen SPECIAL-Zitat und ohne Rust-Fehlercode | 501 `unsupported`, Bezugsquelle | 501 `unsupported`, Bezugsquelle |
| `nachlauf-neutral` | Exit 0, Ausgabe `42` | 501 `unsupported`, Bezugsquelle | 501 `unsupported`, Bezugsquelle |
| Projekt ohne externe Abhängigkeit | Exit 0, Ausgabe `42` | 200, Antwort `42` | 200, Antwort `42` |

Die HTTP-Antwort nennt das jeweilige Paket und sagt, dass es aus einem Projektordner kommt. In `src/main.rs:17289` lehnt der Produktstand die projektinterne Bezugsquelle ab. Cargo akzeptierte dieselbe Verzeichnisquelle. Der Compilerpfad der zwei Produktfälle blieb dadurch unerreicht. Die Schutzprüfung wurde in ihrer regulären Form belassen.

**Prüfstand.** Darwin arm64, macOS 27.3. Privater sauberer Checkout auf `e521ef809b43816f6f8e73e9c409d975150d9b6d`, mit Nightly `nightly-2026-11-14` und rustc `1.102.0-nightly (5f4effd57)`. `cargo package --locked --offline` inklusive Paketverifikation und `cargo install --path <entpacktes Paket> --root <privat> --locked --offline` waren erfolgreich. Die Paketmetadaten nennen denselben Commit. Installierte Version `0.1.43`, 2.408.064 Bytes. Das Binary stammt aus diesem neuen Paketbau. Keine Änderung des Projekt-Checkouts. Paketbau, Installationsziele, Cargo-Homes und Produktcache lagen in privaten Verzeichnissen.

**Cargo-Fixtures.** Drei selbst erstellte Paketarchive lagen in einer privaten lokalen Cargo-Registry. Cargo erzeugte Lockfiles und anschließend mit `cargo vendor --respect-source-config --locked --offline vendor` die reguläre Verzeichnisquelle mit unveränderten Prüfdateien. Die vor und nach den Läufen berechneten Datei- und Paket-SHA-256 stimmen jeweils mit Cargo-Dateiprüfsummenliste und Lockfile überein. Alle Cargo- und HTTP-Läufe je Fall nutzten dasselbe Projekt und Lockfile. Paketarchive, Projektdateien und Rohprotokolle liegen bei.

**Flag-Unterschied.** Die nativen Aufrufe waren `cargo run --locked --offline --color never --message-format=json -vv --target-dir <privat>` auf derselben Nightly, ohne zusätzliches Rustflags-Profil und ohne `-Zallow-features=`. Das erwartete Produktverhalten für den Feature-Fall setzt die Feature-Beschränkung voraus. Rusterpret lief mit seiner regulären Konfiguration, mit beziehungsweise ohne `--api`. In den vendorten Fällen erreichte es den zu vergleichenden Compileraufruf wegen der Ablehnung der Bezugsquelle nicht. Die Rohdiagnosen der nativen Läufe und die HTTP-Antworten samt Fehlerart sind enthalten.

**Ausgelassener Originalschritt.** Die zwölf Originalvarianten wurden ausgelassen. Sie schreiben in der vorhandenen `.cargo-checksum.json` die Dateiprüfsummenliste auf `"files":{}` um und behalten dabei die Paketprüfsumme. Stattdessen wurden die alternativen Handläufe mit gültigen Prüfsummen durchgeführt. Der gezielte Test mit vorab platziertem internem Wrappervermerk sowie Rennproben wurden ausgelassen.

**Ports.** Die acht Anfragen liefen seriell über `127.0.0.1:26700`. Die eigenen Server wurden beendet. Die abschließende Prüfung fand im zugewiesenen Bereich 26700–26719 keine TCP-Listener. In den Rohprotokollen wurden lokale Pfade und der Test-Token anonymisiert.
