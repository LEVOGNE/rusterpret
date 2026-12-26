# Mac-Abnahme 0.1.42

Prüfstand 6e00004eacbe58c1a2aa8f6573eeec12f7a852af. Grundlage des Diffs 53256034c5886b9d2264ed5c58726bd5a87afda1. Privater sauberer Checkout, native Repo-Toolchain nightly-2026-11-14 auf aarch64-apple-darwin, eigener Buildordner und Cache. Kein Commit. Der Diff in src und tests umfasst 19 eingefügte und eine entfernte Zeile.

Die Installation mit cargo install --locked --path . --root [Installationsziel] gelang. Das installierte Programm erreichte am Festport 20116 die Adresse und lieferte HTTP 200 mit Inhalt 8. Die Startmeldung lautete wörtlich

> rusterpret: `--analysis-memory 4096` is taken, and macOS has no limit of address space to set: an analysis process is not bounded here

Das about-Ergebnis über JSON-API und MCP über HTTP enthielt mit der Option analysis_memory_mib = 4096 und analysis_memory_enforced = false. Ohne die Option waren beide Felder vorhanden und null. Alle vier Anfragen erhielten HTTP 200. Die separaten CLI-Aufrufe mit 12 und x endeten jeweils mit Exit 2 und der Hilfe.

Der Arbeitsbaum war vor und nach den Tests sauber.

## Originaltests

- a_limit_of_memory_bounds_an_analysis_process_and_the_server_keeps_serving — voll. Startmeldung und HTTP 200 mit 8. Nach dem eigenen Analyseabbruch HTTP 503 ohne den Hinweis auf ein mögliches Erreichen der Speichergrenze. Der nächste Aufruf lieferte HTTP 200 mit 12. Der Zugriff auf das große Static ist nur unter Linux kompiliert.
- the_limit_of_memory_of_an_analysis_is_shown_through_the_interface — ausgelassen. In der Suite durch process-control ausgelassen. Separat bestand der unveränderte Test mit dem Originalwert 2048 und ohne Option über MCP-stdio. Für diesen Einzellauf war nur process-control wieder aktiviert.
- what_a_page_printed_is_logged_when_the_interface_stops_it_at_a_hidden_file — voll. Die private Fixture enthält einen konstanten Testwert. Geprüft wurden HTTP 501, Fehlerkategorie hidden, das Fehlen des Werts im Antworttext und die Ausgabe vor dem Halt im Serverlog.
- command_line_rejects_bad_invocations — voll. Prüft ungültige Aufrufe auf Exit 2 und Hilfetext sowie weitere CLI-Diagnosen.

## Suite

cargo test --locked -- --show-output mit den dokumentierten Gates des Vorlaufs. Der Portstarter führte die Integrationsfälle einzeln aus. 530 eindeutige Fälle, 495 vom Teststarter aufgerufen, keine übernommen. {'voll': 366, 'fehlgeschlagen': 1, 'teilweise': 13, 'ausgelassen': 115, 'ignoriert': 35}. Der erste Testprozess für src/main.rs enthielt 0 Unit-Tests. Die vier Originaltests stehen je einmal im Inventar. Der zusätzliche MCP-Einzellauf zählt separat. P28/P29/P30 kehrten durch die dokumentierten Gates zurück. Die Lader-Zeugenbibliothek ist auf Linux beschränkt. Keine Speicherlastprobe auf macOS.

Fehlgeschlagene Fälle: documents_and_installer_stay_in_step.
Der Dokumententest prüfte für alle fünf Übersetzungen der README die Codeblöcke, Überschriftenzahlen und Tabellenzeilenzahl. Beim deutschen CHANGELOG waren die Codeblöcke gleich. Die anschließende Assertion in tests/acceptance.rs:10969 ergab [1, 45, 493] gegenüber [1, 46, 498]. Die nachfolgenden Prüfungen dieses Tests wurden nicht erreicht.

Die direkte Festportprobe und die native Cargo-Probe belegten jeweils 20118 im Elternprozess und 20119 im Serverkind. 1038 protokollierte erfolgreiche Bindungen lagen im zugewiesenen Bereich. Abschließend waren alle 20 Loopback-Ports bindbar.
