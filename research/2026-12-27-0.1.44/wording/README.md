# The words of cargo and of the compiler that three refusals rest on

Read on 2026-12-27 from the sources of the pinned toolchain `nightly-2026-11-14`: cargo at
`ede6cefea9731cb595942338824c2f9a610b8189` and the compiler at
`5f4effd579500175af844241eb179e756190f1e7` (both as `cargo -vV` and `rustc -vV` of the toolchain
name them).

| What Rusterpret looks for | Where it is written |
| --- | --- |
| `is not in the list of allowed features` (cargo, a manifest with `cargo-features`) | cargo `src/workspace/features.rs`, lines 700 and 1344: ``"the feature `{}` is not in the list of allowed features: [{}]"`` |
| `believes it's in a workspace`, then a line `current:` | cargo `src/workspace/workspace.rs`, lines 1166 to 1168: `"current package believes it's in a workspace when it's not:\n current:   {}\n workspace: {}\n\n{}\n…"` |
| `failed searching for potential workspace` | cargo `src/workspace/workspace.rs`, line 2216 |
| ``error[E0725]: the feature `…` `` (the compiler, a crate with `#![feature]` under `-Zallow-features=`) | compiler `compiler/rustc_expand/src/diagnostics.rs`, line 164: ``#[diag("the feature `{$name}` is not in the list of allowed features", code = E0725)]`` |
| `error[E0635]` (a feature the compiler does not know or that was renamed) | compiler `compiler/rustc_passes/src/diagnostics.rs`, lines 448 and 471 |
| `error[E0557]` (a feature that was removed) | compiler `compiler/rustc_expand/src/diagnostics.rs`, line 145, and `compiler/rustc_passes/src/diagnostics.rs`, line 489 |

Where Rusterpret finds none of these words, it answers as before: the failure of cargo with 500. The
tests `a_manifest_above_a_project_is_answered_by_what_the_native_program_makes_of_it` and
`an_unstable_feature_is_answered_by_what_the_native_program_makes_of_it` run the real cargo and the
real compiler and are red when a word changes; the test
`the_words_three_refusals_rest_on_were_read_for_the_pinned_toolchain` is red when the toolchain
changes, until this file was read again for the new one.
