Rusterpret 0.1.24 closes what 0.1.23 named as its first open point: behind the interface for programs (`--api`, `rusterpret mcp`), a program could read the path of the cargo home and of the toolchain, which hold the name of the user. Nothing changed without the interface. An independent review and a run on a Mac came before the release; the review said to release and found three things that are now in the documents.

- **A place outside the served folder is a placeholder already in the program:** the place of a panic inside the standard library is `<toolchain>/…`, and a crate is compiled so that `file!()`, the places of its panics and the folder of its manifest are `<cargo-home>/…`, or `<outside>/` and the name of its folder for a source elsewhere. The answer is the same bytes wherever the cargo home lies.
- **Corrected, in versions as published:** behind the interface a crate read `HOME`, `PATH`, `TMPDIR` and the paths cargo and Rusterpret set, with `option_env!` (shown with 0.1.23); and the text of a diagnostic named the real path of the toolchain and of the cargo home, in `describe`, `run` and `evaluate`, while the data beside it held placeholders (shown with 0.1.16, 0.1.20 and 0.1.23). Now the compiler of a crate gets the variables of its package and nothing else, and the text of a diagnostic names the placeholders, with its lines of source.
- **Not closed, and said plainly in the README: a crate is trusted.** The real compiler compiles a crate with the rights of the user, and a crate written for it can include any file that user can read, also the environment of the server through `/proc`. What is enclosed behind the interface is the page and the local libraries. No way was found for a program behind the interface to bring a crate of its own in. Compiling crates inside Rusterpret is 0.1.25.
- **Also open:** a program behind the interface knows the path of the served folder, and it can confirm a guessed path of the cargo home, the toolchain or the cache folder.
- **The price:** behind the interface a crate that includes a file by `concat!(env!("CARGO_MANIFEST_DIR"), "/…")` does not compile, and a crate that asks for `HOME`, `PATH`, `TMPDIR` or `CARGO_HOME` is compiled again at every preparation of the dependencies, with every crate that depends on it (197 to 213 ms beside 100 to 108 ms for a crate of 1,311 lines above one that asks).
- **Measured** in turn against the installed 0.1.23 (Ryzen 9 3950X, one processor held by another user): without the interface a request costs what it cost (the first request after a change of a page of 7 lines 6.5 to 6.8 ms beside 6.6 to 6.7 ms), and no line of the benchmark is slower beyond the spread of its runs.
- **Not yet:** a toolchain or a cargo home inside the served folder with the interface, dependencies with a build script or a procedural macro, anything on Windows.

Install or update in one line:

```console
$ curl -fsSL https://raw.githubusercontent.com/LEVOGNE/rusterpret/main/install.sh | sh
```

375 tests, four more that prepare the standard library with an empty cache, and four fuzz targets. Documents in English, German, Spanish, French, Turkish and Arabic. Details in [CHANGELOG.md](CHANGELOG.md), measurements in [BENCHMARKS.md](BENCHMARKS.md).
