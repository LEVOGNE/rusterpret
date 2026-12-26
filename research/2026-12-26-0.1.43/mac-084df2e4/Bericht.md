# Rusterpret 0.1.43 auf macOS

Geprüft wurde der private, saubere Checkout von `dev-0.1.43` auf `084df2e41ee141461825d6e4c221915d91c8776c` mit macOS 27.3 arm64 und der Repository-Toolchain `nightly-2026-11-14`. Das gebaute Programm meldete `rusterpret 0.1.43`. Cargo-Home, Bauziele, Testordner und Servercache lagen im privaten Arbeitsverzeichnis. Der Checkout blieb sauber.

## Cargo und wirksame Schalter

```sh
export RUSTERPRET_TEST_SKIP=copy-staging,fifo,isolation-probe,fs-race
export RUST_TEST_THREADS=1
cargo test --release --locked --test acceptance -- a_copy_of_a_file_is a_path_over_many_links files_answer_like_native_rust a_page_reaches_files_only_inside_its_folder a_name_outside_ascii
```

Exit 0. Libtest meldete 5 bestanden, 0 fehlgeschlagen, 0 ignoriert, 0 gemessen, 529 ausgefiltert. Die fünf Meldungen umfassen drei vollständig ausgeführte Tests, einen teilweise ausgeführten Test und eine frühe Rückkehr. Laufzeit laut Libtest 18,09 s.

| Test | Ausführung und wirksamer Schalter |
| --- | --- |
| `a_copy_of_a_file_is_what_the_native_program_makes_of_it` | 17 gewöhnliche Kopierfälle je HTTP-Modus samt Dateizustand mit nativem Rust verglichen. `copy-staging` übersprang die reservierte Zielprobe in beiden Modi und damit die nachgelagerte Restesuche dieses Testkörpers. |
| `a_path_over_many_links_or_of_many_bytes_ends_where_the_system_of_the_target_ends_it` | Vollständig ausgeführt. |
| `files_answer_like_native_rust` | Vollständig ausgeführt. |
| `a_page_reaches_files_only_inside_its_folder` | `fifo` griff zuerst. Der Test kehrte vor Fixture- und Serveraufbau zurück. |
| `a_name_outside_ascii_is_reached_as_natively` | Vollständig ausgeführt, einschließlich der U+200F-Probe im normalen HTTP-Modus. |

Die Gate-Positionen wurden vor dem Lauf im Quellcode geprüft. Das Laufprotokoll weist zweimal `copy-staging` und einmal `fifo` aus. `isolation-probe` und `fs-race` waren gesetzt. Der F24-Identitätstest lag außerhalb der fünf Filter. Sein `copy-staging`-Gate steht vor dem Testaufbau. F24-Identität, Umgehungs- und Rennproben wurden nicht ausgeführt.

## Einfache Dateianlage

Im Modus ohne `--api` prüfte je ein Aufruf von `std::fs::write` die direkte Anlage im privaten Testordner. Der Ordner enthielt anfangs allein den Quelltext der Testseite. Die Probe führte keine Kopieroperation aus und überprüfte, dass keine Verzeichnisse entstanden.

| Name | HTTP | Dateizustand |
| --- | --- | --- |
| `.rusterpret-copy-x` | 501, reserviertes Präfix | abwesend |
| `.Rusterpret-Copy-x` | 501, reserviertes Präfix | abwesend |
| `ordinary.txt` | 200 | vorhanden, erwarteter Inhalt |

## Dateinamen im nativen Vergleich

| Pfad | Natives Rust | HTTP ohne API | HTTP mit `--api` |
| --- | --- | --- | --- |
| `übersicht.txt` | lesbar | 200, gleicher Inhalt | 200, gleicher Inhalt |
| `日本.txt` | lesbar | 200, gleicher Inhalt | 200, gleicher Inhalt |
| `Ärger/ordinary.txt` | lesbar | 200, gleicher Inhalt | 200, gleicher Inhalt |
| `.résumé` | lesbar | 200, gleicher Inhalt | 501, API-Punktdateiregel |
| U+200F gefolgt von `marked.txt` | lesbar | 200, gleicher Inhalt | 200, gleicher Inhalt |
| `uebersicht.txt` | lesbar | 200, gleicher Inhalt | 200, gleicher Inhalt |

Bei `.résumé` mit `--api` lautete der HTTP-Fehlerheader `unsupported`. Der Antworttext nennt die Punktdateiregel für die Programmschnittstelle (README, Zeilen 1416–1418). Der Befund entspricht dem Vorlauf. Die reservierten Anlageversuche lieferten ebenfalls 501, nannten jedoch explizit das Präfix für Kopierzwischenordner. U+200F vor dem gewöhnlichen Dateinamen wird beim Vergleich mit dem reservierten Präfix übersprungen (Änderung in `Files::reserved`).

## Vorlauf und offene Prüfung

Die zusätzlichen B11-Proben aus den Einzelarchiven gehören zum Vorlauf `7e191f59`, Team-ID `01a2b3fe-c87e-745f-ba0f-af528d438828`. Die 17 normalen Kopierfälle pro Modus wurden hier im Cargo-Lauf erneut abgedeckt. Die Kopie über zwei Volumes bleibt offen.

## Ports und Belege

Der Teststarter begrenzte IPv4-Listener auf `127.0.0.1:26800–26819`. Die Probe bestätigte die feste Bindung im Elternprozess und die Zuteilung bei Port 0 im Kindprozess. Alle fünf Cargo-Server und die drei Server der Einzelproben banden im zugewiesenen Bereich. Nach Abschluss waren alle 20 Ports frei. `raw/` enthält die anonymisierten Ausgaben, HTTP-Antworten, Gate-Meldungen und Portprüfungen. `setup/` enthält den Teststarter und die Skripte für die lokalen Proben.
