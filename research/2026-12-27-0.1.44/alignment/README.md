# Forced alignment (M16), first arm

The unchanged source of 0.1.42 and the same source with one small function without meaning in front
of the interpreter (`../../2026-12-26-0.1.43/one-function/small-before-machine.diff`), each built
once as usual and once with `RUSTFLAGS="-C llvm-args=-align-all-functions=6 -C llvm-args=-align-loops=64"`,
all four with `cargo install --locked --path` from the same folder. Asked in turn with `ab.py`,
15 rounds, twice, the second time in reverse order, on 2026-12-27 from 00:45 to 00:55.

- `builds-aligned.txt`: the two aligned programs, their sizes and hashes; the two usual ones are in
  `../../2026-12-26-0.1.43/one-function/builds.txt`.
- `rounds-aligned-1.txt`, `rounds-aligned-2-reversed.txt`: the rounds.

Not a result of a release and in no document yet: it belongs to the work on 0.1.44.
