Rusterpret 0.1.21 is about projects of several crates that depend on each other. A matrix of such projects was laid beside `cargo run` first: none answered with another value, two answered 500 where `cargo run` runs, and the lockfile differed in two forms. These are corrected, and the matrix is part of the tests.

- **A local library named only for another target no longer stops the project.** A library under `[target.'cfg(windows)'.dependencies]` is not built, and `cargo run` runs; 0.1.19 and 0.1.20 answered 500, because the copy of the project that cargo works on did not hold its manifest. It passes the same checks before cargo as a library that is built.
- **The lockfile is the one of `cargo run` in more forms.** It loses a local package nobody needs any more, it is written when cargo writes it before it fails, and a lockfile cargo would leave alone is not touched, neither its bytes nor its time.
- **A library named by an absolute path in one manifest and by a relative path in another** answers 501 with the reason, where cargo ended with a collision in the lockfile.
- **40 projects answer as `cargo run`,** each without and with the interface, at a first and a second start and after changes without a restart: shared libraries, chains, renamed libraries, two versions of one crate, united features, optional libraries, dev and build dependencies, lints and flags over several crates, profiles per package, traits and types across crates.
- **Two tests no longer depend on timing.** One read the log of the server before its lines had arrived, one took a short call of cargo for the one that waits.
- **Measured** in turn against the installed 0.1.20 (Ryzen 9 3950X, one processor held by another user): a page with five local libraries starts in 310 ms with both, pages answer as before, the program is 0.5 percent larger.
- **Not yet:** a workspace with members, dependencies with a build script or a procedural macro, a library named by an absolute and by a relative path at once, anything on Windows.

Install or update in one line:

```console
$ curl -fsSL https://raw.githubusercontent.com/LEVOGNE/rusterpret/main/install.sh | sh
```

309 tests, four more that prepare the standard library with an empty cache, and four fuzz targets. Documents in English, German, Spanish, French, Turkish and Arabic. Details in [CHANGELOG.md](CHANGELOG.md), measurements in [BENCHMARKS.md](BENCHMARKS.md).
