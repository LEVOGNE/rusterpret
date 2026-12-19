Rusterpret 0.1.22 is about workspaces. A project whose `Cargo.toml` names members beside its package answered 501 until now. A matrix of such projects was laid beside `cargo run` first, and before the release an independent review and a check on a Mac found ways to a wrong answer, which are closed.

- **A workspace with members runs.** The page is the package at the root, its members are local libraries like any path dependency, and the lockfile is the one `cargo run` writes. What a workspace gives its members (`[workspace.package]`, `[workspace.dependencies]`, `[workspace.lints]`, profiles) is taken as cargo takes it.
- **Members by a pattern,** `crates/*`, with `*`, `?` and a set in brackets, and `exclude`, as cargo's glob meets them. A member that arrives below a pattern or goes is followed at the next request.
- **While the interface for programs is on, `members = ["crates/*"]` answers 501:** a pattern of cargo meets names that start with a dot, and its answer would tell a program whether a file like `.env` is there. Write `members = ["crates/[a-z]*"]`, which runs with and without the interface, or name the members one by one.
- **Corrected, in 0.1.19 to 0.1.21 as published:** a change in the `Cargo.toml` of a local library of more than 16 MiB was not seen, and the page kept answering with the old value. Such a manifest is refused with 501 now.
- **Refused with the reason, where `cargo run` does not run the page alone:** `default-members` without the root package or with a member beside it, a workspace without a package at its root, a pattern with `**`. A refusal writes no lockfile.
- **Measured** in turn against the installed 0.1.21 (Ryzen 9 3950X, one processor held by another user): five local libraries as members start in 263 ms and answer an unchanged request in 0.72 ms; with 205 members by a pattern an unchanged request takes 5.02 ms, because every manifest is read before every request. Pages answer as before.
- **Not yet:** the served folder as a member of a workspace above it, a workspace without a package at its root, dependencies with a build script or a procedural macro, on APFS a member whose name is written in another case or Unicode form than its folder, anything on Windows.

Install or update in one line:

```console
$ curl -fsSL https://raw.githubusercontent.com/LEVOGNE/rusterpret/main/install.sh | sh
```

356 tests, four more that prepare the standard library with an empty cache, and four fuzz targets. Documents in English, German, Spanish, French, Turkish and Arabic. Details in [CHANGELOG.md](CHANGELOG.md), measurements in [BENCHMARKS.md](BENCHMARKS.md).
