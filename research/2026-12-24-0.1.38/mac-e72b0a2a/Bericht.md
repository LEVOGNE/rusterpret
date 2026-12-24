# Mac-Prüfung dev-0.1.38

Commit `e72b0a2ac75fce0357f3fa56890d423683755199`, natives aarch64-apple-darwin, nightly-2026-11-14. Privat ausgecheckt und ohne Commit geprüft.

## Prüferfälle

| F22 und Mischprofile | Ergebnis |
|---|---|
| `crate-off` | 7/7 Cargo-gleich |
| `library-never-on` | 7/7 Cargo-gleich |
| `strings-strsim-off` | 7/7 Cargo-gleich |
| `profile-off-flag-on` | 7/7 Cargo-gleich |
| `page-off-profile-on-flag-off` | 7/7 Cargo-gleich |
| `flag-without-value` | 7/7 Cargo-gleich |
| `flag-joined-without-value` | 7/7 Cargo-gleich |
| `flag-long-without-value` | 7/7 Cargo-gleich |
| `flag-long-joined` | 7/7 Cargo-gleich |
| `cfg-named-like-the-flag` | 7/7 Cargo-gleich |
| `debug-assertions-flag` | 7/7 Cargo-gleich |
| `all-on-but-debug-assertions-off-in-the-flags` | 7/7 Cargo-gleich |
| `other-opt-level` | HTTP 501, abweichender opt-level bei unterschiedlichen Überlaufprüfungen |

F19 prüfte vier Manifestzustände (Folge A, B, A, B) in Server-PID 62739.

| Stand | Paket mit ausgeschalteter Überlaufprüfung | cargo run | HTTP |
|---|---|---|
| 0 | m | `1 44 44` | 200 |
| 1 | l | `panic` | 500 |
| 2 | m | `1 44 44` | 200 |
| 3 | l | `panic` | 500 |

## Einzelne Originaltests

- `overflow_checks_that_differ_beside_crates_rustflags_and_opt_levels_answer_as_cargo_run_or_are_refused` — voll.
- `a_running_server_follows_a_change_between_two_states_with_other_overflow_checks` — voll.
- `an_instance_two_libraries_share_whose_vtable_has_a_check_answers_as_cargo_run_or_is_refused` — voll.
- `deep_random_overflow_checks_per_instance_answer_as_cargo_run_or_are_refused` — separater Pflichtlauf bestanden, in der normalen Suite ignoriert.

F20 `instanced-dyn-a-off` ergab HTTP 501. Zwei Bibliotheken teilen sich eine generische Instanz mit unterschiedlichen Überlaufprüfungen.

F20 `instanced-dyn-b-off` ergab HTTP 501. Zwei Bibliotheken teilen sich eine generische Instanz mit unterschiedlichen Überlaufprüfungen.

## Zufallsvergleich

Seed 20261224. Alle 100 Fälle und 209 Stände abgeschlossen. 193 Stände Cargo-gleich, 16 begründete HTTP 501, 0 abweichend, 0 unvollständig. Elf Ablehnungen betrafen unterschiedliche Optimierungsstufen, fünf eine geteilte generische Instanz. Zufallsstaende.jsonl enthält die genauen Meldungen.

## Defensive Suite

504 eindeutige Testnamen. 340 voll, 14 teilweise, 114 ausgelassen, 35 ignoriert, 1 fehlgeschlagen. Hauptprogramm mit 0 Unit-Tests. Der separate Zufallslauf ist einer der ignorierten Einträge. Die drei gezielten aktiven Tests sind im Inventar enthalten.

T1 wurde durch fs-race und Include-Linktausch durch fs-links ausgelassen. Die tatsächlichen Skipzeilen stehen im Archiv.

Dokumententest `documents_and_installer_stay_in_step`, tests/acceptance.rs:10861:13.

```text
assertion `left == right` failed: docs/de/CHANGELOG.md: headings differ from CHANGELOG.md
  left: [1, 41, 455]
 right: [1, 42, 462]
```

## Ports

1069 erfolgreiche Bindungen in 21940–21959 bei 1071 protokollierten Versuchen. Am Ende ließen sich alle 20 Ports auf IPv4 und IPv6 binden und abhören.
