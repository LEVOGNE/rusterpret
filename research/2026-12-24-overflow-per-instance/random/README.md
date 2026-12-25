# The random comparison of overflow checks per instance (2026-12-24)

Condition of the coordinator after two rounds of review with five silent faults (F17 to F21), each
in a setting the tables of the developer did not have: a comparison of random projects with
`cargo run`, where every state must answer as `cargo run` or be refused with a known reason, never a
third state.

The test is `deep_random_overflow_checks_per_instance_answer_as_cargo_run_or_are_refused` in
`tests/acceptance.rs` (ignored; the area `random-instances` of `nightly` and `full` runs it with a new
seed and 500 cases). A case is a page, one or two local libraries (the second sometimes calling the
first) and, in two cases of three, the registry crate `rusterpret-test-summed` from the directory
source of the tests. Each library gets two to five forms of a kit of seventeen: plain, generic,
`#[inline]` and `#[inline(never)]` arithmetic, `Iterator::sum` and `product`, `pow`, `abs`, negation,
a closure inside, a closure of the page called in the library, a default method of a trait through
`dyn`, a function pointer, `Drop` with arithmetic, `wrapping` and `checked` beside, `<u8 as Sum>::sum`
called directly over `copied`, and a call down to the other library. The page calls each of them with
values that overflow, and adds its own arithmetic, `iter().sum()` and `iter().copied().sum()`. Each
case has one to three states of profiles in the same running server; a state after the first is, with
a chance of one in two, the one before it with the checks of two packages turned the opposite way (one
on, the other off), as a developer changes one line, and otherwise drawn anew: `[profile.dev]` with an opt-level of 0 to 3, `overflow-checks` on, off or unnamed and
sometimes `debug-assertions = false`, the same for each package with a chance of one in two, in one
case of four with an opt-level of its own; and `build.rustflags` with `-C overflow-checks=on`, `=off`,
`-Coverflow-checks`, `-C debug-assertions=off`, `--cfg feature="overflow-checks"`, `--cfg noise` or
nothing.

| seed | cases | states | compared with `cargo run` | refused with a known reason | third state |
| --- | ---: | ---: | ---: | ---: | ---: |
| 11 | 40 | 81 | 74 | 7 | 1, see below |
| 12, after the correction | 100 | 200 | 191 | 9 | 0 |
| 13 | 100 | 201 | 192 | 9 | 0 |
| 20261224 | 500 | 1006 | 959 | 47 | 0 |

The third state of seed 11 (case 29, state 1): every profile named `overflow-checks = true`, one
package `debug-assertions = false` beside it, and `build.rustflags` held `-C debug-assertions=off`.
cargo passes `-C overflow-checks` only where it differs from debug-assertions
(`src/compiler/mod.rs` of the pinned cargo, lines 1485 to 1504), and the flags come after it, so
every package without that difference had no checks; the unit graph said on for all of them. It is
now a fixed case of `overflow_checks_that_differ_beside_crates_rustflags_and_opt_levels_answer_as_cargo_run_or_are_refused`.

`seed-20261224-500-cases.txt` is the line of the run of 500 cases.

## Against the faults it has to find (2026-12-25)

Condition of the coordinator: each of the seven faults found before the release (F17 to F22 and the
case of seed 11) is put back into the program alone, and the random comparison has to find it within
150 cases for five seeds (20261224, 20261225, 20261226, and 1 and 2 of the review).
`generator-check.py` builds each fault into a separate worktree and runs the test with
`RUSTERPRET_STOP_AT_THIRD`; `generator-check.txt` is its output. With the first kit it found F19 in
none of 500 cases and F20 in none of 150; each gap led to a form or a weight, and every change of a
weight was run again against all seven, because a weight that helped one fault cost another (mixed
states every second draw found F17 and lost F19). The table and the probability of a missed fault are
in the changelog under the tests of 0.1.38.
