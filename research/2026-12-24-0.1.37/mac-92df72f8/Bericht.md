# macOS-Prüfung für Rusterpret 0.1.37

Prüfstand 92df72f8256897412c598b9c1845cb297b949bc3, dev-0.1.37. cargo test --locked -- --show-output endete mit Exit 1.

## Ergebnis

487 eindeutige Integrationsfälle. Herkunft: 152 ausgeführt, 299 übernommen, 36 übersprungen. Ergebnis: 325 voll, 114 ausgelassen, 34 ignoriert, 13 teilweise, 1 fehlgeschlagen. Das Unit-Binary enthält null Tests. Die Vortests und die PWD-Ergänzung zählen separat.

Von den ausgelassenen Originalfällen wurden 2 vor dem Aufruf ausgespart. Bei 112 erreichte der Aufruf ein Gate für den gesamten Test. Einzelne Skipzeilen und Gründe stehen unverändert in skips/, die Anzahlen pro Art in gate-arten.tsv. faelle.tsv verknüpft Herkunft und Ergebnis je Fall. Die Hostausnahme des Snapshot-Tests ist separat gezählt.

## Wechsel des Prüfstands

Vorläufer 016756a4423d277bc7a5c27a11a9b564940b7c87. In einem privaten, sauberen Checkout wechselte der Stand nach 54 erfassten Einträgen. Der unvollständige erste Suiteaufruf wurde gestoppt. Produktquellen, Buildskript, Toolchain, Cargo-Eingaben, übrige Testhilfen und Fixtures blieben identisch. Geändert wurden zwei Originaltestkörper bzw. deren Auswahl (ein neuer Test, ein erweiterter), Dokumentation und Recherchedateien. Für die abgeschlossenen Übernahmen wurden die Funktionskörper verglichen. Belege in wechsel, uebernahme.tsv und git-objekte. Die Ignore-Auswahl stammt aus der neuen libtest-Liste. Keine Ergebnisse aus 0.1.36 übernommen.

Zweiter Wechsel von 9400298e7ad81299b63135add29a5ddf937dc2d4 auf 92df72f8256897412c598b9c1845cb297b949bc3. Auch hier ist der Produktcode identisch. In tests/acceptance.rs wurde ausschließlich der neue Instanced-Block ergänzt. Nach dessen Abzug sind die vorherigen Testquellen bytegleich. 50 aufgerufene Fälle stammen von 016756a4, 249 von 9400298e. Die geänderten Dokumente sind eine Eingabe des Dokumententests, der auf dem Zielstand erneut lief. Der frühere Lauf zählt separat. Die übrigen verwendeten Eingaben sind gleich. uebernahme2.tsv nennt Herkunft und Prüfsumme für jeden übernommenen Testkörper.

## Auswahl auf Darwin

Gegenüber dem Referenzstand bbd8773eb9ab3baaaec5dd9c95efe06fc5c98a59 sind elf Testfunktionen hinzugekommen. Neun gab es schon auf 016756a4, darunter der zusätzliche ignorierte Kaltstartfall. Auf 9400298e kam der Variablentest hinzu, auf 92df72f8 der Profilvergleich zur Überlaufprüfung. Der geänderte Fall zu reservierten Namen ist bereits Teil der Suite.

- `flags_and_variables_of_a_configuration_in_the_project_above_it_and_in_the_cargo_home_answer_as_cargo_run` — voll, übernommen. Drei Konfigurationsorte in zwei Betriebsarten, Vergleich mit nativem Cargo.

- `a_change_of_the_manifest_keeps_the_analysis_running_and_the_folder_a_page_reads_as_its_own` — voll, übernommen. PWD und Kindprozess nach zwei Manifeständerungen. Separater Aliasbeleg in var-pwd.

- `no_variable_a_page_can_ask_for_names_the_folder_cargo_runs_in` — ausgelassen, übersprungen. Im Original gemeinsam mit privaten Pfadproben, ohne Zweigschalter. Reguläres PWD separat belegt.

- `with_a_snapshot_of_its_configuration_cargo_plans_the_units_it_plans_without_it` — teilweise, ausgeführt. Darwin überspringt list per continue. snapshot-fixtures protokolliert die beobachteten regulären Projekte.

- `a_variable_written_under_env_while_cargo_waits_reaches_no_process_cargo_starts` — ignoriert, übersprungen. Darwin-ignore vor dem Körper. Im Körper zusätzlich isolation-probe und fifo.

- `a_secret_of_the_configuration_of_cargo_stays_out_of_answers_logs_and_what_is_left_in_the_cache` — ausgelassen, übersprungen. Untrennbare Geheimnis- und Cache-Ausleseprobe ohne Gate.

- `cold_start_a_configuration_above_the_cache_and_not_above_the_project_refuses_the_project` — ignoriert, übersprungen. Kaltstartfall ausdrücklich mit #[ignore] markiert.

- `overflow_checks_that_differ_between_a_page_and_its_library_are_refused_where_each_instance_would_follow_its_own_crate` — voll, ausgeführt. Acht Profile mit je 16 Aufrufen. Die nativen Originalausgaben stehen in instanced-*.stdout.

- `the_test_control_ends_the_processes_of_an_area_it_stops_and_no_others` — ausgelassen, ausgeführt. process-control beendet den Test vor dem Aufbau der Prozessgruppe.

- `the_budget_of_quick_follows_the_last_calm_run_and_only_quick` — voll, ausgeführt. Sechs Budgetfälle und Regel für ruhige Läufe.

- `a_prune_leaves_the_folder_another_prune_is_removing` — voll, übernommen. Eigene Testsperre und reguläre Dateien im privaten Cache.

- `a_project_cannot_hand_the_settings_of_rusterpret_to_its_processes` — ausgelassen, übernommen. isolation-probe beendet den gesamten Test. Statisch belegt: Die Prüfung von [env] weist alle Namen mit dem Präfix RUSTERPRET_ zurück, einschließlich RUSTERPRET_CALLS_STOOD.

## Überlaufprüfungen pro Crate

Auf aarch64-apple-darwin lief der native Cargo-Vergleich mit opt-level 0 und 3 sowie allen vier Paarungen der Überlaufprüfungen. Bei gleichen Einstellungen verglich der Originaltest je Aufruf Ergebnis oder Panic, bei unterschiedlichen Einstellungen prüfte er je Aufruf HTTP 501 samt Benennung beider Einstellungen. Die 128 Antworten gehören zu einem einzigen Test. Für opt-level 0, Seite an und Bibliothek aus ergab die native Ausgabe bei Aufruf 1 und 2 jeweils 44. Die vollständige Ausgabe dieses Profils lautet:


```text
0 panic
1 44
2 44
3 panic
4 44
5 44
6 panic
7 44
8 44
9 panic
10 64
11 panic
12 44
13 44
14 -128
15 2
```

## macOS und Portschutz

rustc 1.102.0-nightly (5f4effd57 2026-11-13)
binary: rustc
commit-hash: 5f4effd579500175af844241eb179e756190f1e7
commit-date: 2026-11-13
host: aarch64-apple-darwin
release: 1.102.0-nightly
LLVM version: 23.1.5
cargo 1.102.0-nightly (ede6cefea 2026-11-11)
release: 1.102.0-nightly
commit-hash: ede6cefea9731cb595942338824c2f9a610b8189
commit-date: 2026-11-11
host: aarch64-apple-darwin
libgit2: 1.9.6 (sys:0.21.0 vendored)
libcurl: 8.14.1 (sys:0.4.90+curl-8.21.0 system ssl:LibreSSL/3.3.6 (SecureTransport))
ssl: OpenSSL 3.6.3 9 Jun 2026
os: Mac OS 27.3.0 [64-bit]
ProductName:		macOS
ProductVersion:		27.3
BuildVersion:		26C62

Festport-Vortest über den Starter bis zum Serverkind auf 20918/20919, native Cargo-Ausgabe „probe apple“, Exit 17. 930 erfolgreiche Bindungen im Bereich 20900–20919. Portabschluss für alle 20 Ports auf beiden Loopback-Adressen. Prüfkopie nach der Suite sauber.

Die ergänzende PWD-Probe auf dem Vorläufer nutzte /var/tmp und eine reguläre eigene Seite. Der identische Produktstand antwortete vor und nach zwei regulären Manifeständerungen dreimal mit HTTP 200 und dem kanonischen /private/var/tmp-Projektpfad. pgrep -P am eigenen Server zeigte dabei denselben Kindprozess. Die genauen Werte stehen in var-pwd.

## Fehlgeschlagene Fälle

- `documents_and_installer_stay_in_step`. Das vollständige Originalprotokoll steht unter raw/documents_and_installer_stay_in_step.log.


```text
thread 'documents_and_installer_stay_in_step' (13270005) panicked at tests/acceptance.rs:10892:9:
CHANGELOG.md: a placeholder was left in the text
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

## Offen

Die vollständig ausgelassenen und ignorierten Originaltests sowie die nicht ausgeführten Teilzweige bleiben offen. Die Dokumentationsplatzhalter stehen mit Zeilennummern in platzhalter.
