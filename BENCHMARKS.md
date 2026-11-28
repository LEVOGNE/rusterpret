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
- start a run only when the load of the machine is low, and record the load before and after it
- compare two versions only when both were measured after the same start of the machine, and measure
  the older version again
- time native code only after it has run for a while, because an idle processor lowers its clock

## 0.0.3

Measured on 2026-11-28 on the Linux machine described under 0.0.2, with the same toolchain. 0.0.3 has
a new interpreter core and interprets the standard library from its own MIR (see
[`CHANGELOG.md`](CHANGELOG.md)).

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`. The machine was restarted with this kernel at 17:40, after the measurements of 0.0.2 further down |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 757,680 bytes for the runs of the tables and 757,920 bytes as published (see "The published binary") |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | quiet: a script started each run only when the load average of the last minute was below 0.6. It was 0.52 to 0.55 at the start of the three runs and 0.99 to 1.12 at their end, which is the benchmark itself |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Every table gives the lowest and the highest value of three runs, in milliseconds unless a column
says otherwise. The three runs took place between 18:28 and 18:36. One change was made after them,
and the section "The published binary" measures it.

### The restart changed the machine

The machine was restarted at 17:40 with a new kernel. So 0.0.2 was measured again after the restart,
between 17:47 and 17:49. The same build that was measured before the restart had become slower in
everything the compiler does:

| Median of 0.0.2 | Before the restart, Linux 7.0.0-43 | After the restart, Linux 7.0.0-44 |
| --- | ---: | ---: |
| First request of a fresh process | 13.155 to 13.957 | 17.011 to 17.190 |
| Request after an edit, 7-line program | 4.682 to 4.879 | 5.848 to 6.068 |
| Request after an edit, 59-line program | 5.921 to 5.984 | 7.092 to 7.118 |
| Request after an edit, type error | 9.092 to 9.320 | 11.647 to 11.796 |
| Request on a reused version | 0.126 to 0.156 | 0.128 to 0.171 |
| Request `fib(27)`, interpreted | 77.974 to 81.010 | 80.462 to 80.860 |

A preparation takes 19 to 29 percent longer than before the restart. Requests that prepare nothing
did not change. The cause was not looked for. Everything below compares only measurements taken
after the restart. The section of 0.0.2 keeps its numbers as they were measured.

### Requests in 0.0.3

| Measurement | Samples per run | 0.0.2 median | 0.0.2 p95 | 0.0.3 median | 0.0.3 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 5.888 to 5.992 | 6.083 to 6.189 | 6.329 to 6.458 | 9.749 to 10.660 |
| First request of a fresh process (includes the first preparation) | 20 | 17.011 to 17.190 | 17.862 to 22.815 | 32.701 to 33.520 | 43.471 to 49.473 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.128 to 0.171 | 0.154 to 0.203 | 0.133 to 0.148 | 0.169 to 0.183 |
| Request after an edit, 7-line program | 300 | 5.848 to 6.068 | 6.867 to 8.188 | 18.119 to 18.336 | 18.952 to 19.774 |
| Request after an edit, 59-line program | 300 | 7.092 to 7.118 | 7.538 to 9.873 | 19.703 to 20.139 | 20.534 to 26.322 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 11.647 to 11.796 | 12.255 to 18.337 | 9.427 to 9.622 | 10.066 to 14.196 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | cannot run it | cannot run it | 55.143 to 55.420 | 59.912 to 61.209 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | cannot run it | cannot run it | 32.424 to 32.726 | 35.773 to 36.699 |
| Request `fib(27)`, interpreted | 30 | 80.462 to 80.860 | 82.078 to 82.330 | 34.144 to 34.922 | 35.464 to 46.583 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | not measured this way | not measured this way | 0.568 to 0.601 | 0.575 to 0.631 |
| Request stopped by the step limit (ten times as many steps in 0.0.3) | 10 | 102.567 to 107.540 | 112.162 to 114.116 | 523.460 to 525.655 | 534.268 to 566.413 |

The slowest single request after an edit took 27 to 34 ms for the two small programs, 44 to 52 ms
for the page with its module and 68 to 72 ms for the 196-line program.

What the numbers say:

- **Interpreting is 2.3 to 2.4 times as fast.** `fib(27)` needs 6,356,207 steps instead of 7,627,449
  and runs at 182.8 to 186.9 million steps per second instead of 94.5 to 94.9. The published binary
  is a little slower here, see "The published binary".
- **Against native Rust `fib(27)` is 57 to 61 times slower, not 29 to 30 times.** On the published
  binary it is 62 to 66 times. An earlier text of
  this section said 29 to 30. The benchmark had timed the native function thirty times directly
  after waiting for the server, when the processor had lowered its clock, and measured 1.1 ms. After
  300 ms of warming the same function takes 0.568 to 0.601 ms. The native time of 0.0.2 was taken in
  the same way and came out between 0.510 and 1.150 ms in its three runs. With the native time of
  this table, 0.0.2 is 134 to 142 times slower than native Rust, not 65 to 74 times. The 65x to 75x
  of 0.0.1 further down were measured in the same way on a Mac and cannot be checked again.
- **The first request after an edit is 3.0 to 3.1 times slower than in 0.0.2 and misses the first
  target of the roadmap,** a 95th percentile of at most 15 ms. For the 7-line page it is 19.0 to
  19.8 ms, for the page with a module 35.8 to 36.7 ms and for a program of 196 lines 59.9 to
  61.2 ms. One measurement inside the analysis process, taken before the restart, showed where the
  time goes: of 15 to 19 ms for the 7-line page, 10 to 12 ms were the translation of 109 functions,
  of which about a hundred belong to the standard library and are the same for every page. Keeping
  translated library functions between preparations is the next work on the interpreter.
- **A file with a type error is answered faster than a file that compiles,** because nothing is
  translated. It is also faster than in 0.0.2. The reason for that was not looked for.
- **A request for the prepared 7-line page takes as long as before.**
- **The first request after the start takes 16 ms longer,** for the same reason as the request
  after an edit.
- **One more kind of instruction cost 10 percent.** The first correction for an `Option` of a
  128-bit number added an instruction to the main loop of the interpreter. In three runs with it,
  `fib(27)` took 37.171 to 37.590 ms, 169.8 to 171.6 million steps per second. The correction was
  then built from instructions that already existed, and the three runs of the table followed.

### The published binary

After the runs of the table, the translation got three checks that refuse `f16` and `f128` (see the
changelog). They touch neither the interpreter nor the path of a prepared request, and the binary
grew from 757,680 to 757,920 bytes. The benchmark then ran three more times on that binary, between
19:15 and 19:23, with a load average of 0.52 to 0.54 at the start of the runs. The medians:

| Measurement | Runs of the table | Published binary |
| --- | ---: | ---: |
| Request on a reused version, 7-line program, `x=7` | 0.133 to 0.148 | 0.135 to 0.153 |
| Request after an edit, 7-line program | 18.119 to 18.336 | 18.047 to 18.243 |
| Request after an edit, 196-line program | 55.143 to 55.420 | 54.881 to 55.208 |
| Request after an edit of a module, page and module of 101 lines | 32.424 to 32.726 | 32.409 to 32.577 |
| Request `fib(27)`, interpreted | 34.144 to 34.922 | 35.294 to 35.854 |
| `fib(27)` in native Rust, after 300 ms of warming | 0.568 to 0.601 | 0.542 to 0.565 |
| Request for `examples/vorgaenge`, prepared | 0.281 to 0.300 | 0.281 to 0.306 |
| Request for `collections.rs`, prepared | 0.998 to 1.033 | 1.010 to 1.014 |

For six of the seven requests the two ranges overlap. The interpreted `fib(27)` is the exception: it
is 3 percent slower in the runs on the published binary, which is 178.0 to 180.9 million steps per
second, 62 to 66 times slower than the native function of the same runs and 2.2 to 2.3 times as fast
as 0.0.2. A direct comparison of
the two binaries, five alternating blocks of 40 requests each, gave 33.1 to 34.0 ms for the binary of
the table and 33.9 to 34.5 ms for the published one, a difference of 1 to 4 percent. The interpreter
is the same source code in both. Builds of the same loop differ by a few percent with the placement
of their machine code, and the other series of this evening show the same: 33.4 to 34.1 ms at 18:05
and 34.1 to 34.9 ms at 18:28.

### Ordinary pages in 0.0.3

`fib(27)` only calls and adds. This table measures the test programs of the project and the
acceptance example, each as a prepared page with `x=39` and as the same function compiled natively
into the test process. Each is timed 2,000 times per run after 300 ms of warming. The native times
are in microseconds.

| Program | Lines | Steps per request | Request median | Request p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 8 | 0.153 to 0.178 | 0.181 to 0.195 | 0.03 |
| `waiting.rs` | 49 | 4,456 | 0.206 to 0.236 | 0.222 to 0.303 | 0.33 to 0.35 |
| `examples/vorgaenge`, page and module | 101 | 9,354 | 0.281 to 0.300 | 0.353 to 0.486 | 0.50 to 0.54 |
| `abstractions.rs` | 196 | 24,777 | 0.347 to 0.362 | 0.439 to 0.586 | 1.30 to 1.34 |
| `shapes.rs` | 169 | 25,689 | 0.345 to 0.381 | 0.443 to 0.578 | 1.69 to 1.74 |
| `numbers.rs` | 72 | 34,769 | 0.424 to 0.431 | 0.484 to 0.501 | 1.88 to 1.91 |
| `system.rs` | 101 | 38,533 to 38,729 | 0.458 to 0.492 | 0.497 to 0.542 | 1.28 to 1.33 |
| `details.rs` | 212 | 81,428 | 0.789 to 0.790 | 0.921 to 0.938 | 4.22 to 4.62 |
| `collections.rs` | 127 | 128,270 | 0.998 to 1.033 | 1.109 to 1.140 | 5.33 to 5.36 |
| `math.rs` | 189 | 387,589 | 3.259 to 3.271 | 4.090 to 4.498 | 24.33 to 25.57 |
| `integers.rs` | 214 | 1,128,705 | 8.602 to 8.677 | 9.682 to 9.921 | 83.59 to 87.55 |

What the numbers say:

- **An ordinary page answers in 0.2 to 1.0 ms.** The two programs that exist to call every numeric
  operation, `math.rs` and `integers.rs`, take 3.3 and 8.6 to 8.7 ms.
- **About 0.15 ms of every request is not the program.** That is the smallest page, which executes
  8 steps: the connection, its thread and the HTTP exchange.
- **Interpreted code is about 100 to 250 times slower than native code here.** With the smallest
  page of the same run taken away, interpreting costs 0.18 to 0.86 ms for six of the programs,
  3.1 ms for `math.rs` and 8.4 to 8.5 ms for `integers.rs`. That is 97 to 160 times the native time
  for seven programs and 227 to 255 times for `system.rs`. For the two smallest programs,
  `waiting.rs` and the acceptance example, the difference of two requests is 0.03 to 0.15 ms and too
  small to measure well: it gives 80 to 294 times. The native functions are compiled with
  optimisations and without overflow checks, and the interpreter checks every calculation.
- **A step is not always the same work.** After the same subtraction the eight larger programs run
  at 114 to 152 million steps per second, `fib(27)` at 178 to 187 million. They copy text and larger
  values, which `fib(27)` never does.

### Requests keep their memory

The table of ordinary pages was first measured between 17:50 and 17:56, and it showed that the
memory of a request was reused only by pages that never allocate (see the changelog). The medians of
three runs before and after the correction:

| Program | Before | After |
| --- | ---: | ---: |
| `doubled.rs`, the smallest page | 0.127 to 0.156 | 0.153 to 0.178 |
| `waiting.rs` | 0.471 to 0.488 | 0.206 to 0.236 |
| `examples/vorgaenge`, page and module | 0.583 to 0.584 | 0.281 to 0.300 |
| `abstractions.rs` | 0.617 to 0.627 | 0.347 to 0.362 |
| `shapes.rs` | 0.612 to 0.620 | 0.345 to 0.381 |
| `numbers.rs` | 0.699 to 1.197 | 0.424 to 0.431 |
| `system.rs` | 0.728 to 0.735 | 0.458 to 0.492 |
| `collections.rs` | 1.274 to 1.275 | 0.998 to 1.033 |

Every page that uses the heap answers 0.23 to 0.30 ms sooner. The smallest page uses no heap and did
not change: its two ranges come from six runs of the same code path. `numbers.rs` had measured
0.699 ms in one run and 1.182 and 1.197 ms in the two others. That was not explained, and it is gone
with the correction.

### Memory, size and preparation in 0.0.3

| Measurement | 0.0.2 | 0.0.3 |
| --- | ---: | ---: |
| Resident memory of the server before 2,000 further preparations, after the restart | 27.7 to 27.8 MiB | 31.0 to 31.1 MiB |
| Resident memory of the server after them | 27.7 to 27.8 MiB | 28.9 to 29.0 MiB |
| The same before the restart | 82.2 to 82.3 MiB | 82.9 to 83.5 MiB |
| Release binary | 403,256 bytes | 757,920 bytes |
| `cargo build --release` from a clean target directory | 1.95 s | 3.41 s |
| Build of the program and the test program, debug, from a clean target directory | 4.32 s | 6.68 s |
| First start with an empty cache folder until the address is printed, which prepares the standard library | not needed | 14.4 to 14.6 s in four starts |
| Prepared standard library in the cache folder | none | 98 MB |
| `cargo test` with the standard library already prepared | 29 tests, about 5.5 s | 38 tests, about 26 s |

The resident memory of the server says little. The same build measured 83 MiB before the restart and
29 to 31 MiB after it. One reading of `/proc/<pid>/smaps_rollup` with the acceptance example
prepared shows why: of 29.0 MiB resident, 23.6 MiB are pages of the compiler library, which the
server shares with the analysis process and which the kernel maps as it sees fit, and 5.0 MiB are
the server's own. After 1,000 requests the reading was the same. The analysis process had 85.3 MiB
resident, 18.0 MiB of them its own. The server does not grow over 2,000 preparations. The memory of
the analysis processes over many preparations is measured with the next version. The two build times
of 0.0.2 were measured before the restart.

### Earlier runs of 0.0.3 on a machine in use

The first three runs of 0.0.3 took place before the restart, on the code before the corrections
above, while a second session worked on the machine (load average 1.3 to 3.2). They are kept as a
record. The columns of 0.0.2 are its measurements before the restart.

| Measurement | Samples per run | 0.0.2 median | 0.0.2 p95 | 0.0.3 median | 0.0.3 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 4.975 to 5.074 | 5.050 to 7.459 | 5.198 to 5.353 | 5.562 to 8.458 |
| First request of a fresh process (includes the first preparation) | 20 | 13.155 to 13.957 | 13.636 to 18.183 | 27.237 to 28.976 | 29.169 to 31.605 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.126 to 0.156 | 0.166 to 0.186 | 0.151 to 0.156 | 0.177 to 0.179 |
| Request after an edit, 7-line program | 300 | 4.682 to 4.879 | 5.970 to 6.266 | 15.897 to 16.516 | 17.431 to 23.098 |
| Request after an edit, 59-line program | 300 | 5.921 to 5.984 | 6.420 to 6.968 | 17.785 to 18.049 | 18.680 to 22.970 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 9.092 to 9.320 | 9.935 to 10.076 | 7.829 to 8.596 | 9.150 to 12.465 |
| Request `fib(27)`, interpreted | 30 | 77.974 to 81.010 | 81.983 to 82.229 | 33.920 to 34.428 | 35.037 to 45.898 |
| Request stopped by the step limit (ten times as many steps in 0.0.3) | 10 | 101.580 to 106.729 | 107.247 to 111.898 | 522.038 to 535.775 | 546.454 to 601.369 |

Three more runs, started at 17:29, took place while the second session loaded all 32 processors for
a measurement of its own (load average 3.5 to 5.8). They are discarded. Nine quiet runs after the
restart, taken while the benchmark was being extended, agree with the table further up: 18.0 to
18.4 ms in the median for the edit of the 7-line program and 33.2 to 34.2 ms for `fib(27)`.

In those first runs a request for a prepared page had measured 0.22 to 0.41 ms at first, because
every request asked the system for a new block of memory with a stack of 4 MiB. Blocks were then
kept and reused, which brought the 7-line page back to 0.151 to 0.156 ms, and only that kind of
page, as the section above shows.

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
