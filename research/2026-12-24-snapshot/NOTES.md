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

## The second probe, the same night (`probe.py`, `probe.txt`)

A project below a folder with a configuration of its own and with a configuration in the cargo
home: `target.<triple>.rustflags` in the project, `target.'cfg(unix)'.rustflags`, a profile and
`build.dep-info-basedir` in the folder above, `[env]` with `relative = true` in the project and in
the cargo home.

- **Alive and with the snapshot the same,** byte for byte: `check --unit-graph`, `metadata
  --offline --filter-platform`, `metadata --frozen`, and the output of `cargo run`.
- **A relative value belongs to the folder above the folder of its file.** For
  `<project>/.cargo/config.toml` that is the project; for `<cargo home>/config.toml` it is the
  folder above the cargo home, not the cargo home. The first form of the probe took the cargo home
  and differed from native cargo.
- **The rank is `--config`, then the environment, then the files, and `config get` does not show
  what the environment sets.** With `CARGO_PROFILE_DEV_OPT_LEVEL=2` beside a file that says 1,
  cargo alive takes 2 and cargo with the snapshot took 1: the snapshot overruled the operator. With
  the key left out of the snapshot whenever the environment of the server names it, both take 2.
  So the snapshot must leave out every key the environment sets. Tried for one scalar key; a key
  that is a list (the two merge) is not tried, the probe cut such a table wrongly, and the three
  variables of flags answered the same alive and with the snapshot only in the cases the probe
  laid, where the tables of targets win anyway.
- **A `rust-toolchain.toml` above the private folder has no effect:** cargo is called by its path
  in the toolchain, and the unit graph is the same below a file that names `nightly-1999-01-01`.
- **The lockfile** is written beside the manifest when `metadata` runs from the private folder,
  not into that folder.

Still open before the change: keys that are lists beside the environment, `source.*.directory` and
a local registry, a `file:` index, `http.cainfo`, a token or a proxy with a password in the
snapshot (mode 0600, removed, in no answer), and the matrix of 0.1.22 byte for byte.
