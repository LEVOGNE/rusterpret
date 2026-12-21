Rusterpret 0.1.29 names the standard library by a placeholder behind the interface for programs. An independent review checked the candidate and three deltas and said to release, and the tests ran on a Mac before the release, for the first time with no test left out by hand.

- **Behind the interface the compiler names the standard library `<toolchain>/…` itself.** The library the analysis uses there is prepared with that placeholder, so no text of a diagnostic is replaced for the toolchain any more, and a page reaches the sources of the library by the placeholder alone. A guessed real path of the toolchain in `include!`, `#[path]`, `include_str!` or `include_bytes!` is refused as every absolute path is, and a guess in a `compile_error!` comes back as it was written, right or wrong; until 0.1.28 both told a right guess from a wrong one.
- **Without the interface nothing changes:** the server uses a library prepared as in 0.1.28, the same 50 files byte for byte, and every answer is the one of 0.1.28.
- **The price:** a machine that uses both ways keeps two prepared libraries of about 101 MB each, and the first start in the second way prepares the second one, about 15 seconds once. The first start after an update from 0.1.28 takes 14.2 to 14.9 seconds in each way used. The request after a save is as fast as with 0.1.28, with and without the interface.
- **The tests carry a kind for everything a machine may not run,** and the run on the Mac switched kinds off with `RUSTERPRET_TEST_SKIP` alone.

The changelog has the whole account, with the findings of the review, the tests, the measurement and what was not checked: https://github.com/LEVOGNE/rusterpret/blob/main/CHANGELOG.md

Install or update:

```console
$ curl -fsSL https://raw.githubusercontent.com/LEVOGNE/rusterpret/main/install.sh | sh
```
