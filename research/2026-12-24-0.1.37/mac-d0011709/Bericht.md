# macOS-Prüfung für Rusterpret 0.1.37

Geprüft wurde d0011709287c38c75880dd387d2e468f15ba0433 auf macOS 27.3 (aarch64-apple-darwin), mit nightly-2026-11-14 und natürlichem Hostziel. Der private Checkout war vor und nach der Suite sauber. Vergleichsbasis war 92df72f8256897412c598b9c1845cb297b949bc3. Der Diff umfasst Produktcode in src/main.rs, Integrationstests, Dokumentation und Recherchedateien. diff.tsv enthält die Dateibilanz.

## Ergebnis

cargo test --locked -- --show-output endete mit Exit 1. 491 eindeutige Integrationsfälle, davon 114 ausgelassen, 1 fehlgeschlagen, 34 ignoriert, 13 teilweise, 329 voll. Das Unit-Testprogramm meldete null Fälle. Alle gezählten Ergebnisse stammen vom Zielstand. faelle.tsv enthält das endgültige Inventar, raw die Einzelausgaben, skips und einzel die originalen Skipzeilen. Die beiden regulären Cargo-Home-Includes wurden in privaten Projekten zusätzlich in beiden Betriebsarten geprüft und je einmal gezählt.

## Portschutz

Der Vortest protokollierte 24578 im Testprozess und 24579 im Serverkind. Der native Cargo-Vortest gab wie erwartet „probe abc“ und Exit 17 zurück. 940 protokollierte erfolgreiche Bindungen lagen im zugewiesenen Bereich 24560 bis 24579. Am Ende ließen sich alle 20 Ports auf IPv4- und IPv6-Loopback binden.

## F14

Cargo lief nach cd -L mit explizitem logischem PWD. pwd -L, kanonischer Pfad, native Ausgabe und HTTP-Antwort stehen in f14.jsonl.

- var, logischer Startpfad `/var/tmp/rusterpret-f14-a1q28gjy/projekt-var`. Cargo gab `/var/tmp/rusterpret-f14-a1q28gjy/projekt-var` mit Exit 0 aus. Rusterpret antwortete mit HTTP 200 und `/var/tmp/rusterpret-f14-a1q28gjy/projekt-var`.

- alias, logischer Startpfad `/var/tmp/rusterpret-f14-a1q28gjy/lokaler-alias`. Cargo gab `/var/tmp/rusterpret-f14-a1q28gjy/lokaler-alias` mit Exit 0 aus. Rusterpret antwortete mit HTTP 200 und `/var/tmp/rusterpret-f14-a1q28gjy/lokaler-alias`.

- `pwd_of_a_page_is_what_cargo_run_gives_through_a_link_and_with_a_value_of_env` — voll.

- `no_variable_a_page_can_ask_for_names_the_folder_cargo_runs_in` — ausgelassen.

- `a_snapshot_is_for_its_owner_alone_and_the_next_start_removes_what_a_killed_server_left` — ausgelassen.

- `behind_the_interface_an_included_file_swapped_for_a_link_before_cargo_reads_it_is_refused` — ausgelassen.

Die Original-PWD-Probe vergleicht den lokalen Link sowie erzwungenes und einfaches PWD aus der Cargo-Konfiguration. Der Variablenkatalog ist insgesamt durch isolation-probe gesperrt. Der Snapshot-Test hat nur ein gemeinsames Eingangsgate für Abbruch, Berechtigungsprüfung, Geheimnisprobe und Bereinigung. process-control hat ihn auch allein vor dem Aufbau beendet. Beim Dateiaustausch haben fs-links und fs-race jeweils allein vor dem Aufbau gegriffen. Beide Testkörper bleiben auf macOS ungeprüft.

## F12

Der Originaltest ist voll. Er vergleicht pro Lage HTTP-Status und den relativ zum privaten Testverzeichnis normalisierten Inhalt mit Cargo. Die nativen Originalausgaben stehen in f12-native.

| value | relative | Cargo-Exit | HTTP | Gemeinsames normalisiertes Ergebnis |
|---|---|---:|---:|---|
| Projekt | Elternordner | 0 | 200 | `1 <Projektwurzel>/site/data/x` |
| Elternordner | Projekt | 0 | 200 | `1 <Projektwurzel>/data/x` |
| Cargo-Home | Projekt | 0 | 200 | `1 <Projektwurzel>/data/x` |
| Projekt | Cargo-Home | 0 | 200 | `1 <Projektwurzel>/site/data/x` |

## Fehler und offene Prüfungen

- `documents_and_installer_stay_in_step`. thread 'documents_and_installer_stay_in_step' (13677217) panicked at tests/acceptance.rs:10855:13:
assertion `left == right` failed: docs/de/CHANGELOG.md: headings differ from CHANGELOG.md
  left: [1, 41, 454]
 right: [1, 41, 455]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

Der Dokumententest bricht bei der deutschen Überschriftenzahl ab. Im englischen CHANGELOG.md kam in Zeile 29 die Überschrift zum Review von 0.1.37 hinzu. Alle fünf Übersetzungen haben 454 Überschriften dritter Ebene, das Original hat 455. dokumentform.tsv enthält die unabhängige Strukturzählung. Der Originaltest erreicht die spätere Platzhalterprüfung in diesem Lauf nicht.

Die offene Releasevorlage in CHANGELOG.md enthält `@DATE@` (Zeile 13), `@TESTS@` (Zeile 56), `@MEASURED@` (Zeile 60), `@FULL@` (Zeile 64), `@REVIEW@` (Zeile 66), `@MAC@` (Zeile 68). Die übrigen offenen Fälle und Teilzweige sind im Inventar und in den Skipdateien ausgewiesen.
