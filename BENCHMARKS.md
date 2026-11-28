# Benchmarks

**English** · [Deutsch](docs/de/BENCHMARKS.md) · [Español](docs/es/BENCHMARKS.md) · [Français](docs/fr/BENCHMARKS.md) · [Türkçe](docs/tr/BENCHMARKS.md) · [العربية](docs/ar/BENCHMARKS.md)

Every measurement of Rusterpret is recorded here, version by version, with the method and the machine,
so that later versions can be compared against earlier ones. Newest version first.

All numbers come from real HTTP requests against the real server on the loopback interface. Nothing is
estimated.

## How to measure

```console
$ cargo test --release --test acceptance benchmark -- --ignored --nocapture
```

The benchmark is the ignored test `benchmark` in `tests/acceptance.rs`. It builds Rusterpret with the
release profile, starts it as a separate process on a free port and measures from the client side. One
client sends one request after another, each on a new connection, because Rusterpret closes the
connection after every answer.

Rules for comparable runs:

- release profile, and the regular test suite is not running at the same time
- note the load of the machine (`uptime`). A run on a busy machine is recorded as such
- run it several times and report the spread between runs, not one run alone
- times are wall-clock times of a whole request: connect, send, prepare if needed, interpret, receive
- the client lets the server close the connection first, as browsers and `curl` do
- within a run, report the minimum, the median, the 95th percentile and the maximum, never an average
  alone

## 0.0.2

Measured on 2026-11-28 on a second machine, a Linux tower. The numbers of 0.0.1 further down come
from a Mac and cannot be compared with these. So the published 0.0.1 was measured again on this
machine first, and every comparison below is between two builds on the same machine on the same
afternoon.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-43, `x86_64-unknown-linux-gnu` |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults |
| Limits | 10,000,000 steps and 1,000 nested calls per request |
| Load | quiet: load average 0.1 to 1.1, nothing else was running |

### The separate analysis process

The compiler front end moved from the server process into a long-lived analysis process (see
[`CHANGELOG.md`](CHANGELOG.md)). The question was what that costs for the first request after an edit.
Each build ran the benchmark three times, 0.0.2 on its final code. The table gives the lowest and the
highest value of the three runs, in milliseconds.

| Measurement | Samples per run | 0.0.1 median | 0.0.1 p95 | 0.0.2 median | 0.0.2 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 4.971 to 5.002 | 5.211 to 5.636 | 4.975 to 5.074 | 5.050 to 7.459 |
| First request of a fresh process (includes the first preparation) | 20 | 8.402 to 8.591 | 8.840 to 9.356 | 13.155 to 13.957 | 13.636 to 18.183 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.129 to 0.147 | 0.161 to 0.163 | 0.126 to 0.156 | 0.166 to 0.186 |
| Request after an edit, 7-line program | 300 | 6.100 to 6.312 | 7.223 to 7.629 | 4.682 to 4.879 | 5.970 to 6.266 |
| Request after an edit, 59-line program | 300 | 6.999 to 7.594 | 8.561 to 9.293 | 5.921 to 5.984 | 6.420 to 6.968 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 8.706 to 9.056 | 10.909 to 13.462 | 9.092 to 9.320 | 9.935 to 10.076 |
| Request `fib(27)`, interpreted | 30 | 75.558 to 76.202 | 77.351 to 77.890 | 77.974 to 81.010 | 81.983 to 82.229 |
| Request stopped by the step limit | 10 | 95.609 to 101.246 | 103.001 to 106.004 | 101.580 to 106.729 | 107.247 to 111.898 |

The programs are the same as for 0.0.1: `tests/programs/doubled.rs` (7 lines), `scope.rs` (59 lines)
and `fib.rs`.

What the numbers say:

- **The first request after an edit did not become slower.** Its median fell by 1.0 to 1.7 ms for the
  two programs that compile, and rose by 0.0 to 0.6 ms for the file with a type error. Sending the file to the other process and receiving the translated
  program costs less than what is saved: the analysis now runs on a thread that stays, while 0.0.1
  ran it on the new thread of each connection. That explanation fits the numbers and was not measured
  separately.
- **The very first request after the start became 4.6 to 5.6 ms slower.** The analysis process is
  started together with the server, and it is still loading the compiler library when a request
  arrives within the first milliseconds.
- **The slowest single requests are similar.** The slowest of 300 requests after an edit took 15 to
  38 ms in 0.0.2 and 11 to 28 ms in 0.0.1. An earlier series of three runs showed single requests of
  up to 147 ms, but a download and an unpacking ran on the machine at that time, so that series was
  discarded and measured again.
- **`fib(27)` is 2 to 7 percent slower.** The interpreter loop did not change apart from one more
  kind of value. The cause was not looked for, because the interpreter is replaced in the next
  version.

### Memory with the separate process

| Measurement | 0.0.1 | 0.0.2 |
| --- | ---: | ---: |
| Resident memory of the server before 2,000 further preparations | 134.1 to 141.4 MiB | 82.2 to 82.3 MiB |
| Resident memory of the server after 2,000 further preparations | 136.1 to 148.7 MiB | 82.2 to 82.3 MiB |
| Growth of the server per preparation | -1.71 to 3.75 KiB | 0.00 KiB |
| Release binary | 329,696 bytes | 403,256 bytes |

The server no longer grows with preparations, because the compiler's memory now belongs to the
analysis process. The memory of the analysis process itself is **not measured yet**: one reading
during a run showed 198 MiB resident for one analysis process. Whether it grows over many
preparations is open.

### Build and size on Linux

| Measurement | Result |
| --- | ---: |
| `cargo build --release` from a clean target directory | 1.95 s |
| Build of the program and the test program, debug, from a clean target directory | 4.32 s |
| Release binary `target/release/rusterpret` | 403,256 bytes |
| Toolchain `nightly-2026-11-14` with the components Rusterpret needs, on disk | 1.4 GB |
| `cargo test`, 29 tests | about 5.5 s |

## 0.0.1

Measured on 2026-11-28.

| Environment | Value |
| --- | --- |
| Machine | MacBook Pro `Mac17,6`, Apple M5 Max, 18 cores, 64 GB |
| System | macOS 27.0.1 (26A434) |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults |
| Limits | 10,000,000 steps and 1,000 nested calls per request |
| Load | **not quiet**: the machine was in interactive use (browser, load average 4 to 7.5) |

Because the machine was in use, these numbers are an honest record of that day and a cautious baseline.
A run on a quiet machine is still open.

### Requests, one run before pages and sites

| Measurement | Samples | Min ms | Median ms | p95 ms | Max ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 15.796 | 16.533 | 17.556 | 28.724 |
| First request of a fresh process (includes the first preparation) | 20 | 5.465 | 5.942 | 6.489 | 6.880 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.133 | 0.161 | 0.185 | 2.557 |
| Request after an edit, 7-line program | 300 | 2.178 | 2.477 | 2.966 | 8.784 |
| Request after an edit, 59-line program | 300 | 2.896 | 3.292 | 3.709 | 4.933 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 4.047 | 4.804 | 5.992 | 7.077 |
| Request `fib(27)`, interpreted | 30 | 19.676 | 20.067 | 21.108 | 21.276 |
| `fib(27)` in native Rust, same file, inside the test process | 30 | 0.262 | 0.269 | 0.321 | 0.325 |
| Request stopped by the step limit | 10 | 25.815 | 26.573 | 30.033 | 30.033 |

"Request after an edit" means: the file content changed, so this request reads the file, runs the
compiler front end (parsing, type checking, borrow checking), translates the MIR and then interprets.
The programs are `tests/programs/doubled.rs` (7 lines), `scope.rs` (59 lines) and `fib.rs`.

### Requests with pages and sites

After pages and sites were added, the interpreter knows text, tuples and references, and its values
became larger. The benchmark was run three times on the final code of 0.0.1, again on a machine in use
(load average 3.4 to 3.6). One run in full:

| Measurement | Samples | Min ms | Median ms | p95 ms | Max ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 17.806 | 18.663 | 19.298 | 260.485 |
| First request of a fresh process (includes the first preparation) | 20 | 6.285 | 6.600 | 6.679 | 6.788 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.132 | 0.150 | 0.182 | 2.953 |
| Request after an edit, 7-line program | 300 | 2.397 | 2.921 | 3.575 | 12.588 |
| Request after an edit, 59-line program | 300 | 3.306 | 3.713 | 4.268 | 6.752 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 4.571 | 5.190 | 5.815 | 6.338 |
| Request `fib(27)`, interpreted | 30 | 21.188 | 21.646 | 22.030 | 23.394 |
| `fib(27)` in native Rust, same file, inside the test process | 30 | 0.281 | 0.284 | 0.329 | 0.336 |
| Request stopped by the step limit | 10 | 27.896 | 28.239 | 32.016 | 32.016 |

The medians of the three runs:

| Measurement | Lowest median | Highest median |
| --- | ---: | ---: |
| Request on a reused version | 0.150 ms | 0.161 ms |
| Request after an edit, 7-line program | 2.921 ms | 3.295 ms |
| Request `fib(27)`, interpreted | 21.345 ms | 21.646 ms |
| Request stopped by the step limit | 28.060 ms | 28.239 ms |
| Slowdown against native Rust for `fib(27)` | 75x | 76x |
| Interpreter speed | 355 million steps per second | 360 million steps per second |
| Memory growth per preparation | 0.24 KiB | 1.58 KiB |

`fib(27)` still takes 7,627,449 steps. Interpreting it became about 7 percent slower than in the runs
before pages and sites, and the step limit is now reached after about 28 ms. The one start of 260 ms
is a single outlier of twenty. It was not reproduced and nothing is derived from it.

### Spread between runs before pages and sites

Eight runs were made that day. The medians of each run:

| Measurement | Lowest median | Highest median | Remark |
| --- | ---: | ---: | --- |
| Request on a reused version | 0.076 ms | 0.175 ms | seven runs between 0.159 and 0.175 ms, one run at 0.076 ms |
| Request after an edit, 7-line program | 2.079 ms | 3.732 ms | |
| Request `fib(27)`, interpreted | 18.635 ms | 21.634 ms | |
| `fib(27)` native | 0.261 ms | 0.289 ms | |
| Request stopped by the step limit | 24.502 ms | 27.890 ms | |
| Memory growth per preparation | 0.02 KiB | 1.43 KiB | resident memory 69 to 72 MiB in the four runs where it was noted |

The first three runs used the code before the last two changes of the day (root address, silent
close of unused connections). The measured request path is the same.

The one run with 0.076 ms for a reused request is unexplained. It is recorded, but nothing is derived
from it. The likeliest cause is the varying load of the machine, and that was not verified.

### Derived values

| Value | Result | Computed from |
| --- | ---: | --- |
| Requests per second, one client, reused version | 5,700 to 6,300 | 1 / median of a reused request, seven of eight runs |
| Cost of preparing the 7-line program after an edit | 2 to 3.6 ms | median after an edit minus median reused |
| Interpreter steps for `fib(27)` | 7,627,449 | header `X-Rusterpret-Steps` |
| Interpreter speed | 355 to 411 million steps per second | steps / (median `fib(27)` request minus median reused request) |
| Slowdown against native Rust for `fib(27)` | 65x to 75x | interpreted time / native median |
| Longest time a runaway request can occupy a thread | 25 to 28 ms | median of the step limit request |

### Memory

Resident memory is read with `ps -o rss=` before and after 2,000 further preparations of the 59-line
program inside the same server process. In the run shown above it went from 69.0 MiB to 71.8 MiB
(1.43 KiB per preparation, the highest value of the day). Over all eight runs the growth was between
0.02 and 1.43 KiB per preparation. The value moves between runs without a trend, so there is no sign of
a leak per preparation. Runs longer than 2,000 preparations are not measured yet.

### Build and size

| Measurement | Result |
| --- | ---: |
| `cargo build --release` from a clean target directory | 4.07 s |
| Build of the program and the test program, debug, from a clean target directory | 2.23 s |
| Release binary `target/release/rusterpret` | 243,776 bytes |
| `cargo build --release` from a clean target directory, with pages and sites | 1.64 s |
| Release binary with pages and sites | 332,640 bytes |
| Toolchain `nightly-2026-11-14` with all components on disk | 1.0 GB |
| `cargo test`, 20 tests | about 5 s |
| Source size | 1 program file, 1 test file, 0 dependencies from crates.io |

The two build times were measured before the last changes of the day and not repeated afterwards.

The binary is small because the compiler is not inside it. Rusterpret loads `librustc_driver` from the
installed toolchain at start. That is the likely reason for the 16 ms process start and the 70 MiB of
memory, but it was not measured separately.

`cargo test` takes 5 seconds because two tests wait for the 5 second timeout of a deliberately slow
or silent client. All tests run in parallel.

### Deep random run

`testctl.py` runs the comparison tests and the random request test with a fresh seed and 20,000 rounds
each (profiles `nightly` and `full`). On this machine that is about 80,000 requests in 4 to 7 seconds
against the debug build, all answered and all equal to native Rust.

### How to read these numbers

- **The edit loop is the point.** Saving a file and seeing the new answer costs 2 to 4 ms on this
  machine, including the complete compiler front end. A human cannot perceive that.
- **The native comparison flatters native Rust.** The native `fib` is compiled by LLVM with
  optimisations and, in the release profile, without overflow checks. Rusterpret checks every addition and
  subtraction for overflow, as a debug build does. The 65x to 75x is the honest price of interpreting
  today, not a like-for-like comparison.
- **The interpreter is not optimised yet.** It walks basic blocks and copies values. No measurement has
  driven an optimisation so far. These numbers are the baseline.
- **One program, one machine, one busy afternoon.** `fib(27)` is a call-heavy micro benchmark. It says
  little about other programs, and nothing about other machines.
- **Not measured yet:** a quiet machine, several clients at once, large source files, long-running
  servers, other platforms.

### A wrong conclusion, kept as a warning

After the third run, which showed 0.076 ms for a reused request instead of 0.159 ms, this file claimed
that the earlier numbers were too high because the test client had closed its sending side first. The
client had indeed been corrected between those runs. Five further runs with the corrected client showed
0.161 to 0.175 ms again, so the claim was wrong and was removed. What the old client really caused was
something else: it used up the client's ephemeral ports in long runs (see `CHANGELOG.md`).
