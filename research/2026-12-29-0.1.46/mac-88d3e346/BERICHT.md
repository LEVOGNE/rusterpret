# Rusterpret dev-0.1.46 auf macOS

Geprüfter Commit `88d3e34622d113284fb12da454d186cb2e91a1b1`. Privater Checkout, Debug-Acceptance, macOS 27.3 arm64, gepinnte Toolchain `nightly-2026-11-14`.

## Einzelaufrufe

Jeweils `cargo test --locked --test acceptance -- TEST --exact --nocapture`. Die Zeilen beziehen sich auf `tests/acceptance.rs`. Bei einem Linux-Gate zählt libtest den frühen Rücksprung als bestanden, obwohl er keinen Testkörper ausführt.

| Test | Abdeckung auf macOS | Exit und libtest |
|---|---|---|
| `the_limit_of_memory_bounds_cargo_and_its_compilers_and_a_failure_under_it_says_so` | Linux-Gate, Zeilen 39549–39550 | 0. test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 573 filtered out; finished in 0.00s |
| `a_standard_library_that_is_not_prepared_under_the_limit_of_memory_says_so_and_is_prepared_later` | Linux-Gate, Zeilen 39701–39702 | 0. test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 573 filtered out; finished in 0.00s |
| `a_page_opens_as_many_files_as_the_native_program_and_the_server_keeps_a_reserve` | teilweise. Nativer Dateivergleich, lsof und parallele Requests bestanden. Exakte RLIMIT-Werte der Prozesse nur unter Linux, ab Zeile 12449 | 0. test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 573 filtered out; finished in 37.68s |
| `a_hard_limit_of_open_files_that_leaves_no_reserve_is_said_at_the_start` | Linux-Gate, Zeile 12467 | 0. test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 573 filtered out; finished in 0.00s |
| `cargo_and_the_analysis_process_run_under_the_soft_limit_raised_by_the_reserve` | Linux-Gate, Zeile 12739 | 0. test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 573 filtered out; finished in 0.00s |
| `the_program_holds_one_unsafe_block_the_two_calls_for_the_limit_of_open_files` | vollständig. Strukturprüfung der rlimit-Aufrufe | 0. test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 573 filtered out; finished in 0.04s |
| `a_run_an_ended_server_of_the_same_process_number_left_is_not_read` | ausgefiltert. Frühere Referenz 5adb838b, Teamarchiv 01a2c03b-b70c-761f-a5e4-d040fa220810, bytegleicher Testkörper | – |
| `a_page_of_a_session_of_the_playground_opens_as_many_files_as_the_native_program` | Linux-Gate, Zeile 14665 | 0. test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 573 filtered out; finished in 0.00s |
| `a_page_of_a_session_of_the_playground_reads_the_path_of_its_folder_as_about_names_it` | Linux-Gate, Zeile 14706 | 0. test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 573 filtered out; finished in 0.00s |
| `a_link_laid_where_the_note_belongs_while_cargo_waits_is_neither_written_nor_read` | ausgefiltert. Gezielter Symlink-Austausch während Cargo | – |

## Separate Funktionsprobe für H8

Der erste Anlauf endete mit Exit 1 und HTTP 501. Eine geerbte Cargo-Runner-Variable löste im API-Modus die erwartete Ablehnung der Serverumgebung aus. Die folgenden Proben liefen ohne diese Variable.

Die Probe mit frisch vorbereitetem Standardbibliothekscache und regulärer Registry-Abhängigkeit ergab Exit 0. Cargo meldete `ready: either 1.19.0`.

```text
option port=27541 GET /?x=5 HTTP 200 body='7'
option POST about HTTP 200 {"analysis_memory_mib": 1024, "analysis_memory_enforced": false}
rusterpret: `--analysis-memory 1024` is taken, and macOS has no limit of address space to set: an analysis process is not bounded here
```

Der lokale Cargo-Vergleich mit und ohne Option ergab Exit 0.

```text
option port=27541 GET /?x=5 HTTP 200 body='7'
option POST about HTTP 200 {"analysis_memory_mib": 1024, "analysis_memory_enforced": false}
rusterpret: `--analysis-memory 1024` is taken, and macOS has no limit of address space to set: an analysis process is not bounded here
plain port=27541 GET /?x=5 HTTP 200 body='7'
plain POST about HTTP 200 {"analysis_memory_mib": null, "analysis_memory_enforced": null}
plain diagnostic HTTP 500 h8_plain_control, API run HTTP 200, memory hint and memory_limit_mib absent
```

## Debug-Acceptance

Die Gruppen zählen jeden auf macOS gelisteten Test einmal. Sie liefen seriell mit jeweils bis zu acht exakten Namen und den dokumentierten defensiven Schaltern. Zwei nur unter Linux kompilierte Fälle fehlen im macOS-Inventar, `a_limit_of_memory_the_system_refuses_ends_the_start_and_no_server_runs_without_it` und `a_library_named_for_the_loader_under_env_of_a_project_is_loaded_into_no_process`.

```text
Summierte Gruppenbilanz (70 Cargo-Läufe): 522 passed; 0 failed; 37 ignored; 0 measured; 15 scoped exclusions.
nicht ausgeführt (Filter)	15
nicht ausgeführt (Gate)	127
bestanden im macOS-Testzweig	375
ignoriert	37
teilweise bestanden	20
```

`rohausgaben/testausfuehrung.tsv` ordnet jeden Namen einem Cargo-Ergebnis und der tatsächlichen Abdeckung zu. `rohausgaben/filters.tsv` dokumentiert die Ausschlüsse aus dem macOS-Inventar. Jede Gruppe enthält ihre vollständige Cargo-Ausgabe und ihr Gate-Protokoll. Die Einzelaufrufe stehen außerhalb der Gruppenbilanz.

## Installation und Schlussprüfung

`cargo install --locked --path .` mit privatem `--root`, Exit 0. Die erwartete Ausgabe war `rusterpret 0.1.45`, da der Release-Commit die Versionsnummer anhebt. SHA-256 des Binarys `9e875230971942ed3295869c88912f6bbbcb166b7cf0474d815873bc2be7ed9c`.

Der Starter protokollierte im Eltern- und Kindprozess zulässige feste und automatisch gewählte IPv4-Loopback-Ports. Ein fester Port außerhalb des Bereichs wurde abgewiesen. Ein Kindprozess konnte einen privaten Unix-Socket binden und darauf lauschen. Ein verschachteltes Cargo-Programm erhielt seine Argumente und reichte die erwartete Ausgabe und den Exit 7 durch.

```text
probe: 6 Bindungen im Loopback-Bereich 27540–27559
exact: 5 Bindungen im Loopback-Bereich 27540–27559
suite: 1143 Bindungen im Loopback-Bereich 27540–27559
h8: 3 Bindungen im Loopback-Bereich 27540–27559
h8-registry: 1 Bindungen im Loopback-Bereich 27540–27559
TCP und UDP: alle 20 zugewiesenen Loopback-Ports wieder bindbar.
HEAD 88d3e34622d113284fb12da454d186cb2e91a1b1, privater Checkout sauber.
```
