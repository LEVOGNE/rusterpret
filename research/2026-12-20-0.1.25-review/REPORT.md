# Review of the candidate for 0.1.25

Reviewed: `origin/dev-0.1.25` at `7ae7a8c` (first `b359673`, then the delta), against `main` `991a98e` (0.1.24).
Machine: the tower, Linux x86_64, debug builds, `-j 4`, test threads 3. Date: 2026-12-20.
The reviewer did not write the code and did not change it. Probes and mutations ran in a worktree of their own.

## Verdict

Do not release while finding 1 is open. Everything else the candidate promises held in the cases below.

## Finding 1, shown with a case, new against 0.1.24: the file of a diagnostic tells whether a path outside exists

Condition: the served folder holds a link of the owner that points outside (a file link or a folder link).
Behind `--api`, through `evaluate`, `describe` and MCP (HTTP and stdio), in a page and in a local library.

- File link `l.rs -> <outside>/t.rs`, source `include!("l.rs")` (also `#[path]`, `include!` as an item, through a macro):
  the text of the body is the same in every state, but `diagnostics.items[].file` and `error.location.file` are
  `"l.rs"` while the target is missing and `"<outside>"` once it exists (file, folder, unreadable, pipe).
- Folder link `a/dl -> <outside>/`, source `include!("a/dl/../../NAME")`: as text the path is `site/NAME`, which is
  missing, so the replacement text is compiled. The data name `"NAME"` when `<two levels above the target of the link>/NAME`
  is missing and `"<outside>"` (or `"<cache>"`) when it exists. That asks for any path beside the ancestors of the
  target of the link, one call a bit, with no right to write.
- 0.1.24 with the same script: `file` is `"evaluate.rs"` in every state, no difference.
- 0.1.24 does have the same cause in a narrower form: a file that exists in the served folder and carries a
  diagnostic, named through the folder link (`#[path = "a/dl/../../present.rs"]`), is placed as `"present.rs"` or
  `"<outside>"` by the same rule (`side.txt`, case A). The candidate removes the need for such a file and adds the file link.

Expected: the same bytes in every state. Cause: the replacement text `compile_error!` makes a file the loader did
not give the place of a diagnostic, and `Notices::placed` (`src/main.rs`, `fs::canonicalize(root.join(file))`, falling
back to `Snapshot::plain` only on an error) follows links and tests existence. Recommendation: place such files by
their text alone, or never run `canonicalize` behind the interface on a path the loader refused or did not find;
compare the whole answer in the test (`Unread::alike` compares `body` only) and cover a file link and a folder link with `..`.

Evidence: `oracle.sh`, `oracle.txt`, `side.sh`, `side.txt`, `matrix-*-api-7ae7a8c.txt` (the rows `link-inside` and
`folder-link-inside`), `library-api-7ae7a8c.json.gz`, `stdio.txt`. `judge.py` shows that these rows differ in nothing but the file of a diagnostic.

## Not findings of this round, reported

- Known border (same in 0.1.24): a module named by an absolute path inside the served folder that uses an undeclared
  module. It is wider than one bit for each link with a fitting name: with a folder link of the owner and a file the
  client can name inside, `#[path = "/…/site/a/dl/../../x/part.rs"]` asks whether `<two above the target>/x/<name>.rs`
  exists, for any identifier (`border2.sh`, `border2.txt`, the same in 0.1.24). No content, no names of other files (`border.txt`).
- The test `while_the_interface_is_on_a_path_in_a_message_is_named_with_a_placeholder` fails alone in a fresh
  worktree: it canonicalizes the cache folder of the tests before any test made it (`tests/acceptance.rs`, the
  `expect("the cache folder of the tests")`). Same in 0.1.24; it showed in the first run here and passes once another test ran.
- On `b359673` one matrix stood still at `include_bytes!` of a pipe inside the served folder; on `7ae7a8c` the same
  case answers at once (`pipe` rows of the matrix). Not followed further.

## What held, shown with cases (`7ae7a8c`, behind `--api`)

- 25 forms (`include!` as expression, item, type, pattern, `std::include!`, `include_str!`, `include_bytes!`, returned,
  in a const, `#[doc = include_str!]`, inner doc, `#[path]`, nested, through `cfg_attr`, a macro that makes `include!`,
  a macro that passes the path, `debugger_visualizer` natvis, gdb and on a module, `global_asm!`, `compile_error!`,
  `concat!`, const assertions on length and first byte) times 5 spellings of a path outside (absolute, from the start
  folder, above the served folder, absolute with `..`, a file of the start folder) times 8 states (missing, valid,
  invalid UTF-8 with a secret word, folder, link, unreadable, binary, empty; a pipe in a second run):
  the same bytes in `evaluate`, `GET`, `describe` and MCP, no secret word in an answer or the log (`matrix-above-api-7ae7a8c.*`).
- Started from the folder above with a relative path, from the folder itself with `.`, with an absolute path from
  another folder, with a link as the served folder: the same (`matrix-dot|absolute|link-*`, 8 forms, 6 states).
- 19 special cases in each start: undeclared and declared module with a file, a `mod.rs` or a link, a similar name
  beside the path and in the start folder, the same name in another directory (`find_path_suggestion`), a file inside
  that passes on to outside by `include!`, `include_str!` and `#[path]`, `/proc/self/cwd`, `/proc/self/root` (`special-*`).
- Local library: 13 cases, all the same but finding 1 (`library-api-7ae7a8c.json.gz`).
- `rusterpret mcp` over stdio with one file and with a folder: the same but finding 1 (`stdio.txt`).
- Playground: a session reads nothing of another session, of the folders above it or of the start folder, by a
  relative or an absolute path; its own folder answers as before (`booth.txt`).
- `apart`: empty after an attempt at an internal compiler error (`RUSTC_ICE=0` is set for the worker, read in the
  code); without rights, as a file, as a link to a folder with files, as a dangling link, with a file in it, with the
  version folder not writable: 503 `compiler` with a reason that names no path, and 200 again without a restart once
  the cause is gone; a link to an empty folder outside is used; a second server on the same cache with and without
  `--api` is not disturbed, and without `--api` the hint `mod hidden` still appears (`apart.txt`).
- The environment of the server is not readable through `env!` or `option_env!` (`side.txt`, case C).
- Without `--api`: 1771 answers (200 matrix cases and 19 special cases, 8 and 9 states) are byte for byte those of
  0.1.24, status and body (`plain-*`).

## Mutations by hand, each built and run against the four tests of the change

All eight red (`mutations.txt`, `mutate.py`): no replacement text; no change of folder; the closing line names the
resolved path; `stated` never recognises the refusal; `stated` always says the refusal; `apart` not checked for
emptiness (two forms); the error of the change dropped.

## Read in the compiler source of the pinned toolchain

`rustc_parse/src/lib.rs` (the `read_dir` and `fs::read` after an error of the loader: no longer reached, since
`read_file` returns text), `rustc_resolve/src/diagnostics/impls.rs` (`exists()` for an undeclared module, on the
compiler's own, relative to the working folder or to an absolute file name), `rustc_builtin_macros/src/source_util.rs`
(`load_binary_file` and `find_path_suggestion` go through the loader), `rustc_passes/src/debugger_visualizer.rs`
(through the loader), `rustc_session/src/session.rs` (`resolve_path`).

## Run, taken over, skipped, incomplete

- Run: everything above; the four tests of the change on the unchanged candidate (green, 7 s).
- Taken over: `quick` of the developer, not repeated.
- Not checked: macOS; the whole acceptance suite, `full`, measurements; crates behind `--api` and procedural macros
  (0.1.26); a race that puts a file into `apart` after the check (only the owner can); headers of the answers other
  than the status in the comparison without `--api`; the virtual machine of the playground (`--machine`).
- Incomplete: the first matrix on `b359673` was stopped when the delta arrived; its results are not used.

## Delta round: `60769f1` (src unchanged up to `1537c21`)

Verdict: release. Finding 1 is closed; one gap in the tests is left (below), the code is right.

- `Notices::placed(root, bound)` places behind `--api` by text alone, at both call sites (page and failed local
  library); the second stage of the interface (`placed` of the API) works on text alone as well. A path with `..`
  is folded by `Snapshot::plain`: `site/a/dl/../../NAME` becomes `NAME`, and a path that leaves the served folder
  becomes a placeholder; neither asks the file system.
- `oracle.sh` (`oracle-60769f1.txt`): file link and folder link with `..` give the same `file` in every state.
  The narrower case of 0.1.24 (`side-60769f1.txt`, case A) now names `present.rs` in both states.
- Matrices again in all four starts (9 forms, 5 spellings, 6 states), the 19 special cases, the local library
  (13 cases), `mcp` over stdio: no difference between states left, no secret word (`*-60769f1.txt`). The one row
  that still differs in the start `.` is a module that lies in the served folder itself, as it should.
- Without `--api`: 1771 answers byte for byte those of 0.1.24 (`plain-*-60769f1.txt`).
- Mutations (`mutations2.txt`): D1 `canonicalize` again behind the interface: red. D2 the page passes `false`: red.
  D3 the failed local library passes `false`: green. A binary with D3 shows finding 1 again for `include!` of a link
  in a local library (`mutant-D3-library.txt`). The library test covers absolute paths and a path above the project,
  but no link inside the library. Recommendation: add the case `include!("l.rs")` with `l.rs` a link out of
  `mylib/src` to `behind_the_interface_a_local_library_shows_no_line_of_a_file_the_loader_did_not_give_it`.
- The tests now compare the whole answer (evaluate through API and MCP, GET with status, header and body, describe,
  run, the end of the log). `Unread::undated` takes every ASCII digit out of describe, run and the log, so a
  difference in digits alone (an `os error` number, a line) would not show there; the answer of `evaluate` is
  compared with its digits.
