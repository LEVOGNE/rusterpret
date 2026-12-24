# Delta review of 0.1.37 at `d0011709` (F12 to F15, stage three)

Reviewer thread 7f3d8fcf, 2026-12-24 04:05 to 06:10. Delta `92df72f8..d0011709` (`src`, `tests`).
Own worktrees, ports 29027 to 29038, own caches. The mark folder was empty before every run; the
machine carried other load (up to 14).

## Verdict

F12, F14 and F15 are corrected and match `cargo run` in every case tried. F13 is corrected: a killed
server's snapshot is gone at the next start, and a living server's runs are never touched. Stage three
holds: no swap between the check and the read of cargo brought content from outside the served
folder into an answer. Open are three gaps in the tests and one small over-refusal:

| | what | kind |
| --- | --- | --- |
| T1 | mutation `s3-unchecked-unknown-allowed` survives: no test covers the case where an included file in the served folder starts to include a file outside it between the check and the read of cargo. `Crates::unchecked` is the only guard there. With that guard removed, the outside file's flags reach the page and stay (`200 false true`, also at the next request; `inc37.py` "going out with .." against the mutant) | test gap on a security guard |
| T2 | mutation `f13-clean-locked-too` (runs of a server whose lock is held are removed too) survives: the property of point (a) holds at run time (`lock37.py`), but no test guards it | test gap |
| T3 | mutation `f13-snapshot-kept` (no removal after the last call of cargo) survives; `Scratch` removes the folder at the end, so only a kill -9 between the last call of cargo and the end of the preparation would show it | small test gap |
| F16 | behind `--api`, the cargo home includes a file of the served folder by a path with `<missing folder>/..`: 501 with the reason of `UNCHECKED` ("can happen when a file changes …; the next request prepares them again"), permanently. `cargo run`, the plain server and the same path with the folder present answer 200. `real()` falls back to the raw path when `canonicalize` fails, and cargo names the file lexically | over-refusal with a wrong reason |

Also equivalent or layered, not a gap: `budget-all-profiles` is equivalent as long as the fixed
budgets of nightly (5400 s) and full (3600 s) exceed `LONGEST` (900 s); the test now holds all three
profiles. `s3-lone-ignores-nlink` survives because `unchecked` checks the number of names a second
time.

Documents: the English README changed its row of refused files; the five translated READMEs still say
that `include` in or into the served folder is refused behind the interface (German line 1117).

## (a) Removal of the runs of other servers (`Crates::reserved`)

At run time (`lock37.py`):

- Server A held at `checking` with its run `<A>-2` in place; server B on the same project and the same
  cache starts and prepares twice: A's run stays, A answers 200 after release.
- Planted entries before a start: a free lock with a run (removed, with its snapshot), a lock held by
  a living process (`flock` by another process: kept), a run without a lock file (kept, by design),
  a run that is a link to a folder outside (kept, target untouched), a lock that is a link to a file
  outside (kept), a lock that is a named pipe (kept, no hang), names that are not numbers (kept).
- Six servers started at once on one project and one cache, four rounds: no error of the lock; some
  answer 503 "cargo did not start the compiler …", which 0.1.36 shows alike (`many37.py` with both
  programs), so it is no effect of the delta.

In code:

- `flock` belongs to the open file description, so opening and closing another server's lock file
  does not release it; a living server is safe as long as its lock file exists.
- Race in the window between `create` and `try_lock` of a starting server B: a server C that cleans at
  that moment can take B's still free lock, remove B's lock file and, if C still holds it when B tries,
  B's `try_lock` fails and its preparation ends with an error. If B wins, it holds a lock on a file
  without a name; its runs are never removed by others after a kill -9. Narrow, not seen in four rounds
  of six starts.
- PID reused after a kill -9: the new server skips its own number, takes over the lock file and leaves
  the dead server's runs with its number until its own `Scratch` of the same serial or its end.
- Two servers with the same number in different PID namespaces on one cache: the second fails at every
  call of cargo (its `try_lock` fails); before, both would have shared run folders. NFS not tried.
- The own lock is opened without `O_NOFOLLOW` and without `O_NONBLOCK`; a planted pipe with the number
  of the next server would make it wait. It needs write access to the cache, which is the operator's.
- The own lock file stays after a normal stop and is removed by the next start.

## (b) `PWD` (`Site::logical`, `Shim::record`)

`pwd37.py`, each case with `cargo run` in the logical folder, 0.1.36 and `d0011709`:

| case | cargo run | 0.1.36 | d0011709 |
| --- | --- | --- | --- |
| in the link, `PWD` the link; chain of two links | the link | the link | the link |
| from the parent, argument `lnk`; from a sibling, `../lnk`; `B//lnk//`; `lnk/b/..` | `B/lnk` | the real folder | `B/lnk` |
| `a/tob/..` (lexically `a`, physically the site) | – | real | real |
| `PWD` names another folder, is relative, or is missing | – | real | real |
| `PWD=B/other/../lnk` naming the site | (cargo passes it on as it is) | `B/other/../lnk` | `B/lnk` |
| `[env] PWD` forced; not forced; forced with `relative` | `/forced`; the link; `B/real/site/.` | same | same |
| behind `--api`, through the link | – | – | 501, `PWD` not answered |

The only difference to cargo is a `PWD` of the server that holds `..` and still names the site: cargo
passes such a value on as it is, Rusterpret cleans it. No shell sets such a value; not a finding.
`./lnk/../lnk` does not start in either version, because the kernel resolves `..` after the link.

## (c) Stage three

`inc37.py`, gate `RUSTERPRET_GATE_SNAPSHOT`, `--api`, page `cfg!(probe)` set only by `outside.toml`:

| swap at the gate | during | next |
| --- | --- | --- |
| none | 200 | 200 |
| included file for a link to TOML outside / to a non-TOML file outside | 501 form | 501 |
| `config.toml` itself for a link to TOML / to a non-TOML file | 501 | 501 |
| link to a non-TOML file, swapped back once cargo failed | 200 inner | 200 |
| hard link to the outside file | 501 form | 501 |
| hard link, outside name removed after the read | 501 form | 200 with the content (the file is now only inside) |
| optional include, missing at the check, appears as a link | 501 form | 501 |
| optional include, appears as a regular file | 200, its flags | 200 (as cargo run) |
| content swapped for a wrapper, a linker and runner, rustc and rustdoc (scripts that leave a mark) | 200, no script ran | 200 |
| content swapped for an include going out with `..` | 501 (`UNCHECKED`, then `INCLUDED_INSIDE`) | 501 |
| content swapped for an include of a regular file inside, not included before | `UNCHECKED` once, then 200 | 200 |
| home includes a file inside, which includes outside with `..` | 501 `INCLUDED_INSIDE` | |
| include through `./sub/../`, through a doubled slash, served through a link | 200 | |
| include through a linked folder inside | 501 form (cargo run takes it) | |

Behind the interface the message of cargo is kept in `message-of-cargo.txt` and not answered
(`Crates::failure`), so a parse error that quotes an outside file shown through a swapped link does
not reach the client. `inc37f.py`, `inc37g.py`: F16 above.

## (d) Line break

The 501 is documented in CHANGELOG (six languages) and CONTRIBUTING with its reason. The reason "cannot
be told apart" holds for a reader of lines; a TOML parser could take `"""` values. Accepted as a
decision.

## Suite and mutations

Suite on `d0011709`: 480 passed, 1 failed (`documents_and_installer_stay_in_step`, the placeholder),
10 ignored, 899 s.

Mutations (`mutate37b.py`, `mut.txt`): baseline survives; killed: `f12-origin-of-relative`,
`f14-canonical`, `f14-logical-ignores-pwd`, `f15-always-replaced`, `f13-no-cleanup`, `f13-mode-open`,
`s3-unchecked-none`, `s3-unchecked-form-skipped`, `s3-lone-always`, `s3-outward-allowed`,
`s3-lone-ignores-links`; survive: `f13-clean-locked-too` (T2), `f13-snapshot-kept` (T3),
`s3-unchecked-unknown-allowed` (T1), `s3-lone-ignores-nlink` (layered).

## Not run

Mac; NFS and other PID namespaces; the create/lock race of `reserved` forced; the cold tests.
