# Overflow checks per instance (0.1.37, second item; probe of 2026-12-24)

0.1.36 refuses with 501 a project whose page and a package of its graph have different
`overflow-checks`. This is the native behaviour the interpreter has to follow before the 501 can
go. Pinned toolchain (`rust-toolchain.toml`), compiler source `5f4effd57`.

## Native, a page and a local library `l`

`project/run.sh` (run on a copy: it writes `Cargo.toml`) builds `project/` eight times, opt-level
0 and 3, `overflow-checks` of the page and of `l` (`[profile.dev.package.l]`) on and off, and
calls each function once with values that overflow. Output: `native.txt`; as a table, the
columns are opt-level, page, library, in `table.md`.

What it shows:

1. **A non-generic function of `l`** (`plain_add`, `sum_inside`, `pow_inside`, `shared`, a
   closure, `-`, `<<`) follows `l`, also for the functions of the standard library it calls that
   inherit the checks (`Sum`, `pow`).
2. **A generic function of `l` instantiated by the page with a trait call**
   (`generic_trait_add::<u8>`, `sum_generic`, `pow_generic`) follows the page.
3. **A generic or `#[inline]` function with its own arithmetic** (`generic_own`, `inline_add`)
   panics only when both are on: the check exists in the MIR only if `l` had it, and runs only
   if the page has it.
4. **The page reuses instances of `l`:** at opt-level 0 `iter().sum::<u8>()` in the page panics
   or wraps as `l` says (columns 2 and 3), because `l` instantiated the same
   `<u8 as Sum<&u8>>::sum` and the page links that one (share-generics, on for opt-level 0, 1, s
   and z in the pinned compiler, `Options::share_generics`); at opt-level 3 the page has its own
   copy and follows itself.

## Native, the standard library alone

`std/` with the page at `overflow-checks = true`: 120 forms of `sum` and `product` over the twelve
integer types (`iter`, `copied`, `cloned`, `into_iter` of an array and of a `Vec`, `rev`,
`Option`) all panic at opt-level 0 and 3 (`std-opt-level-0.txt`, `std-opt-level-3.txt`): the
standard library hands out no instance that the page would reuse. (Sums over ranges wrap through
`Step` and were left out.)

## The rule rustc follows

The check of an operation exists in the MIR of a function when the crate that defines it was
compiled with checks, or the function inherits them (`#[rustc_inherit_overflow_checks]`,
`intrinsics::overflow_checks()`); it runs when the crate that **generates the code of the
instance** has checks (`rustc_codegen_ssa/src/mir/block.rs:768`). That crate is the defining one
for a function that is not generic and not inlinable; for a generic or inlinable one it is the
crate whose code asks for it (`should_codegen_locally` in the collector), unless that crate shares
generics and an upstream crate exports the same instance (`Instance::upstream_monomorphization`),
whose code is then used.

## Plan

- The worker gets the setting of every package of the graph (from the profile of the units,
  which 0.1.36 already reads for the 501).
- Each frame of the interpreter carries the crate that generates its code: a call of a function
  that is neither generic nor inlinable takes its defining crate; a generic or inlinable one takes
  the crate of an upstream instance when `upstream_monomorphization` names one and the calling
  crate shares generics, else the crate of the calling frame.
- `Assert` of an optional overflow check and `RuntimeChecks::OverflowChecks` read that crate's
  setting instead of the page's; the key of the shared functions in the cache carries it.
- The 501 of 0.1.36 is removed; the native table above becomes a test, the eight columns natively
  and interpreted, and the old 501 tests are turned into comparisons.
- Limit known before building: `upstream_monomorphization` is asked from the page; from inside a
  library it would be asked from that library, which sees fewer crates. Where they differ is part
  of the test.

## Without the 501 of 0.1.36 (a mutation, 2026-12-24)

Decision of the coordinator of 2026-12-24: the checks per instance are the first item of 0.1.38;
0.1.37 shows that the 501 covers every case. The test
`overflow_checks_that_differ_between_a_page_and_its_library_are_refused_where_each_instance_would_follow_its_own_crate`
lays the project above in the eight settings and asks the 16 calls: where page and library agree,
each answer is that of `cargo run`; where they differ, each is 501. With the refusal taken out of
`Crates::units` for one run, the four columns that differ answer wrongly in silence:

| opt-level, page, library | calls that differ from `cargo run` (native, interpreted) |
| --- | --- |
| 0, on, off | 1, 2 (the sum the page takes from the library: 44, panic), 8, 12 (44, panic), 10 (64, panic) |
| 0, off, on | 1, 2, 4, 8, 12, 13 (panic, 44), 10 (panic, 64), 14 (panic, -128), 15 (panic, 2) |
| 3, on, off | 8, 12 (44, panic), 10 (64, panic) |
| 3, off, on | 4, 8, 12, 13 (panic, 44), 10 (panic, 64), 14 (panic, -128), 15 (panic, 2) |

The four columns that agree answered as `cargo run` in this run as well. Output:
`mutation-without-the-refusal.txt`.
