# Mac-Abnahme für dev-0.1.25

Geprüft wurde b359673f74334918dcb072cc97eefa863947ea21 auf macOS 27.3 (26C62), arm64, mit nightly-2026-11-14. Die Paketversion am Commit lautet 0.1.24.

## Normale Projekte

Alle 16 Vergleiche ergaben HTTP 200 und nativen Exit 0. Die Änderung der jeweils rechts bezeichneten Datei lieferte in jedem laufenden Server zuerst 41 und dann 52. Die Spalten enthalten die unveränderte PID des jeweiligen Serverlaufs.

| Projekt | Ohne API | Mit API | Geänderte Datei |
|---|---:|---:|---|
| Seite | 36502 | 37300 | index.rs |
| mod | 37379 | 37585 | number.rs |
| #[path] | 37700 | 37884 | parts/value.rs |
| Lokale Bibliothek | 37997 | 38211 | helper/src/lib.rs |

projects.jsonl enthält Exit, Ausgabe, HTTP-Status und Antwort je Abruf. Beim ersten Startversuch sperrte der Teststarter den reservierten Projektport 28419. Die gewerteten Läufe nutzten einen korrigierten Teststarter. Der optionale Vergleich mit einer installierten Vorversion entfiel.

## Testsuite

384 Tests gelistet. 290 vollständig bestanden, 1 teilweise bestanden, 8 ganze Testkörper ausgelassen, 0 fehlgeschlagen, 27 ignoriert, 58 zusätzlich ausgeschlossen.

Serielle Einzelläufe mit cargo test --locked -- --show-output --exact und ohne Zielvorgabe. Abgleich der Ausschlüsse gegen Teamarchiv 01a29417-abbf-7582-a7de-05566260ba36. Status.tsv enthält jeden Namen einmal. Auslassungen.tsv ordnet die Ausschlussgründe und die Meldungen der 9 Original-Skipdateien zu. Die neuen macOS-Ignore-Fälle erschienen nur in der Testliste.

- behind_the_interface_a_local_library_shows_no_line_of_a_file_the_loader_did_not_give_it
- behind_the_interface_the_compiler_reads_no_file_itself_that_the_loader_did_not_give_it

782 erfolgreiche Loopback-Bindungen im zugewiesenen Bereich. Der Checkout war am Ende sauber, die Ports waren frei und die Prozesskontrolle fand keine verbliebenen Prüfprozesse. Die Aussage gilt für die geprüften Projekte und den ausgewählten Suite-Umfang. Die allgemeine Compiler-Isolation bleibt offen.
