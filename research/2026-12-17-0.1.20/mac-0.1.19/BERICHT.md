# Rusterpret 0.1.19 auf macOS

Die Veröffentlichung war am 17.12.2026 um 01:23:39 Uhr Berliner Zeit über die exakte crates.io-API und den offiziellen Git-Remote belegt. Bei der letzten planmäßigen Abfrage um 01:20 Uhr waren `max_version=0.1.18`, HTTP 404 für 0.1.19 und eine leere Git-Tag-Abfrage belegt.

- Plattform macOS 27.3 (26C62), Darwin 27.3.0, Apple Silicon arm64. Xcode-SDK 27.3, `nightly-2026-11-14`, Rust und Cargo 1.102.0-nightly.
- Der annotierte Tag `v0.1.19` hat das Tag-Objekt `333f3d56171017f24008a60a7985be2c9e627c20`, Commit `d3e9f2f1f5337214394e4da8f88ef54a72cb5f2b`.
- `cargo install rusterpret --version 0.1.19 --locked` installierte frisch von crates.io. `--version` meldete `rusterpret 0.1.19`. Die VCS-Datei des Pakets nennt den Tag-Commit. Die Paket-Prüfsumme entspricht der API. `Cargo.toml.orig`, `Cargo.lock` und `src/main.rs` stimmen bytegenau mit dem Tag-Checkout überein.

## Installiertes Paket

| Prüfung | Soll | Ist |
|---|---|---|
| Erste Änderung | Neue Seite im selben Serverprozess | PID 82681, HTTP 200 `vorher 19` → HTTP 200 `nachher 19` |
| Fehlendes Lockfile mit lokaler Abhängigkeit | HTTP liefert denselben Wert und schreibt exakt das Lockfile von `cargo run --offline` ohne `--locked` | HTTP 200 `42`, Cargo Exit 0 und `42`. Beide Lockfiles 237 Bytes, SHA-256 `a7467ecfa7327b29e6f9017c5f5eb42e8a325e96443af022b0bb4946da310cb8` |
| Workspace über dem frischen Cache | HTTP 200 und gleiche Standardbibliothek auch bei Release-Profil-Overrides für `core` oder alle Abhängigkeiten | In allen drei Fällen HTTP 200 `42`, je 50 Artefakte (98.554.317 Bytes) mit gleichen Pfaden, Größen und SHA-256. Der Elternordner blieb ohne Lockfile. Dasselbe Ergebnis am Tag-Binary. |
| Debug-Overflow und Workspace-Guard | Native Debug-Arithmetik panict. Rusterpret verweigert die vom Eltern-Workspace beanspruchte Cache-Kopie mit Cache-Hinweis und schreibt kein Lockfile. | Cargo Exit 101 mit `attempt to add with overflow`. HTTP 501 mit `Set RUSTERPRET_CACHE`. Kein Lockfile in Seite oder Elternordner. Nach Entfernen des Workspace-Manifests und Korrektur des Demo-Ausdrucks antwortete dieselbe PID 83285 mit HTTP 200 `42`. |

Paket und Tag wurden in einem eigenen Tempordner mit getrenntem Cargo-Zustand und expliziten Cachepfaden geprüft. Die Workspace-Fixtures blieben in ihrem eigenen Verzeichnisbaum. Die direkten Server liefen auf Port 20058, der einmalige Suite-Cache-Aufbau auf 20059.

## Kaltstart mit explizitem Darwin-Target am veröffentlichten Tag

| Fall | Soll für die erste Anfrage | Ist vor und nach Entfernen im selben Serverprozess |
|---|---|---|
| `unstable.build-std` | HTTP 501 nennt den Schlüssel | 501 mit `unstable.build-std` → 200 `42`, PID 83853 |
| Verzeichnis als `config.toml` | HTTP 501 nennt den Dateitypfehler | 501 mit `Is a directory` → 200 `42`, PID 83995 |
| Reguläre Datei mit 16.777.217 Bytes | HTTP 501 ein Byte oberhalb der 16-MiB-Grenze | 501 mit Größenhinweis → 200 `42`, PID 84145 |
| Syntaxfehler in `config.toml` | HTTP 501 nennt die Konfigurationsdatei | 501 mit Dateipfad und Formatdiagnose → 200 `42`, PID 84273 |

Jeder Fall startete mit eigenem leerem Cache, vor der Ablehnung lagen keine Bibliotheksartefakte vor, und nach Erholung waren je 50 vorhanden. Das ausgewählte Verhalten der vorhandenen Kaltstartregression wurde mit regulären Dateien separat geprüft, da der umfassende Test auch FIFO und ausführbare Cargo-Umleitungsfixtures anlegt. Die elf ergänzenden Fälle umfassten Referenzlauf, Profil, Flags, Zielordner, Feature-Schalter, ins Leere zeigenden Konfigurationslink und die Ablehnung der Schlüssel `env`, `patch`, `include`, `profile.release.package` und `resolver`. Die Artefakte stimmten nach erfolgreichem Start oder Reparatur in allen elf Fällen bytegenau mit der Referenz überein.

## Tag-Suite

Die 259 gelisteten Fälle wurden einzeln abgeglichen. In der natürlichen Mac-Konfiguration war `RUSTERPRET_TARGET` ungesetzt und rustc meldete `aarch64-apple-darwin`. `cargo test --locked` lief in seriellen Gruppen zu je höchstens zwölf Fällen, damit sich die Hilfslistener zwischen den Gruppen lösen. Bibliotheks-Cache und Cargo-Zustand lagen im isolierten Prüfverzeichnis. Der Cache für die Suite wurde vorher einmal mit einem gewöhnlichen HTTP-Abruf aufgebaut, weil der gezielte Workspace-Test einen vorbereiteten Cache voraussetzt.

| Gewerteter natürlicher Mac-Lauf | Anzahl |
|---|---:|
| Bestanden | 223 |
| Fehlgeschlagen | 3 |
| Vom Testframework ignoriert | 4 |
| Ausgeschlossen | 29 |
| Gesamt | 259 |

Die drei Fehler traten in Testzweigen für das implizite Target auf. Alle drei gezielten Wiederholungen und der defensive Workspace-Guard bestanden mit `RUSTERPRET_TARGET=aarch64-apple-darwin`.

| Test | Natürlicher Lauf | Explizites Target |
|---|---|---|
| `a_function_the_loader_runs_before_or_after_main_is_refused_in_a_page_a_local_library_and_a_crate_from_crates_io` | Mach-O-Compiler lehnt die ELF-Sektion `.init_array` ab | Bestanden |
| `a_native_library_that_the_toolchain_does_not_name_is_refused_and_one_it_names_answers_as_natively` | Nativer Linker findet `-lrt` nicht | Bestanden |
| `the_names_the_system_library_of_macos_carries_are_taken_there_and_util_is_not` | Der Test erwartet HTTP 200 für `util`. Rusterpret liefert HTTP 501. | Bestanden |
| `a_workspace_above_the_cache_that_claims_the_copy_of_a_project_is_refused_and_writes_nothing` | Bestanden | Bestanden |

Im ersten Suite-Lauf geriet der Linux-RSS-Test mit einer logisch 400 MiB großen Sparse-Datei in die Auswahl. Der Server lehnte die Konfiguration mit HTTP 501 ab. Anschließend scheiterte die RSS-Messung am fehlenden `/proc/<pid>/status`. Der Fall wurde aus der Mac-Wertung genommen und blieb als ursprünglicher Fehlschlag protokolliert. Der eigenständige Grenztest des Auftrags verwendete eine reguläre Datei mit 16.777.217 Bytes.

Der temporäre Teststarter beschränkte alle IP-Bindungen der Suite auf Ports 20040–20057 und behielt die Kollisionsprüfung bei. Die Bindungsaufzeichnung enthält 399 erfolgreiche Bindungen in 20040–20044 und zwei erwartete Ablehnungen einer Doppelbelegung. Der Tag-Checkout war vor und nach den Läufen sauber.

### Durch das Testframework ignoriert

- `assembly_a_naked_function_and_a_fixed_symbol_name_are_refused_in_a_page_a_local_library_and_a_crate_from_crates_io`
- `benchmark`
- `cold_start_with_the_cache_below_the_served_folder_runs_no_program_of_a_configuration_a_page_left_there`
- `endurance`

### Einzeln ausgeschlossene Tests

- `a_page_reaches_files_only_inside_its_folder` (FIFO)
- `a_session_behind_a_machine_starts_from_a_plan_without_a_network_device_and_is_reached_over_its_socket` (FIFO (also ignored by upstream on macOS))
- `a_call_that_hangs_ends_its_session_at_the_call_limit_also_when_the_idle_time_is_longer` (FIFO (also ignored by upstream on macOS))
- `a_link_to_a_library_outside_is_refused_before_cargo_reads_its_manifest` (FIFO)
- `a_configuration_of_cargo_that_takes_in_other_files_is_refused_before_cargo_reads_them` (FIFO and Cargo source redirection)
- `a_directory_source_with_what_is_no_file_is_refused_before_cargo_reads_it` (FIFO and Cargo source redirection)
- `every_change_of_what_stands_in_the_place_of_a_configuration_of_cargo_is_a_new_state` (FIFO)
- `cold_start_prepares_the_same_standard_library_with_any_configuration_of_cargo_above_the_cache` (FIFO and Cargo source redirection, safe cases covered by separate regular-file probes)
- `cold_start_ends_a_cargo_that_hangs_at_its_limit_and_the_next_request_prepares_again` (FIFO)
- `cold_start_takes_no_package_of_the_standard_library_from_a_folder_a_configuration_names` (Cargo source redirection with a build script)
- `paths_in_a_configuration_of_cargo_is_refused_before_cargo_reads_the_place_it_names` (FIFO and Cargo source redirection)
- `a_named_pipe_in_the_place_of_a_file_cargo_reads_is_refused_and_the_server_keeps_answering` (FIFO)
- `cargo_check_with_the_linker_rusterpret_gives_cargo_runs_no_build_script` (Cargo build-script execution routing)
- `remove_dir_all_removes_only_the_link_when_a_folder_is_swapped_for_one_before_it_is_opened` (timed symlink substitution across filesystem isolation)
- `remove_dir_all_works_on_in_the_open_folder_when_it_is_swapped_for_a_link_after_it_was_opened` (timed symlink substitution across filesystem isolation)
- `a_folder_swapped_for_a_link_between_the_check_and_the_use_of_a_path_keeps_the_call_inside` (timed symlink substitution across filesystem isolation)
- `an_operation_of_the_interface_stays_inside_when_a_folder_is_swapped_for_a_link_between_its_check_and_its_use` (timed symlink substitution across filesystem isolation)
- `a_file_a_page_and_a_module_are_read_where_they_were_checked_when_a_folder_is_swapped_for_a_link` (timed symlink substitution across filesystem isolation)
- `a_folder_swapped_on_the_written_path_of_the_cache_after_the_start_does_not_move_the_cache` (timed cache path substitution across filesystem isolation)
- `a_hard_link_of_a_link_with_parent_is_never_made_while_a_page_moves_its_name` (timed link substitution across filesystem isolation)
- `a_cargo_that_hangs_ends_at_its_own_limit_and_the_next_request_prepares_again` (FIFO in a vendored source)
- `a_cargo_that_hangs_ends_with_the_server_that_started_it_also_with_programs_of_its_path_that_lie` (FIFO in a vendored source (also ignored by upstream on macOS))
- `a_newer_state_of_the_project_ends_the_cargo_of_the_older_one` (FIFO in a vendored source (also ignored by upstream on macOS))
- `a_page_climbs_no_higher_than_the_served_folder_from_a_folder_moved_out_of_it` (timed path substitution across filesystem isolation)
- `a_page_reads_nothing_outside_the_served_folder_while_the_interface_is_on` (sandbox bypass input fixture)
- `a_link_a_page_makes_holds_no_parent_so_that_no_move_turns_it_outward` (sandbox bypass input fixture)
- `a_link_a_page_makes_while_the_interface_is_on_leads_no_checked_read_out_of_the_served_folder` (sandbox bypass input fixture)
- `a_link_that_leads_outside_after_it_or_its_folder_was_moved_is_refused_at_every_access` (sandbox bypass input fixture)
- `a_file_of_cargo_larger_than_the_most_that_is_read_is_refused_and_not_taken_into_memory` (Linux-RSS-Messung mit 400-MiB-Sparsedatei, nach dem ersten Versuch aus der Wertung genommen).
