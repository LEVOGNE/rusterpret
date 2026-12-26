# Delta review of 0.1.41 at `be072005` (P1, T14, T15, N2)

Reviewer thread 7f3d8fcf, 2026-12-26 04:25 to 05:20. All runs ended before the measurement of the
developer began; `6a970ae6` (version number and one test) was read, not run.

## Verdict

No finding. A variable of the loader or of a shell under `[env]` is refused in every spelling and
place tried, and a witness library is loaded into no process.

## P1 (`p1.py`, `witness.c`: a library whose constructor writes the program it was loaded into)

Each case with 0.1.40 as the control, and the candidate plain, behind the interface and with
`--analysis-memory 8192`:

| `[env]` | 0.1.40 | candidate |
| --- | --- | --- |
| `LD_PRELOAD` plain, forced, as `env.LD_PRELOAD`, with an escape in a quoted key, in an included file, in the folder above, in the cargo home | loaded into rustc and rusterpret, page answers | 501 naming the variable, loaded into nothing |
| `LD_PRELOAD` relative | not loaded (the path did not resolve), answers | 501 |
| `LD_AUDIT` | loaded into rusterpret, cargo fails | 501 |
| `LD_LIBRARY_PATH`, `DYLD_INSERT_LIBRARIES`, `BASH_FUNC_ulimit%%`, `BASH_ENV` with `ENV`, `SHELLOPTS`, `BASHOPTS`, `PS4`, `IFS` | answers | 501 |
| `RUST_LOG`, `ENVIRONMENT`, `ENV_NAME`, `MY_LD_PATH`, `ld_preload`, `LDFLAGS`, `PATH`, `PS1`, `BASH`, `DYLDX`, `TMPDIR` | answers | answers (behind the interface 501 for `[env]`, as before) |
| `GCONV_PATH`, `LOCPATH`, `GLIBC_TUNABLES`, `CDPATH` | answers | answers |

Read in code:

- The finding is made in `Crates::flagged` from the table cargo itself prints (`config get`), beside
  the reserved names, so the spelling of a key is cargo's matter and the refusal comes before
  `metadata`, the check calls and the call for the marks. The preparation of the standard library
  runs with the environment of the server and reads no `[env]` of a project.
- The list: `LD_` covers every variable of ld.so that loads code (`LD_PRELOAD`, `LD_AUDIT`,
  `LD_LIBRARY_PATH`); `GCONV_PATH` loads modules only in a program that converts character sets,
  which neither the shell nor the compiler nor the analysis process does; `LOCPATH`, `NLSPATH`,
  `GLIBC_TUNABLES`, `MALLOC_*`, `HOSTALIASES`, `RESOLV_*` load no code. `DYLD_` covers dyld. For the
  shell text `ulimit -v "$1" && shift && exec "$@"`: `BASH_FUNC_` (a function named `ulimit`),
  `SHELLOPTS` with `PS4` (a command substitution under xtrace), `BASH_ENV`, `ENV`, `BASHOPTS`, `IFS`
  are the ones that can run or change something; `CDPATH`, `GLOBIGNORE`, `POSIXLY_CORRECT` have
  nothing to act on in it.
- Other ways: a project cannot set the environment of the server or of cargo itself; `[env]` does not
  apply to cargo, so `RUSTFLAGS`, `RUSTC_WRAPPER` or `CARGO_*` under `[env]` reach only the compiler,
  which reads none of them to load code. `PATH` stays allowed and is not handed to the analysis
  process' start (absolute paths).
- Left as it is: `TMPDIR` under `[env]` reaches the compiler, which may write temporary files there.
  That is a place of writing, not code; noted.

## T14, T15, N2

Mutations (`mutate41d.py`): `copy-of-a-standard-stream-taken`, `terminal-question-on-a-closed-stream`,
`write-to-the-input-answers-ebadf` are killed by the new test; `loader-variable-not-refused`,
`only-ld-preload`, `no-shell-names` killed. Survive: `loader-variable-handed-on` (the second barrier
cannot be reached while the first holds), `names-as-prefixes` (`ENVIRONMENT` or `ENV_NAME` refused;
no test has an ordinary name beside the list), `hint-at-every-end` (N2 without a test, as said).
T15 read in the test: the wait has the bound now.
