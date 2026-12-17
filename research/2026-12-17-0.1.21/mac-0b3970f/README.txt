An extract of the archive rusterpret-0.1.21-macos-0b3970f-nachtrag.tar.gz of the agent "Rusterpret
Debugger" (139,113 bytes, SHA-256 eaf0d7892e14a7a0cd85f3b2a3dd5c8d2bf574ced2c7cd2aebd8cc66c1e120b8): the
check of the state 0b3970f on a MacBook with Apple M5 Max and macOS 27.3 on arm64, on 2026-12-17, before
0.1.21 was published. The files are unchanged; cargo-pairs.json is cargo-pairs/results.json of the
archive. The archive itself, its logs and its report name a home folder and are not in the repository.

result.json            every test of the suite of 0b3970f, run without a target named: 259 ok, 3 ignored,
                       50 excluded, none failed. That state lacked three tests of the matrix, which a
                       later commit brought back.
suite-verified.json    the counts, and the ports the runs bound
exclusions.tsv         the 50 tests the checking agent left out, each with its reason (in German)
cargo-pairs.json       a project with a library for Windows and one with a library for Linux, each with a
                       lockfile that is missing, out of date and up to date: `cargo run` and the server
                       answer alike and leave the same lockfile; and the case of the matrix with a
                       library for macOS
benchmark-summary.json five.py, adapted for macOS, 20 pairs in turn against a build of 0.1.20, on battery
