# Keys of cargo after an exchange of the configuration (0.1.36, 2026-12-23)

A check by a helper of the developing agent, on `bf182301` of `dev-0.1.36`, against the source of
cargo `ede6cefea9731cb595942338824c2f9a610b8189`. The question of the coordinator: which keys of
the configuration of cargo are not overruled by Rusterpret and could start foreign code or reach the
network in one of its calls of cargo, also when a configuration is exchanged between the check of
Rusterpret (`cargo config get`) and the later calls. `$WORK` stands for the folder of the helper,
`$DEV` for the folder of the developing agent, `$HOME` for the home folder of the machine.

## The calls

| Call | Flags |
|---|---|
| A `config get --format json` | `-Zallow-features=unstable-options -Zunstable-options`, no offline flag |
| B `metadata --frozen` | `-Zallow-features=` |
| C `metadata --offline` (writes the lockfile) | `-Zallow-features=` |
| D `check --frozen --unit-graph` | as A |
| E `check --frozen --message-format=json` | `-Zallow-features=` |

All five carry the 13 `--config unstable.*=false` of `Crates::SWITCHED`. A starts no process; B to E
start `rustc` through the wrapper 5 to 8 times (`rustc -vV` and the query of the target).

## Gaps found

| Key | Read by | Effect | Proof |
|---|---|---|---|
| `[env]` (also `force = true`) | B, C, D, E | every variable reaches the shim and `rustc`, also `LD_PRELOAD`; the refusal in `flagged` holds only before an exchange | real server, exchange at the gate `checking`: the loader opened `notalib.so` in six processes before the 501 |
| `build.rustflags`, `target.<triple>.rustflags`, `target.<cfg>.rustflags` | B, C, D, E | the shim takes `--extern` and `-L` (`Setting::TAKEN`), so `rustc` could load a foreign macro library | natively: `--extern evil=…/evil.so -L …` from `target.'cfg(all())'` passes, exit 0; the loading itself was not run |
| `build.rustc-workspace-wrapper` | B, C, D, E | taken from the environment when A showed none; then the exchanged file holds | natively the foreign program starts 4 to 5 times per call; the shim refuses `-vV`, but runs the foreign wrapper at the query of the target with `--print` |
| `resolver.lockfile-path` | B, C, D, E | cargo reads and writes a `Cargo.lock` anywhere | **without an exchange**, through the server with `--api`: `e2e/static-aussen/Cargo.lock` was written outside the served folder |
| `build.build-dir` | B, C, D, E | cargo lays its build folder with `.rustc_info.json` anywhere and reads the cache of the compiler from there; `CARGO_TARGET_DIR` does not cover it | **without an exchange**, through the server: answer 200, a tree under `e2e/static-aussen2/build` |
| `unstable.advanced-env` | B, C, D, E | cargo ends with a stack overflow (exit 134); no foreign code | natively, narrowed to this one switch |

## Without danger, with the reason

| Key | Covered by |
|---|---|
| `[alias]` | cargo drops aliases of built-in commands (`cli.rs:293`) |
| `build.rustc`, `build.rustc-wrapper` | the environment `RUSTC`, `RUSTC_WRAPPER` |
| `build.rustdoc`, `build.rustdocflags`, `doc.browser`, `[cargo-new]`, `[install]` | read only by `doc`, `new`, `install` |
| `target.*.linker`, `.runner`, `.ar`, `[host]` | the linker from the environment, `host-config=false`, a runner only for `run` and `test` (`compilation.rs:345`) |
| `[credential-alias]`, `registry.*credential-provider*`, `registries.*`, `registry.default`, tokens | `--frozen` and `--offline`; no helper started, also for a missing crate |
| `[http]`, `[net]` with `git-fetch-with-cli`, `net.offline=false`, `net.ssh` | the offline flag of the command line wins (`http.rs:72`); no `connect`, no `git` |
| `[source]` to sparse or git | ends without the network |
| `[source]` to a directory, `paths` | a build script slipped in is compiled, linking fails at the linker, the shim refuses it; foreign source runs only in the virtual machine |
| `[patch]` | `--frozen` ends; C would lock anew |
| `build.target`, `build.target-dir` | `--target` of the command line, `CARGO_TARGET_DIR` |
| `target.<triple>.<links>`, `[profile]` | start nothing; flags pass the shim |
| other `unstable.*` | start nothing, reach no network |
| `[term]`, `[cache]`, `[future-incompat-report]`, `build.jobs`, `incremental`, `pipelining`, `warnings`, `dep-info-basedir`, `resolver.incompatible-*` | start nothing |

## Not run

The loading of a macro library through `--extern`; a `.rustc_info.json` slipped into a foreign
`build-dir`; the server without `--api`; macOS; a configuration in the cargo home.

## Files

`run.sh`, `mkcase.sh`, `bin/mark.sh`: the native probes, one `cases/<case>/proj` each.
`out/summary-*.txt`, `out/marks.log`: their results (the traces and binaries are left out).
`e2e/run-e2e.sh`, `e2e/gate.py`, `e2e/swap-*.toml`: the runs through the real server.
