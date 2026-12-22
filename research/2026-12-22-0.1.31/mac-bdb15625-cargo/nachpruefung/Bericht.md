# Rusterpret 0.1.31 auf macOS · gezielte Cargo-Nachprüfung

Privater Checkout von bdb15625ccca4eecf76d171c1308a15c8af94902. Das zurückgelesene Ausgangsarchiv 01a29da1-c145-71af-9f29-0a61a41c59bf umfasst 279102 Byte, SHA-256 af96ca4b4b21e24158e029a28fd1019cdc3f058c092abe989c6ca982b2516e33. Die Auswahl umfasst alle dort als fehlgeschlagen geführten Namen außer dem Dokumententest.

Der Build lief mit gesperrten Abhängigkeiten auf aarch64-apple-darwin mit nightly-2026-11-14. Der archivierte Starter unterscheidet Testbinärdateien und native Programme. Sein Libtest-Helfer reicht hier genau einen vorab ausgewählten Namen durch. Jeder Vergleich lief in einem eigenen Prozess mit --exact und --show-output. Die 13 Ausschlussarten des Vorlaufs stehen unverändert in check.py. Festportprobe und nativer Cargo-Lauf gingen den Vergleichen voraus. Referenz 42 stimmte bytegenau einschließlich Zeilenumbruch. Protokolle enthalten Exitcode, Compilerstand und Festport-PIDs.

## Nachgeprüfte Originaltests

| Test | Ergebnis | Gemeldete Auslassung |
| --- | --- | --- |
| a_build_script_of_a_library_for_another_target_runs_nowhere_and_the_page_answers_as_cargo_run | bestanden | keine |
| a_build_script_of_a_member_nobody_uses_runs_nowhere_and_one_of_a_member_the_page_uses_is_refused_by_name | bestanden | keine |
| a_build_script_that_appears_later_in_a_local_library_or_the_package_of_the_page_is_refused_and_nothing_runs | bestanden | keine |
| a_cargo_toml_created_changed_and_removed_next_to_a_page_is_followed_without_a_restart | bestanden | keine |
| a_change_of_one_function_of_a_local_library_alone_gives_the_new_result_at_the_next_request | bestanden | keine |
| a_change_of_one_function_of_a_local_library_runs_through_the_interface_over_the_api_and_both_ways_of_mcp | bestanden | keine |
| a_configuration_of_cargo_that_cargo_cannot_read_answers_like_native_rust_and_its_repair_is_followed | bestanden | keine |
| a_crate_compiled_again_is_the_crate_the_page_answers_with | bestanden | keine |
| a_diagnostic_of_an_outer_library_goes_when_only_the_inner_library_is_corrected | bestanden | keine |
| a_feature_of_cargo_that_cargo_has_stabilized_is_accepted_as_natively | bestanden | keine |
| a_folder_in_the_place_of_a_file_of_cargo_answers_like_native_rust_and_its_removal_is_followed | bestanden | keine |
| a_folder_with_the_name_of_a_module_file_beside_its_mod_rs_is_e0761_in_a_page_and_in_a_library | bestanden | keine |
| a_generic_function_a_const_a_static_and_a_type_with_drop_of_a_local_library_change_alone_like_native_rust | bestanden | keine |
| a_global_allocator_in_a_local_library_or_a_crate_from_crates_io_runs_as_natively_and_two_give_the_diagnostic_of_the_compiler | bestanden | keine |
| a_library_compiled_before_a_name_came_into_env_of_the_configuration_is_compiled_again_with_it | bestanden | keine |
| a_library_that_asks_for_a_variable_its_package_sets_otherwise_gets_the_value_cargo_gives_it | bestanden | keine |
| a_library_that_takes_a_module_back_and_then_changes_it_answers_like_native_rust | bestanden | keine |
| a_library_that_takes_back_a_module_named_by_path_an_included_file_or_a_missing_file_answers_like_native_rust | bestanden | keine |
| a_local_build_dependency_without_a_build_script_does_not_change_the_page | bestanden | keine |
| a_local_dependency_used_only_for_tests_does_not_change_the_page | bestanden | keine |

## Gesamtstand

297 bestanden, 8 teilweise, 28 ignoriert, 94 ganz ausgelassen, 1 fehlgeschlagen. Insgesamt 428 eindeutige Namen. Die 20 neuen Ergebnisse ersetzen die alten Einträge. Ergebnisse.tsv kennzeichnet die übrigen 408 Einträge als übernommen. Der bekannte Dokumentationsfehler bleibt offen. Beide Kaltstartergebnisse stammen aus dem Vorlauf.

## Drei ausgelassene Funktionen

Quellensichtung in tests/acceptance.rs am unveränderten Commit. Alle drei Einträge sind bereits unter den vollständig ausgelassenen Tests enthalten.

| Test | Betroffener Zweig | Fehlende Gate-Art |
| --- | --- | --- |
| while_the_interface_is_on_a_path_in_a_message_is_named_with_a_placeholder | Ab Zeile 17175 vergleicht der Diagnosetest zwei Pfadannahmen. Die Abtrennung fehlt vor dem Aufbau. | isolation-probe |
| a_payload_thrown_where_the_caller_is_tracked_names_the_place_cargo_run_names | Ab Zeile 29931 enthält der Vergleich der Panic-Orte zwei Fälle mit einer nachgebildeten internen Hook-Funktion. Diese Sonderfälle brauchen eine eigene Abtrennung. | isolation-probe |
| an_error_in_a_local_library_and_in_a_crate_of_a_registry_names_the_place_cargo_run_names | Ab Zeile 30643 umfasst der Vergleich der Fehlerorte zusätzliche Ausgabeprüfungen für den Cargo-Home-Pfad. Die Linkvariante hat bereits ein fs-links-Gate. Für die Pfadprüfungen fehlt eine eigene Abtrennung. | isolation-probe |
