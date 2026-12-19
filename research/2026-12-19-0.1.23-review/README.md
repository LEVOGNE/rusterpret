# Review of the candidate 0.1.23, 2026-12-19

Branch `review-0.1.23`. Product code: `acdd58b` (`src/main.rs`), tests as of `4fb184c`. The reviewer
did not write the code and did not change it; `src/` on this branch is the candidate's.

Verdict: not to be released while F1 is open. F2 and F3 are to be corrected with it or named as open.

## What is here

- `tests/programs/probe_errors.rs`: 71 ways a page fails, beside the native program.
- `tests/crates/probe-leaky-0.1.0`: a crate in the cargo home whose functions panic.
- The tests `probe_…` at the end of `tests/acceptance.rs`. `PROBE_OUT` names the folder they write
  their tables to, `PROBE_OLD=1` with `RUSTERPRET_BINARY` runs them against 0.1.22.
- `out/`: the tables of the runs on the Linux machine.

## Findings in the product

| | Case | Expected | Found |
|---|---|---|---|
| F1 | x=39: a caught overflow (line 180), then `std::process::abort()` (line 182) | kind `abort`, function `run`, the place of the abort or none | kind `abort`, function `run::{closure#2}`, location 180:49 and the chain of calls of the caught panic. The body named the same function in 0.1.22 |
| F2 | x=20, x=21: `std::panic::panic_any` | message `Box<dyn Any>` and `owned payload`, the place native Rust names | message `a panic without a message left the page`, no location, an empty chain. `printed` holds the right line |
| F3 | x=13: `10i32.pow(40)` | kind `overflow` | kind `panic`; message and place agree. All of `core::num::imp::overflow_panic` (pow, strict_*) is missing in `Trace::WAYS` |

64 of 71 cases agree with the native program in kind, message, file, line and column. The other
differences are no findings: threads are refused with 501 (x=38), a `capacity overflow` of
`str::repeat` is `expect_none` because the library calls `expect` (x=71), and the body of x=54 comes
in base64 through the interface because it holds control characters.

## What held

- The body, the headers (without the new one), `printed`, `diagnostics` and `describe` are the same
  as with 0.1.22 for 47 pages and the 71 cases (`out/unchanged-*.txt`, `out/catalogue-bodies-*.txt`,
  no difference after the process numbers are taken out).
- No header can be made through a message (ESC, CR LF, NUL, U+2028). `error` names no path outside
  the served folder for a crate in the cargo home, and tells alike whether the server has a variable
  or not (`out/env.txt`). The body, `printed` and the log name the absolute path of the cargo home
  there, as 0.1.22 does.
- `extern crate core as kern;` and a function of the page named `core::option::unwrap_failed` do not
  change a kind. The three ways, the text of a tool and `structuredContent` carry the same `error`.
- Sizes on the release programs: 20,000 caught panics below 900 calls 420 ms beside 377 ms of
  0.1.22 (one run each); a message of 16 MB makes the answer of `run` 4.4 kB larger and the peak of
  the server 166 MB beside 164 MB; a log of 1,000 lines after 300 errors is 858 kB and carries the
  `error` of the newest 37.
- Mutations of the product, twelve of fourteen turned a test red. The two that stayed green: the
  tags of the log are never dropped for room (M9), and a function of the page counts as one of the
  library (M13; the probe `probe_a_function_of_the_page_…` turns red with it).

## The tests of the processes (4fb184c)

- With `RUSTERPRET_TEST_PS=1` the eight tests pass on Linux.
- A process that leaves its parent at once (`setsid`, the parent ends) is not found
  (`out/orphan.txt`); CONTRIBUTING names this as open.
- Mutations of the tests: without the control `met` (T1), with an unreadable line of `ps` taken as
  nothing (T2) and without the groups in `listed` (T4) every test stays green; when no descendant is
  found below the server (T3), eight tests turn red.

## Not checked

macOS; the whole suite (`quick`, `full`); more than 1,000 nested calls, which the fixed limit of
the depth does not allow; the page of the playground in a browser.

## Delta rounds of the same day

Product code `a916e90`, then `0fd5a12`; tables in `delta/` and `delta2/`.

Verdict on `0fd5a12`: F1, F2, F3, D1 and D2 are corrected. To be released once the documents say what
D3 shows, or D3 is closed at its source; the coordinator decides which.

| | Case | Expected | Found |
|---|---|---|---|
| D1 (a916e90) | behind the interface a page writes the byte 0xff, then a crate in the cargo home panics | `printed` and the log with `<cargo-home>` | the absolute path, because bytes that are no text were not replaced. Corrected in 0fd5a12 |
| D2 (a916e90) | `panic_any` inside a crate | the place native Rust names, or none | the place of the call in the page, in the body and in `error`. In 0fd5a12 no place, as documented |
| D3 (0fd5a12, as in every version since 0.1.15) | behind the interface a page keeps `Location::file()` of a panic of a crate through its own hook and returns it, or prints it in hexadecimal, backwards or with another separator (x=6, 7, 8 of `probe_a_name_of_a_function_in_a_crate_names_no_path`) | no path outside the served folder leaves the server | the body of status 200, the body of an error, `printed` and the log carry the path of the cargo home, as text or in the form the page chose. The replacement meets what Rusterpret writes, not what a page computes |

What held on `0fd5a12`:

- The four cases of the first round agree with the native program; the catalogue has no difference
  left that is a finding (`delta2/catalogue.txt`).
- Without the interface, 106 answers and the output of the server are those of 0.1.22 except the
  bodies of F1 and F2 and the new field of the log line (`delta/plain/`). Behind the interface the
  only other difference is the placeholder `<toolchain>`.
- A cargo home written as `../cargo-home`, `./../cargo-home/` and `../site/../cargo-home` is
  replaced. There the second, canonical spelling is the one that matches.
- 20,000 caught panics below 900 calls: median of five runs 423 ms beside 401 ms of 0.1.22.
- Mutations: of the product 11 of 11 turned a test red, among them the two that stayed green in
  the first round. Of the control of the processes three of four; the one that stays green is the
  call of `Kin::met` left out in `Orphan::met`.
- The two tests that compare `printed` with the native program behind the interface still compare
  every byte, with the sysroot replaced by `<toolchain>`; that is no weakening.

Not checked: macOS, `quick` and `full` as a whole, the page of the playground in a browser.
