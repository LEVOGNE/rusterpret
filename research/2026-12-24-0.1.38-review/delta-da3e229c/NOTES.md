# Interim state of the review of 0.1.38 at `da3e229c` (stopped on request, 2026-12-24 14:50)

Reviewer thread 7f3d8fcf. The review was stopped so that `full` of 0.1.37 runs on a quiet machine;
0.1.38 comes back after a random comparison against native. What was run until then, under disk
pressure of `aide`:

## Results

- **F19 corrected:** `miss38.py`, last part: the running server gives `panic panic 1` after the change
  to the second differing state, as `cargo run` and a fresh server, and `44 44 1` after the change back.
- **F20 refused:** `miss38b.py`: the closure behind `Box<dyn Fn>`, the closure as a function pointer
  and `Box<dyn Shown>` are answered with 501 in all four arrangements; the instance without arithmetic
  answers as `cargo run`.
- **F21 corrected:** `--cfg feature="overflow-checks"` and `…="debug-assertions"`: 65 of 65.
- **F22, new in this commit:** `-C overflow-checks` without a value (which rustc reads as on) is no
  longer taken as the flag: `["-C", "overflow-checks"]`, `["-Coverflow-checks"]` and
  `["--codegen", "overflow-checks"]` beside "all dependencies off" give 22 of 65 as `cargo run`
  (`cargo run` panic, served 44). `767f14c5` answered the first of them right. `flagged` asks for
  `overflow-checks=`. With a value (`=on`, `=yes`, `=no`, `--codegen=…=on`, two words in
  `CARGO_ENCODED_RUSTFLAGS`) 65 of 65.
- **Other ways to code without a call** (`ways38.py`, 10 of 13 calls run, each uniform, `a` off,
  `b` off): `impl Fn` turned into `dyn` in the page, `impl Fn` called, a generic `Drop`, a
  `Box<dyn Any>` dropped in the instance, an iterator adapter with a closure, `catch_unwind`, a
  constant with a function pointer, `#[track_caller]` direct and through a function, `sort_by_key`:
  uniform as `cargo run`, differing 501 every time. No wrong answer. Not run: `OnceLock`, a thread,
  `format!`. The 501 holds also for `eat`, whose answer does not depend on the choice: the rule is
  wide where two crates with other settings export one instance.

## Mutations on `da3e229c` (`mutate38c.py`, `mut.txt`; the two new tests and the ten of the area)

| mutation | result |
| --- | --- |
| `flag-in-two-words-missed` | killed |
| `key-without-fingerprint` | survives, as the developer said: no test isolates F19; `miss38.py` does at run time |
| `unsize-not-a-check`, `reify-not-a-check`, `constant-not-a-check`, each alone | survive: no test isolates one of them |
| `flag-in-one-word-missed` (`-Coverflow-checks=…`) | survives |
| `any-word-with-the-name` (`-C` followed by any text holding the name) | survives |

Mutations on `767f14c5` (`../delta-767f14c5/mut.txt`): `search-skips-runtime-checks`,
`search-skips-drops`, `search-takes-virtual-as-quiet` and `page-shares-by-its-session` survive beside
the three called equivalent.

## Not done

The rule of F20 measured on ordinary projects (`broad38.py`, `inst38.py` on `da3e229c`), the suite on
`da3e229c`, the uniform comparison with 0.1.37 on `da3e229c`, three calls of `ways38.py`.
