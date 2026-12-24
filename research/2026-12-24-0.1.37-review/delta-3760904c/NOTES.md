# Short review of 0.1.37 at `69671966` and `3760904c` (T1 to T3, F16, the pending lock)

Reviewer thread 7f3d8fcf, 2026-12-24 05:10 to 06:00. Delta `158478e5..3760904c` (`src`, `tests`);
between `d0011709` and `158478e5` only a gate cut and documents. Own worktrees, ports 29027 to 29038,
own caches; the mark folder was empty before every run.

## Verdict

T1, T2, T3 and F16 are closed. `Crates::lexical` equals `paths::normalize_path` of the pinned cargo,
and the pending lock leaves no window in which a living server loses its runs. No new finding. Four
mutations survive. One is a small test gap (`pending-kept`), and three are equivalent at run time or
covered by a second check.

## (1) Mutations (`mutate37c.py`, `mut.txt`, on `69671966`)

| mutation | result |
| --- | --- |
| `f13-clean-locked-too` | killed by `a_new_server_leaves_the_runs_of_a_living_server_and_removes_those_of_an_ended_one` |
| `f13-snapshot-kept` | killed by `the_snapshot_is_removed_after_the_last_call_of_cargo_before_the_preparation_ends` |
| `s3-unchecked-unknown-allowed` | killed by `behind_the_interface_an_included_file_that_starts_to_include_outside_before_cargo_reads_it_is_refused` |
| `no-rename` (the pending lock never becomes `<pid>.lock`) | killed by two tests |
| `f16-reached-raw`, `f16-unchecked-raw` each alone | survive: `within` and `lone` flatten in `reached` as well, and cargo already prints the origin flat, so one flattening suffices |
| both together (`f16-both-raw`) | killed by `behind_the_interface_an_include_of_the_cargo_home_into_the_served_folder_is_taken_as_cargo_run` |
| `pending-kept` (a `-pending` of an ended server is left) | survives: an empty file is left behind, and no run is affected. Small test gap |

## (2) Flattening against the read of cargo

The source of the pinned cargo (`cargo -Vv`: commit `ede6cefe`) has `ConfigInclude::resolve_path` at
`src/context/mod.rs:2132` to 2138, which joins the include to the folder of its definition and calls
`paths::normalize_path` before reading. `normalize_path` is at `crates/cargo-util/src/paths.rs:86`
to 118. cargo therefore reads the flattened path. When a link stands before the `..`, cargo does not
go through it, so what cargo reads is what Rusterpret checks.

`lexical-against-normalize-path.rs` holds both functions verbatim, `normalize_path` from cargo and
`Crates::lexical` from `3760904c`. On 25 paths they agree everywhere: `..`, `../..`, `a/../..`,
`/..`, `/../..`, `/a/../../b`, `./`, `./a/./b`, `a//b`, the empty path, `.`, `a/..`,
`../site/../cargo-home`, `//a`, `/./..` and others. Read line by line, they also agree everywhere:

- At the root, `..` is dropped.
- Without a name part before it, `..` is kept.
- After a name, `..` removes that name.
- Prefix components only occur on Windows.

At run time (`inc37h.py`, `cargo run` against the server with and without `--api`), `far/a.toml`
sets `--cfg probe`. Three includes were tried:

- `lnk/../a.toml` from the project, with `.cargo/lnk` pointing to `far/deep`
- `SITE/lnk/../inner.toml` from the cargo home
- `lnk/../../inner.toml`

In all three, `cargo run`, the server without the interface and the server behind it give the same
answer and read the flattened file in the served folder. None reads the one behind the link. A path
whose flattened form lies inside while the file cargo reads lies outside cannot arise, because cargo
reads the flattened path itself. If a part of the flattened path is a link, `lone` and `unchecked`
refuse it, because the resolved path differs from the flattened one.

## (3) The pending lock

Read in code (`Crates::reserved`, `3760904c`):

- **A server that cleans up while another starts:** it can take the still free `-pending` of a server
  B that is starting, between B's `create_new` and its `try_lock`, and remove it. B then fails at
  `try_lock` or at `rename` (ENOENT). That call of cargo ends with an error, `claimed` is not filled,
  and the next call tries again. B has no runs yet, so none can be lost. Before this change, B could
  hold a lock on a file without a name.
- **After the rename:** B already holds the lock, so a cleaning server cannot get it and leaves the
  file.
- **A planted `<pid>.lock`:** `rename` replaces a file, a link (the link itself, not its target) or a
  pipe atomically. A planted folder makes `rename` fail, and that server cannot call cargo at all.
  This needs write access to the cache and the next process number; noted, not judged.

At run time (`many37.py`), six servers started at once on one project and one cache, four rounds:
no error of the lock, no `-pending` left, and every server's `<pid>.lock` in place. Some servers
answer 503 "cargo did not start the compiler …"; 0.1.36 shows this alike (previous round).

## (4) Documents

The row of refused files in all six READMEs now names the included file outside, the link or second
name, and the line break (German, line 1117). The changelog carries F16 in six languages.

## Tests

The 21 tests of this area together with
`an_error_in_a_local_library_and_in_a_crate_of_a_registry_names_the_place_cargo_run_names` pass on
`3760904c` (22 of 22). The whole suite on `3760904c` is in `suite.txt`.

T1 on macOS remains unchecked (P30).
