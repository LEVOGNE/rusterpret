# Independent review of the first 0.1.39 candidate, `927262e5` (choice of the exporter, stage two)

Reviewer thread 7f3d8fcf, 2026-12-25 11:20 to 13:40. Base `main` `df0ec786`. The first runs were on
`7349f08f` and were stopped when the candidate changed; everything below is `927262e5` unless named.
Own worktrees, ports 29021 to 29028, own caches; the mark folder was empty before every run. Load 5 to
12, disk pressure 7 to 39 (`/proc/pressure/io`, some avg10).

## Verdict

No finding. The new call of `cargo build` starts no program but cargo, the wrapper of Rusterpret and
the compiler for its questions; the marks it reads are those of `cargo run -v` in every arrangement
tried; the answers are those of `cargo run`. Six guards have no test (T13).

## (a), F-C, F-D: native code through the new call

`native39.py`, `native39b.py`, a page with `m`, `a`, `b`, `a` without overflow checks:

- `strace -f` of a server on a warm cache, one preparation: programs started are cargo (8, one of them
  `build`), the wrapper of Rusterpret (11) with its guard shell, the compiler for `--print` and `-vV`
  (5), the compiler for the two real check calls, two analysis processes. No linker, no build script,
  nothing else. (The cold start shows linkers and build scripts of the standard library, as before.)
- No file opened for writing outside the cache apart from temporary files of the linker in the cold
  start; no connection.
- Scripts that leave a mark as `build.rustc-wrapper`, `rustc-workspace-wrapper`, `build.rustc`,
  `rustdoc`, `target.<host>.linker`, `runner`, `[env] RUSTC_WRAPPER` and `RUSTC` forced: none ran,
  the page answers `44`; behind the interface `[env]` is refused.
- A build script in `a`: 501 before the call, did not run.
- `[env] RUSTERPRET_CALLS_MARKS` and `_SEEN`: 501, reserved name, nothing written.
  The same two names in the environment of the server: answers as `cargo run`, no file made
  (`Crates::cargo` sets both on every call).
- `m` as `rlib` with `cdylib`, with `dylib`, `lib` with `staticlib`: as `cargo run`, nothing linked.
- After the preparation `calls/` holds only the lock of the server.

Read in code: the folder `calls/<pid>-<run>/marks.built` is the target folder of the call, removed
before and after; a build script is refused by the check calls before, so cargo has no unit to run;
were there one, the wrapper would produce no binary and cargo would fail to start it.

## (b) writes and the network

Above: nothing outside the cache, no connection. `--frozen` is on the call.

## (c), F-A: the marks against `cargo run`

`marks39.py`: the marks the candidate tells its gate against `-C metadata` of `cargo run -v` in the
project, and the answers against `cargo run`, each with `a` off and with `b` off.

| arrangement | marks | answers |
| --- | --- | --- |
| plain; renamed dependency; workspace with members; platform dependency; edition 2021 (`7349f08f`); a feature one library turns on (`7349f08f`); `RUSTFLAGS` and `__CARGO_DEFAULT_LIB_METADATA` in the environment (`7349f08f`); opt-level 1 (`7349f08f`) | the same | as cargo run |
| members with `default-features = false` (the case of F-A); `default-members`; optional dependency by a default feature; dev-dependency with a feature under resolver 1 and 2 | the same | as cargo run |
| two versions of one crate | – | 501, the crate named more than once |
| a library outside the served folder | – | 501, as before |
| `-C metadata` in rustflags | – | 501, as before |

`inst38.py` (two levels of libraries and a registry crate, 21 profiles): 1105 of 1105 calls as
`cargo run`; the six profiles 0.1.38 refused for a shared instance answer now, the four mixtures of
opt-levels stay refused.

Not run: `[patch]`, a git dependency, another target.

## F-B: states

`states39.py`, both placements: cold start, second start, a change of the manifest that compiles
nothing, the other library off instead, back, a feature of `m` turned on by `a`, another feature
instead, opt-level 1 for all, all back, start after `cache prune --all`: every answer as `cargo run`
of that state (20 of 20). `marks-seen` held 19 lines at the end.

A stale line in `marks-seen` cannot make the guard pass wrongly: a line proves the formula only when
the identity computed from it equals the identity the compiler gives the crate now, so a line of
another state either fails to match or is that identity. The guard proves the formula, not the marks
of the build call; those rest on the call choosing what `cargo run` chooses (table above).

## (d) the new reasons behind the interface

They name a crate by its name and nothing else; no path, no mark. Seen: "cargo names the crate `m`
not at all or more than once".

## (e) time

`time39.py`, five later starts each, load 5 to 9 and disk pressure 39 at the start: differing project
344 to 458 ms (one 1506) against 218 to 502 (one 1196) for 0.1.38, which refuses it; uniform 231 to
374 (one 783) against 228 to 345. Rough reading: about 100 ms more where packages differ, nothing
where they do not.

## Suite and mutations

Suite: 500 passed, 0 failed, 11 ignored, 1225 s.

Mutations (`mutate39.py`, 13 tests of the area): killed `dry-call-runs-the-compiler`,
`choice-by-name-only`, `largest-instead-of-smallest`, `marks-of-the-check-calls-as-native`.
Survive (T13): `formula-never-checked`, `failed-call-taken`, `crate-named-twice-taken`,
`forced-version-allowed`, `stage-one-undone`, `build-folder-not-removed-before`. Each is a guard that
answers 501 or keeps a folder clean; no test reaches it. `marks39.py` has the arrangement for the
crate named twice.

## Remarks

- The folder of the cache is still named `0.1.38-2-…`.
- `cache prune --all` keeps the shelf of the own version, so "after prune" is a start on the same
  shelf.
