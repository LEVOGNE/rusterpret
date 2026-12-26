# Independent review of the first 0.1.41 candidate: `a9636f71`, `82918200` (H5), `1e395f69`

Reviewer thread 7f3d8fcf, 2026-12-26 03:15 to 05:30. Base `v0.1.40`, built beside. Own worktrees,
ports 29021 to 29024, own caches; the mark folder was empty before every run. No Mac run exists for
this candidate.

## Verdict

No wrong answer found on `1e395f69`. W6 keeps every answer of a stop as 0.1.40 gives it and puts the
buffered output into the log; W8 has no third state left in 54 cases against a native program; the
limit of memory starts the analysis process through a fixed shell text that no value of a project
reaches. Open are one observation that is older than this candidate (P1) and small gaps in the tests.

| | |
| --- | --- |
| P1, older than the candidate | without the interface, `[env] LD_PRELOAD` of a configuration of cargo in the project is in the environment of the analysis process: the loader tries to load the named file into it (`h5.py`: "cannot be preloaded" once without the new option, the way of 0.1.40; twice with it, the shell and the process). With `--analysis-memory` the same variables stand before `/bin/sh` as well; where `/bin/sh` is bash, a function of the environment named `ulimit` would be of the same kind. Behind the interface `[env]` is refused and the environment is cleared |
| T14 | mutations that survive on `1e395f69`: `copy-of-a-standard-stream-taken` (the new 501 for a copy has no test), `terminal-question-on-a-closed-stream` (errno after `isatty`), `write-to-the-input-answers-ebadf`; `Fault::Hidden` has no test for the closing |
| T15 | `a_limit_of_memory_the_system_refuses_ends_the_start_and_no_server_runs_without_it` has no bound of time: with the probe removed the test hung for 16 minutes until the server was ended by hand, and was red then |
| N2 | an analysis process that cannot be started at all (`exec` fails, exit 127) is answered with 503 and the sentence "It may have reached its limit of N MiB", which is not the cause there |

## W6, the closing after a stop (`w6.py`, 0.1.40 beside, plain and behind the interface)

Thirteen stops (steps, depth, memory, a thread, a file outside, an unsupported call, stack, a stop
while the lock of standard output is held and forgotten, a stop inside `println!`, a stop after
writing to standard error, a stop with a panic hook of the page) and four with a global allocator of
the page, on `a9636f71` and again on `1e395f69`:

- status, headers and body of every answer as 0.1.40, times alike; the buffered text is in the log
  now, behind the interface in `printed`;
- after each stop the next request of the same page and another page answer right;
- (a) code of the page in the closing: only through the global allocator. A panic hook of the page did
  not run. A stop inside the cleanup of a normal end (endless `dealloc`) answers as 0.1.40, no hang;
- (b) a `dealloc` of the page wrote a file in the served folder during the closing; a panic in
  `dealloc` and a print in `dealloc` appear as a second message in the log or in `printed`, the
  answer stays that of the stop. Documented in `1e395f69`;
- (d) no real path in an answer; the path of the toolchain in such a message is `<toolchain>`.

Not run: `Fault::Waited` by a probe of the reviewer (the test of the lock covers it now and dies with
the mutation), `Fault::Hidden`.

## W8, the standard streams (`w8.py`, `w8b.py`, a native program beside)

| candidate | as native | refused | third state |
| --- | ---: | ---: | ---: |
| 0.1.40, 44 cases | 15 | 15 | 14 |
| `a9636f71`, 44 cases | 17 | 22 | 5 |
| `1e395f69`, 54 cases | 29 | 25 | 0 |

The five of `a9636f71`: `fcntl(1, F_GETFD)` and the errno of `isatty(1)` after a close (F23,
corrected), `try_clone` of an open standard stream twice and a write to the standard input (older,
now 501). Ordinary code on `1e395f69`: the lock of standard error, boxed `dyn Write` of both streams,
`is_terminal`, the raw numbers, `LineWriter` and `BufWriter` around them: as native.

No way past `Files::keep`: `create`, `open`, `read_to_string`, `fs::write`, `read_dir` after a close
of 0, 1 or 2 are refused; `dup`, `dup2`, `F_DUPFD` and sockets are refused anyway.

## H5, `--analysis-memory` (`h5.py`, `h5b.py`, on `82918200`)

- The text of the shell is constant; the number, the path of the program and its arguments are
  arguments of the shell, used as `"$1"` and `"$@"`. A program in a folder with a space and with a
  line break in its name starts and is bounded.
- 1024, 2048, 4096 and 8192 MiB: a small page and a page with sixty nested vectors answer; the child
  of the server is the program itself (the shell is replaced), with that limit in `/proc/<pid>/limits`.
  No false 503 seen at 1024.
- After `kill -9` of the analysis process: 503 with the hint, the next analysis process is bounded
  again.
- The program removed before the next start: 503 at once with exit status 127, the server lives (N2).
- A limit above the hard limit of the caller: exit 2 with the sentence, no server. Six bad values:
  usage, exit 2.
- Behind the interface: `about` shows the number; an answer names the number the operator set and no
  path.
- Variables of `[env]` (`ENV`, `BASH_ENV`, `IFS`, `PATH`) changed nothing with dash; `LD_PRELOAD`: P1.

## Suite and mutations

Suite on `1e395f69`: 515 passed, 1 failed (`documents_and_installer_stay_in_step`), 11 ignored, 805 s.

- `a9636f71`: killed `no-closing`, `closing-without-a-bound`, `no-closing-after-memory`,
  `write-to-a-closed-stream-printed`, `open-after-a-close-allowed`; five survived, of which
  `1e395f69` kills `second-close-succeeds`, `read-of-closed-input-refused` and
  `no-closing-after-a-time-limit`; `copy-after-a-close-allowed` is unreachable.
- H5 on `82918200`: all six killed (`limit-not-applied`, `start-without-the-probe` see T15,
  `limit-a-thousand-times-wider`, `hint-dropped`, `about-without-the-limit`, `any-number-taken`).
- `1e395f69`: `control-on-a-closed-stream-answers` killed; three survive (T14).

## Not run

macOS, another target, `/bin/sh` as bash, the measurement of the price of the limit.
