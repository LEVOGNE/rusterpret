Rusterpret 0.1.19 writes `Cargo.lock` as `cargo run` writes it, and prepares the standard library the same way whatever a configuration of cargo or the environment says.

- **`Cargo.lock` as `cargo run` writes it:** a lockfile that no longer fits `Cargo.toml`, or is missing, is written anew without the network, byte for byte as `cargo run --offline` writes it, through a temporary file and a rename. A lockfile that fits is not touched. When the network would be needed, the answer names the reason and no file is written. A link in its place is refused with 501, a file that may not be written answers 500 as cargo fails, and the playground never writes one. `describe` reports what was written.
- **`--cargo-limit <seconds>`** (600 s unless set) ends a call of cargo that hangs. The waiting requests get 503 with the reason, and the next request prepares again. The calls of cargo that prepare the standard library stand under the same limit.
- **What stands in the place of a file of cargo** is a state of its own: missing, a file, a folder, a link, a special file, a file larger than 16 MiB. What native cargo fails at answers 500 with cargo's reason; what Rusterpret does not support answers 501 with its name: `include` in a configuration, a special file, a file over 16 MiB, a directory source that holds something that is no file.
- **Security and correctness, 0.1.18 and earlier are affected:** the standard library is prepared by a cargo with an emptied environment, after its configuration and its plan were read, so no wrapper, linker, profile or source of a configuration above the cache changes it or runs. A `Cargo.toml` above the cache folder no longer takes the helper project into its workspace; 0.1.18 prepared another library there and wrote a `Cargo.lock` beside that manifest. Every obstacle is refused with 501 and the advice how to remove it; the server binds all the same, and each request tries again.
- **Reviewed** in two rounds by a second thread that did not write the code; its probes, its mutations and the one error it found are in `research/`.
- **Measured** in turn against the installed 0.1.18 (Ryzen 9 3950X, one processor held by another user, named in every table): pages answer as in 0.1.18, a later start on a project with a crate takes 296 to 309 ms, and the first start after the update prepares the standard library anew in about 15 s, as after every update.
- **Not yet:** `include` in a configuration of cargo, a project inside the workspace of a folder above, sources other than a directory source looked at before cargo reads them, dependencies with a build script or a procedural macro, the tests of 0.1.19 on a Mac as a whole (single cases ran there by hand), anything on Windows.

Install or update in one line:

```console
$ curl -fsSL https://raw.githubusercontent.com/LEVOGNE/rusterpret/main/install.sh | sh
```

253 tests, four more that prepare the standard library with an empty cache, and four fuzz targets. Documents in English, German, Spanish, French, Turkish and Arabic. Details in [CHANGELOG.md](CHANGELOG.md), measurements in [BENCHMARKS.md](BENCHMARKS.md).
