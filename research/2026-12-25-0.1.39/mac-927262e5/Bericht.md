# Mac-Prüfung für dev-0.1.39

Commit 927262e5aa32141726a38293be4cff3882289f3c. Gegen 7349f08f änderten sich src/main.rs (+41/−24) und tests/acceptance.rs (+119/−5). Der native Host war aarch64-apple-darwin mit nightly-2026-11-14. Cargo.toml nennt 0.1.38. Vor dem Start war kein Prozess dem gestoppten Auftrag eindeutig zuzuordnen. Checkout, Build, Cache und alle Ergebnisdateien wurden für diesen Lauf frisch angelegt.

## Originaltests

- a_shared_instance_answers_the_same_at_a_second_start_and_after_a_change_that_compiles_nothing — vollständig.
- an_instance_two_libraries_share_that_hands_out_a_function_pointer_with_a_check_answers_as_cargo_run — vollständig.
- an_instance_two_libraries_share_that_reaches_a_method_through_a_vtable_answers_as_cargo_run — vollständig.
- an_instance_two_libraries_share_whose_vtable_has_a_check_answers_as_cargo_run — vollständig.
- an_instance_two_libraries_share_with_other_overflow_checks_answers_as_cargo_run — vollständig.
- the_marks_read_for_the_choice_of_a_shared_instance_are_those_of_cargo_build_in_the_project — vollständig.
- the_wrapper_asked_for_the_marks_writes_a_note_and_starts_no_compiler — vollständig.

Die zwei zusätzlichen Serien stehen in wiederholung, die dritte Ausführung im Suite-Inventar. Der Markierungstest prüft acht Cargo-Projekte je Durchlauf. Beim regulären Geschwisterpfad ist „leads outside the served folder“ vorgeschrieben. Der Neustarttest prüft die erste Antwort, einen reinen Manifestkommentar im laufenden Server und den zweiten Serverprozess. F-C wurde nur im normalen Aufrufpfad erfasst.

| Variante | Server-PIDs | Cargo je Start | HTTP je Start | Übereinstimmung |
|---|---|---|---|---|
| instanced-dyn-a-off | 42321, 43728, 80314 | '1 1 44\n', '1 1 44\n', '1 1 44\n' | 200, 200, 200 | 3/3 |
| instanced-dyn-b-off | 42438, 43850, 80449 | 'panic\n', 'panic\n', 'panic\n' | 500, 500, 500 | 3/3 |
| instanced-pointer-a-off | 41818, 43363, 79957 | '1 1 44\n', '1 1 44\n', '1 1 44\n' | 200, 200, 200 | 3/3 |
| instanced-pointer-b-off | 42103, 43508, 80089 | 'panic\n', 'panic\n', 'panic\n' | 500, 500, 500 | 3/3 |
| instanced-two-la-off | 42550, 43960, 80565 | 'panic\n', 'panic\n', 'panic\n' | 500, 500, 500 | 3/3 |
| instanced-two-lb-off | 42652, 44070, 80671 | '1 1 44\n', '1 1 44\n', '1 1 44\n' | 200, 200, 200 | 3/3 |
| instanced-vtable | 42212, 43619, 80204 | 'panic\n', 'panic\n', 'panic\n' | 500, 500, 500 | 3/3 |

Eigenes Projekt mit den Eingaben 89 und 181, Profilwechsel a/b/a im selben Server.

- PID 44755, Profil a, Cargo '182 182 14\n', HTTP 200, Gleichheit True.
- PID 44755, Profil b, Cargo 'panic\n', HTTP 500, Gleichheit True.
- PID 44755, Profil a, Cargo '182 182 14\n', HTTP 200, Gleichheit True.

## Separater Zufallsvergleich

RUSTERPRET_CASES=100 RUSTERPRET_SEED=3 cargo test --locked --test acceptance deep_random_overflow_checks -- --ignored --nocapture

100 beobachtete Fälle, 217 Profilstände. 201 Cargo-gleich, 16 501.
deep38: seed 3, 217 states of 100 cases in 198.018680792s: 201 compared with cargo run, 16 refused with a known reason, 0 in a third state

Wörtliche Ablehnungsgründe

- 16 × rusterpret: the project asks for what this version does not prepare:

  a package of the project has other overflow checks than the page and another opt-level than a crate beside it, which this version does not follow per instance yet: give every package the opt-level of the page

Rusterpret prepares dependencies from crates.io with cargo check, which runs no code of theirs, and refuses before that what would run natively.

Bei einer erkannten 501 überspringt der Originaltest den nativen Aufruf für diesen Stand. Zu Abweichungen enthalten random, profile.jsonl und Zufallsantworten.jsonl die Fallnummer, Profile, Cargo-Ausgaben und HTTP-Antworten.

## Defensive Suite

511 eindeutige Acceptance-Fälle. 114 ausgelassen, 348 vollständig, 35 ignoriert, 14 teilweise.
Dokumenten- und Installertest documents_and_installer_stay_in_step — vollständig.


Die Gate-Liste ist bytegleich mit dem Vorlaufarchiv 01a2a8b2-c370-7687-abd5-297b7268f6a6. Die geänderte Prüfung reservierter Einstellungen endet am Gate isolation-probe. Beide Include-Rennen kehren vor dem Versuchsaufbau zurück. Die Originalfälle verwenden die dokumentierten Kategorien und protokollieren ihre Rücksprünge in Skipzeilen.tsv. Der Snapshot-Test lässt unter Apple den Teilfall list ohne Logzeile aus. Das Inventar zählt jeden Zieltest einmal.

Die Festportprobe protokollierte den Testprozess auf 27978 und sein Serverkind auf 27979. Die native Cargo-Probe gab „Cargo-Probe ok“ mit Exitcode 7 für das Argument festport aus. Alle erfolgreichen Bindungen lagen zwischen 27960 und 27979. Nach Abschluss waren alle 20 Ports auf beiden Loopback-Adressen frei.

Der Git-Checkout war vor und nach dem Lauf sauber. Es wurde kein Commit erstellt.

Alle 100 Fälle wurden bis einschließlich Fall 99 abgearbeitet. 201 Profilstände Cargo-gleich, 16 begründete HTTP 501, 0 abweichende und 0 unvollständige Stände.

Beim Neustarttest lautete die native Ausgabe 'panic\n'. Die HTTP-Statuscodes vor und nach dem Manifestkommentar sowie nach dem Neustart waren 500, 500, 500. Die vollständigen Antworten stehen in Neustart.jsonl.

Die Suite meldete 0 fehlgeschlagene Fälle. 130 wirksame Skipzeilen stehen im Archiv. Zwei Bindungsversuche auf einen bereits belegten Port wurden abgewiesen. Der separate Befehl cargo test --locked --doc meldete „no library targets found in package `rusterpret`“. Der Dokumenten- und Installertest im Acceptance-Inventar bestand.
