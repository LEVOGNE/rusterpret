# Mac-Release-Abnahme von Rusterpret 0.1.24

Das frisch aus crates.io mit `cargo install rusterpret@0.1.24 --locked` installierte Binary meldete 0.1.24. Paketmetadaten, der explizit aufgelöste Tag `refs/tags/v0.1.24^{commit}` von LEVOGNE/rusterpret und der getestete Checkout ergaben 79e0bb7cef30ea284e0a845ce9913d2ace28f4fb. macOS 27.3 (26C62), arm64, nightly-2026-11-14. Installationsziel, Installationsbuild, Tag-Build, native Referenz und Projektcache lagen getrennt im eigenen Prüfbereich.

## Installiertes Programm

Die lokal bereitgestellte Crate rusterpret-test-faulty 0.1.0 wurde bei leerem Projektcache hinter `--api` vorbereitet. Ein neues 4108 Byte großes Compilerartefakt entstand. Sein Pfad und SHA-256 stehen in Artefakte.tsv. Bei x=35 lieferten natives Cargo und beide HTTP-Aufrufe 42. Das Protokoll zeigt fresh und reused für Version 1. Nach der regulären Änderung von x+7 auf x+8 lieferte derselbe Serverprozess 74613 erneut HTTP 200 und jetzt 43, ebenso der native Wiederholungslauf. Version 2 wurde frisch vorbereitet.

Der Aufruf mit x=0 löste in der eigenen Crate eine gewöhnliche Index-Panic aus. Die Seite verarbeitete ausschließlich Zahlen. Der GET meldete HTTP 500, der API-Aufruf HTTP 200 mit eingebettetem Status 500 und Fehlerart index. HTTP-Body, run.body, run.printed, strukturierter Fehler, API-Log und Serverlog enthielten den Pfad unter <cargo-home>. Beide Schreibweisen des synthetischen Cargo-Home fehlten in allen geprüften Ausgaben. Die lokale Cargo-Quelle verwendete /private/tmp, der Prozess /tmp. Beide verwiesen auf denselben selbst angelegten Ordner.

## Tag-Suite

Cargo lief mit `test --locked -- --show-output --exact <Testname>`, seriell und ohne Targetvorgabe, mit synthetischem Home und auf Loopback begrenztem Teststarter. Auswahlbasis war das Teamarchiv 01a2936a-99ea-70af-a414-215638d0f069. Zwei neue Namen wurden nach derselben Auswahlregel ausgelassen, ein Kandidatentest entfiel. Der temporäre mkfifo-Ersatz ließ die FIFO-Voraussetzung kontrolliert scheitern.

```
ok	290
teilweise bestanden	1
Testkörper ausgelassen	8
FEHLER	0
ignoriert	25
zusätzlich ausgeschlossen	58
```

Status.tsv führt jeden gelisteten Test einmal auf. PID-Auslassungen.tsv ordnet die Originaldateien unter logs/ zu. list und ignored enthalten die Cargo-Prüflisten.

774 erfolgreiche Bindungen in der Suite auf [23520, 23521, 23522]. Produktprobe 127.0.0.1:23539. Keine verbliebenen Listener oder eigenen Testserver. Checkout sauber. 9 PID-Dateien.
