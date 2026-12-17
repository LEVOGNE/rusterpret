Rusterpret 0.1.20 takes the settings of a page and of every local library from the calls of the compiler that cargo itself makes. Three refusals of 0.1.18 end where a test shows the result of `cargo run`; what is not shown stays refused with its name.

- **cargo's calls of the compiler go through Rusterpret** as `RUSTC_WRAPPER`. A call for a unit of the project is recorded with its arguments and its environment and gets an empty source, so cargo compiles no code of the project; the analysis compiles the page and the libraries from the record. Every setting outside two lists, a procedural macro and a call that makes more than metadata are refused before the compiler starts.
- **Ten flags for the compiler are taken as `cargo run` takes them:** `--cfg`, `--check-cfg`, `-A`, `-W`, `-D`, `-F`, `--force-warn`, `--cap-lints`, `-C overflow-checks` and `-C debug-assertions`, from the four variables of the environment and from `build.rustflags` and `target.<triple or cfg>.rustflags`. Every other flag stays 501 with its source and its name.
- **`[lints]`** of `Cargo.toml` applies to a page and to a local library as `cargo run` applies it.
- **`env!` and `option_env!`** answer as natively for the variables cargo sets for a package, such as `CARGO_PKG_NAME`. Without the interface a name of `[env]` reaches the code as natively.
- **Behind the interface for programs, 0.1.15 to 0.1.19 are affected:** a setting of cargo in the environment of the server, and `[env]` of a configuration, refuse the project with 501 instead of answering 200 with another value than `cargo run`. A project there is compiled and run in an empty environment, and the answer does not depend on what the operator has set.
- **A later start on a project with a crate takes about a third of the time:** 115 to 118 ms beside 310 to 315 ms with 0.1.19, and the first request after a change of `Cargo.toml` 113 to 114 ms beside 298 to 299 ms (Ryzen 9 3950X, both programs in turn). Since 0.1.15 cargo ran without its cache of what the compiler tells; it is on again. Pages answer as in 0.1.19. The program is 4.5 percent larger.
- **Reviewed** in two rounds by a second thread that did not write the code, and run on a Mac by a third; the findings and what was not checked are in the changelog.
- **Not yet:** a flag outside the ten, `profile.rustflags`, `[lints]` of a workspace, `panic = "abort"`, dependencies with a build script or a procedural macro, a workspace with members, anything on Windows.

Install or update in one line:

```console
$ curl -fsSL https://raw.githubusercontent.com/LEVOGNE/rusterpret/main/install.sh | sh
```

264 tests, four more that prepare the standard library with an empty cache, and four fuzz targets. Documents in English, German, Spanish, French, Turkish and Arabic. Details in [CHANGELOG.md](CHANGELOG.md), measurements in [BENCHMARKS.md](BENCHMARKS.md).
