# `PWD` of the folder cargo runs in reached the page (2026-12-24, before any release)

Found by the measurement of `924482b8` beside the installed 0.1.36 (02:00 to 02:20, not a quiet
machine: other processes used 1.02 to 1.37 processors, no wait reached a load of 0.9). Phase
`crates`, three runs, medians in ms:

| what | 0.1.36 | `924482b8` | `3b294ae0` (02:38 to 02:40, quiet: load 0.86 to 0.90, others 0.02 to 0.05) |
| --- | ---: | ---: | ---: |
| save and GET after a change of `Cargo.toml` | 120.42 to 121.68 | 170.19 to 171.13 | 133.91 to 134.84 |
| later starts, their preparation as logged | 111 to 117 | 125 to 129 | 126 to 129 |
| save and GET after a change of the page | (unchanged) | 6.69 to 7.06 | 6.88 to 6.98 |

The values of 0.1.36 are those of the run of 02:00 to 02:20; in the quiet run of 02:38 the phase
measured the new program only.

## The cause

`strace -f -e trace=execve` on both servers, three changes of `Cargo.toml` each: 0.1.36 starts six
times cargo per change, `924482b8` seven (the one more is `cargo config get --show-origin`), and
after each change `924482b8` starts `rusterpret --worker` anew, 0.1.36 never. With `-v -s 3000` the
environment of two such starts differs in one variable:

    PWD=<cache>/crates/<project>/calls/<pid>-3/apart
    PWD=<cache>/crates/<project>/calls/<pid>-4/apart

The shell that starts cargo (`Crates::GUARD`) sets `PWD` to its folder; up to 0.1.36 that was the
project, with the snapshot it is the folder of the run. `Shim::record` takes every variable that
differs from the environment Rusterpret gave as one cargo gives the page, and `Workers::take` keeps
an analysis process only for the same variables. So a page also read the path of the cache with
`option_env!("PWD")`.

## The correction

`Crates::cargo` hands the canonical project folder as `RUSTERPRET_CALLS_STOOD` when cargo runs
apart; `Shim::record` writes it in the place of `PWD`. After it the trace shows two starts of the
analysis process in the whole run, as for 0.1.36. What stays is the one more call of cargo, about
13 ms after a change of `Cargo.toml` and at a later start.

Test: `a_change_of_the_manifest_keeps_the_analysis_running_and_the_folder_a_page_reads_as_its_own`
(red on `ce1d965d` with the path of the cache in the answer).

## Every variable at the calls of the compiler, 0.1.36 beside `3b294ae0`

Question of the coordinator: which other variables depend on the folder cargo now runs in.
`variables.py <program> <old|new> <port>` serves a project with a page, a local library `a` and
the crate `strsim` under `strace -f -v -s 20000 -e trace=execve`; `variables-compared.py` takes the
whole environment at each start of Rusterpret as the compiler of cargo (`--crate-name`), per crate,
and prints every variable whose value differs between the two versions, with the folders of the
two runs, the versions and the numbers of the runs made alike. The output is
`variables-0.1.36-and-now.txt` (`$WORK` is the folder of the developing agent):

- `PWD`: the project in 0.1.36, `calls/<run>/apart` now, at all four kinds of call (the query of
  the target `___`, `strsim`, `a`, the page). This is the finding; `Shim::record` writes the
  project in its place.
- `RUSTERPRET_CALLS_STOOD`: new, the project; a name of Rusterpret, never recorded for a page.
- `RUSTERPRET_CALLS_COPY`, `CARGO_MANIFEST_DIR`, `CARGO_MANIFEST_PATH` of the page and of `a`:
  listed only because the copy of the manifests carries the number of the server process
  (`manifests/<pid>-1`), in both versions alike; a page gets the project for them, as before.
- Nothing else differs: `OLDPWD`, `_`, `CARGO`, `CARGO_HOME`, `OUT_DIR`, `CARGO_TARGET_TMPDIR`
  and every `CARGO_*` of the package are the same in both.

Tests: `no_variable_a_page_can_ask_for_names_the_folder_cargo_runs_in` (fifteen names, plain and
behind the interface, where the guard of the tests reads every answer; red without the correction)
and `RUSTERPRET_CALLS_STOOD` among the reserved names of
`a_project_cannot_hand_the_settings_of_rusterpret_to_its_processes`.
