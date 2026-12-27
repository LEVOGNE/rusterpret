# The two cases of 0.1.44 with crates as they lie on crates.io

Run by hand on 2026-12-27 on Linux x86_64, because the tests build their crates from a directory
source and the checker on the Mac runs no crate whose content was changed. Each project has a
`Cargo.toml` with `[lib] path = "index.rs"`, an empty `[workspace]`, a `rust-toolchain.toml` with
the pinned toolchain, a `Cargo.lock` from `cargo generate-lockfile`, and the crate fetched with
`cargo fetch` into a cargo home of its own. Served with `rusterpret serve . --port …`, once plain
and once with `--api` and `RUSTERPRET_TOKEN`, and asked with `curl` for `/`.

## A crate that uses the unstable feature it turns on

`smallvec = { version = "=1.13.2", features = ["may_dangle"] }` (checksum in the lockfile
`3c5e1a9a646d36c3599cd173a41282daf47c44583ad367b8e6837255952e5c67`), the page sums a `SmallVec` of 40
and 2. Natively `cargo run --offline` prints 42.

| Program | plain | with `--api` |
| --- | --- | --- |
| the candidate at `f22d5ece` | 500, `diagnostic`, with the sentence "a manifest asks for an unstable feature of cargo" | the same |
| the candidate with the correction | 501, `unsupported`, "the crate `smallvec` asks for an unstable feature of the compiler with `#![feature]`, which Rusterpret does not allow" | the same |

The compiler gives two errors for such a crate: `E0725` for the attribute, and `E0658` where the
crate uses what the feature would allow. The first draft counted the second as another error and
kept the 500, and it took the kind of the failure from the messages of the compiler, where the
words of the barrier of cargo stand as well. The fixtures of the tests had turned a feature on
without using it, so no test saw it. Since the correction a message with the code `E0658` beside
`E0725` is not counted as another error, and the kind of a failed cargo is read from the standard
error of cargo alone.

## A crate with an ordinary error, in a cargo home whose name holds the sentence about a special file

`traitobject = "=0.1.0"`, which no longer compiles (`E0119`, three times; natively `cargo run` ends
with them). The cargo home is a folder named `the file is a named pipe, a socket or a device and no
file the compiler can read`, so the compiler quotes the sentence in the path of every message.

| Program | plain | with `--api` |
| --- | --- | --- |
| 0.1.43 as installed | 501, `unsupported` | 500, `diagnostic` |
| the candidate | 500, `diagnostic` | 500, `diagnostic` |

Behind the interface 0.1.43 already answered 500 here, because the paths of a crate are shown by a
placeholder; the case of the test, a crate that quotes the sentence with `compile_error!`, was a 501
there as well.

Two crates that were tried and do not serve: `rustc-ap-rustc_graphviz` 727.0.0 turns on `nll`, which
is stable, and runs; `time` 0.3.30 builds natively and brings `serde` with a build script.

## Eight crates with a switch for `#![feature]`

`table-512420fd.txt`, made by `realcrates.py` with the candidate at `512420fd`: for each crate the
native `cargo run`, the codes of the errors the compiler gives under `-Zallow-features=` (from the
JSON of `cargo check`), and the answer of the page plain and with `--api`. A ninth, `bytemuck` with
`nightly_portable_simd`, was not fetched (no such version with that feature).

| Crate and switch | Natively | Codes beside `E0725` | The page |
| --- | --- | --- | --- |
| `smallvec` 1.13.2, `may_dangle` | 42 | `E0658` | 501, the crate named |
| `smallvec` 1.13.2, `specialization` | 42 | `E0658`, `E0119` | 500 |
| `smallvec` 1.13.2, `union` (no `#![feature]`) | 42 | none, no `E0725` | 200 |
| `hashbrown` 0.14.5, `nightly` | fails (cannot specialize on `Copy`) | `E0658` 33 times, `E0119`; `E0725` 9 times | 500 |
| `bumpalo` 3.16.0, `allocator_api` | fails (`E0308`) | `E0308` twice | 500 |
| `parking_lot` 0.12.3, `nightly` | 42 | not reached | 501, a build script of `parking_lot_core` and `libc` |
| `nodrop` 0.1.14, `use_union` (a feature that was removed) | fails (`E0557`) | `E0557`, `E0740`; no `E0725` | 500 |
| `rustc-ap-rustc_graphviz` 727.0.0 (`nll`, stable by now) | 42 | none, no `E0725` | 200 |

What it shows: the errors that follow from a refused feature are not `E0658` alone. A crate that
needs `specialization` gets `E0119` for the implementations that overlap without it, and such a
crate, which runs natively, is answered with 500 by this state.

## After the answer was decided by the unit

`table-per-unit.txt`, the same eight crates with the candidate at `d98630ca`: a unit that reports
`E0725` is refused whatever else it reports. `smallvec` with `specialization`, `hashbrown` and
`bumpalo` are answered with 501 and their name now; the others as before. `bumpalo` does not build
natively either, so its 501 is one where 500 would be more exact.
