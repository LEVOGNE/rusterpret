# A snapshot of the configuration of cargo: the first native probe (2026-12-24)

Before anything is built for 0.1.37. A project with a path dependency and a `.cargo/config.toml`
that sets `build.rustflags = ["--cfg", "probe"]`, `[env]` with `REL = { value = "data/x",
relative = true }` and `PLAIN`, and `profile.dev.opt-level = 1`; the pinned cargo
(1.102.0-nightly `ede6cefea`), offline.

1. `cargo -Zunstable-options config get --show-origin`, without its comment lines, is valid TOML
   with dotted keys and the file of every value behind it. Written to `snapshot.toml` in an empty
   folder beside the project.
2. `cargo check --unit-graph --lib --target x86_64-unknown-linux-gnu` in the project, and the same
   from the empty folder with `--manifest-path <project>/Cargo.toml --config snapshot.toml`: the
   two outputs are the same byte for byte. From the empty folder without the snapshot the output
   differs, so the configuration of the project is not found from there and the snapshot carries
   it.
3. `cargo run` in the project prints `true <project>/data/x 1`. From the empty folder with the
   snapshot it prints `true <folder above the empty folder>/data/x 1`: a value with
   `relative = true` is resolved by the place of the file given with `--config`, not by the file
   that defined it. With `env.REL.relative = false` and the absolute value written into the
   snapshot it prints `true <project>/data/x 1`, as natively.

So the way holds for the unit graph, and relative values have to be made absolute by their origin,
which `--show-origin` gives. Not yet tried: `cargo metadata`, the lockfile, a configuration above
the project and in the cargo home, `source.*.directory` and the other keys with paths, the rank of
the environment of the server beside the snapshot, and a `rust-toolchain` above the empty folder.
