# Zusätzlicher Release-Lauf

`cargo test --locked --release` ist hier der zuerst beauftragte Diagnoseaufruf. Für die Abnahme gilt der in CONTRIBUTING.md dokumentierte Dev-Aufruf mit `--show-output`.

Vier Unit-Tests grün. Acceptance mit 524 bestanden, darunter 367 voll, 22 teilweise und 135 an Schranken. Zehn rot, 37 ignoriert und 15 ausgefiltert. Alle 72 Gruppen endeten. Die Originalausgaben stehen in `groups/`.

| Roter Test | Ausgabe oder beobachteter Unterschied |
|---|---|
| `arithmetic_catalogue_answers_like_native_rust` | `0x47`, Addition in `all_i8`, HTTP 500 `attempt to add with overflow`, nativ erwarteter Status 200 |
| `constructs_beyond_the_promised_scope_answer_like_native_rust` | `native Rust must run with overflow checks`, `Ok(-2147483648)` statt `Err("attempt to add with overflow")` |
| `details_of_the_language_answer_like_native_rust` | `x=-2147483648`, HTTP 500 `attempt to multiply with overflow`, nativ erwarteter Status 200 |
| `edit_is_live_and_the_prepared_version_is_reused` | `native Rust must run with overflow checks`, `Ok(-2147483648)` statt `Err("attempt to add with overflow")` |
| `mathematical_functions_answer_like_native_rust` | `x=-51`, f32-Bits `3f09c5ae` für die Seite und `3f09c5af` für den nativen Lauf |
| `ordinary_rust_answers_like_native_rust` | `x=-2147483648`, HTTP 500 `attempt to negate with overflow`, nativ erwarteter Status 200 |
| `panics_are_caught_and_destructors_run_like_native_rust` | `x=-57`, interpretierter Additionsüberlauf mit `inner unwinding` und `again unwinding`, nativ `ok -2147483646` mit `inner leaving` und `again leaving` |
| `parameter_program_answers_like_native_rust` | `native Rust must run with overflow checks`, `Ok(-2147483648)` statt `Err("attempt to add with overflow")` |
| `plain_pairs_of_number_and_flag_answer_like_native_rust` | `native Rust must run with overflow checks`, `Ok(-2147483648)` statt `Err("attempt to add with overflow")` |
| `supported_scope_answers_like_native_rust` | `native Rust must run with overflow checks`, `Ok(-2147483648)` statt `Err("attempt to add with overflow")` |
