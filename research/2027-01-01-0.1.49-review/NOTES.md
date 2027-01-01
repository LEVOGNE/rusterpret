# Independent review of the candidate 0.1.49, round 1

Candidate `4bb6736f` on `wip-0.1.49`, base `v0.1.48` (`d6bd0118`). 2027-01-01, 20:05 to 20:50,
Linux x86_64, load 14 to 19 during the probes and 50 to 55 at the end, pressure of the disk up to
50 percent. No suite, no `full`; own probes with an own cache each, ports 29021 to 29028, and 14
mutations against six tests of the developer. Both programs were built in debug from own worktrees.
The candidate still calls itself 0.1.48, so it shares the cache folder name with the tag.

## Verdict

No finding against the three deltas as they are described. Two gaps beside the check of C38, both
as old as 0.1.48, and four mutations that no test kills.

## Removal (644ae6df)

`probes/del49.py`, `runs/del49.txt`: a living server A, a second server B on the same project and
cache, 26 planted entries in `calls` and in `manifests`.

- Removed as described: `<ended>-3`, `<16 hex>-<ended>-3-paths`, a folder with a link inside (the
  aim of the link stayed).
- Stayed: the runs of the living A in both folders, `4321-1` beside a held `4321.lock`, a number
  that is a prefix (`5432-1`, `543216-1` beside the ended `54321`), 15 and 17 hex digits,
  `-pathsx`, a file, a link as an entry, `+54321-3`, ` 54321-3`, an Arabic digit, the runs of a
  number whose lock is a link, a folder or only a `.lock-pending`.
- Nothing outside changed. A answered 200 before and after, and both after a change.
- At the edge of the pattern, removed: `<ended>-` without digits, `<16 hex>-<ended>--paths`,
  capitals in the hex mark, and through a file named `.lock` (empty number) the folders `-5` and
  `<16 hex>--5-paths`. All inside `calls` and `manifests` of the project.
- Read in the code, not run: the own number is cleared once per folder and process, under the lock
  of `claimed`, before the first own run exists; there is one `Crates` per process.
- Left for ever: the runs of a number of which only `<n>.lock-pending` exists.

## C38 (4bb6736f)

`probes/c38.py`, `runs/c38.txt`, `c38api.txt` (with `--api`), `c38kind.txt` (a file in place of a
folder, a pipe in place of the message).

- The six names as a link, as a file or as a pipe: 503 with the path, at the start of the server
  and at a request, with and without `--api`; nothing written outside, no entry of the cache
  changed (names and sizes compared), no lock file. 200 after the removal and a change of the
  manifest. Without that change the 503 stays (waiting 10 s, a change of `index.rs`); the message
  says so.
- Not checked by the program, and followed (same in 0.1.48):
  - `shared/marks-seen` as a link: the lines of the marks are written into the aim.
  - `.rustc_info.json` as a link: cargo rewrites the aim.
  - `debug` and `x86_64-unknown-linux-gnu` as links: cargo lays `.cargo-lock` and `debug/` in the
    aim.
  - `calls/<pid of the living server>-<n>` as a link (`probes/c38b.py`): `apart`, `base`,
    `empty.rs` and `snapshot.toml` were written into the aim; the answer was 500. The number of a
    running server is known and the serial counts up, so this needs no race.
- Not run: MCP, playground.

## C37 (fafc2dc9)

`probes/lin49.py`, `lin49b.py`.

- Plain, `--analysis-memory 4096`, `--api`, both, and a server whose starter ended (child of 1):
  one analysis process over four changes and 4 s of rest, its parent is the server, gone 0.02 s
  after a KILL of the server. Same in 0.1.48.
- After a KILL of the analysis process: 503, then a new one and 200. Same in 0.1.48.
- By hand: `abc`, `-5`, ``, ` 12`, numbers too large fall back to the parent and work; `0`, `1`
  and a foreign number end with 0 and without a word; no third argument or four arguments: usage,
  exit 2. No crash, no hang.

## Mutations (`probes/mutate49.py`, `runs/mut.txt`)

Survived: `mark.len() == 16` to `>= 1` (19797); the hex check of the mark dropped (19798);
`kind.is_dir()` dropped (19805); `linked` refusing links only (19760 and 19761); `reserved`
dropped from `scratch` (19773). Killed: eight. `note-zero-on-nonsense` was red once for another
reason: the test of the links got no answer in 60 s at a load of 55 (`runs/note-zero-on-nonsense.log`).
