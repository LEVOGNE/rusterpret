# P46: what a crate reads for `RUST_TARGET_PATH`, against the native program

A probe, no change of the program (coordinator, 2026-12-29: P46 only as a probe).

- A local library, a path dependency of the project (`site/`): natively and served the library and
  the page read the value of the environment, `None` without it and `Some("/tmp/specs")` with it
  (`native.txt` with the cargo of the pinned toolchain started by its path, `served.txt` through
  `serve.py` on the state `a6fe6bde`). No difference.
- A crate from a registry, vendored, in the comparison test of the environment with `RUST_TARGET_PATH`
  taken out of the names it leaves out, run once: the crate reads the empty folder of Rusterpret,
  `…/crates/<project>/no-target-specifications`, where `cargo run` gives `None`
  (`test-without-limit.txt`). The page reads it as natively. The test was restored after the run.

So P46 holds for crates from a registry only, not for a local library as its row reads.
