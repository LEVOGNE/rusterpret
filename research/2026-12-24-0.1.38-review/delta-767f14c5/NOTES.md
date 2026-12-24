# Delta review of the 0.1.38 candidate at `767f14c5`

Reviewer thread 7f3d8fcf, 2026-12-24 14:10 to 17:00. Delta `f8709618..767f14c5`. Own worktrees,
ports 29021 to 29024, own caches; the mark folder was empty before every run. Disk pressure of
`aide` between 19 and 69 (`/proc/pressure/io`, some avg10), so times are rough readings.

## Verdict

Not ready. F17, F18 and B1 are corrected in every case of the first round. Three new ways to a wrong
answer without a message were found:

| | finding | kind |
| --- | --- | --- |
| F19 | a running server that goes from one differing state to another keeps a function of the page whose calls were resolved for the first state: `44` where `cargo run` and a fresh server give `panic` | wrong answer, silent, in a running server |
| F20 | `Makers::overflowing` does not see a method that is reached only through a vtable the shared instance builds (an unsizing cast, no call): no 501, and the instance taken is not the one rustc takes | wrong answer, silent |
| F21 | `flagged` looks for the text `overflow-checks` anywhere in a word of the flags: `--cfg feature="overflow-checks"` counts as `-C overflow-checks`, the project is taken as uniform, 20 of 65 calls are wrong | wrong answer, silent |

## (1) F17 and F18 again

`inst38.py`, 21 profiles: every profile is 65 of 65 as `cargo run` or refused, 715 of 715 for those
answered. Refused with the new reason of opt-levels: the four mixtures of opt-levels with other
checks. Refused for a shared instance: `l` off, registry crate off, `l` and `m` off, page off with
`l` or the registry crate on, opt 1 with `l` off. Answered now and refused before: `m` off, page off
with `m` on.

`flags38c.py`, "all dependencies off" or "page off, dependencies on" in the profile:

| flags | result |
| --- | --- |
| `RUSTFLAGS=-C overflow-checks=on`; `RUSTFLAGS=-Coverflow-checks=off`; `CARGO_ENCODED_RUSTFLAGS` | 65 of 65 |
| configuration: one word `-Coverflow-checks=on`; `-C overflow-checks` without a value; on then off; off then on | 65 of 65 |
| configuration on with `RUSTFLAGS` off; configuration on with `RUSTFLAGS` holding only a cfg (cargo takes the environment alone) | 65 of 65 |
| `target.<triple>.rustflags`; `target.'cfg(unix)'.rustflags`; `target.'cfg(windows)'.rustflags`, which does not apply | 65 of 65 |
| `-C debug-assertions=off` | 501 |
| `--cfg feature="debug-assertions"` | 501, not needed |
| `--cfg feature="overflow-checks"` | 45 of 65, **F21** |
| `profile.dev.rustflags` | cargo itself refuses the manifest |

## (2) B1 and `Makers::overflowing`

`broad38.py`: all 50 calls as `cargo run`, no refusal left.

`miss38.py`, `miss38b.py`: a library `m` with generic functions, two libraries `a` and `b` that both
make their instances for `u8`, a page that uses `a` and `b` and calls one function of `m`; `a` off,
`b` off, page off with `a` on, page off with `b` on.

| the shared instance | result |
| --- | --- |
| calls a closure directly | 501 |
| returns a closure as `Box<dyn Fn>` | 501 |
| returns a closure as a function pointer | as cargo run in all four |
| returns `Box<dyn Shown>` of a generic type whose method adds | `a` off: cargo run `44`, served `panic` (**F20**); the other three as cargo run |
| no arithmetic (`quiet`) | as cargo run |

Read in code: an indirect call (`func` that is no `FnDef`) and `InstanceKind::Virtual` count as a
check; intrinsics are skipped, which is right because the panic of an overflow is an `Assert` in
MIR; functions with `#[rustc_inherit_overflow_checks]` carry such an `Assert` or
`RuntimeChecks::OverflowChecks`; `Step` and ranges call them; constants are evaluated by the
compiler and do not depend on the setting; drops are followed into their glue. More than 20,000
instances count as a check, so the page is refused. What is missed is everything an instance hands
out without calling it: the methods of a vtable (F20) and a function or closure turned into a
pointer. The second matched `cargo run` here four times of four, which rests on the choice between
the exporters alone.

Native behaviour seen on the way: a page that names neither `a` nor `b` makes its own instance (the
candidate does the same); with both used, rustc took the crate with the checks off in all four
arrangements.

## F19

`miss38.py`, last part. `m` exports only `<u8 as Sum>::sum` for `Copied<Iter<u8>>`; the page calls
`[200u8, 100].iter().copied().sum::<u8>()`. State one: `m` off. State two: `l` off (an unrelated
library), `m` on. A fresh server and `cargo run` give `44 44 1` and `panic panic 1`. The running
server after the change of `Cargo.toml` gives `44 panic 1`, and after the change back `44 44 1`.
`Iterator::sum` of the page is a kept library function with the key "made by page"; the key does not
hold what its calls were resolved to, and the stock outlives the change of the profile.

## (3) The mutations called equivalent

- `libraries-always-share`: equivalent since differing opt-levels are refused; at one opt-level the
  libraries and the page share alike, and at opt-level 2 or 3 nothing but `#[inline(never)]`
  instances is exported. Survives again.
- `reaches-always`: equivalent in what can be built: a library that makes an instance exports it at
  opt-level 0, 1, "s" and "z", so the caller is among the exporters and wins before the question of
  reach; the page reaches everything. Survives again.
- `kept-without-maker`: not safe to call equivalent while F19 stands, since the key decides what a
  running server keeps.

## (4) and (5)

Mutations of the new code: `mut.txt`.

Uniform projects against 0.1.37 (`same38.py`): status, steps and bodies of 65 calls the same in
three projects, no folder `shared`. The times were taken while the mutations built and under disk
pressure and say nothing.

Suite: 489 passed, 1 failed (`documents_and_installer_stay_in_step`, the placeholder), 10 ignored,
1060 s.

## Not run

Another target, macOS, the measurement, F19 on `f8709618`.
