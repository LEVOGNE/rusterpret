Rusterpret 0.1.28 is the stabilisation after the version of speed and memory. An independent review checked two candidates and said to release, and the tests ran on a Mac before the release, for the first time without a list of tests left out by hand.

- **Corrected, in versions as published since 0.1.15:** when cargo compiled a crate again under the same package, features and profile, a page went on answering with the old code of that crate until the server started again. It happens when a crate of a directory source changes in place and cargo compiles it again; another version, another feature or another profile were not affected, and git, `[patch]` and `paths` are refused. Now an analysis process notes the hash of every crate and translates the page again; that costs 93 to 120 ms once instead of 18 to 23 ms with the old code.
- **A named pipe, a socket or a device** that a page, a module or a library takes in is refused at once with 501 and its name, with and without the interface, on Linux and macOS, where the preparation waited until its limit or read a device without end.
- **A crate with `#![feature]`** is named as that crate, and the warnings of a page asked once more are printed once.
- **The tests carry their kinds,** and `RUSTERPRET_TEST_SKIP` switches kinds off; `testctl.py` reports what was skipped by kind.
- **Measured:** the request after an edit is as fast as with 0.1.27. Four clients on four pages hold 19 to 21 percent more memory in the analysis processes than with 0.1.26 over 100,000 preparations, since 0.1.27; a limit of two arenas of glibc would hold about 40 percent less and was left out, because it made the request after a save 0.1 to 0.2 ms slower. Without the interface an operator can set `MALLOC_ARENA_MAX=2` for the server.

The changelog has the whole account, with the findings of the review, the tests, the measurement and what was not checked: https://github.com/LEVOGNE/rusterpret/blob/main/CHANGELOG.md

Install or update:

```console
$ curl -fsSL https://raw.githubusercontent.com/LEVOGNE/rusterpret/main/install.sh | sh
```
