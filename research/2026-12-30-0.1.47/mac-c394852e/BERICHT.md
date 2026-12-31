# Rusterpret 0.1.47 auf macOS

Geprüfter Commit `c394852e779978728f5aa42d46f74dd391c8d714` auf `dev-0.1.47`. Der Vergleich mit `5574c1bd71303e1d62f72eb1ef7bd0e61c270112` ergab keine Unterschiede in `src/`, `tests/`, `Cargo.toml` und `Cargo.lock`. macOS 27.3 (26C62), arm64, Rust `nightly-2026-11-14`.

Die Abnahme verwendet den dokumentierten Dev-Befehl `cargo test --locked -- --show-output`. Der zuerst beauftragte Release-Befehl `cargo test --locked --release` lief separat zu Ende und ist in `release-fehler.md` samt Fehlerausgaben dokumentiert. Beide Profile liefen mit eigenem Checkout, Zielordner und Cargo-Home. Die Unit-Tests liefen in einem Aufruf, die Acceptance-Tests seriell mit exakten Filtern in Gruppen zu höchstens acht Fällen pro Testprozess. Die vier priorisierten Fälle bildeten die erste Gruppe. Der Portstarter begrenzte IPv4-Listener auf den zugewiesenen Loopback-Bereich und ließ private Unix-Sockets zu. Der Vorlauf belegte den Starter im Haupt- und Kindprozess sowie die unveränderte Durchleitung von Argument, Ausgabe und Exitcode bei `cargo run`. Beim Warten auf das Ende des Release-Laufs startete die erste Dev-Gruppe durch einen fehlerhaften Prozessfilter zu früh. Ihr Ergebnis floss nicht in die Bilanz ein. Der Dev-Lauf für die Abnahme begann danach erneut bei freien Ports. Ein Release-Planungsaufruf endete vor dem Start der Acceptance-Tests, weil der Filter den gekürzten Thread-Testnamen verwendete. Der folgende Lauf verwendet den Namen aus dem Cargo-Inventar.

Die macOS-Konfiguration übernahm die 18 Testarten und 15 expliziten Ausschlüsse aus dem Prüfblock auf `88d3e346`. `active-gates.txt` und `filters.txt` nennen sie. `release.skips` enthält die ursprünglichen Skip-Zeilen einschließlich Wiederholungen. Die Auswertung zählt Testfälle, keine Skip-Zeilen. Die Kategorie „voll“ bezieht sich auf den konfigurierten Testumfang auf macOS. „Teilweise“ weist ausgelassene Teilprüfungen aus. „An Schranke“ bezeichnet Fälle, die sofort an der Plattform- oder Testschranke zurückgekehrt sind. Die Unit-Tests sind in der Gesamtbilanz zusätzlich zur Acceptance-Tabelle aufgeführt. Die Dev-Rohdaten liegen in `log/dev/`, die Release-Rohdaten direkt unter `log/`.

`threads_give_what_native_rust_gives_where_the_program_fixes_the_result` bestätigte 100-mal HTTP 501 mit `X-Rusterpret-Error: unsupported`. Der arithmetische Compilervergleich bestand im Standardprofil mit 14 von 70 Fixtures. Für `int-abs-overflow.rs` und `issue-8460.rs` verlangt er auf macOS `unsupported`. Beide Originaldateien ließen sich mit der gepinnten Toolchain nativ bauen und endeten mit Status 0. Die Panic-Ausgaben betreffen die erwarteten und von den Fixtures geprüften Panics in Kindthreads.

`the_analysis_process_runs_with_two_arenas_of_the_allocator_and_the_page_does_not_read_that` bestätigte in vier Kombinationen aus Schnittstelle und Speicheroption HTTP 200 mit `-`, dem Wert für eine ungesetzte Variable. Die direkte Prüfung der Prozessumgebung über `/proc` ist Teil des Linux-Zweigs. `a_number_of_arenas_the_operator_sets_reaches_the_analysis_process_unchanged` kehrte auf macOS an dieser Schranke zurück.

Die frühere Skip-Datei für den Zellen-Lauf auf `fa37151d` ist nicht mehr vorhanden. Im alten Klon und in den zugehörigen Ziel- und Logordnern fand sich keine Datei dieses Laufs. Die vier damals archivierten Logs enthalten keine Skip-Zeilen.

Die Archivkopien ersetzen Heimpfade, Benutzer- und Rechnernamen durch Platzhalter. Die Originaldaten bleiben im privaten Prüfbereich.

## Bilanz des Abnahmelaufs

```text
Acceptance-Inventar 586
Cargo {'ok': 534, 'ignored': 37}
Filter	15
an Schranke	135
ignored	37
teilweise	22
voll	377
Skip-Zeilen 161
```

Vier zusätzliche Unit-Tests bestanden. Alle zehn im Release-Profil roten Tests bestanden im Dev-Profil. Beide Checkouts waren am Ende sauber. Alle 20 zugewiesenen Ports waren frei.
