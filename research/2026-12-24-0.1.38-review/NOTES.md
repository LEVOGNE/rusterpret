# Independent review of the 0.1.38 candidate `f8709618` (overflow checks per instance)

Reviewer thread 7f3d8fcf, 2026-12-24 13:25 to 16:10. Base: the program of 0.1.37 (`3760904c`).
Own worktrees, ports 29021 to 29024, own caches. The mark folder was empty before every run. The disk
was under pressure of `aide` the whole time (`/proc/pressure/io` some avg10 between 17 and 79), so
every time below is a rough reading only.

## Verdict

Not ready. Where the page and every package share generics alike (one opt-level for all, the usual
case) the candidate follows each instance as `cargo run`: 828 of 845 own calls, and every difference
belongs to F17. Two ways give a wrong answer without any message, both answered with 501 by 0.1.37,
and the new 501 for shared instances is wide.

| | finding | kind | 0.1.37 |
| --- | --- | --- | --- |
| F17 | the page at opt-level 2 or 3 and a library at opt-level 0, 1, "s" or "z" with other overflow checks: the page takes the library's instance of a generic function, natively it makes its own. 6 to 11 of 65 calls differ (`44` for `panic` and the reverse) | wrong answer, silent | 501 |
| F18 | a profile gives a package other overflow checks and `build.rustflags` holds `-C overflow-checks`: natively the flag wins for every crate, the candidate follows the profile for the libraries. 43 and 20 of 65 calls differ | wrong answer, silent | 501 |
| B1 | the 501 "two libraries share an instance …" is raised for any instance two crates with other settings both export and the page reaches, also one without arithmetic (`Vec<u8>::push`, `String` from `chars().rev().collect()`). A page with strings, one local library and strsim with `overflow-checks = false` is refused although no answer depends on it | refusal wider than needed | 501 (all) |
| T4 | no test runs `Pressure`: the only check is a line of the source of `testctl.py` | test gap |
| T5 | mutation `libraries-always-share` survives: no test has a library at opt-level 2 or 3 beside one that exports instances | test gap |

## F17, the cause

`Taken::paged` hands the analysis of the page only `debug-assertions` and `overflow-checks`; the
opt-level of the page is dropped, so `tcx.sess.opts.share_generics()` in `Makers::shares` is true for
the page whatever its profile says. For the libraries `Crates::profile` reads the opt-level from the
unit graph, and they are right (`l` at opt-level 3 calling `m` at opt-level 0: as cargo run).
`inst38.py`, profiles "page opt 3, m opt 0 and off", "page opt 3 and off, m opt 0 and on, l opt 1
and on"; `flags38.py`, "page opt 2, m opt 0 and off", "page opt 3, m opt 1 and off".

## F18, the cause

`Crates::profiles` reads `overflow_checks` of the unit graph; flags of `build.rustflags` (and of
`RUSTFLAGS`) come after the flags of the profile at every call of the compiler and win. The page gets
them through the record of its call; the libraries are judged by the graph. `flags38b.py`:
"all deps off in the profile, rustflags -C overflow-checks=on" 22 of 65, "page off and deps on in
the profile, rustflags -C overflow-checks=off" 45 of 65; with `-C debug-assertions=off` and without
flags 65 of 65. `-C opt-level` in rustflags is refused with 501.

## Point 1, own cases (`inst38.py`)

A page, a library `l` that depends on a library `m`, and the registry crate
rusterpret-test-faulty with four functions added; 65 calls: arithmetic of the page, `Iterator::sum`
and `product`, `pow`, `next_power_of_two`, `abs`, negation, shift, plain, `#[inline]`,
`#[inline(never)]` and generic functions of `m`, a `const fn` at run time and in a constant, default
methods of a trait of `m` for types of `m`, `l` and the page, called directly, through `dyn` and
through a generic function, closures made in `m` and called in the page and the reverse, boxed
closures, function pointers, a generic struct, and the same through `l`.

| profile | result |
| --- | --- |
| uniform; all off; uniform with other opt-levels | 65 of 65 |
| page off, all others on | 65 of 65 |
| opt 1, 2, 3 and "s" for all with `m` off; opt 3 with `l` off | 65 of 65 |
| page opt 0, `m` opt 3 and off; page opt 0, `l` opt 3 and off | 65 of 65 |
| `m` debug-assertions off, overflow not named | 65 of 65 |
| page opt 3, `m` opt 0 and off | 59 of 65 (F17) |
| page opt 3 and off, `m` opt 0 and on, `l` opt 1 and on | 54 of 65 (F17) |
| `l` off; `m` off; registry crate off; `l` and `m` off; page off with one of them on; opt 1 with `l` off | 501, two libraries share an instance (in this project `l`, `m` and the registry crate each export `Iterator::sum` for a slice of `u8` or `copied().sum()`) |

## Point 2, the own build folder and the change in a running server (`switch38.py`)

22 pages, one library. Uniform, differing, uniform, differing in one running server: the answers of
each state return (13 pages change between the states), a second server on the same cache answers
alike while the first runs, and fresh servers with fresh caches give the same answers for both
states. `crates/<project>/shared` exists only after the differing state.

## Point 3, `-C incremental`

The folder is `<cache>/<version>/locals/<pid of the server>/incremental`, beside
`locals/<pid>.lock`; it stays after the stop and is removed by the next start with its
`locals/<pid>`. Behind the interface `describe` shows the argument as `-Cincremental` without a
value, the library folder with `<cache>`, and no answer of `run`, `describe`, `pages` or of a
library that does not compile holds a real path or the word of the folder (`api38.py`; `about` names
the served folder, as before).

The cache folder of the candidate is still named `0.1.37-2-…`: the version is not raised yet, so
until then it shares its folder with an installed 0.1.37.

## Point 4, a uniform project

`probe27.py compare` (23 requests without a manifest): 0 differ, the server output is the same apart
from times. `same38.py`, three uniform projects with the 65 calls, 0.1.37 beside the candidate:
status, steps and bodies the same, no folder `shared`. Preparation at later starts under the disk
pressure: 205 to 466 ms against 205 to 445 ms, three starts each; no difference that this noise
would show. The developer's measurement was not repeated.

## Point 5, the 501

Complete apart from F17 and F18. Too wide in B1 (`broad38.py`): with "only the libraries use
`Vec<u8>`" every profile answers; once the page uses it too, "reg off" and "l off" are refused; with
strsim and strings "strsim off" and "l off" are refused. "all deps off" and "uniform" always answer.

## Suite and mutations

Suite: 486 passed, 1 failed (`documents_and_installer_stay_in_step`, the placeholder), 10 ignored,
1064 s under the disk pressure. The tests under another target did not run here.

Mutations (`mutate38.py`, `mut.txt`), against the eight tests of the area; the baseline survives.

| mutation | result |
| --- | --- |
| `maker-always-caller`, `page-never-shares`, `runtime-checks-of-the-session`, `asserts-of-the-session`, `split-never`, `no-emit-mir-for-locals` | killed |
| `libraries-always-share` (a library shares whatever its opt-level) | survives (T5) |
| `no-emit-mir-for-crates` (the shim no longer adds `--emit=mir` for crates cargo builds) | survives: no test has a crate of a registry that exports an instance while the settings differ (T6) |
| `no-own-build-folder` (cargo builds in the same folder in both states) | survives: the test of the running server has only a local library, which cargo does not build (T6) |
| `never-rule-dropped` (`#[inline(never)]` generics are not shared without share-generics) | survives (T7) |
| `reaches-always` (an exporter counts whether the caller depends on it or not) | survives (T7) |
| `kept-without-maker` (the key of a kept library function without the crate that makes it) | survives (T8) |
| `other-target-allowed` | survives here, the tests under another target did not run |

`inst38.py` is offered as the pattern for T5 to T7: its registry crate, its two levels of libraries
and its `#[inline(never)]` function are what the tests of the candidate lack.

## Not run

Another target; macOS; the measurement; `Pressure` itself (starting `testctl.py full` would start the
suite when the pressure is low).
