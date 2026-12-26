# Mac-Abnahme Rusterpret 0.1.41

**Abnahme fehlgeschlagen.** Auf macOS 27.3 arm64 beendet sich der installierte Server bei `--analysis-memory 4096` mit Exit 2 vor der Adressausgabe. Der Originaltest am Tag bestätigt den Startfehler. `/var/select/sh` verweist auf /bin/bash (3.2.57). Die Prüfung in Workers::bounded ruft die Shell vor der Ausgabe der Zusage auf. Sie weist die virtuelle Speichergrenze mit „Invalid argument“ zurück. Erwartet war wörtlich:

> rusterpret: `--analysis-memory 4096` is taken, and macOS does not enforce this limit: an analysis process is not bounded here

Speicher.txt enthält die tatsächliche Meldung. Die große statische Variable wird nur unter Linux angefordert. Auf diesem Mac entfielen auch die nachfolgenden Assertions des Tests zur Erholung nach einem abgebrochenen Analyseprozess.

Das offizielle Tag-Objekt 7d56aed5a7771dafded3afcd9b19e50ac65367fd zeigt auf 9652aee37dfeafb77d46fba973020cd77194f59d. Die Paket-VCS-Angabe stimmt in allen drei privaten Cargo-Homes überein. src ist identisch zu 26f28677e9d4c376f9773a12b7fcb00c815d2acd. Der abgetrennte Checkout blieb sauber. Die gepinnte Toolchain ist nightly-2026-11-14 für aarch64-apple-darwin.

Installationen über /bin/sh install.sh --locked und cargo install rusterpret@0.1.41 --locked mit jeweils privatem Installationsziel. install.txt enthält Exitcode, Sekunden und Version. Der Installer verwendet --no-self-update. Rustup meldete die vorhandene Toolchain unverändert. Update im dritten Installationsziel von 0.1.40 auf 0.1.41. Beide Server antworteten am selben Cache mit HTTP 200. Der separate Kaltstart mit leerem Cache erreichte die Adresse nach 8,288 s und die volle erste Antwort nach 8,433 s. Nach dem Edit wechselte die Antwort von 41 auf 42 bei derselben PID. Beide Antworten entsprachen nativem Cargo bytegenau.

36 geprüfte Kombinationen mit inertem Testwert. Die zwölf Namen des Originaltests sowie zusätzlich DYLD_LIBRARY_PATH erhielten in beiden Betriebsarten HTTP 501 mit Variablennamen. Die fünf Kontrollnamen ergaben regulär HTTP 200 mit Inhalt 14 und hinter --api HTTP 501 durch die allgemeine [env]-Regel. Alle API-Antworten waren frei von privaten Pfaden. Die Zeugenbibliothek ist am Tag nur für Linux kompiliert. Ihr Test blieb ungeprüft.

13 HTTP-Vergleiche zu Standardstreams stimmen mit separat kompilierten nativen Programmen überein. Die vollständigen Paare einschließlich mehrerer Aufrufe im selben Fall stehen in errno.jsonl. Bei allen beobachteten Fehlerwerten ergaben Interpreter und natives Rust jeweils errno 9 (EBADF). Der Flush-Fall ergab beiderseits true.

529 eindeutige Integrationsfälle, 365 vollständig bestanden, 13 teilweise bestanden, 115 durch Gates ausgelassen, 35 ignoriert und 1 fehlgeschlagen. Die Zieltests zählen innerhalb der Suite je einmal. Fehler: a_limit_of_memory_bounds_an_analysis_process_and_the_server_keeps_serving.

Gates.txt und Skipzeilen.tsv dokumentieren Auswahl und wirksame Zweige. Die P28/P29/P30-Tests kehren vor der Probe zurück. Der Dokumententest prüft Übersetzungen, Versionsnummer und Toolchain in Installer und README. Der separate Installer-Test prüft die tatsächliche Argumentfolge mit einem Testprogramm.

1031 erfolgreiche protokollierte Bindungen innerhalb 27440–27459. Die vorgeschaltete native Cargo-Probe und ihr Serverkind belegten nachweislich 27458 und 27459. Portabschluss.tsv dokumentiert die anschließende Bindbarkeit aller 20 Ports. Die eigenständigen Produktproben verwendeten feste Ports im selben Bereich.

## Zieltests

- documents_and_installer_stay_in_step — voll
- a_closed_standard_stream_answers_calls_on_it_as_the_native_program — voll
- a_limit_of_memory_bounds_an_analysis_process_and_the_server_keeps_serving — fehlgeschlagen
- closed_standard_streams_answer_like_native_rust — voll
- the_closing_after_a_stop_is_bounded_where_code_of_the_page_runs_in_it — voll
- the_installer_installs_the_toolchain_without_updating_rustup_itself — voll
- what_is_not_built_for_a_standard_stream_is_refused_and_the_rest_is_as_natively — voll
- what_stands_in_the_buffer_of_standard_output_is_logged_when_the_interpreter_stops_a_page — voll
