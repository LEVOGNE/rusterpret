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

## Later arms of the same night

- `rounds-eleven-aligned-*`: all eleven sources of `../../2026-12-26-0.1.43/one-function/` with
  both flags, beside two usual builds; 02:48 to 03:18, quiet machine.
- `rounds-split-*`: functions alone and loops alone, five sources; 03:24 to 03:50, quiet machine.
- `rounds-hot-*`, `hot-control.diff`: `#[rustc_align(64)]` on the function `execute` alone, five
  sources, each beside its usual build; 03:55 to 04:19, quiet machine. No effect.
- `rounds-eleven-loops-*`: all eleven sources with the loops alone aligned to 64 bytes, beside the
  installed 0.1.40 to 0.1.43; 04:27 to 05:03. **Not on a quiet machine:** the daily check of the
  system (`aide`) loaded the disk from about 04:37 on (the kernel reported 64 to 74 percent of
  pressure of input and output at 05:16), and in the first minutes the one who measured fetched
  and unpacked small files beside the run.
- `rounds-steps-*`: loops aligned to 32 and to 64 bytes and the usual build, three sources; 05:03
  to 05:24, under the same pressure of the disk. With 16 bytes the builds have the bytes of the
  usual ones (`builds-loops16.txt` beside `../../2026-12-26-0.1.43/one-function/builds.txt`).
- `builds-*.txt`: sizes, hashes and flags of every program; `m16flags.py` built them.
