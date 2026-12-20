# Mac-Nachlauf auf 7ae7a8c

Der Kandidat 7ae7a8cdd956a90fcff97f8c6736e737eaeb0348 von origin/dev-0.1.25 trägt die Paketversion 0.1.24. Geprüft auf macOS 27.3 (26C62), Darwin arm64, nightly-2026-11-14 mit rustc 1.102.0-nightly (5f4effd57) und Cargo 1.102.0-nightly (ede6cefea).

## Seiten und Neuladen

Normale Seite, mod, projektinternes #[path] und lokale Bibliothek lieferten mit und ohne --api je HTTP 200 mit 41, nach Änderung im selben Prozess HTTP 200 mit 52. Natives Cargo lieferte in allen 16 Fällen Exit 0 und denselben Wert. Die folgenden PIDs gehören zum Kandidaten.

| Projekt | Ohne API | Mit API |
|---|---:|---:|
| page | 86241 | 87157 |
| mod | 87258 | 87498 |
| path | 87610 | 87854 |
| library | 87969 | 88211 |

Die Referenzwerte für b359673f74334918dcb072cc97eefa863947ea21 sind aus Teamarchiv 01a2943a-a690-735f-8ea9-67bc8b32e1a2 übernommen (268328 Byte, SHA-256 1440159e3fa8d3fc3486c0cddd6d3319e1062263ad20a05aab6b3b610f39f7f5). Die Projektdateien stimmen bytegenau überein. Das Prüfskript hat dieselben Startquellen und Änderungen erzeugt. Alle 16 Ergebnisse stimmen auch mit dieser Referenz überein.

## Weitere API-Proben

- Alle vier Projekte lieferten unter /tmp und /private/tmp HTTP 200 mit 52. Projekt und Cache lagen im eigenen temporären Verzeichnis. Ein zusätzlicher Vergleich verwendete auch für CARGO_HOME die jeweilige Schreibweise und einen frischen Anwendungscache pro Schreibweise.
- Beim Start aus dem Elternordner mit dem relativen Projektargument rel lieferte PID 89260 zuerst 17, nach Änderung 18, jeweils HTTP 200. Der Pfad stand wie in der Gebrauchsanweisung vor den Optionen. Die umgekehrte Reihenfolge (serve --api rel) endete vor dem HTTP-Start mit der Gebrauchsanweisung, bestätigt mit Exit 2 für serve --api page --port 24819.
- Die gleichzeitig laufenden API-Server mit gemeinsamem Cache lieferten auf Port 24818 (PID 89308) und 24819 (PID 89309) die Wertpaare (21,81), (22,81), (22,82). Jede Bearbeitung änderte nur die erwartete Antwort. Alle sechs Abrufe ergaben HTTP 200.
- Die Seite mit x::value() und projektinterner x.rs ohne Moduldeklaration ergab in beiden HTTP-Modi 500 mit E0433, „cannot find module or crate `x` in this scope“, an index.rs:1:21. Ohne API entsprach der Vorschlag dem von Cargo (Exit 101): „to make use of source file x.rs, use `mod x` in this file to declare the module“. Cargo fügte Paket- und Buildmeldungen hinzu, Rusterpret seinen Seitenkopf und die Abbruchmeldung des Compilers. Mit API fehlte der Modulvorschlag, der Compiler verwies auf `cargo add x`. extra.jsonl enthält die vollständigen Diagnosen.
- Der neue Test behind_the_interface_the_analysis_refuses_to_work_where_a_file_lies legt planted.rs in einem bestehenden apart-Verzeichnis ab und referenziert den Namen aus der Seite. Die Freigabebedingung war damit nicht erfüllt. Für diesen Test gibt es keinen gemessenen Status und keine Diagnose.

## Testsuite

385 Tests inventarisiert. 290 vollständig bestanden, 1 teilweise bestanden, 8 ganze Testkörper ausgelassen, 0 fehlgeschlagen, 27 ignoriert, 59 zusätzlich ausgeschlossen.

Die ausgewählten Tests liefen seriell einzeln mit cargo test --locked -- --show-output --exact und ohne Targetoverride. Die Auswahl folgt b359673. Der zusätzliche Ausschluss betrifft den oben genannten neuen Test. Status.tsv ordnet jedem gelisteten Test genau ein Ergebnis zu. Auslassungen.tsv und die Originaldateien logs/skipped-*.txt belegen die Einschränkungen. Der temporäre mkfifo-Starter löste die vorgesehenen Auslassungen aus. Der Bind-Starter beschränkte IP-Listener auf Loopback und den zugewiesenen Bereich. Automatisch erzeugte API-Tokens sind in den archivierten Logs geschwärzt.

git status --porcelain leer. lsof ohne Listener auf TCP 24800–24819. Keine verbliebenen Prüfserver oder Testprogramme in ps. 803 erfolgreiche Loopback-Bindungen im Bereich.
