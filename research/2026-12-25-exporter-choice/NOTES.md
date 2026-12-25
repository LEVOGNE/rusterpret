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
