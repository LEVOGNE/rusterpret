# macOS-Abnahme für dev-0.1.47, Schritt 6

Bestanden auf fa37151dfcb0784235fbaf6554e72e80f371483b. Die beiden Remote-Zweige dev-0.1.47
und wip-0.1.47-threads zeigen auf diesen Commit. Die Prüfung deckt Schritt 6 der Anleitung
„Checking a Mac by hand“ ab. Der private Checkout war vor und nach der Prüfung sauber.

macOS 27.3 (26C62), arm64, Apple M5 Max. Gepinnt war nightly-2026-11-14.
Der Vorlauf belegt rustc und Cargo aus einem privaten Arbeitsverzeichnis außerhalb des Checkouts.

| Debug-Filter | Ausgabe | Exit |
| --- | --- | --- |
| the_rows_of_threads_are_rows_on_linux_only | 1 passed, 0 failed, 0 ignored | 0 |
| threads_give_what_native_rust | 1 passed, 0 failed, 0 ignored | 0 |
| thread_locals_answer_like_native_rust | 1 passed, 0 failed, 0 ignored | 0 |
| a_page_prints_what_the_native_program_prints | 1 passed, 0 failed, 0 ignored | 0 |

Jeder Filter traf genau einen Test. Die vier Befehle liefen nacheinander mit --locked und
zusätzlich --nocapture. Es gab keine Skip-Zeilen. Die macOS-Verzweigung des Thread-Tests prüft
25 Fälle mit vier Eingaben. Jede der 100 Antworten muss 501 mit X-Rusterpret-Error: unsupported
liefern. Die beiden folgenden Tests vergleichen thread-lokale Werte und Programmausgabe mit nativem Rust.

Der Vergleich verwendet das veröffentlichte Paket 0.1.46 aus crates.io und den Release-Build
aus dem Checkout. Die Paketmetadaten stimmen mit dem Commit des Tags v0.1.46 überein.
Beide Binaries melden 0.1.46, weil das Manifest am Kandidatencommit diesen Versionsstand trägt.
Die Binärdateien haben verschiedene SHA-256-Prüfsummen, siehe binary-before.txt und binary-after.txt.

Für beide Binaries lief das unveränderte steps.py auf 127.0.0.1:28277 mit je einem eigenen Seiten- und
Cache-Verzeichnis. Die ersten sechs Zeilen stimmen bytegenau überein. Jede Seite wurde zweimal mit
HTTP 200 beantwortet. Nur die letzte Zeile mit dem Serverlog-Ende blieb aus dem Vergleich.

| Seite | Schritte je Abruf | Antwortinhalt |
| --- | ---: | --- |
| fib.rs | 219384 | 6765 |
| output.rs | 16828 | 7 |
| local.rs | 8765 | 10 [0, 1, 2, 3, 4] 3 |

Der private Starter begrenzte IP-Bindungen auf 127.0.0.1:28260–28279. Der Vorlauf prüfte
Festport, Port 0, private relative Unix-Sockets im Haupt- und Kindprozess und abgelehnte Bindungen.
Der Kindprozess erhielt die Begrenzung über den kompilierten Starter. Der erste Vorlauf
endete vor jedem Test mit „Permission denied“, da der kopierten Starterdatei das Ausführungsbit
fehlte. Nach chmod lief der Vorlauf vollständig durch. Der Portnachweis enthält neun erfolgreiche
Bindungen einschließlich der vier Vorlaufbindungen. Bei der Endkontrolle waren alle 20 Ports für
TCP und UDP frei. Installations-, Build- und Messverzeichnisse lagen im privaten Arbeitsordner.

Das Archiv enthält redigierte Protokolle, Befehle, Exit-Codes, Bindungsnachweise und die Skripte
unter tools/. Die Prüfung hat keine Dateien im Checkout geändert.
