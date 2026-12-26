# The witness probe on the final state of 0.1.41 (2026-12-26, 05:15 to 05:30)

Program: the crate of `26f28677` as the developer installed it (2712704 bytes, SHA-256 beginning `4e5b62e4d6178002`, `rusterpret 0.1.41`); `src` is the same in `26f28677` and `daa56b76`. Control: 0.1.40 built by the reviewer. Port 29024, own caches.

72 rows in `p1end.txt`: 18 cases, each with 0.1.40 and with the installed program plain, behind the interface and with `--analysis-memory 8192`.

- Every refused name (`LD_PRELOAD` plain, forced, relative, dotted, with an escape, in an included file, in the folder above, in the cargo home; `LD_LIBRARY_PATH`; `LD_AUDIT`; `DYLD_INSERT_LIBRARIES`; `BASH_FUNC_ulimit%%`; `BASH_ENV` with `ENV`, `SHELLOPTS`, `BASHOPTS`, `PS4`, `IFS`; `GCONV_PATH`; `GETCONF_DIR`): 501 in all three modes, the witness library loaded into no process.
- 0.1.40 loaded the witness into rustc and rusterpret in seven spellings of `LD_PRELOAD` and into rusterpret with `LD_AUDIT`.
- The ordinary names (`ENVIRONMENT`, `ENV_NAME`, `LDFLAGS`, `RUST_LOG`, `PS1`, and `MY_LD_PATH`, `ld_preload`, `PATH`, `BASH`, `DYLDX`, `TMPDIR`, `LOCPATH`, `GLIBC_TUNABLES`, `CDPATH`): 200 plain and with the limit of memory; behind the interface 501 for `[env]` as such, as in 0.1.40.
- `GCONV_PATH` and `GETCONF_DIR` were run as names; no witness module was built.
