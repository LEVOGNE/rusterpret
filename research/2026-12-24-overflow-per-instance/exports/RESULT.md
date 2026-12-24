# Can Rusterpret know which instances a library shares? (probe, 2026-12-24)

Question of the coordinator before building: the page takes an instance of a generic function
from a library that made it (share-generics), and follows the overflow checks of that library.
rustc writes the list of these instances (`exported_generic_symbols`) only when it generates
code; `cargo check` leaves it empty, and so does the list of functions a library exports that are
not generic (`reachable_non_generics`), on which the collection of rustc starts. Does running the
collection of rustc in a session without code generation give the same list?

`probe/` is a driver of the pinned compiler. It sets the query `reachable_non_generics` to
`rustc_codegen_ssa::back::symbol_export::reachable_non_generics_helper` (the same function
without the check for code generation), runs `collect_and_partition_mono_items` after the
analysis of a crate compiled with `--emit=metadata`, and applies the filter of
`exported_generic_symbols_provider_local` (external linkage, share-generics or
`#[inline(never)]`, generic arguments, instantiable downstream, drop glue). With
`PROBE_EXTERN=<crate>` it instead prints the list rustc wrote into the metadata of that crate in a
real build, read from a session of the page. `compare.py <project> <crate> <page>` builds the
project with `cargo build -v`, runs both with the arguments cargo gave, and compares the symbol
names without the instantiating crate at their end (two crates that both make an instance give it
their own suffix; the page names it after one of them).

| project, crate | opt-level | rustc writes | predicted | both |
| --- | ---: | ---: | ---: | ---: |
| the page and library `l` of this folder | 0 | 17 | 17 | 17 |
| the same | 1 | 4 | 4 | 4 |
| the same | 3 | 0 | 0 | 0 |
| `real/`: strsim 0.11.1 | 0 | 267 | 267 | 267 |
| smallvec 1.16 | 0 | 7 | 7 | 7 |
| memchr 2.8 | 0 | 74 | 74 | 74 |
| itoa 1.0 | 0 | 21 | 21 | 21 |
| serde_json 1.0 | 0 | 556 | 556 | 556 |
| strsim, smallvec, memchr, itoa, serde_json | 1 | 56, 3, 7, 2, 184 | the same | the same |
| strsim, smallvec, memchr, itoa, serde_json | 3 | 1, 0, 1, 0, 5 | the same | the same |

The rows of opt-level 3 hold the instances of `#[inline(never)]` functions, which rustc shares
without share-generics. Earlier rounds of the probe differed by these, by closures that are not
reachable from outside (the filter "instantiable downstream"), and by comparing printed names,
which differ between sessions for closures; each was a fault of the probe, not of the collection.

Not run: `serde_core`, whose build script sets `OUT_DIR` (the probe does not run build scripts);
another target than x86_64-unknown-linux-gnu; a crate that two libraries both share.

## Without replacing a query: `--emit=mir` (second round, 2026-12-24)

Condition of the coordinator: why does rustc not compute these lists in a check build, and does
the analysis compute the same as a real build? The pinned source answers the first part:
`reachable_non_generics_provider` and `exported_generic_symbols_provider_local` return nothing
when `!tcx.sess.opts.output_types.should_codegen()`, and `should_codegen` is true for
`OutputType::Mir` (`rustc_session/src/config.rs:958`). The check is a shortcut for builds that
produce no code; `reachable_non_generics_helper` exists "without the should codegen check so Miri
can access it". A check build that also asks for `--emit=mir` therefore runs rustc's own providers,
and rustc writes the lists into the metadata itself; no query is replaced.

`compare2.py <project> <page> <crates>` builds the project twice, `cargo build` and `cargo check`
with `RUSTFLAGS=--emit=mir`, and reads from a session of the page the list each metadata holds.
Symbol names are compared without the hashes of the crates (`Cs…_`), because cargo gives a check
and a build different `-C metadata`.

| crate | real build | check with `--emit=mir` | both |
| --- | ---: | ---: | ---: |
| `l` of this folder, opt-level 0 | 17 | 17 | 17 |
| strsim | 267 | 267 | 267 |
| smallvec | 7 | 7 | 7 |
| memchr | 74 | 74 | 74 |
| itoa | 21 | 21 | 21 |
| serde_json | 556 | 556 | 556 |
| serde_core (with a build script) | 74 | 74 | 74 |

So the build takes the route of rustc itself: when a package has other overflow checks than the
page, the preparation asks cargo for `--emit=mir` as well, and the analysis reads
`exported_generic_symbols` and `is_reachable_non_generic` from the metadata as rustc does.

## Local libraries: `-C incremental` as cargo gives it (third round, 2026-12-24)

cargo builds a local library with `-C incremental`; Rusterpret compiles it again in the analysis
process. The pinned source shows what incremental changes there: `cross_crate_inlinable` returns
false (`cross_crate_inline.rs:85`), the MIR inliner stays off at `mir-opt-level` 2
(`inline.rs:57`), drop glue at an optimization above 0 is instantiated by
`opt_incr_drop_glue_mode` instead of as a local copy (`mono.rs:180`), and attributes of parameters
for the ABI are not deduced (`deduce_param_attrs.rs:183`, `ty/mod.rs:2380`, encoder 2013); the
rest concerns the partition into codegen units and hashing. A first attempt rebuilt the first two
with `-Zcross-crate-inline-threshold=never -Zinline-mir=no`; it missed the third. So the analysis
now gives the local library `-C incremental` itself, into a folder of the analysis process, when
cargo gave it and the project has packages with other overflow checks.

`mircmp.py <opt-level>` compiles the library `l` of this folder with the arguments the analysis
process used (taken from a run of the server) and with those of `cargo build -v`, both with
`--emit=mir`, and compares the MIR and the lists of shared instances read from both metadata:

| opt-level | MIR | shared instances, Rusterpret / native / both |
| ---: | --- | --- |
| 0 | byte for byte the same | 17 / 17 / 17 |
| 1 | byte for byte the same | 4 / 4 / 4 |
| 3 | byte for byte the same | 0 / 0 / 0 |
