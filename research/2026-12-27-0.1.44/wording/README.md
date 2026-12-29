# The words of cargo and the code of the compiler that three refusals rest on

Read on 2026-12-27 from the sources of the pinned toolchain `nightly-2026-11-14`: cargo at
`ede6cefea9731cb595942338824c2f9a610b8189` and the compiler at
`5f4effd579500175af844241eb179e756190f1e7` (both as `cargo -vV` and `rustc -vV` of the toolchain
name them).

| What Rusterpret looks for | Where it is written |
| --- | --- |
| `is not in the list of allowed features` (cargo, a manifest with `cargo-features`) | cargo `src/workspace/features.rs`, lines 700 and 1344: ``"the feature `{}` is not in the list of allowed features: [{}]"`` |
| `believes it's in a workspace`, then a line `current:` | cargo `src/workspace/workspace.rs`, lines 1166 to 1168: `"current package believes it's in a workspace when it's not:\n current:   {}\n workspace: {}\n\n{}\n…"` |
| `failed searching for potential workspace` | cargo `src/workspace/workspace.rs`, line 2216 |
| the code `E0725` of a message of the compiler (a crate with `#![feature]` under `-Zallow-features=`), read from the JSON cargo passes on, not from its text | compiler `compiler/rustc_expand/src/diagnostics.rs`, line 164: ``#[diag("the feature `{$name}` is not in the list of allowed features", code = E0725)]`` |

Where Rusterpret finds none of these, it answers as before: the failure of cargo with 500. The words of cargo choose a sentence and never a status; the status follows the code of the compiler's message or a note of Rusterpret's own wrapper. The
tests `a_manifest_above_a_project_is_answered_by_what_the_native_program_makes_of_it` and
`an_unstable_feature_is_answered_by_what_the_native_program_makes_of_it` run the real cargo and the
real compiler and are red when a word changes; the test
`the_words_three_refusals_rest_on_were_read_for_the_pinned_toolchain` is red when the toolchain
changes, until this file was read again for the new one.

## The files cargo reads for an unstable feature, and the ones Rusterpret's reader reads

Read from the same sources. An unstable feature of cargo reaches cargo in two ways: the key
`cargo-features` of a manifest, and a key of the table `unstable` of a configuration (or a variable
`CARGO_UNSTABLE_…`). Rusterpret starts cargo with `-Zallow-features=`, so cargo refuses the first
and passes over the second, and a setting that needed it fails then.

| What cargo reads | Where it is written | What the reader of Rusterpret reads |
| --- | --- | --- |
| the manifest of the project | `src/workspace/workspace.rs`, `find_root`, line 821 | the same |
| the manifest `package.workspace` points to | `read_root_pointer`, line 2233 | the same; no folder above is searched then |
| every `Cargo.toml` in a folder above the project, up to the first that is a workspace root, not beyond a folder that ends in `target/package`, and not above the home of cargo | `find_workspace_root_with_loader`, line 2192, and `find_root_iter`, line 2243; not searched when the manifest of the project has a table `workspace` | the same |
| the manifest of every library named by `path` | `find_path_deps`, line 928 | the same, from the dependency tables of each manifest it read |
| the folders above a library named by `path`, when the project is a workspace and the library lies outside its folder | `find_path_deps`, lines 941 to 944 | not read: Rusterpret refuses a library outside the served folder before cargo runs (run in the test `a_workspace_above_a_local_library_is_either_not_read_by_cargo_or_refused_before_cargo_runs`) |
| the manifest of every crate of a registry or of a directory source | the packages of the resolved graph | not read: the answer stays 500 with the message of cargo (test `an_unstable_feature_of_cargo_in_a_place_the_reader_does_not_read_stays_a_diagnostic`) |
| the configuration files and the files they include | the configuration of cargo | the files Rusterpret already tracks for the project, for a table `unstable` with a key |
| variables `CARGO_UNSTABLE_…` | the configuration of cargo | their names, without the interface; behind the interface a setting of cargo in the environment is refused before |

The reader decides nothing alone, and neither do the words of cargo. The status changes to 501
only when both hold: the reader found a place, and the standard error of cargo carries the words of
its barrier, `not in the list of allowed features`. The messages of the compiler come as JSON on
standard output and are not searched. An empty `cargo-features` and a feature that is stable by now
let cargo succeed, and the page runs (cases `empty-list` and `stable-feature` of the table test). A
table `unstable` in the configuration of the user, a variable `CARGO_UNSTABLE_…` or a stable feature
in the manifest beside an ordinary failure of cargo stay 500 (test
`a_place_the_reader_finds_decides_nothing_where_cargo_fails_for_another_reason`). A setting that
needs a feature the configuration would unlock fails with `feature … is required`, which is not the
barrier, and stays 500 as well.

Known limits, each 501 where 500 would be more exact:

- a manifest names a feature cargo lets pass, cargo fails for another reason, and its message quotes
  a path that holds the words of the barrier, such as the name of the folder (test
  `a_known_limit_a_stable_feature_and_a_folder_named_like_the_refusal_of_cargo_answer_501`);
- a crate that reports `E0725` is refused whatever else it reports, also when it does not build
  natively either (`bumpalo` 3.16.0 with `allocator_api`). No text and no other code is read for
  it: the errors are counted by unit, a package with its target and kind.
- the sentence about a missing `Cargo.lock` is left out when the first line of the report names the
  workspace above that does not name the project and a real workspace lies above. The path of the
  project stands in that line, so a folder whose name holds the sentence, below a real workspace,
  loses the hint about the lockfile. It chooses a sentence, never a status.

The origin of the class is carried in what the step returns, not in a state of the object: the
function that writes the report of a failed cargo returns the class with it.

## A limit of the reader that no case reaches

Behind the interface the reader takes the manifest of a local library only when it lies inside the
served folder. No case reaches that limit today: a library outside the served folder, or reached
through a link, is refused before cargo runs, with and without the interface (test
`a_workspace_above_a_local_library_is_either_not_read_by_cargo_or_refused_before_cargo_runs`). The
limit stands as a second barrier, in case that refusal is ever loosened: without it the reader would
read files outside the served folder behind the interface. A mutation that removes it survives
every test, and that is known (coordinator, 2026-12-27).

## Read for 0.1.45: the settings of a profile that need a feature of cargo

From the same sources of cargo, `src/workspace/parser/mod.rs`, `validate_profile_layer`, lines 2741
to 2770: a profile with `codegen-backend` needs the feature `codegen-backend`, one with `rustflags`
the feature `profile-rustflags`, one with `panic = "immediate-abort"` the feature
`panic-immediate-abort`; each is let pass when the manifest names the feature or the unstable
setting of the same name is on. The refusal is written in `src/workspace/features.rs`, line 760:
``"feature `{}` is required"``. The names of the unstable settings stand in the same file, lines
1427, 1464 and 1479.
