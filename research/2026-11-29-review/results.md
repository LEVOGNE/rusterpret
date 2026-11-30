# Review of calls, of the end of a request and of ordinary pages, 2026-11-29

A reviewer compared Rusterpret with native Rust while 0.1.3 was made. This folder holds the
tool, `differ.py`, and the result of one run. The files of the review are in `tests/review/`:
the pages of both passes in `pages/`, the smallest program for each difference of the first
pass in `found/` and of the second pass in `found2/`. A test runs them since 0.1.3. The
changelog of 0.1.3 describes the review.

```console
$ cd tests/review
$ uv run --no-project ../../research/2026-11-29-review/differ.py <rusterpret> <port> <empty work folder> pages/*.rs found/*.rs found2/*.rs --inputs=-7,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,39 --width=300
```

For every page and every input the tool compiles the file with `rustc` of the pinned toolchain
to a native program, runs it, runs the same file through Rusterpret over the HTTP API, and
compares how both end, what they return and what they print.

Run on the code of 0.1.3 with the 19 inputs above: 170 files, 3,230 comparisons,
2,931 the same, 299 different. The different ones, and why:

| File | Different of 19 | Why |
| --- | ---: | --- |
| `pages/d02-environment.rs` | 5 | 501: `sched_getaffinity`, `getpid`, the system call 202 (`futex`), `read` |
| `pages/d03-io-errors.rs` | 3 | 501: `strerror_r`, `__errno_location` |
| `pages/d04-async-closure.rs` | 19 | 501: an `async` closure |
| `pages/d05-runtime-services.rs` | 9 | 501: `clock_nanosleep`, `getcwd`, `getenv`, `setenv`, `readlink`, the system calls 202 and 332, `getaddrinfo` |
| `pages/d06-environment-more.rs` | 11 | 501: the arguments and the environment of the process, `getenv` |
| `pages/d07-process-identity.rs` | 2 | 501: `getpid`, `gnu_get_libc_version` |
| `pages/e02-output-more.rs` | 3 | one case ends at the limit of steps (60,000 lines printed), one is 501 for `isatty`, one prints more than 1 MiB |
| `pages/l05-char-tables.rs` | 3 | the limit of 100,000,000 steps |
| `pages/l08-maps-and-sets.rs` | 3 | the limit of 100,000,000 steps |
| `pages/l17-allocator-accounting.rs` | 19 | the size of the table of a `HashMap`, seen by the allocator of the page |
| `pages/l19-allocator-runtime.rs` | 19 | allocations of a panic and of a `HashMap`, seen by the allocator of the page |
| `pages/m08-names.rs` | 9 | the crate of a page is called `rusterpret_source` |
| `pages/m25-hash-order.rs` | 1 | the order of a `HashSet` with a fixed hasher |
| `pages/m26-panic-allocations.rs` | 19 | a panic makes more allocations than in the native program |
| `pages/m27-panic-loop.rs` | 11 | the limit of 100,000,000 steps, reached by 5,000 caught panics |
| `pages/r-big-string.rs` | 19 | the interface returns the first MiB of an answer and says so with `truncated` |
| `pages/r-run-tracked.rs` | 1 | `#[track_caller]` on `run` with a panic: the native place lies in the `main` the tool appends |
| `pages/w13-game-boards.rs` | 1 | the limit of 100,000,000 steps. The native program did not end within 60 seconds either |
| `pages/w24-bytecode-machine.rs` | 3 | the limit of 100,000,000 steps |
| `pages/w34-large-text.rs` | 5 | the limit of 100,000,000 steps |
| `found/04-std-source-path-in-panic.rs` | 19 | a panic inside the library names the file in the folder of the toolchain, the native program `/rustc/<commit>/` |
| `found/05-crate-name-in-type-names.rs` | 19 | the crate of a page is called `rusterpret_source` |
| `found/10-printed-cut-at-one-mebibyte.rs` | 19 | the interface returns the first MiB of what a page printed |
| `found2/01-std-source-path-two-forms.rs` | 16 | the path of the library in a panic message, as above |
| `found2/02-hash-table-layout.rs` | 19 | the table of a `HashMap` is laid out in the form the library has for Miri |
| `found2/04-caught-panics-exhaust-the-heap.rs` | 2 | the page prints more than 1 MiB, and the interface returns the first MiB |
| `found2/05-arguments-and-variables-are-empty.rs` | 19 | 501: the arguments and the environment of the process |
| `found2/06-backtrace-status.rs` | 1 | `Backtrace::force_capture()` has the status `Unsupported` |
| `found2/07-type-id-text.rs` | 1 | the number in the text of a `TypeId` of a library type |
| `found2/08-panic-allocation-count.rs` | 19 | a panic makes six allocations where the native program makes three |

A case that ends at the limit of steps is not a wrong answer: the page is stopped with status
500 and the name of the limit.
