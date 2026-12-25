# Why the choice between two exporters changed between starts (2026-12-25, for 0.1.39)

The review of 0.1.38 found that on `767f14c5` the same project answered `44` at one start and a
panic at the next (N1, C23 of the inventory). 0.1.38 refuses every such project with 501, so no
answer changes; this is the cause, shown on `c51e6f62` with the rule for function pointers taken out
(the fault F20 put back) and the test
`an_instance_two_libraries_share_that_hands_out_a_function_pointer_with_a_check_answers_as_cargo_run_or_is_refused`
printing its answers.

## The cause

rustc takes, of the crates that export an instance, the one with the lowest `StableCrateId`
(`upstream_monomorphizations_provider` in `rustc_codegen_ssa/src/back/symbol_export.rs` of the pinned
compiler), and `Makers::maker` does the same (`min_by_key(stable_crate_id)`). A `StableCrateId` is a
hash of the crate name and of the values of `-C metadata`. The analysis compiles each local library
with `-C metadata=<mark>`, and `Workbench::mark` makes the mark from a random number of the analysis
process and a counter. So the order of the two libraries is drawn anew in every analysis process.

## The proof

Eight starts each, the two placements of the test (`a` without checks, `b` without checks):

| mark | answers |
| --- | --- |
| random, as shipped | `a-off`: 5 times `1 1 44`, 3 times a panic; `b-off`, where it was reached: 2 times `1 1 44`, 2 times a panic |
| fixed (`RUSTERPRET_GATE_FIXED`, the mark `fixed` for every library) | `a-off`: 8 times `1 1 44`; `b-off`: 8 times a panic |

With one mark for all, the order follows the crate names alone and is the same at every start.
`cargo run` answers `1 1 44` in both placements, so the fixed order is the same at every start and
still not the one of cargo.

## What cargo gives natively

`probe/` is a page with the libraries `a`, `b` and `m`. `cargo build -v`:

| crate | `-C metadata`, `cargo build` | the same project in another folder | `cargo check` |
| --- | --- | --- | --- |
| m | 9166f193d808ea26 | 9166f193d808ea26 | 045098ed78164e4c |
| a | 8f040e5379bd1c77 | 8f040e5379bd1c77 | 8604b8aafcb3c439 |
| b | 4a670cd00380b282 | 4a670cd00380b282 | 7572af63486c6d6f |

The mark of cargo does not depend on the place of the project, and it differs between `cargo check`,
which Rusterpret calls, and `cargo build`, which `cargo run` uses. The pinned cargo has no
`--build-plan` (`error: unexpected argument '--build-plan' found`).

## What follows

To take the exporter rustc takes, the analysis needs the `StableCrateId` each crate has in the
program `cargo run` builds: the crate name and the `-C metadata` of the call `cargo build` makes.
A way to read it without building: one call of `cargo build` whose compiler is the wrapper, which
writes down the arguments and compiles nothing. Open until it is decided and compared with
`cargo run`.

## The probe of that way (2026-12-25)

`wrap.sh` as `RUSTC_WRAPPER` passes the questions of cargo to the compiler (`-vV`, `--print`, the
crate `___`) and for every other call writes down the crate name and the value of `-C metadata` and
ends with 0, without starting the compiler. `cargo build --offline` on `probe/` with it ended with 0
in 0.12 s ("Finished"), wrote only fingerprints and locks into its target folder, and the marks it
wrote down are those of the real build above, byte for byte: m 9166f193d808ea26, a
8f040e5379bd1c77, b 4a670cd00380b282. A fresh target folder is needed each time, or cargo takes the
units for built.

## Stage one in 0.1.39: the order by the crate name

The mark of a local library stays new for every compile: since 0.1.17 it keeps a symbol name from
ever standing for two contents ("A new name for every compile" in `CONTRIBUTING.md`, after a finding
of the review of that version), so it cannot be derived from the package. What changes is the order
`Makers::maker` takes the exporter by: the crate name first, the `StableCrateId` only between two
crates of one name. The order of rustc is not known to the analysis either way (see above), and the
rule of the 501 for a shared instance with a check stays as it is.

With the fault F20 put back, eight starts of the test of the function pointer: `a-off` passed and
`b-off` failed with the same message in all eight, where the answer changed between starts before.

## The questions before stage two (coordinator, 2026-12-25)

`probe.py` lays the project in variants and compares the marks of a real `cargo build -v` with those
the wrapper writes down in a call that compiles nothing; `probe.txt` is its output.

- **(a) Build scripts and procedural macros.** With a local library that has a `build.rs`, the call
  ends with 101 after the units that could start before it (two in one run, four in another): the "compile" of the build script produced no program, cargo cannot
  start it ("No such file or directory"), and the script did not run (it would have written a file).
  The units behind it are not reached, so their marks are missing; such a project is refused before
  any call of cargo today (C10). With a local procedural macro the call ends with 0, every unit is
  reached, and the macro did not run: nothing compiles the page. No native code of the project runs
  in this call in either case.
- **(b) The same marks, byte for byte,** in eight variants: the plain project, a feature of a
  dependency, a profile of one package (`opt-level = 3`, `overflow-checks = false`), flags of the
  compiler in a configuration, a crate of a directory source (strsim), `--release`, `--target` for
  the host, and the plain project two folders deeper (which also has the marks of the first place).
  Not probed: a dependency from git and another registry, both refused today, and a foreign target
  with a real build, which needs its standard library.
- **(c) `StableCrateId::new`** (`rustc_span/src/def_id.rs` of the pinned compiler) hashes the text of
  the crate name, every value of `-C metadata` once, sorted, with its length, `exe` or `lib`, and the
  version text of the compiler, or `RUSTC_FORCE_RUSTC_VERSION` when the environment sets it. So the
  inputs are the crate name, all values of `-C metadata` of the call (a flag of the project can add
  one), whether it is a program, and `sess.cfg_version`. The formula can be checked against the
  compiler in the analysis itself: for a crate cargo compiled, the mark of that call is known and
  `tcx.stable_crate_id` must be what the formula gives.
- **(e) The price:** 0.07 to 0.08 s for the call on this project of four packages.
- **(f) `cargo build --unit-graph`** names no mark: a unit has `dependencies`, `features`, `mode`,
  `pkg_id`, `platform`, `profile` and `target`.

## Stage two as built (2026-12-25)

For a project whose packages differ, after the calls of `cargo check` and before the snapshot is
removed, `Crates::marked` calls `cargo build --frozen --lib -p <the packages of the check>` through
`Crates::cargo`, as every other call: the snapshot as `--config`, the empty folder, the wrapper. The
call has no `--target`, as `cargo run` has none, and a build folder of its own inside the folder of
the run. The wrapper, asked for the marks (`RUSTERPRET_CALLS_MARKS`), passes the questions of cargo
(`--print`, `-vV`) to the compiler of the toolchain and for every other call writes the crate name,
the crate types and every value of `-C metadata` into a file and ends with 0. In the calls of
`cargo check` the wrapper writes the same line into a second file and goes on, so the marks of the
crates cargo compiled for the analysis are known too.

Each entry of the profiles the analysis gets then carries both lists. `Makers::of` computes
`StableCrateId::new(name, false, marks, sess.cfg_version)` for the marks of `cargo build` and checks
the formula against the compiler for every such crate: with the marks of the call of `cargo check`
for a crate cargo compiled, or with the mark in the name of its file for a local library, the
formula must give `tcx.stable_crate_id`. `Makers::maker` takes the exporter with the lowest of the
identities of `cargo build` where the exporters reached have other overflow checks and the instance
holds a check; where an identity is missing or the formula was not confirmed for every crate, it
refuses as before (501). A missing mark, a crate named twice with other marks, an exit code other
than 0 of the call and `RUSTC_FORCE_RUSTC_VERSION` in the environment are refused with 501 before
the analysis.

What the tests show (`tests/acceptance.rs`):

- `the_marks_read_for_the_choice_of_a_shared_instance_are_those_of_cargo_build_in_the_project`: the
  marks read on the copy of the project are those of `cargo build -v` in the project itself, for a
  plain project, a feature of a library, a crate of the registry with a profile of its own and a flag
  of the compiler in the configuration of the cargo home; the files of the served folder are the
  same before and after; a library outside the served folder is refused before, as always.
- `the_wrapper_asked_for_the_marks_writes_a_note_and_starts_no_compiler`: a source that cannot be
  compiled (`compile_error!`) "compiles" with exit code 0 as a library, a procedural macro and a
  program, writes nothing into its output folder and one line each into the file; without the
  question the same call runs the compiler and fails; a question of cargo is still answered by the
  compiler.
- The four tests `an_instance_two_libraries_share_*` answer as `cargo run` in every placement and no
  longer accept a 501 on the host.

Mutations (`mutations.py`), each red:

| mutation | red |
| --- | --- |
| the exporter by the crate name where the identity was asked | three of the four tests of shared instances |
| the identity computed as for a program (`is_exe`) | all four: the formula is not confirmed, the answer is 501, not another value |
| the marks read with `--target` | three of them and the test of the marks |
| the marks of `cargo check` in the place of those of `cargo build` | three of them and the test of the marks |
| the wrapper going on to the compiler | all six |
| only the first value of `-C metadata` written | the test of the wrapper |

The random comparison, seed 3, 150 cases, 312 states: 270 compared with `cargo run` and 42 refused
on `main` (`df0ec786`); 285 compared and 27 refused with stage two; no third state in either.
With the exporter taken by the crate name where the identity was asked, the random comparison
found a third state after 31, 20 and 11 cases (seeds 3, 1 and 2).

## Four questions of the coordinator on the first build of stage two (2026-12-25)

- **F-A, the packages of the call.** The first build asked `cargo build` with the list of `-p` of the
  calls of `cargo check`. With the libraries as members of the workspace and
  `default-features = false` at the page, cargo then gives a member its default features, and the
  mark read differed from the one of `cargo build` in the project (`lb=b41a0cb63858e05a` beside
  `lb=5473861d4278fbdf`); the order of two crates could have tipped without a 501. The call now names
  no package, so cargo chooses as `cargo run` does. The test of the marks has the placement twice,
  with the resolver of the edition and with resolver 1, and one with `default-features = false`
  outside a workspace. The installed 0.1.38 answers that project as `cargo run` (2, not 20): the
  fault was in the new call alone.
- **F-B, the same answer over starts.** The marks of `cargo check` were written into the folder of
  the run, and a call of cargo that compiles nothing writes none: after a change of the manifest
  that compiled nothing the same project answered 501 where the first request had answered. They
  are now kept in a file in the build folder of such a project and die with it; every set of marks
  noted there may confirm the formula. Test:
  `a_shared_instance_answers_the_same_at_a_second_start_and_after_a_change_that_compiles_nothing`,
  red before.
- **F-C, the build folder of the call** is removed before the call as well as after it. It lies in
  the folder of the run, which only this server writes.
- **F-D, what reaches the compiler:** in the call for the marks only the questions of cargo
  (`--print`, `-vV`); the test of the wrapper holds both sides. The two new variables are in the
  test of the reserved names (`a_project_cannot_hand_the_settings_of_rusterpret_to_its_processes`),
  and `Crates::cargo` sets both itself at every call, so a value in the environment of the server
  does not reach the wrapper.

## The guards without a test (T13 of the review, 2026-12-25)

The review of `927262e5` found no fault and six mutations that no test killed. Four have a test now,
each red with its mutation and green without:

| mutation of the review | test |
| --- | --- |
| `formula-never-checked` | `an_identity_the_compiler_does_not_confirm_is_refused_and_no_instance_is_chosen`: the notes of the marks of `cargo check` removed, then a change of the manifest that compiles nothing |
| `failed-call-taken` | `a_call_for_the_marks_that_fails_is_refused_and_no_instance_is_chosen`: the copy of the manifest spoiled at a hook of the tests before the call (`marking`, new, with `RUSTERPRET_GATE_MARKS`) |
| `crate-named-twice-taken` | `a_crate_cargo_names_twice_in_the_program_is_refused_where_an_instance_would_be_chosen`: two versions of one crate, the layout of the review |
| `forced-version-allowed` | `a_forced_version_text_of_the_compiler_is_refused_where_an_instance_would_be_chosen` |

After the word of the review on the two others:

- `build-folder-not-removed-before` is not without effect: the folder of a run is `calls/<process>-<number>`
  and the number begins anew in every server, so after a server ended with KILL and a process number
  used again, the build folder of the dead server can lie in the place of the new one; cargo would
  take its units for built, the wrapper would not be asked, and the answer would be a 501 that is
  not needed (never a wrong answer). The test
  `what_an_ended_server_left_in_the_place_of_the_build_folder_of_the_call_for_the_marks_is_removed_first`
  plants something in that place at the hook before the call and expects an answer; without the
  removal it is red (501). What stands there is removed whether it is a folder or a file.
- `stage-one-undone` has no test and is not without effect either: the name of the crate taken is
  part of the key of the kept functions, so without the order by name a kept function is found less
  often; and where `Makers::overflowing` should miss a check, the order by name decides an answer
  after all, and keeps it the same at every start. For the answers of every case known it changes
  nothing, which is why no test kills it.

The tests of `[patch]` and of a dependency from git do not reach the choice of an exporter: they
show that such a project ends with 501 before it, which is the reason they are not probed with it,
not a proof about the marks.
