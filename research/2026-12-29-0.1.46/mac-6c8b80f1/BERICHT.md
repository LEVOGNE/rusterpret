# macOS-Nachlauf von Rusterpret dev-0.1.46

Geprüft wurde der feste Commit `6c8b80f18a65c4b31eb807cbfc8e53a38fc5d140` gegen `88d3e34622d113284fb12da454d186cb2e91a1b1`. Cargo meldet am Kandidaten die Paketversion 0.1.45. Die Tests liefen im Debug-Profil auf macOS 27.3 arm64 mit `nightly-2026-11-14`.

H8 lief einmal exakt mit dem freigegebenen Cargo-Befehl. Vorher fehlte sein privater Standardbibliotheks-Cache. Danach lag darin eine `ready`-Marke. Die HTTP-Prüfungen ohne Speicherlimit liefen mit und ohne API. Libtest meldete 1 bestanden in 18,09 s und Cargo Exit 0 nach 26,79 s einschließlich Build. Der Linux-Speichergrenzenzweig wurde mit protokolliertem Skip ausgelassen.

Die übrigen sechs Testnamen liefen gemeinsam mit exakten Filtern, seriell und mit `--nocapture`. Libtest meldete 6 bestanden in 0,00 s und Cargo Exit 0 nach 0,03 s. Alle sechs kehrten am jeweiligen Gate zurück. Beim macOS-Kopiertest war `copy-staging` für diesen Aufruf ausgeschaltet, entsprechend dem Ausschluss gezielter Umgehungsversuche. Die neue `foreign-target`-Zeile dieses Tests betrifft andere Plattformen. Im beobachteten Umfang gab es keinen Gate-Rücksprung ohne protokollierte Zeile.

Der Starter belegte vor H8 die erlaubte Bindung im gestarteten Programm und im Kindprozess, einschließlich TCP am festen Port 21739 und einer privaten Unix-Socket-Bindung im Kindprozess. Alle sieben protokollierten IP-Bindungen lagen in 21720–21739. Nach dem Lauf waren auf IPv4 und IPv6 alle zwanzig zugewiesenen Ports für TCP und UDP frei. Der private Checkout war vor und nach dem Lauf sauber.

## Meldungen je Test

```text
the_limit_of_memory_bounds_cargo_and_its_compilers_and_a_failure_under_it_says_so: limit-memory: the parts under a limit not run on this platform: the limit of memory bounds nothing here; the answer without the option is run
```

Libtest `ok`.

```text
a_hard_limit_of_open_files_that_leaves_no_reserve_is_said_at_the_start: platform-linux: the test not run on this platform: the limits of open files it sets and expects are those of Linux
```

Libtest `ok`.

```text
a_page_of_a_session_of_the_playground_opens_as_many_files_as_the_native_program: platform-proc: the test not run on this platform: the sessions of the playground are found in /proc
```

Libtest `ok`.

```text
a_page_of_a_session_of_the_playground_reads_the_path_of_its_folder_as_about_names_it: platform-linux: the test not run on this platform: it was written and run on Linux only
```

Libtest `ok`.

```text
a_standard_library_that_is_not_prepared_under_the_limit_of_memory_says_so_and_is_prepared_later: limit-memory: the test not run on this platform: the limit of memory bounds nothing here
```

Libtest `ok`.

```text
cargo_and_the_analysis_process_run_under_the_soft_limit_raised_by_the_reserve: platform-proc: the test not run on this platform: the limits of the processes are read from /proc
```

Libtest `ok`.

```text
no_page_reaches_the_folder_a_copy_is_made_through_under_any_name: copy-staging: the test not run: its kind copy-staging is switched off by RUSTERPRET_TEST_SKIP
```

Libtest `ok`.

Das Archiv enthält anonymisierte Konsolenausgaben, den relevanten Diff, die Startskripte und die Port- und Cache-Nachweise.
