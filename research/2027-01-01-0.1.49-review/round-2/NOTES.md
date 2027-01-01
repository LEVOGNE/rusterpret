# Independent review of the candidate 0.1.49, round 2

`src/` of `cf71635a` on `wip-0.1.49` against round 1 (`4bb6736f`) and `v0.1.48`. 2027-01-01, 22:38
to 23:12 by the clock of the machine, Linux x86_64, load 20 to 55. Debug build. A release build
ran `c38.py` and `c38b.py` once more with the same results (`runs/rel-c38.txt`, `runs/rel-c38b.txt`). Own cache per probe, ports 29021 to 29034.
Mutations first against the tests of `cf71635a`, the survivors and the case of the capitals again
against `tests/acceptance.rs` of `e50b242e`.

## Verdict

No finding. The four findings of round 1 are closed in the runs. Five mutations survive.

## The probes of round 1, unchanged

- `c38b.py` (`runs/c38b.txt`): links `calls/<pid>-<n>` and `manifests/<pid>-<n>` of the living
  server: 503 with the path `calls/<pid>-4`, nothing written outside, 80 of 80 links left. In
  round 1: four files written outside and 500.
- `c38.py` (`runs/c38.txt`): all twelve names. Eleven are 503 with the path, nothing outside, no
  entry of the cache changed: the six of round 1 and now `debug`, `x86_64-unknown-linux-gnu`,
  `.rustc_info.json`, `CACHEDIR.TAG` and `shared/marks-seen`. `calls/<ended>.lock` as a link: 200,
  nothing written outside, the link stays (it lies one level deeper and is opened without
  following).
- `del49.py` (`runs/del49.txt`): `<ended>-`, `<16 hex>-<ended>--paths`, capitals in the mark, `-5`
  and `<16 hex>--5-paths` beside a file `.lock` now stay; `999-1` beside a lone
  `999.lock-pending` is removed in both folders.

## New

- `man49.py`: `manifests/<pid>-<n>` alone as a link and as a file: 503 with the path, nothing
  outside. As a folder with a foreign `Cargo.toml` in it: 200 with the right answer, the folder
  replaced.
- `r2a.py`: two servers on one project and cache, six requests at once to each after every change.
  No lock file at the start, a path dependency added (lock stale), taken out (lock has one too
  many), added again, lock removed, lock rewritten: always 200 with the right number on both. The
  planted `<pid>-900` in `calls` and `manifests` and `<hex>-<pid>-900-paths` of both living servers
  stayed through all of it and through the start of a third server; a stale
  `<pid>.lock-pending` beside the held lock of a living server was removed and its runs stayed;
  `998-1` beside a pending file and a `998.lock` that is a folder stayed.
- Ordinary projects: workspace with three members with and without `--api` (`ws33.py`, 10 pages
  each), a project with path dependencies over five rounds with `--api` (`crate28.py`; its two
  "wrong answers" are pages my arguments did not lay), `r2a.py`: no link anywhere in the cache, no
  503. The project folder holds `.rustc_info.json`, `calls`, `debug`, `manifests`,
  `no-target-specifications`, `x86_64-unknown-linux-gnu`; `shared` was empty or absent there. A
  vendored crate is answered with 501 (not supported), so that case does not exist.
- MCP (`mcp49.py`): `shared/extra`, `shared/marks-seen`, a link `other` in the project folder,
  `calls` as a link, and links `<pid>-<n>` of the living mcp process: 503 `compiler` in the result
  of the tool, nothing outside changed; 200 after removal and a change of the manifest. The
  analysis process was gone 0.02 s after a KILL of the mcp process.
- Playground (`play49.py`): a session is an `mcp` process with an analysis process that carries
  the number of the session process; both gone 0.02 s after a KILL of the playground, as in 0.1.48.
  A `Cargo.toml` in a session is refused, and the cache has no `crates` folder: there is no way to
  a preparation.

## Mutations (`probes/mutate49b.py`, `runs/mut.txt`, `runs/mut-e50b.txt`)

Survived, also against the tests of `e50b242e`:

- `Scratch::fresh`: `create_dir` to `create_dir_all` (line 18041)
- `Shim`: the flags without following dropped at the write of `marks-seen` (14925)
- `Crates::text`: the flags dropped at the read (19820)
- `Crates::cargo`: laying the run folder again instead of refusing (20110 to 20112)
- `reserved`: `kind.is_dir()` dropped (about 19862)

The first four are second lines behind `linked` and `Scratch::fresh`; they only count in the window
between check and use. Killed: twelve, among them every part of the narrow pattern, both halves of
the rule for pending files, both folders of the general rule, `fresh` taking a link, `fresh`
keeping a folder, and the three survivors of round 1 on the length of the mark and `linked`.

## Read only

- A remnant with capitals in the mark on a file system that does not tell capitals from small
  letters: `Scratch::fresh` finds it under the small name, removes the folder and lays a new one,
  or refuses it when it is a link or a file. It is never used as found.
- Tests that read an empty list of `calls()` as green: `Project::said` (18776) gives an empty text
  for an empty list, and
  `while_the_interface_is_on_a_message_of_cargo_quoting_a_file_outside_reaches_neither_the_answer_nor_the_log`
  asserts at 20370 and 20403 only that this text does not contain the secret. All other uses assert
  a length or a find. `Live::locks` (18219) still reads the common cache only; it is a help for
  messages, not an assertion.
- `reserved`: a server that finds the pending file of another in the moment between its creation
  and its lock would remove it, and the rename of the other would fail. Not run; the removal of
  pending files is as in round 1.
