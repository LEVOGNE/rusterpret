# Does crates.io take a manifest with `cargo-features`?

Read on 2026-12-27, before a release build of Rusterpret sets a profile flag through
`cargo-features = ["profile-rustflags"]`.

- `crates_io_tarball-manifest.rs.txt`: the checks of a manifest in the source of crates.io
  (`crates/crates_io_tarball/src/manifest.rs` of `rust-lang/crates.io`, branch `main` at
  `7be566e16e29`). They refuse a manifest without `[package]`, one with `[patch]`, and values not
  set from a workspace. The type the manifest is read into (`crates_io_cargo_toml::Manifest`) has
  no field for `cargo-features` or for `[profile]` and does not refuse fields it does not know
  (no `deny_unknown_fields` in that file).
- `bootloader-0.11.7-Cargo.toml.txt`: the `Cargo.toml` of the crate `bootloader` 0.11.7 as it lies
  on crates.io, published on 2024-02-16, not yanked (checksum
  `870f24755a97b8a8b436b243465eb7d4e1aa191369eeab062172eedd74493bcb`): its line 12 is
  `cargo-features = ["profile-rustflags"]`, and it sets `rustflags` in a profile. 0.11.8 and
  0.11.9 carry the same line; 0.11.10 to 0.11.17 do not.

What this shows: crates.io took such a manifest in 2024, and its source of today has no rule
against one. Not shown: that a publication of today with such a manifest succeeds. Only
`cargo publish` shows that, and no version comes to be when it is refused.
