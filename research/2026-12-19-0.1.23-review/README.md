# Review of the candidate 0.1.23 (a07c2e6), 2026-12-19

Branch `review-0.1.23`, from `a07c2e6`. The reviewer did not write the code and does not change it.

- `tests/programs/probe_errors.rs`: 71 ways a page fails, beside the native program.
- `tests/crates/probe-leaky-0.1.0`: a crate whose function has a name with `<impl at …>`.
- The tests `probe_…` at the end of `tests/acceptance.rs`. `PROBE_OUT` names the folder they write
  their tables to, `PROBE_OLD=1` with `RUSTERPRET_BINARY` runs them against 0.1.22.

The tables and the report follow in this folder.
