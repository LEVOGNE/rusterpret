# Variables of the environment that make a process load code, read from `man ld.so` (secure-execution mode) and `man 7 environ`

| name | read by | loads code? | refused under `[env]` (501)? |
| --- | --- | --- | --- |
| `LD_PRELOAD`, `LD_AUDIT`, `LD_LIBRARY_PATH`, `LD_ORIGIN_PATH`, every `LD_*` | ld.so | yes, or steers what is loaded | yes, as `LD_*` |
| `DYLD_*` | dyld (macOS) | yes | yes; run as a name only, not on a Mac |
| `GCONV_PATH` | glibc, `iconv_open` | yes: the modules of a conversion are shared objects | yes, since the question of the coordinator |
| `GETCONF_DIR` | `getconf` | yes: `getconf` runs helper programs from it; none of the processes here runs `getconf` | yes, conservatively |
| `BASH_ENV`, `ENV` | bash, sh | a file of commands; not read by `sh -c`, which is how the shell is started | yes |
| `BASH_FUNC_*` | bash, also as `sh` | yes: a function that takes the place of `ulimit` | yes |
| `SHELLOPTS`, `BASHOPTS`, `PS4` | bash | `xtrace` with a command in `PS4` | yes |
| `IFS` | sh | no; the text of the shell quotes every word | yes, conservatively |
| `PATH` | sh, cargo | which program is found; the shell is `/bin/sh` and gets the absolute path of the program for `exec` | no; never handed to an analysis process (since 0.1.20) |
| `LOCPATH`, `NLSPATH`, `TZDIR`, `HOSTALIASES`, `LOCALDOMAIN`, `RESOLV_HOST_CONF`, `RES_OPTIONS`, `NIS_PATH` | glibc | no: data | no |
| `MALLOC_TRACE` | glibc | no: names a file that is written | no |
| `GLIBC_TUNABLES` | glibc | no | no |
| `OPENSSL_CONF`, `OPENSSL_ENGINES` | OpenSSL | yes, where a program uses OpenSSL; neither the compiler nor the analysis process nor `/bin/sh` does | no: no process behind `[env]` reads them |
| `GCC_EXEC_PREFIX`, `COMPILER_PATH`, `LIBRARY_PATH` | the driver of a linker | they steer what a linker runs and links; a check starts no linker | no: no process behind `[env]` reads them |
| `TERMINFO` | terminal libraries | no: data | no |
| `TMPDIR` | glibc, the compiler | no: a place that is written | no (L9 of the inventory) |

Does a process behind `[env]` ask for a conversion? One run under `strace -f -e trace=openat,open` of the installed 0.1.40, a project with a local dependency and `GCONV_PATH` under `[env]`, answer 200: 100 processes and threads, 1637 lines, the compiler among them, and no line with `gconv`. So not in this run; a diagnostic in another locale or another path of the compiler was not tried.
