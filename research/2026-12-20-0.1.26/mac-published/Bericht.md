# Mac-Abnahme v0.1.26

Der offizielle Tag refs/tags/v0.1.26, der saubere Checkout und die VCS-Metadaten des frisch mit cargo install rusterpret@0.1.26 --locked installierten Pakets stimmen auf 7470c3c0be4200a74ff631f8cb1f76ac63316b9c überein. Das installierte Binary meldet rusterpret 0.1.26. macOS und gepinnte Toolchain sind in platform dokumentiert.

## Installiertes Binary

Seitenänderung vor und nach Reload (Phase, PID, HTTP-Status, Wert): [('initial', 42805, 200, '42'), ('reload', 42805, 200, '43')]. Neun Reload-Paare stimmten mit nativem Cargo überein. Seite, mod, relativer #[path] und lokale Bibliothek lieferten mit und ohne API erst 42 und danach 43. Der absolute Modulpfad auf die eigene Datei im bedienten Ordner lieferte ohne API dieselben Werte. Mit API wurde er mit HTTP 500 und diagnostic abgelehnt.

Die Crate aus der lokalen Verzeichnisquelle lieferte nativ und über die API-fähige Serverinstanz Macprobe 42. Ihre gewöhnliche Panic meldete Macprobe-Panic und <cargo-home>/vendor/macprobe-0.1.0/src/lib.rs:2:15. Die native Ausführung endete mit 101, die HTTP-Seite mit 500. Der API-Aufruf antwortete mit HTTP 200 und eingebettetem Status 500. Einzelbelege stehen in probes.jsonl.

## Suite am Tag

Für 389 gelistete Tests wurde die Auswahl des Kandidaten 38c378e wiederholt. Jeder ausgewählte Test lief mit cargo test --locked -- --show-output --exact TESTNAME und ohne Targetoverride. Die Einzelergebnisse stehen in Status.tsv, die PID-Auslassungsdateien unter logs/.

- ok: 279
- ignoriert: 28
- zusätzlich ausgeschlossen: 18
- ausgeschlossen: 61
- Testkörper ausgelassen: 2
- teilweise bestanden: 1
- Fehlgeschlagen: 0

Dokumentationstest documents_and_installer_stay_in_step: ok.

761 erfolgreiche Loopback-Bindungen lagen in 25900–25919. Bei Abschluss waren alle 20 TCP-Ports ohne Listener. Git-Status nach dem Lauf sauber.

Die Auswahl der Testnamen stimmt mit dem Kandidatenarchiv 01a294f3-01c0-74d9-b18a-b7153bb6c4b2 überein.

## Vom Testprogramm protokollierte Auslassungen

- a_configuration_of_cargo_that_takes_in_other_files_is_refused_before_cargo_reads_them-skipped-44645.txt — the test not run on this platform: it needs named pipes, and mkfifo fails here: No such file or directory (os error 2)
- a_file_of_cargo_larger_than_the_most_that_is_read_is_refused_and_not_taken_into_memory-skipped-44955.txt — memory part not run on this platform: the peak of the server is read from /proc
- a_newer_state_of_the_project_ends_the_cargo_of_the_older_one-skipped-50885.txt — the test not run on this platform: it needs named pipes, and mkfifo fails here: No such file or directory (os error 2)
