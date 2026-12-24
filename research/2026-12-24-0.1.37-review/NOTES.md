# Independent review of the 0.1.37 partial candidate (stages one and two of the snapshot)

Reviewer thread 7f3d8fcf, 2026-12-24 02:45 to 04:30. Commits: `016756a4`, then `9400298e`, then
`92df72f8` (no product code changed between the three; `git diff 016756a4 92df72f8 -- src` is
empty). Base for comparisons: `v0.1.36`. Own worktrees under the reviewer's temporary folder, own
ports 29020 to 29039, own `RUSTERPRET_CACHE` for every server. The mark folder was empty before every
run. `T` in the outputs is the reviewer's temporary folder, `B` the folder of one case, `P` the shared
project folder.

## Verdict

Stages one and two hold for what they were built for: after `cargo config get --show-origin` no cargo
call reads a configuration of the project or above it, the snapshot is written with mode 0600 and
removed after a normal end, and every new test is killed by a mutation of what it guards, apart from the
mode of the file. Four findings, all small and all outside the path of foreign native code:

| | finding | kind | 0.1.36 |
| --- | --- | --- | --- |
| F12 | `[env]` entry whose `value` and `relative = true` come from two files: the path is joined to the folder of the file that holds `relative`, cargo joins it to the folder of the file that holds `value` | wrong answer, silent | right |
| F13 | `kill -9` of the server while it prepares: `calls/<pid>-<run>/snapshot.toml` with the token of the configuration stays in the cache, also after the next start and its normal stop | secret at rest | no snapshot |
| F14 | served through a symbolic link: `option_env!("PWD")` is the resolved path, `cargo run` and 0.1.36 give the path of the link | wrong answer, silent | right |
| F15 | `[env] PWD = { value = "...", force = true }`: cargo gives the page the forced value, 0.1.37 the project folder | wrong answer, silent | right |

Behaviour change without a wrong answer: a value of the configuration that holds a line break
(`"""…"""` or `"\n"`) now gives 501 ("holds a line this version cannot take into its snapshot"), 0.1.36
answered as `cargo run`.

Test gaps: no test checks the mode 0600 of `snapshot.toml` (mutation `mode-open` survives); the
budget test does not hold the other profiles to their fixed budget (testctl mutation
`budget-all-profiles` survives).

## Point by point

### 1. Snapshot (`Frozen::of`, `Crates::frozen`, `Crates::cargo`)

At run time (`trace37.py`, `strace -f` on a server with configurations in the project, in a member,
above the project and in the cargo home): the call with `--show-origin` opens the three files of the
home, above and the project; each of the following 26 calls of cargo opens only
`calls/<pid>-1/snapshot.toml` and `<home>/config.toml`. No call opens the configuration of the project,
of the member or of the folder above.

Spellings (`snap37.py`, `snap37b.py`, each case native `cargo run`, 0.1.36 and 0.1.37):

| case | 0.1.37 |
| --- | --- |
| `#`, `,`, `]`, `[` inside a string; literal string with a backslash; dotted quoted key `"E.F"`; `\t`, `ä`, `\U0001F600`; spaces at both ends; empty string; `x = y` as a value | as `cargo run` |
| quoted keys `"A"` and `'B'` | as `cargo run` |
| value with a line break, multi-line or escaped | 501, 0.1.36 answered |
| `env.*.relative` in the project, in the folder above, in the home, in a file included beside or deeper, with `force` and with a dotted name | as `cargo run` |
| `value` and `relative` from two different files, both directions | **F12** |
| `force = true` over the environment of the server; scalar `build.jobs` set in the environment | as `cargo run` |
| list `build.rustflags` in the home (also with `--cap-lints`, which rustc refuses twice), in the home and the project, as one string, `target.<triple>.rustflags` in the home | as `cargo run`; the home is read again at every call, the lists do not double where it could be seen |
| `include` beside, deeper, optional and missing (without `--api`) | as `cargo run` |

In code: `Frozen::base` takes the folder of the origin of the `.relative` entry for both entries
(`relative` in `Frozen::of`); cargo resolves `env.<name>.value` against the definition of the value.
The rank holds: `with_a_snapshot_…` dies when the keys set in the environment are no longer left out
(mutation `environment-kept`).

### 2. Known limits

- The cargo home is read by cargo at every call (trace above). It lies outside the served folder; a
  change between the snapshot and a later call of the same preparation is not covered. Accepted limit.
- Configuration above the cache and not above the project: `cold_start_a_configuration_above_…`
  passes (ignored test, run alone), and dies when the check is removed (mutation `stray-unchecked`).
- `target.<host>.linker` of a configuration is allowed by the check of the table and now stands in the
  snapshot, whose `--config` outranks `CARGO_TARGET_<HOST>_LINKER=/nonexistent/…` in the environment
  of cargo. `link37.py`: a project with a build script and a linker of the project (absolute and found
  on `PATH`, in the project and in the home) is refused with 501 for the build script before cargo
  builds anything; the linker of the project never ran, also not on 0.1.36. In code the environment
  no longer has the last word; it costs nothing as long as everything that links is refused before.
- **`include` behind `--api`:** with the snapshot every later call reads what `config get` showed, so
  the window between the check of the included files and their use by cargo closes for all calls but
  the one that writes the snapshot. It can be allowed when the check runs on the output it writes: every
  origin that `--show-origin` names must be a file the server allows (the home, above the project, or
  inside the served folder after resolving links, no special file), checked on exactly the text that
  goes into `snapshot.toml`, the included files taken into the watched list, and F12 corrected first,
  because included files are where `value` and `relative` most often part. Without these three
  conditions it stays 501.

### 3. Secrets

`secret37.py`, `secret37b.py`, `secret37c.py`, token in the project configuration:

- During a preparation the snapshot has mode 0600 and holds the token in clear text.
- `kill -9` of the process group during the preparation: the snapshot stays; the next start, one GET
  (200) and a normal stop leave it in place (`calls/<dead pid>-2/snapshot.toml`). **F13.**
- With the cache inside the served folder as `.c` and `--api`: `read` of the file and of its folder
  answer 403, `pages` does not list it, a page that reads it with `std::fs` gets 501; without `--api` a
  GET of the path is 404, a page can read it with `std::fs`, as it can read the configuration itself.
- After a normal stop no file with the token is left (as the test says).

### 4. Window test (`a_variable_written_under_env_while_cargo_waits_…`)

Holds: dies when cargo runs in the project with the snapshot (`not-apart`) and when the snapshot is
not passed (`snapshot-not-passed`). The only file read after the snapshot besides it is the home
configuration (trace), which the test does not write.

### 5. `RUSTERPRET_CALLS_STOOD`

- `[env]` in the project and in the home, with `force`, as a dotted key and with `D` in the key:
  501 "a name reserved for Rusterpret" in 0.1.36 and 0.1.37.
- In the environment of the server: `Crates::cargo` sets the name on every call (empty when alive),
  behind `--api` the environment is cleared first. Rustflags cannot set a variable; build scripts are
  refused before cargo runs.
- The name cannot be injected. What it writes is the problem: `Shim::record` replaces `PWD` whatever
  cargo set, so a forced `[env] PWD` (F15) and the logical path of a link (F14) are lost.

### Variables at the calls of the compiler (question of the coordinator)

The comparison of the developer covers what one project with one page shows. Outside it:

- `PWD` from `[env]` with `force` (F15) and the logical `PWD` of a folder reached through a link (F14).
- `OUT_DIR` exists only with a build script (refused); `CARGO_TARGET_TMPDIR` and `CARGO_BIN_EXE_*` only
  for integration tests and benches, which the analysis does not build; `CARGO_RUSTC_CURRENT_DIR` is in
  the fifteen names. No further variable found that depends on the folder cargo runs in.
- The test with fifteen names checks that no value names `calls/` or `apart`, and that `PWD` is the
  canonical project; it cannot see F14 and F15.

### 6. prune and testctl

- `a_prune_leaves_the_folder_another_prune_is_removing` dies when the lock of another prune is not
  seen (`prune-lock-ignored`).
- testctl (`testctl-mutations.txt`): an area started without its own session (`start_new_session=False`)
  and a stop that signals only the leader (`os.kill`) are killed by
  `the_test_control_ends_the_processes_of_an_area_…`; a budget of three times the calm run is killed
  by `the_budget_of_quick_…`. The calm budget applied to every profile (`if not calm:`) survives:
  the test does not check that `nightly` and `full` keep their fixed budget although its name says
  "only quick".

### Overflow per instance (`92df72f8`)

`over37.py`, the page and library of the test, sixteen calls, native against Rusterpret:

| how the setting differs | 0.1.37 |
| --- | --- |
| `profile.dev.package.l`, in the manifest and in `.cargo/config.toml`; `package."l@0.1.0"`; `package."*"` | 501 |
| `CARGO_PROFILE_DEV_PACKAGE_L_OVERFLOW_CHECKS=false` | cargo ignores it, all panic, as cargo run |
| `CARGO_PROFILE_DEV_OVERFLOW_CHECKS=false`; `-C overflow-checks=off` and `-C debug-assertions=off` in rustflags and in `RUSTFLAGS` | all crates alike, as cargo run |
| `debug-assertions` off for `l` or for dev with overflow unset; dev overflow off with `l` debug-assertions on | as cargo run |
| `opt-level` 3 for dev or for `l` only, overflow equal; dev opt 1 off, `l` opt 0 | as cargo run |

No case with a different setting answered without 501. The check reads `overflow_checks` from the unit
graph of cargo, so every way cargo resolves a profile is covered; a per-crate `-C overflow-checks`
through rustflags would need `profile.*.rustflags`, which stays switched off. Mutation
`differing-package-allowed` is killed by the new test.

## Suite and mutations

Suite on `9400298e` (product code as `92df72f8`): 475 passed, 1 failed
(`documents_and_installer_stay_in_step`, placeholder in the changelog, as announced), 10 ignored, 946 s.
On `92df72f8` the three new or changed tests alone: passed.

Mutations (`mutate37.py`, `mut.txt`, `cold-mutation.txt`): baseline survives; `stood-ignored`,
`snapshot-not-passed`, `not-apart`, `environment-kept`, `relative-left`, `stray-unchecked` (with the
ignored cold test), `prune-lock-ignored`, `differing-package-allowed` killed; `mode-open` survives.

## Not run

Mac and other platforms; `include` behind `--api` (stays 501 in the candidate, judged in code and on
the plain server); a change of the home configuration inside one preparation; timing of the extra
call (measurement belongs to the developer).
