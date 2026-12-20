# Mac-Nachlauf auf 60769f1

Alle 16 Seiten- und Reloadvergleiche stimmen mit nativem Cargo und dem früheren Lauf auf 7ae7a8c überein. Die Fehlerorte und der interne Symlink ergaben die unten aufgeführten Werte.

Geprüft wurde 60769f1195d552f1d900e6a4ab717581500d4419 aus origin/dev-0.1.25, Paketversion 0.1.24, macOS 27.3 (26C62), Darwin arm64. Die Toolchain nightly-2026-11-14 enthält rustc 1.102.0-nightly (5f4effd57) und Cargo 1.102.0-nightly (ede6cefea).

## Seiten und Neuladen

Normale Seite, reguläres mod, projektinternes #[path] und lokale Bibliothek antworteten jeweils mit und ohne --api zuerst mit 41, nach Bearbeitung im selben Serverprozess mit 52. Alle Seitenabrufe ergaben HTTP 200, alle nativen Aufrufe Exit 0. projects.jsonl enthält die acht PID-Paare. Die Projektdateien stimmen bytegenau mit 7ae7a8cdd956a90fcff97f8c6736e737eaeb0348 überein. Dessen Bericht hat die Team-ID 01a29448-b0e6-75a5-836f-966fcfd6e5d4, das Archiv 01a29448-b2e5-711e-8d55-3ba3068125d7. Die 386 Einträge seines Prüfsummenverzeichnisses wurden verifiziert.

## Fehlerorte und Link

| Fall | Natives Cargo | Seiten-HTTP ohne und mit --api | Strukturiertes Ergebnis über API run |
|---|---|---|---|
| Explizite Panic | Exit 101, index.rs:2:5, nachlauf | 500, runtime/panic, identischer Ort und Text | HTTP 200, innerer Status 500. error.location enthält file=index.rs, line=2, column=5. diagnostics.items ist leer. |
| Fehlende Deklaration für eigenes x.rs | Exit 101, E0433, index.rs:1:21 | 500, diagnostic, gleicher Ort in beiden Modi | HTTP 200, innerer Status 500. error.location enthält index.rs, 1, 21. Separat geprüft wurde diagnostics.items[0] mit file=index.rs, line=1, column=21, end_column=22 und Code E0433. |
| index.rs als Symlink auf eigen.rs im selben Ordner | Exit 0, Wert 73 | 200, Wert 73 in beiden Modi | HTTP 200, innerer Status 200, Wert 73 |

Cargo druckt bei der Panic den Threadkopf und den Backtrace-Hinweis. Das Seiten-HTTP liefert den Ort im Klartext und die Fehlerklasse als Header. Strukturierte Felder liefert der API-Modus. Bei E0433 schlägt Cargo wie das Seiten-HTTP ohne API die Deklaration mod x vor. Mit API erscheint der Hinweis auf cargo add x. Die Seiten-Diagnosen stimmen für jeden Modus bytegenau mit dem Vorbericht überein.

## Testsuite

385 inventarisiert, 288 vollständig bestanden, 1 teilweise bestanden, 6 ganze Testkörper ausgelassen, 0 fehlgeschlagen, 27 ignoriert und 63 zusätzlich ausgeschlossen.

Alle ausgeführten Tests liefen auf dem Kandidaten neu. Die Liste der Testnamen gegenüber 7ae7a8c ist identisch. Basis.tsv dokumentiert den vorigen Umfang. Auswahl-Aenderungen.tsv nennt die gegenüber der Basis zusätzlich ausgelassenen gemischten Fälle. Die Ausführung verwendete einzeln cargo test --locked -- --show-output --exact TESTNAME, seriell, ohne Targetoverride. Eigener Checkout, TMPDIR, CARGO_HOME und RUSTERPRET_CACHE. Der temporäre Bind-Starter erlaubte ausschließlich Loopback im Threadbereich. Der mkfifo-Starter ließ die vorgesehenen FIFO-Tests ihren Auslassungsgrund schreiben.

Status.tsv ordnet jedem Test ein Ergebnis zu. Auslassungen.tsv, Skip-Zuordnung.tsv und die Originaldateien logs/skipped-*.txt dokumentieren die Einschränkungen. Checkout sauber. Keine verbliebenen eigenen Testprogramme oder Server. Kein TCP-Listener auf 26840–26859. 785 erfolgreiche protokollierte Bindungen, alle innerhalb des Bereichs.
