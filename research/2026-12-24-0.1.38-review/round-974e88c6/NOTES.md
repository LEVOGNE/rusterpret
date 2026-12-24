# Review of the 0.1.38 candidate at `974e88c6` (program `e72b0a2a`)

Reviewer thread 7f3d8fcf, 2026-12-24 22:50 to 2026-12-25 00:10. Delta `da3e229c..974e88c6`. Own
worktrees, ports 29021 to 29024, own caches; the mark folder was empty before every run. Load 13 to 25
(own runs and the developer's installation probes), disk pressure 2 to 25; times are rough readings.

## Verdict

No wrong answer found. Every case of the earlier rounds and every new one answers as `cargo run` or
is refused with a reason. What remains are remarks, none of them a wrong answer:

| | remark |
| --- | --- |
| B2 | the rule "two libraries share an instance with a check and have other settings" refuses ordinary code: a page and two libraries that each use `format!`, `Vec<Box<dyn Fn>>`, `sort`, `HashMap`, `dyn Error` and `Rc<dyn Any>` are refused as soon as one library alone has other overflow checks (`broad38b.py`). `767f14c5` refuses the same, so it is the basic rule, not the rule of F20 |
| T9 | mutations `first-flag-wins` and `y-and-true-read-as-off` survive: no test has two flags for one setting in a row, and none the values `y` or `true` |
| T10 | mutation "no cast is a check" (unsizing and function pointers removed together) survives, because the constant catches the isolating test; `miss38b.py` separates them at run time |
| G | the generator finds every known fault with seed 1 within 150 cases, but F17, F19 and F20 only after 77, 101 and 88 cases (F17 with seed 2 after 104): the margin to 150 is small |

## 1. `-C debug-assertions` and F22 (`flags38d.py`)

Read against the rule of cargo the developer cites: `Crates::checking` takes the named setting when
`overflow_checks` and `debug_assertions` of the unit differ (cargo then passes `-C overflow-checks`
itself, before the flags), and the flag otherwise; `-C overflow-checks` in the flags makes every crate
alike; the last flag wins.

44 arrangements, 65 calls each: 42 are 65 of 65 as `cargo run`; the two with an invalid value
(`=maybe`) fail in cargo and are answered with the diagnostic. Among them: debug-assertions on and off
beside "dependencies off" and "page off, dependencies on"; `debug-assertions = false` in the profile
of dev or of `m`, with and without a named overflow setting (one of them a differing state the flag
creates: `m` stays on while everything else goes off, 25 of 65 calls panic natively); opt-level 3;
both orders with `-C overflow-checks`; on then off and off then on; the values n, no, false, y, yes,
true, on, off for both flags; the five spellings without a value and with `--codegen`.

## 2. What the generator does not cover

`ways38.py`, all 13 calls (the earlier ten, `OnceLock`, a thread, `format!`), each uniform, `a` off,
`b` off: uniform as `cargo run` (the thread is "not supported yet"), differing 501 every time.
`inst38.py` (registry crate with content of its own, two levels): 715 of 715, the same refusals as on
`767f14c5`. `miss38.py` and `miss38b.py`: right or refused, as on `da3e229c`.

The generator against the known faults (`gen38.py`): each fault built in again, the random test run
with `RUSTERPRET_STOP_AT_THIRD` and at most 150 cases.

| fault built in | seed 1: first third state after |
| --- | ---: |
| F17 (other opt-levels allowed, the page shares by its session) | 77 cases (seed 2: 104) |
| F18 (`-C overflow-checks` of the flags ignored) | 6 |
| F19 (key without the state of the profiles) | 101 |
| F20 (no cast and no constant counts) | 88 |
| F21 (any word with the name) | 3 |
| F22 (flag without a value) | 47 |
| seed 11 (debug-assertions of the flags ignored) | 1 |

## 3. Breadth

`broad38.py`: 50 of 50, no refusal. `broad38b.py`: B2 above.

## 4. A uniform project against 0.1.37

`same38.py`: status, steps and bodies of 65 calls the same in three projects, no folder `shared`.
The times were taken under the reviewer's own load and say nothing.

## 5. Suite and mutations

Suite: 492 passed, 1 failed (`documents_and_installer_stay_in_step`), 11 ignored, 1650 s under load.

Mutations (`mutate38d.py`, twelve tests of the area): killed `flag-without-value-missed`,
`debug-assertions-of-the-flags-ignored`, `flags-beat-a-named-overflow-setting`,
`one-word-form-missed`, `key-without-fingerprint` (by the isolating test); survive `first-flag-wins`,
`y-and-true-read-as-off`, `no-cast-and-no-constant-is-a-check`.

## Not run

Another target, macOS, the measurement, seeds 2 and 3 of the generator against F18 to F22.
