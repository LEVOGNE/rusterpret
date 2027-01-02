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
- before two versions are compared, bring the prepared standard libraries of both into the same
  state of the page cache, and say which state it is
- record how much processor time the other processes of the machine used during a run

Since 0.1.1 the script `measure.py` of the repository does this: it runs the benchmark in turn
against an older program, sets the state of the page cache before every run, counts what other
processes use, and makes the other measurements of a section. `CONTRIBUTING.md` describes its
phases.

## What a difference of up to 2.5 percent in the older sections is worth

Added on 2026-12-26, with 0.1.41. Up to 0.1.39 the release build of Rusterpret was cut into 16
units, and the cut depended on the folder of the build: the same source, built in two folders, ran
code that only interprets up to about 2.5 percent apart (0.1.40, "Publication" in the changelog).
The sections below were all measured with such builds, most of them as the build of a checkout
against a program installed from crates.io. So a difference of this size between two versions, in
a request whose time is the time of the interpreter, is not shown to be a difference of the
programs by any of them. The old numbers stay as they were measured; this paragraph says how to
read them.

All sections and the inventory were read for sentences that name a gain, a loss or a price
between two versions or two builds: 140 passages (`research/2026-12-26-0.1.41/retrospective.md`,
with each passage, its numbers and the difference in percent; the tables were read only where a
passage points to one, and the raw files not at all).

- **46 stand:** the difference is far above 2.5 percent or does not hang on the speed of the
  interpreter. Among them the 2.6 ms per preparation of 0.1.23, about 40 percent, with its cause in
  the code and gone after the correction; the early answer of 0.1.27, 7 to 8 percent, also with
  both programs built the same way and on the Mac; the 113 ms per preparation of the dependencies
  of 0.1.39.
- **57 are of the size a build gives.** 30 of them say so themselves ("follows the build", "no
  gain"). 27 stand without that or name a cause in the program, and are not shown: first of all
  `math.rs` in 0.1.6, where "the other half" of a difference was given to the code, 2.7 percent
  between two builds, beside 3.7 percent between two builds of the same source in the same table;
  the request after a change of a small page in 0.1.17, 1.1 to 1.9 percent, given to "the check of
  the page at every preparation"; and the 2.3 percent of 0.1.39, given to the new code of the
  preparation in the section of 0.1.39 below, in the inventory and in the mistakes of 0.1.40,
  where the correction stands beside the sentence. Without a cause and without a reservation stand
  fib(27) and the step limit of 0.1.35, 3.3 and 3.6 percent lower, eight rows of 0.1.24 that were
  "faster and were not looked into", and fib(27) of 0.1.30, 2.6 percent lower.
- **37 are open:** larger than a build explains and never explained. The largest between two
  installed versions is the step limit of 0.1.23, which fell from 517 to 524 ms to 489 to 498 ms
  and stayed there. The evening on which the installed 0.1.36 ran fib(27) in 36.6 to 37.7 ms where it had
  taken 31.5 to 31.7 ms in the morning is no matter of a build either: one binary, 15 percent.

Since 0.1.40 the build is one unit, and since 0.1.41 a release is measured with both programs as
installed.

## What the length of a text in the program is worth

Added on 2026-12-30, with the work on 0.1.47. A page that prints 1,000 lines with `println!` ran 2.7
and 2.8 percent slower with the state of the threads than with 0.1.46, both programs installed from
a packaged crate, in rounds in turn. A distance of the same kind, 1.1 to 4.4 percent over four runs,
showed on a page without any thread-local value, fib(24), and on a page that formats 1,000 lines and
prints nothing, with the same number of steps in both programs. So it did not belong to the cells of
the thread-local values.

The search for a cause changed one place of the new code per build, and no such build reached 0.1.46
on all three pages. Then builds were made that change no code that runs: the text of one message
that none of these pages ever prints was made longer or shorter, in the source of 0.1.46 and in the
state of the threads. All builds are `cargo install --locked --path` from one folder with one target
folder; 15 rounds in turn and 15 in reverse order, each round the median of 30 requests after 3 to
warm up; the pressure on the disk over 300 s was below 3 percent and the load 1.2
(`research/2026-12-29-0.1.46/threads/cells-time/arms/`, `neutral-1.txt` and
`neutral-2-reversed.txt`). The medians of the rounds, in milliseconds, forward and in reverse order:

| Build | `println!`, 1,000 lines | fib(24) | `format!`, 1,000 lines |
| --- | --- | --- | --- |
| 0.1.46 | 18.266 / 18.191 | 7.605 / 7.597 | 5.618 / 5.602 |
| 0.1.46, one text 16 characters longer | 18.588 / 18.642 | 7.690 / 7.826 | 5.666 / 5.699 |
| 0.1.46, the text 25 characters shorter | 18.378 / 18.192 | 7.623 / 7.652 | 5.963 / 5.724 |
| threads, `4715645b` | 18.636 / 18.754 | 7.739 / 7.689 | 5.965 / 5.789 |
| threads, one text 27 characters longer | 17.889 / 17.779 | 7.668 / 7.683 | 5.521 / 5.482 |
| threads, the text 79 characters longer | 18.967 / 18.748 | 8.027 / 7.959 | 6.115 / 6.059 |
| threads, the text 26 characters shorter | 17.801 / 17.884 | 7.631 / 7.642 | 5.313 / 5.318 |

Between the three builds of 0.1.46 the medians lie 1.8 and 2.5 percent apart for `println!`, 1.1 and
3.0 percent for fib(24) and 6.1 and 2.2 percent for `format!`. Between the four builds of the state
of the threads they lie 6.6 and 5.5 percent apart, 5.2 and 4.1 percent, and 15.1 and 13.9 percent.
The unchanged state of the threads against the unchanged 0.1.46 is 2.0 and 3.1 percent slower, 1.8
and 1.2 percent, and 6.2 and 3.3 percent, each inside the span of the builds of the threads; two of
the three changed builds of the threads are faster than 0.1.46 for `println!` and `format!`. Within
each of the two states the order of the builds is the same in both runs for fib(24) and `format!`;
for `println!` the two fastest and the two slowest builds of the threads change places. So this is
more than the noise of a run: the length of a text moves what follows it in the program, and the
time of a request moves with it. Why a place makes code faster or slower was not looked into.

What follows for reading the sections: a distance between two versions inside this span is not shown
to be one of the programs. It starts no search for a cause and is still named with its numbers. The
threshold of 4 percent against 0.1.40 as installed stays. By this the state of the threads counts as
without a shown loss.

One setting was tried for a build whose time does not move with such a text, without a change of the
product: link-time optimisation (`CARGO_PROFILE_RELEASE_LTO=fat`), on the state of the threads with
three lengths of the text (`lto-1.txt`). The spans became smaller, 2.0 percent for `println!`, 3.1
for fib(24) and 6.0 for `format!`, where the same three builds without it lay 5.5, 3.8 and 14.5
percent apart in that run, and the builds did not fall together; with and without it the build with
the longest text was the slowest on every page. `cargo install` took 28.1 to 28.8 s with it and 25.2
to 26.0 s without, and the program had 2,859,776 bytes against 2,871,520. The run in reverse order
showed the same order and ran while the check of the system held the disk, with 28 to 33 percent
over 60 s (`lto-2-reversed.txt`). The profile of the release is unchanged: one unit, as since
0.1.40.

## 0.1.49

0.1.49 changes what the server keeps in its cache folder, what it removes there at a start, and how
its analysis processes end. None of it is on the path of a request of a page that is prepared.
Measured on 2027-01-02 with the program installed from the packaged crate, 2,909,872 bytes (sha256
`b2540bbd5b8d6f3c`), against 0.1.48 as installed from crates.io, 2,894,168 bytes (sha256
`6df5fed7d1184598`). The program is 15,704 bytes larger.

**The machine was started anew in the middle of this measurement, with another kernel, and no number
of this section can be compared with a number of a section before it.** Until 05:32 on 2027-01-02
the machine ran the kernel 7.0.0-48-generic under the steady load of another user, as in the
sections of 0.1.47 and 0.1.48. At 05:32 it was started anew, not by this project, with the kernel
7.0.0-56-generic, and the steady load was gone: the load was 1.1 to 9.0 until 10:17, and another
agent's builds and then the load of the other user came back towards the end, which the sections
below name where it touches them. Everything this section says about 0.1.48 against 0.1.49 rests on
runs after that start, in which both programs ran in turn. The runs before it are given as rows of
their own, with their kernel and their load. A comparison counts by the control in the measurement
itself, as before: the same bytes run as two files, and the two lie at most 2 percent apart with
ranges that overlap; and a difference a document names is measured in two runs with folders made
anew.

### The installed programs in turn in 0.1.49

| | |
| --- | --- |
| Date | 2027-01-02, 05:39 to 05:47 and 05:47 to 05:54, after the start of the machine |
| Hardware | the Linux test machine, see "How to measure"; kernel 7.0.0-56-generic |
| Programs | 0.1.40 and 0.1.48 as installed from crates.io; a copy of the file of 0.1.48; 0.1.49 installed from its packaged crate outside the checkout; a copy of its file; each copied to a path of the same length |
| Load | `fib(27)`, 30 requests; 5 requests that the step limit ends; 300 requests of `/vorgaenge?status=offen` (`vorgaenge.rs` with `records.rs`); each program started anew in every round |
| Runs | two runs with folders made anew, each one round that does not count and 15 rounds in an order drawn anew in every round (seeds 20270105 and 20270106); the median of the medians of the rounds, for fib(27) with the lowest and the highest round |
| The machine | load 1.9 to 3.0 in the first run and 2.7 to 5.6 in the second, read at every round; pressure of the disk 2.4 to 8.2 and 1.9 to 6.2 percent over 300 s, falling after the start (`research/2027-01-01-0.1.49/measurement/`) |

Milliseconds, less is better:

| Program | fib(27), first run | second run | step limit, first run | second run | `vorgaenge.rs`, first run | second run |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.1.40 as installed | 32.249 (31.812 to 32.535) | 32.534 (31.905 to 32.818) | 491.442 | 494.434 | 0.447 | 0.446 |
| 0.1.48 as installed | 33.051 (32.477 to 33.879) | 33.598 (32.517 to 33.982) | 505.099 | 507.936 | 0.446 | 0.445 |
| 0.1.48, a copy of the same file | 33.266 (32.500 to 33.670) | 33.495 (32.899 to 34.707) | 504.046 | 507.939 | 0.445 | 0.446 |
| 0.1.49 from its packaged crate | 32.258 (31.657 to 33.551) | 32.304 (31.945 to 32.997) | 493.424 | 495.556 | 0.444 | 0.443 |
| 0.1.49, a copy of the same file | 32.053 (31.331 to 33.038) | 32.388 (31.910 to 32.968) | 494.487 | 494.473 | 0.446 | 0.445 |

- **The control holds in both runs.** The two files of 0.1.48 lie 0.65 and 0.31 percent apart for
  fib(27) and 0.21 and 0.00 percent for the step limit; the two files of 0.1.49 lie 0.64 and 0.26
  percent apart for fib(27) and 0.22 percent in both runs for the step limit. All ranges overlap.
- **fib(27):** 0.1.49 lies 2.40 and 3.85 percent below 0.1.48 as installed, and within 0.03 percent
  above and 0.71 percent below the fixed version 0.1.40. That is below the threshold of 4 percent,
  and it is not called a gain: `src` is unchanged on this path, no cause was looked for, and the
  section "What the length of a text in the program is worth" shows builds of one source that lie
  1.6 percent apart. The ranges of the rounds of the two versions overlap at their edges.
- **The request stopped by the step limit:** 2.31 and 2.44 percent below 0.1.48, 0.40 and 0.23
  percent above 0.1.40.
- **`vorgaenge.rs`:** 0.443 to 0.447 ms with every program, with the same 9957 steps.

**Three runs before the start of the machine, kernel 7.0.0-48-generic, under the foreign load.**
They are rows of their own and carry no statement of this section; the first ran into a load that
rose to 44.6 and was repeated as the third (seeds 20270102, 20270103 and 20270104; 04:15 to 04:24,
04:24 to 04:33 and 04:39 to 04:48). The median of the medians of the rounds for fib(27),
milliseconds, less is better:

| Run | Load | 0.1.40 | 0.1.48 | 0.1.48, copy | 0.1.49 | 0.1.49, copy | the copy of 0.1.48 against it, percent | 0.1.49 against 0.1.48, percent |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| first, under a load that rose | 21.1 to 44.6 | 35.643 | 39.281 | 40.463 | 36.016 | 36.513 | +3.01 | -8.31 |
| second | 15.6 to 20.9 | 35.402 | 36.078 | 36.400 | 35.290 | 35.690 | +0.89 | -2.18 |
| third | 15.7 to 27.0 | 34.984 | 36.240 | 35.642 | 35.679 | 35.708 | -1.65 | -1.55 |

### The request after an edit in turn in 0.1.49

| | |
| --- | --- |
| Date | 2027-01-02, 05:54 to 06:28 and 06:28 to 06:49, after the start of the machine |
| Programs | 0.1.48 as installed from crates.io, a copy of its file, 0.1.49 from its packaged crate, a copy of its file; each on a path of the same length |
| Load | as in the section of 0.1.47: 100 requests after an edit of `doubled.rs` (7 lines), of `scope.rs` (59 lines) and of `abstractions.rs` (196 lines); 100 after an edit of `records.rs` beside `vorgaenge.rs`; 20 after an edit of the page of the project of `research/2026-12-04-first-crate/`; a server started anew for each of the three in every round |
| Runs | two runs with folders made anew, each one round that does not count and 30 rounds in an order drawn anew in every round (seeds 20270102 and 20270103); the median of the medians of the rounds with the lowest and the highest round |
| The machine | load 2.7 to 7.7 in the first run and 2.1 to 7.2 in the second; **the disk was under pressure in both:** the daily check of the system (`aide`) ran after the start of the machine, and the pressure over 60 s was 13.3 to 63.3 percent in the first run and 9.8 to 35.0 percent in the second (6.2 to 42.5 and 18.9 to 37.6 percent over 300 s). `aide` was seen in the list of processes at 06:29. The first run took 34 minutes for its rounds and the second 21 (`research/2027-01-01-0.1.49/measurement/`) |

Milliseconds, less is better; first run:

| Request after an edit of | 0.1.48 | 0.1.48, copy | 0.1.49 | 0.1.49, copy |
| --- | ---: | ---: | ---: | ---: |
| 7 lines | 6.093 (5.651 to 6.433) | 6.088 (5.657 to 6.505) | 6.109 (5.610 to 6.344) | 6.099 (5.638 to 6.677) |
| 59 lines | 7.574 (7.112 to 7.771) | 7.566 (7.106 to 7.899) | 7.571 (7.112 to 7.843) | 7.561 (7.197 to 8.051) |
| 196 lines | 33.203 (32.369 to 36.029) | 33.106 (32.063 to 34.164) | 33.213 (32.587 to 34.699) | 33.128 (32.381 to 35.039) |
| a module, page and module of 101 lines | 21.920 (21.419 to 22.781) | 21.927 (21.576 to 22.635) | 21.925 (21.690 to 22.791) | 21.897 (21.527 to 22.927) |
| the page of a project with a crate | 6.960 (6.443 to 7.333) | 6.927 (6.446 to 7.253) | 7.013 (6.506 to 7.405) | 6.881 (6.446 to 7.313) |

Second run:

| Request after an edit of | 0.1.48 | 0.1.48, copy | 0.1.49 | 0.1.49, copy |
| --- | ---: | ---: | ---: | ---: |
| 7 lines | 5.759 (5.670 to 6.262) | 5.796 (5.650 to 6.429) | 5.781 (5.624 to 6.475) | 5.754 (5.706 to 6.279) |
| 59 lines | 7.273 (7.095 to 7.834) | 7.304 (7.112 to 7.916) | 7.264 (7.024 to 7.957) | 7.277 (7.007 to 8.172) |
| 196 lines | 33.816 (33.102 to 36.065) | 33.822 (33.023 to 37.056) | 33.843 (32.701 to 36.636) | 33.618 (33.096 to 35.108) |
| a module, page and module of 101 lines | 22.779 (22.280 to 23.341) | 22.883 (21.853 to 23.396) | 22.818 (22.267 to 23.654) | 22.740 (22.306 to 23.215) |
| the page of a project with a crate | 6.621 (6.282 to 7.022) | 6.669 (6.379 to 7.269) | 6.688 (6.455 to 7.219) | 6.608 (6.435 to 8.418) |

Distances of the medians in percent, first run and second run:

| Request after an edit of | 0.1.48, its copy against it | 0.1.49, its copy against it | 0.1.49 against 0.1.48 | 0.1.49 against the copy of 0.1.48 |
| --- | ---: | ---: | ---: | ---: |
| 7 lines | -0.08 and +0.64 | -0.16 and -0.47 | +0.26 and +0.38 | +0.34 and -0.26 |
| 59 lines | -0.11 and +0.43 | -0.13 and +0.18 | -0.04 and -0.12 | +0.07 and -0.55 |
| 196 lines | -0.29 and +0.02 | -0.26 and -0.66 | +0.03 and +0.08 | +0.32 and +0.06 |
| a module, page and module of 101 lines | +0.03 and +0.46 | -0.13 and -0.34 | +0.02 and +0.17 | -0.01 and -0.28 |
| the page of a project with a crate | -0.47 and +0.72 | -1.88 and -1.20 | +0.76 and +1.01 | +1.24 and +0.28 |

- **The control holds for all five, in both runs.** The two files of each version lie at most 1.88
  percent apart (the page with a crate, 0.1.49), and at most 0.72 percent for the other four; every
  range overlaps. In the section of 0.1.48 the same two runs, under the load of another user, did
  not hold.
- **No difference between 0.1.48 and 0.1.49 is shown.** 0.1.49 lies between 0.12 percent below and
  1.01 percent above 0.1.48, and between 0.55 percent below and 1.24 percent above the copy of
  0.1.48: inside the distance of a program to itself.
- **The pressure of the disk did not move the medians of the requests** as far as the control
  shows. It made the rounds of the first run longer, which start three servers each, and both runs
  are given with it.
- **One run before the start of the machine is incomplete:** the first of this form began at 04:48
  under the kernel 7.0.0-48-generic and was cut off by the start of the machine after 20 of its 30
  rounds, under a pressure of the disk of 25 to 40 percent over 60 s. It carries no number here.

### The request after an edit, programs and folders crossed, in 0.1.49

The crossed layout of the section of 0.1.48, unchanged: four programs and four seats, a seat being
a cache folder and the folders of the pages; eight Latin squares, so that in 32 rounds every program
ran 8 times in every seat; the order drawn with the seed 20270107, written down before; one square
that does not count; a server started anew for each page. To count as evidence: both pairs of the
same bytes at most 2 percent apart with ranges that overlap, for 7 lines, 196 lines and the module.
2027-01-02, 11:21 to 11:54, after the start of the machine. **This run lay under a foreign load
that had come back, and its condition does not hold:** the load of the other user returned at
11:18, the load was 5.0 to 21.3 in the run, and from about 11:40 the daily check of the system held
the disk again, with a pressure of 4.5 to 47.7 percent over 60 s
(`research/2027-01-01-0.1.49/measurement/crossed.txt`). It was not repeated: the two runs in turn
above hold their control, which the crossed layout was made for when they did not.

The median of 32 rounds with the lowest and the highest, milliseconds, less is better:

| Request after an edit of | 0.1.48 | 0.1.48, copy | 0.1.49 | 0.1.49, copy |
| --- | ---: | ---: | ---: | ---: |
| 7 lines | 6.268 (5.412 to 6.840) | 6.209 (5.813 to 7.281) | 6.245 (5.443 to 9.804) | 6.258 (5.360 to 7.240) |
| 59 lines | 7.764 (7.024 to 8.609) | 7.744 (6.962 to 8.842) | 7.744 (6.994 to 11.386) | 7.701 (6.947 to 8.903) |
| 196 lines | 33.685 (32.472 to 46.813) | 33.819 (31.305 to 38.968) | 34.360 (32.411 to 44.448) | 33.653 (29.520 to 42.437) |
| a module, page and module of 101 lines | 22.926 (21.781 to 27.502) | 22.538 (20.418 to 32.794) | 22.882 (21.845 to 30.910) | 22.557 (21.555 to 32.765) |
| the page of a project with a crate | 7.142 (6.382 to 8.244) | 7.183 (6.183 to 8.993) | 7.154 (6.156 to 8.189) | 7.152 (6.366 to 10.030) |

Distances of the medians in percent:

| Request after an edit of | 0.1.48, its copy against it | 0.1.49, its copy against it | 0.1.49 against 0.1.48 | 0.1.49, copy, against 0.1.48, copy | 0.1.49, copy, against 0.1.48 | 0.1.49 against 0.1.48, copy |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 7 lines | -0.94 | +0.21 | -0.37 | +0.79 | -0.16 | +0.58 |
| 59 lines | -0.26 | -0.56 | -0.26 | -0.56 | -0.81 | +0.00 |
| 196 lines | +0.40 | -2.06 | +2.00 | -0.49 | -0.09 | +1.60 |
| a module, page and module of 101 lines | -1.69 | -1.42 | -0.19 | +0.08 | -1.61 | +1.53 |
| the page of a project with a crate | +0.57 | -0.03 | +0.17 | -0.43 | +0.14 | -0.40 |

The median of the 32 rounds each seat saw, over all four programs:

| Request after an edit of | seat 0 | seat 1 | seat 2 | seat 3 | highest against lowest, percent |
| --- | ---: | ---: | ---: | ---: | ---: |
| 7 lines | 6.262 | 6.291 | 6.237 | 6.250 | 0.87 |
| 59 lines | 7.725 | 7.726 | 7.771 | 7.764 | 0.60 |
| 196 lines | 33.895 | 33.699 | 34.061 | 34.030 | 1.07 |
| a module, page and module of 101 lines | 22.699 | 22.609 | 22.889 | 22.717 | 1.24 |
| the page of a project with a crate | 7.170 | 7.142 | 7.056 | 7.217 | 2.28 |

- **The control does not hold for 196 lines:** the two files of 0.1.49 lie 2.06 percent apart,
  34.360 and 33.653 ms, where the two files of 0.1.48 lie 0.40 percent apart. For 7 lines the pairs
  lie 0.94 and 0.21 percent apart and for the module 1.69 and 1.42 percent. By the condition laid
  down, the run is a search run.
- **0.1.49 against 0.1.48:** between 1.61 percent below and 2.00 percent above, over all four
  pairings of a file of one version with a file of the other: inside the distance of 0.1.49 to
  itself in this run. It shows no difference and rules out none below about 2 percent.
- **The seats** differ by at most 1.24 percent for the three pages of the condition and by 2.28
  percent for the page with a crate.

### The full measurement of 0.1.49

Every phase of `measure.py` ran twice, each time in a checkout made anew for it with a cache folder
of its own, on `413cefbf`, whose `src` is that of the candidate: a control from 06:51 to 07:25 and
the measurement from 07:32 to 09:00, then a control from 09:02 to 09:35 and the measurement from
09:35 to 11:21 on 2027-01-02, all after the start of the machine. The programs are 0.1.48 as
installed from crates.io and 0.1.49 from its packaged crate, on paths of the same length; the
control is 0.1.48 against a copy of its file. Started through
`research/2026-12-30-0.1.47/measurement/measure047.py` with `--load 24`, as for 0.1.47 and 0.1.48;
no run had to wait for that load. The log names what other processes used in every run: 0.09 to
3.11 processors in the 30 runs of the first measurement and 0.62 to 4.72 in the 12 runs of its
control; 0.09 to 4.01 in the 12 runs of the second control. **The second measurement ended under a
foreign load:** its first 20 runs saw 0.09 to 3.02 processors used by others, and its last ten,
from 11:18 to 11:21, 4.76 to 19.25, at a load of up to 22.19. Those ten are the third run of the
interface and the three runs each of the playground, of the project with a crate and of the
instances; none of them is in the tables below, and where they enter a range further down, that
range is given for the first measurement alone.

With three runs the control holds for 10 of the 25 rows in the first measurement and for 12 in the
second with the libraries dropped from the page cache before each run, and for 19 and 18 with the
libraries written again. A row whose control does not hold is a search run, whatever it shows; on a
machine nearly without foreign load that is still more than half of the rows with the libraries
dropped, most of them the requests of 0.15 to 0.5 ms: the same bytes lie up to 18.6 percent
apart there (`waiting.rs` in the first measurement). The median of the medians of three runs in
turn with the lowest and the highest, milliseconds, less is better, libraries dropped; the first
measurement:

| Measurement | Samples | 0.1.48, median of three runs | 0.1.49, median of three runs | 0.1.49 against 0.1.48, percent | the same program twice, percent | counts as |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| process start until the port is open | 20 | 7.486 (7.064 to 7.548) | 7.138 (7.083 to 7.144) | -4.6 | -3.7 | search run |
| first request of a fresh process | 20 | 41.294 (34.593 to 41.975) | 34.913 (34.591 to 36.191) | -15.5 | -2.0 | evidence¹ |
| request on a reused version, 7 lines | 5,000 | 0.175 (0.167 to 0.190) | 0.190 (0.151 to 0.206) | +8.6 | -4.1 | search run |
| request after an edit, 7 lines | 300 | 6.514 (6.496 to 6.627) | 6.558 (6.345 to 6.569) | +0.7 | -0.3 | evidence |
| request after an edit, 59 lines | 300 | 8.224 (8.126 to 8.283) | 8.245 (8.072 to 8.270) | +0.3 | -0.1 | evidence |
| request after an edit, type error | 300 | 10.653 (10.652 to 10.747) | 10.580 (10.138 to 10.640) | -0.7, ranges apart | +0.7 | evidence |
| request fib(27) interpreted | 30 | 32.767 (32.539 to 33.026) | 31.471 (31.464 to 32.509) | -4.0, ranges apart | +2.1 | search run |
| fib(27) native Rust, in process | 300 | 0.548 (0.533 to 0.562) | 0.561 (0.550 to 0.565) | +2.4 | +0.0 | evidence |
| request stopped by the step limit | 10 | 500.750 (498.888 to 502.737) | 490.051 (487.653 to 494.233) | -2.1, ranges apart | -0.6 | evidence |
| request after an edit, 196 lines | 300 | 36.627 (36.046 to 37.035) | 36.317 (35.871 to 36.594) | -0.8 | +0.2 | evidence |
| request after an edit of a module, 101 lines | 300 | 25.338 (25.137 to 26.095) | 25.312 (24.576 to 25.317) | -0.1 | +0.7 | evidence |
| form that stores a case (`sync_all`) | 300 | 144.784 (133.569 to 155.947) | 155.921 (144.837 to 157.120) | +7.7 | -8.4 | search run |
| form for a case that is stored already | 300 | 0.440 (0.438 to 0.448) | 0.429 (0.418 to 0.436) | -2.5, ranges apart | -2.2 | search run |
| list read from the store | 300 | 0.416 (0.396 to 0.428) | 0.394 (0.393 to 0.394) | -5.3, ranges apart | -9.1 | search run |
| `doubled.rs` | 2,000 | 0.166 (0.163 to 0.184) | 0.166 (0.159 to 0.185) | +0.0 | +14.0 | search run |
| `numbers.rs` | 2,000 | 0.461 (0.457 to 0.500) | 0.451 (0.450 to 0.495) | -2.2 | -6.7 | search run |
| `shapes.rs` | 2,000 | 0.378 (0.370 to 0.379) | 0.372 (0.370 to 0.410) | -1.6 | -8.6 | search run |
| `collections.rs` | 2,000 | 1.031 (1.019 to 1.036) | 1.021 (1.018 to 1.093) | -1.0 | -5.5 | search run |
| `abstractions.rs` | 2,000 | 0.387 (0.374 to 0.389) | 0.383 (0.378 to 0.390) | -1.0 | -3.8 | search run |
| `system.rs` | 2,000 | 0.483 (0.480 to 0.486) | 0.487 (0.484 to 0.493) | +0.8 | -8.1, ranges apart | search run |
| `waiting.rs` | 2,000 | 0.250 (0.221 to 0.259) | 0.225 (0.224 to 0.233) | -10.0 | -18.6 | search run |
| `details.rs` | 2,000 | 0.826 (0.802 to 0.844) | 0.800 (0.798 to 0.815) | -3.1 | +2.8 | search run |
| `math.rs` | 2,000 | 3.264 (3.168 to 3.366) | 3.128 (3.110 to 3.159) | -4.2, ranges apart | +0.6 | evidence |
| `integers.rs` | 2,000 | 8.425 (8.307 to 8.471) | 8.443 (8.292 to 8.462) | +0.2 | +0.7 | evidence |
| `vorgaenge.rs` with `records.rs` | 2,000 | 0.328 (0.320 to 0.343) | 0.337 (0.331 to 0.338) | +2.7 | -5.6 | search run |

¹ The control holds, but the distance does not come from the version: the first request of a fresh
process has two levels in these tables, about 34.6 to 36.2 ms and about 40.3 to 42.0 ms. Here two
of the three runs of 0.1.48 lay on the higher one; in the second measurement two of the three runs
of 0.1.49 did.

The second measurement:

| Measurement | Samples | 0.1.48, median of three runs | 0.1.49, median of three runs | 0.1.49 against 0.1.48, percent | the same program twice, percent | counts as |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| process start until the port is open | 20 | 7.114 (7.060 to 7.168) | 7.403 (7.054 to 7.698) | +4.1 | -1.7 | evidence² |
| first request of a fresh process | 20 | 35.223 (34.318 to 35.957) | 40.324 (35.489 to 40.542) | +14.5 | +2.5 | search run |
| request on a reused version, 7 lines | 5,000 | 0.194 (0.153 to 0.206) | 0.190 (0.189 to 0.210) | -2.1 | -15.5 | search run |
| request after an edit, 7 lines | 300 | 6.556 (6.482 to 6.571) | 6.463 (6.461 to 6.601) | -1.4 | -2.2 | search run |
| request after an edit, 59 lines | 300 | 8.264 (8.222 to 8.268) | 8.252 (8.233 to 8.290) | -0.1 | -0.1 | evidence |
| request after an edit, type error | 300 | 10.654 (10.643 to 10.803) | 10.623 (10.369 to 10.718) | -0.3 | -0.1 | evidence |
| request fib(27) interpreted | 30 | 32.810 (32.621 to 33.240) | 31.577 (31.152 to 31.767) | -3.8, ranges apart | -2.6 | search run |
| fib(27) native Rust, in process | 300 | 0.559 (0.544 to 0.575) | 0.553 (0.537 to 0.575) | -1.1 | +2.1 | search run |
| request stopped by the step limit | 10 | 507.737 (495.259 to 510.564) | 488.353 (488.145 to 488.655) | -3.8, ranges apart | -1.4 | evidence |
| request after an edit, 196 lines | 300 | 36.503 (36.115 to 36.812) | 36.499 (36.224 to 36.788) | -0.0 | +1.1 | evidence |
| request after an edit of a module, 101 lines | 300 | 25.211 (25.194 to 25.275) | 25.223 (25.202 to 25.388) | +0.0 | +1.6 | evidence |
| form that stores a case (`sync_all`) | 300 | 166.850 (133.955 to 167.046) | 167.250 (155.888 to 168.582) | +0.2 | -0.0 | evidence |
| form for a case that is stored already | 300 | 0.423 (0.421 to 0.424) | 0.431 (0.431 to 0.452) | +1.9, ranges apart | +3.6 | search run |
| list read from the store | 300 | 0.393 (0.391 to 0.436) | 0.388 (0.381 to 0.427) | -1.3 | +5.6 | search run |
| `doubled.rs` | 2,000 | 0.171 (0.170 to 0.172) | 0.191 (0.188 to 0.194) | +11.7, ranges apart | +3.6 | search run |
| `numbers.rs` | 2,000 | 0.451 (0.446 to 0.500) | 0.454 (0.446 to 0.465) | +0.7 | +0.9, ranges apart | search run |
| `shapes.rs` | 2,000 | 0.377 (0.371 to 0.416) | 0.364 (0.364 to 0.372) | -3.4 | -2.9 | search run |
| `collections.rs` | 2,000 | 1.077 (1.027 to 1.089) | 1.022 (1.016 to 1.097) | -5.1 | +0.6 | evidence |
| `abstractions.rs` | 2,000 | 0.381 (0.378 to 0.383) | 0.382 (0.381 to 0.387) | +0.3 | -1.3 | evidence |
| `system.rs` | 2,000 | 0.487 (0.482 to 0.529) | 0.484 (0.479 to 0.492) | -0.6 | -0.2 | evidence |
| `waiting.rs` | 2,000 | 0.257 (0.229 to 0.264) | 0.228 (0.226 to 0.254) | -11.3 | -5.2 | search run |
| `details.rs` | 2,000 | 0.809 (0.801 to 0.824) | 0.824 (0.794 to 0.849) | +1.9 | -0.4 | evidence |
| `math.rs` | 2,000 | 3.267 (3.240 to 3.271) | 3.224 (3.214 to 3.339) | -1.3 | -2.3 | search run |
| `integers.rs` | 2,000 | 8.479 (8.248 to 8.546) | 8.778 (8.588 to 8.993) | +3.5, ranges apart | -0.5 | evidence |
| `vorgaenge.rs` with `records.rs` | 2,000 | 0.379 (0.360 to 0.379) | 0.352 (0.348 to 0.353) | -7.1, ranges apart | +8.7 | search run |

² The control holds, but the row shows no direction: the same row reads -4.6 percent in the first
measurement, where its control does not hold, and +0.1 and -1.3 percent with the libraries written.

- **fib(27) lies below 0.1.48 in all four tables,** 1.4 to 4.0 percent, with ranges apart, as in
  the rounds above; the control of this form holds for it in the two tables with the libraries
  written (0.4 and 0.5 percent between the same bytes) and not in the two with the libraries
  dropped (2.1 and 2.6 percent). The request stopped by the step limit lies 1.6 to 3.8 percent
  below, and its control holds in all four tables (0.6 to 2.0 percent). Neither is called a gain:
  `src` is unchanged on this path, and no cause was looked for.
- **The first request of a fresh process has two levels and shows no direction.** With the
  libraries dropped a run lies at about 35 ms or at about 41 ms, and the rows read -15.5 and +14.5
  percent because the higher level fell to 0.1.48 in the first measurement and to 0.1.49 in the
  second: they say nothing about the versions. With the libraries written they read +1.0 percent
  with ranges apart, 33.099 beside 32.770 ms, where the control lay 1.8 percent apart, and +0.6
  percent, 34.238 beside 34.039 ms, where the control does not hold. The 2.1 to 2.6 percent that
  the section of 0.1.48 found against 0.1.47 are neither confirmed nor refuted by this. M20 in
  `CONTRIBUTING.md` stays open, and the two levels, whose cause is not known, are its new part.
- **The requests after an edit show no difference:** for 7 lines +0.7, -0.5, -1.4 and +0.8 percent
  over the four tables, for 196 lines -0.8, -0.7, -0.0 and -0.1 percent, for the module -0.1, +0.7,
  +0.0 and -0.7 percent. The stall of the disk and the two levels that the section of 0.1.48
  describes for these rows did not appear.
- **The process start until the port is open:** -4.6 and +4.1 percent with the libraries dropped,
  +0.1 and -1.3 percent with them written, 7.009 to 7.486 ms in every median. No direction.
- **With the libraries written again before each run** the tables are `table-a-written.txt` and
  `table-b-written.txt` beside the raw output.

The phases that measure one program have no second arm and so no control. The first measurement
ran nearly without foreign load and the end of the second under it, as said above:

- **`endurance`, six runs:** a preparation of 196 lines takes 35.7 to 36.4 ms in median with one
  client and 36.0 to 38.4 ms with four clients on four pages, and 99.3 to 103.6 ms while every
  processor is busy. After 5,001 preparations of one client the analysis process holds 52.4 to
  63.6 MiB of anonymous memory.
- **24 pages, each asked once and edited twice, with the interface:** the server holds 43.5 MiB of
  anonymous memory at the end with both programs in both measurements, the analysis process 106.2
  and 113.3 MiB with 0.1.49 and 107.0 and 105.9 MiB with 0.1.48.
- **The long run, four clients on four pages:** 100,000 preparations with 0.1.49 and 20,000 with
  0.1.48, as the phase does. After 20,000 preparations the server and its four analysis processes
  hold 227.5 and 238.0 MiB of anonymous memory with 0.1.49 beside 222.9 and 220.2 MiB with 0.1.48
  in the same two measurements: 2 and 8 percent more, with the two values of 0.1.49 lying 10.5 MiB
  apart and those of 0.1.48 2.7 MiB; the highest value of 0.1.48 in the first measurement was
  239.1 MiB, at 12,000 preparations. Two runs of each version neither show a difference nor rule
  one out. After 100,000 preparations 0.1.49 holds 246.2 and 252.3 MiB, with the highest value at
  the end in the first measurement and 253.7 MiB at 96,000 in the second. 0.1.48 was not run that
  far here; its section gives 235.0 and 248.8 MiB, measured under another kernel and under the
  foreign load, and the two cannot be set beside each other. Open as M21 in `CONTRIBUTING.md`.
- **The interface, three runs of the first measurement:** the first request after a change of the
  page of 8 lines takes 6.072 to 7.050 ms in median over the four ways, with one run of the
  interface over HTTP at 12.468 ms; of the page of 196 lines 33.446 to 35.639 ms, with one run over
  MCP on standard input at 46.201 ms. In the second measurement, whose third run lay under the
  foreign load, the ranges are 5.865 to 41.959 ms and 34.241 to 44.562 ms.
- **The playground, three runs of 15 sessions in the first measurement:** a save until the preview
  shows it takes 21.49 to 21.69 ms in median; both processes of a session hold 133.6 to 133.7 MiB
  after its first preview, where the section of 0.1.48 gives 133.4 to 133.6 MiB. Measured with the
  release build of the checkout, as the phase does. Under the foreign load of the second
  measurement: 20.60 to 22.92 ms.
- **A project with a crate, three runs in the first measurement:** the first start prepares the
  dependencies in 375 to 516 ms, later starts take 132.84 to 136.73 ms; the request after a change
  of the page takes 6.68 to 7.24 ms in median, after a change of `Cargo.toml` 133.08 to 137.00 ms.
  With one package of other overflow checks the first preparation takes 696 to 707 ms, later starts
  250.64 to 258.41 ms and the request after a change of `Cargo.toml` 249.06 to 252.19 ms. Under the
  foreign load of the second measurement the same rows read 599 to 933 ms, 150.76 to 395.29 ms,
  8.49 to 9.17 ms and 167.63 to 176.59 ms, and they say nothing about the version. **Not measured
  apart:** what the new check of the folder of a project and the removal of the runs of ended
  servers cost at the first preparation of a server; they lie inside these rows, which have no
  second arm.

### The start of 0.1.49

The phase `pause`, 15 starts per pause before the first request, medians in milliseconds, less is
better, without a control of its own; in the two controls the two files of 0.1.48 gave 34.4 and 31.9
ms and 33.2 and 34.5 ms without a pause and 21.2 to 23.4 ms with one:

| Pause before the first request, s | 0.1.48, first measurement | 0.1.49, first measurement | 0.1.48, second measurement | 0.1.49, second measurement |
| ---: | ---: | ---: | ---: | ---: |
| 0.0 | 35.0 | 37.3 | 34.5 | 34.4 |
| 0.2 | 23.1 | 23.1 | 22.9 | 23.1 |
| 0.5 | 23.1 | 23.2 | 23.3 | 22.8 |
| 1.0 | 23.2 | 23.1 | 23.1 | 23.0 |

Without a pause 0.1.49 reads 37.3 beside 35.0 ms in the first measurement and 34.4 beside 34.5 ms in
the second, and the two files of 0.1.48 lay 2.5 ms apart in the first control. No difference between
the versions is shown.

## 0.1.48

0.1.48 lets a page wait for a time on Linux (`thread::sleep`, `park_timeout`,
`Condvar::wait_timeout`, `recv_timeout`), answers `available_parallelism`, and writes the line of
`cache prune` before it removes a folder. None of it is on the path of a request that does not wait.
Measured on 2026-12-31 with the program installed from the packaged crate, 2,894,088 bytes (sha256
`e5591899024984dd`, the same bytes from the checkout and from `cargo install --path`), against
0.1.47 as installed from crates.io, 2,872,176 bytes (sha256 `4c8659e5772fe3b7`).

**The machine was not quiet, as for 0.1.47, and no number of this section can be compared with a
number of a section before 0.1.47.** Another user of the machine ran a steady load of about 16 on 32
logical processors through the whole day; the load was 17.6 to 25.7 during the rounds in turn of the
afternoon and the pressure of the disk 4.4 to 16.4 percent over 300 s, higher than on the day
before; the crossed run of the evening had a load of 16.1 to 17.8 and nearly no pressure of the
disk, and the full measurement between them is described with its own numbers. A comparison counts
by the control in the measurement itself, as in the section of 0.1.47: the same bytes run as two
files, and the two lie at most 2 percent apart with ranges that overlap. And by the rule this
version is the first to follow (`CONTRIBUTING.md`, "Profiles"): one control is one draw, so a
difference a document names is measured in two runs with folders made anew.

### The installed programs in turn in 0.1.48

| | |
| --- | --- |
| Date | 2026-12-31, 14:52 to 15:00 and 15:00 to 15:08 |
| Hardware | the Linux test machine, see "How to measure" |
| Programs | 0.1.40 and 0.1.47 as installed from crates.io; a copy of the file of 0.1.47; 0.1.48 installed from its packaged crate outside the checkout; a copy of its file; each copied to a path of the same length |
| Load | `fib(27)`, 30 requests; 5 requests that the step limit ends; 300 requests of `/vorgaenge?status=offen` (`vorgaenge.rs` with `records.rs`); each program started anew in every round |
| Runs | two runs with folders made anew, each one round that does not count and 15 rounds in an order drawn anew in every round (seeds 20261231 and 20270101, written down before); the median of the medians of the rounds, for fib(27) with the lowest and the highest round |
| The machine | foreign steady load: 17.9 to 22.1 in the first run, 17.9 to 22.6 in the second; pressure of the disk 10.3 to 16.4 and 9.0 to 10.7 percent over 300 s (`research/2026-12-30-0.1.48/measurement/`) |

Milliseconds, less is better:

| Program | fib(27), first run | second run | step limit, first run | second run | `vorgaenge.rs`, first run | second run |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.1.40 as installed | 32.972 (32.700 to 36.607) | 32.858 (32.684 to 48.942) | 510.640 | 508.179 | 0.477 | 0.475 |
| 0.1.47 as installed | 33.967 (33.445 to 42.267) | 33.960 (33.302 to 47.552) | 522.509 | 522.178 | 0.477 | 0.477 |
| 0.1.47, a copy of the same file | 33.799 (33.467 to 47.634) | 33.829 (33.399 to 50.761) | 520.960 | 521.617 | 0.478 | 0.482 |
| 0.1.48 from its packaged crate | 32.957 (32.650 to 44.840) | 32.871 (32.622 to 48.757) | 509.118 | 513.030 | 0.475 | 0.475 |
| 0.1.48, a copy of the same file | 32.977 (32.616 to 46.204) | 32.927 (32.591 to 34.420) | 510.972 | 509.588 | 0.477 | 0.475 |

- **The control holds in both runs.** The two files of 0.1.47 lie 0.5 and 0.4 percent apart for
  fib(27) and 0.3 and 0.1 percent for the step limit; the two files of 0.1.48 lie 0.06 and 0.17
  percent apart for fib(27) and 0.4 and 0.7 percent for the step limit. All ranges overlap.
- **fib(27):** 0.1.48 lies 3.0 and 3.2 percent below 0.1.47 as installed, in both runs, and within
  0.05 percent of the fixed version 0.1.40 (0.05 below and 0.04 above). That is below the threshold
  of 4 percent, and it is not called a gain: nothing in 0.1.48 changes this path, and the section
  "What the length of a text in the program is worth" shows builds of one source that lie 1.6
  percent apart.
- **The request stopped by the step limit:** 2.6 and 1.7 percent below 0.1.47, 0.3 percent below
  and 1.0 percent above 0.1.40.
- **0.1.47 as installed from crates.io lies 3.0 and 3.4 percent above 0.1.40 for fib(27) here.** The
  section of 0.1.47 measured the program from its packaged crate, 2,872,096 bytes, and found it 0.2
  and 1.2 percent above 0.1.40; the program crates.io delivers has 2,872,176 bytes, and this is its
  first measurement in rounds. Still below 4 percent, and named because it is larger than what the
  section of 0.1.47 says.
- **`vorgaenge.rs`:** 0.475 to 0.482 ms with every program, with the same 9957 steps.
- Single rounds lie high in both runs, up to 50.761 ms for fib(27) and 801.156 ms at the step
  limit. The medians of the rounds are not moved by them.

### The request after an edit in turn in 0.1.48

| | |
| --- | --- |
| Date | 2026-12-31, 15:09 to 15:32 and 15:33 to 16:11 |
| Programs | 0.1.47 as installed from crates.io, a copy of its file, 0.1.48 from its packaged crate, a copy of its file; each on a path of the same length |
| Load | as in the section of 0.1.47: 100 requests after an edit of `doubled.rs` (7 lines), of `scope.rs` (59 lines) and of `abstractions.rs` (196 lines); 100 after an edit of `records.rs` beside `vorgaenge.rs`; 20 after an edit of the page of the project of `research/2026-12-04-first-crate/`; a server started anew for each of the three in every round; one folder of the page for all programs, the cache folders with names of the same length |
| Runs | two runs with folders made anew, each one round that does not count and 30 rounds in an order drawn anew in every round (seeds 20261231 and 20270101); the median of the medians of the rounds with the lowest and the highest round |
| The machine | foreign steady load 17.6 to 25.7 in the first run and 18.1 to 22.3 in the second; pressure of the disk 4.4 to 9.0 and 5.3 to 10.1 percent over 300 s (`research/2026-12-30-0.1.48/measurement/`) |

Milliseconds, less is better; first run:

| Request after an edit of | 0.1.47 | 0.1.47, copy | 0.1.48 | 0.1.48, copy |
| --- | ---: | ---: | ---: | ---: |
| 7 lines | 6.238 (5.525 to 8.105) | 6.837 (5.706 to 8.378) | 6.626 (5.347 to 8.509) | 6.467 (5.703 to 7.918) |
| 59 lines | 7.718 (6.685 to 10.099) | 8.105 (7.147 to 10.802) | 7.893 (6.907 to 10.800) | 7.912 (6.937 to 10.122) |
| 196 lines | 34.393 (28.585 to 44.378) | 36.573 (30.346 to 48.359) | 35.478 (29.028 to 46.297) | 35.898 (29.569 to 45.470) |
| a module, page and module of 101 lines | 23.852 (19.516 to 29.084) | 24.750 (21.150 to 30.453) | 24.598 (20.929 to 60.544) | 24.973 (20.631 to 30.468) |
| the page of a project with a crate | 7.140 (6.271 to 9.705) | 7.271 (6.553 to 9.547) | 7.221 (6.302 to 9.170) | 7.206 (6.407 to 9.501) |

Second run:

| Request after an edit of | 0.1.47 | 0.1.47, copy | 0.1.48 | 0.1.48, copy |
| --- | ---: | ---: | ---: | ---: |
| 7 lines | 5.999 (5.549 to 6.422) | 6.016 (5.726 to 6.616) | 5.975 (5.647 to 7.086) | 6.014 (5.773 to 7.619) |
| 59 lines | 7.325 (6.922 to 8.263) | 7.460 (7.117 to 8.863) | 7.489 (6.962 to 9.351) | 7.413 (7.013 to 9.528) |
| 196 lines | 30.109 (28.351 to 38.982) | 32.194 (29.164 to 41.898) | 32.446 (28.884 to 43.643) | 32.048 (28.927 to 34.122) |
| a module, page and module of 101 lines | 20.234 (19.420 to 28.833) | 21.309 (19.621 to 27.953) | 20.996 (19.801 to 28.452) | 21.658 (19.744 to 22.615) |
| the page of a project with a crate | 6.701 (6.395 to 8.771) | 6.860 (6.445 to 7.529) | 6.860 (6.345 to 7.888) | 6.852 (6.619 to 7.476) |

Distances of the medians in percent, first run and second run:

| Request after an edit of | 0.1.47, its copy against it | 0.1.48, its copy against it | 0.1.48 against 0.1.47 | 0.1.48 against the copy of 0.1.47 |
| --- | ---: | ---: | ---: | ---: |
| 7 lines | +9.60 and +0.28 | -2.40 and +0.65 | +6.22 and -0.40 | -3.09 and -0.68 |
| 59 lines | +5.01 and +1.84 | +0.24 and -1.01 | +2.27 and +2.24 | -2.62 and +0.39 |
| 196 lines | +6.34 and +6.92 | +1.18 and -1.23 | +3.15 and +7.76 | -2.99 and +0.78 |
| a module, page and module of 101 lines | +3.76 and +5.31 | +1.52 and +3.15 | +3.13 and +3.77 | -0.61 and -1.47 |
| the page of a project with a crate | +1.83 and +2.37 | -0.21 and -0.12 | +1.13 and +2.37 | -0.69 and +0.00 |

- **The control does not hold, in either run.** The two files of 0.1.47 lie up to 9.60 percent apart
  in the first run and up to 6.92 percent in the second, and for 196 lines in both. By the rule both
  runs are search runs.
- **No difference between 0.1.47 and 0.1.48 is shown.** 0.1.48 lies between 0.40 percent below and
  7.76 percent above 0.1.47, and between 3.09 percent below and 0.78 percent above the copy of
  0.1.47: inside the distance of 0.1.47 to itself. Neither a gain nor a loss is claimed.
- **What these two runs do not rule out:** a difference up to the size of the control, about 10
  percent for the small pages and about 7 percent for 196 lines.
- **One arm lies low through a whole run, twice the same one.** 0.1.47 as installed lies below its
  own copy for every page in both runs. That is what M19 in `CONTRIBUTING.md` describes: an arm can
  carry several percent through a run that is neither its bytes nor its paths.

### The request after an edit, programs and folders crossed, in 0.1.48

Because the two runs above did not hold, one more attempt was laid down before it ran, with its
reading and what would count: an arm is a program and its folders, so the two were crossed. Four
programs and four seats, a seat being a cache folder and the folders of the pages; eight Latin
squares, so that in 32 rounds every program ran 8 times in every seat; the order of the rounds, the
order inside a round and the squares drawn with the seed 20270102, written down before; one square
that does not count, in which every program prepared its library in every seat; a server started
anew for each page as before. To count as evidence: both pairs of the same bytes at most 2 percent
apart with ranges that overlap, for 7 lines, 196 lines and the module. 2026-12-31, 22:00 to 22:22,
foreign steady load 16.1 to 17.8, nearly no pressure of the disk (at most 0.1 percent over 60 s),
which the two runs above did not have (`research/2026-12-30-0.1.48/measurement/crossed.txt`).

The median of 32 rounds with the lowest and the highest, milliseconds, less is better:

| Request after an edit of | 0.1.47 | 0.1.47, copy | 0.1.48 | 0.1.48, copy |
| --- | ---: | ---: | ---: | ---: |
| 7 lines | 5.793 (5.329 to 8.281) | 5.758 (5.427 to 7.336) | 5.814 (5.521 to 7.923) | 5.840 (5.568 to 7.867) |
| 59 lines | 7.114 (6.704 to 9.817) | 7.099 (6.770 to 8.770) | 7.156 (6.765 to 9.520) | 7.193 (6.810 to 9.634) |
| 196 lines | 30.271 (28.689 to 43.315) | 30.319 (28.663 to 40.974) | 30.319 (28.832 to 43.849) | 30.474 (28.943 to 44.068) |
| a module, page and module of 101 lines | 21.097 (19.508 to 28.513) | 21.012 (19.696 to 28.693) | 21.144 (19.797 to 29.862) | 21.123 (19.738 to 29.335) |
| the page of a project with a crate | 6.543 (6.192 to 8.091) | 6.518 (6.323 to 8.618) | 6.542 (6.353 to 8.000) | 6.546 (6.374 to 8.683) |

Distances of the medians in percent:

| Request after an edit of | 0.1.47, its copy against it | 0.1.48, its copy against it | 0.1.48 against 0.1.47 | 0.1.48, copy, against 0.1.47, copy |
| --- | ---: | ---: | ---: | ---: |
| 7 lines | -0.60 | +0.45 | +0.36 | +1.42 |
| 59 lines | -0.21 | +0.52 | +0.59 | +1.32 |
| 196 lines | +0.16 | +0.51 | +0.16 | +0.51 |
| a module, page and module of 101 lines | -0.40 | -0.10 | +0.22 | +0.53 |
| the page of a project with a crate | -0.38 | +0.06 | -0.02 | +0.43 |

The median of the 32 rounds each seat saw, over all four programs:

| Request after an edit of | seat 0 | seat 1 | seat 2 | seat 3 | highest against lowest, percent |
| --- | ---: | ---: | ---: | ---: | ---: |
| 7 lines | 5.800 | 5.810 | 5.800 | 5.784 | 0.45 |
| 59 lines | 7.127 | 7.143 | 7.106 | 7.119 | 0.52 |
| 196 lines | 30.500 | 30.214 | 30.128 | 30.438 | 1.23 |
| a module, page and module of 101 lines | 21.196 | 21.033 | 21.017 | 21.175 | 0.85 |
| the page of a project with a crate | 6.544 | 6.555 | 6.528 | 6.520 | 0.54 |

- **The control holds for all five.** Both pairs of the same bytes lie at most 0.60 percent apart,
  and every range overlaps.
- **0.1.48 against 0.1.47:** between 0.02 percent below and 1.42 percent above, over all four
  pairings of a file of one version with a file of the other. For the request after an edit no
  difference is shown; the highest pairing stays below the 2 percent laid down as the condition.
- **No seat lies apart:** the four seats differ by at most 1.23 percent (196 lines). In this run
  the effect of M19 did not appear, neither with a program nor with a folder; it ran without
  pressure on the disk, so it does not say what carried the 6 to 10 percent of an arm in the two
  runs above.

### The full measurement of 0.1.48

Every phase of `measure.py` ran twice, each time in a checkout made anew for it with a cache folder
of its own, on `eb81b35c`: a control from 17:05 to 17:39 and the measurement from 17:43 to 19:16,
then a control from 19:33 to 20:10 and the measurement from 20:10 to 22:00 on 2026-12-31. The
programs are 0.1.47 as installed from crates.io and 0.1.48 from its packaged crate, on paths of the
same length; the control is 0.1.47 against a copy of its file. Started through
`research/2026-12-30-0.1.47/measurement/measure047.py` with `--load 24`, as for 0.1.47. The log
names what other processes used in every run: 13.2 to 15.1 processors in the 30 runs of the first
measurement and 13.2 to 16.2 in those of the second, 14.5 to 15.2 and 14.1 to 15.3 in the 12 runs of
each control.

A first control at 16:14 ended after 11 minutes without one table: a guard added to the helpers of
the tests in this version had broken the two tests the measurement starts (see "Mistakes" in the
changelog). They were repaired in `eb81b35c`, in three lines of two tests; `src` is that of
`a3d7b138`, and the measured program is the one of the packaged crate.

With three runs the control holds for 10 of the 25 rows in the first measurement and for 13 in the
second with the libraries dropped from the page cache before each run, and for 13 and 11 with the
libraries written again. A row whose control does not hold is a search run, whatever it shows. The
median of the medians of three runs in turn with the lowest and the highest, milliseconds, less is
better, libraries dropped; the first measurement:

| Measurement | Samples | 0.1.47, median of three runs | 0.1.48, median of three runs | 0.1.48 against 0.1.47, percent | the same program twice, percent | counts as |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| process start until the port is open | 20 | 7.368 (7.139 to 8.829) | 8.605 (7.253 to 8.649) | +16.8 | +0.4 | evidence¹ |
| first request of a fresh process | 20 | 34.675 (33.704 to 35.495) | 35.410 (34.716 to 35.776) | +2.1 | +0.8 | evidence |
| request on a reused version, 7 lines | 5,000 | 0.165 (0.160 to 0.171) | 0.168 (0.167 to 0.175) | +1.8 | +7.0 | search run |
| request after an edit, 7 lines | 300 | 6.351 (6.157 to 6.357) | 6.417 (6.295 to 6.743) | +1.0 | -1.6 | evidence |
| request after an edit, 59 lines | 300 | 7.988 (7.492 to 8.171) | 8.213 (8.042 to 8.642) | +2.8 | -0.7 | evidence |
| request after an edit, type error | 300 | 10.283 (10.085 to 10.805) | 10.293 (10.257 to 11.130) | +0.1 | -0.7 | evidence |
| request fib(27) interpreted | 30 | 34.406 (34.311 to 35.773) | 33.149 (32.995 to 33.297) | -3.7, ranges apart | +3.4, ranges apart | search run |
| fib(27) native Rust, in process | 300 | 0.652 (0.605 to 0.665) | 0.609 (0.606 to 0.658) | -6.6 | -7.5 | search run |
| request stopped by the step limit | 10 | 533.482 (518.783 to 548.783) | 536.811 (511.464 to 561.557) | +0.6 | +1.1, ranges apart | search run |
| request after an edit, 196 lines | 300 | 37.054 (31.819 to 37.065) | 39.376 (36.508 to 39.474) | +6.3 | +0.7 | evidence² |
| request after an edit of a module, 101 lines | 300 | 25.570 (22.428 to 25.644) | 26.299 (25.401 to 26.413) | +2.9 | -6.8 | search run |
| form that stores a case (`sync_all`) | 300 | 155.896 (144.906 to 166.846) | 167.013 (155.849 to 167.110) | +7.1 | +27.1 | search run |
| form for a case that is stored already | 300 | 0.423 (0.419 to 0.459) | 0.418 (0.409 to 0.439) | -1.2 | +10.0 | search run |
| list read from the store | 300 | 0.402 (0.399 to 0.435) | 0.414 (0.382 to 0.418) | +3.0 | +2.8 | search run |
| `doubled.rs` | 2,000 | 0.169 (0.169 to 0.174) | 0.163 (0.153 to 0.186) | -3.6 | -10.6 | search run |
| `numbers.rs` | 2,000 | 0.464 (0.457 to 0.476) | 0.445 (0.440 to 0.466) | -4.1 | -3.0 | search run |
| `shapes.rs` | 2,000 | 0.376 (0.372 to 0.411) | 0.362 (0.361 to 0.370) | -3.7, ranges apart | -0.5 | evidence |
| `collections.rs` | 2,000 | 1.071 (1.071 to 1.077) | 1.046 (1.042 to 1.067) | -2.3, ranges apart | -1.7 | evidence |
| `abstractions.rs` | 2,000 | 0.390 (0.380 to 0.394) | 0.368 (0.364 to 0.406) | -5.6 | -2.2 | search run |
| `system.rs` | 2,000 | 0.502 (0.490 to 0.511) | 0.475 (0.468 to 0.516) | -5.4 | -2.5 | search run |
| `waiting.rs` | 2,000 | 0.222 (0.219 to 0.229) | 0.215 (0.211 to 0.252) | -3.2 | +4.9 | search run |
| `details.rs` | 2,000 | 0.835 (0.830 to 0.838) | 0.823 (0.811 to 0.841) | -1.4 | +2.6 | search run |
| `math.rs` | 2,000 | 3.287 (3.254 to 3.301) | 3.241 (3.170 to 3.287) | -1.4 | -1.0 | evidence |
| `integers.rs` | 2,000 | 8.883 (8.705 to 9.552) | 8.786 (8.764 to 8.854) | -1.1 | -1.4, ranges apart | search run |
| `vorgaenge.rs` with `records.rs` | 2,000 | 0.343 (0.342 to 0.345) | 0.347 (0.336 to 0.347) | +1.2 | +0.9 | evidence |

¹ The control holds, but the distance does not come from the version: the start has two
levels with both programs and in the control of the other table, and the row reads -9.7 percent
with the libraries written. What the levels are is not known.

² The control holds, but the distance does not come from the version: with the libraries written
the same row reads -16.5 percent. These are the two levels of M19, whose cause is not known.

The second measurement:

| Measurement | Samples | 0.1.47, median of three runs | 0.1.48, median of three runs | 0.1.48 against 0.1.47, percent | the same program twice, percent | counts as |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| process start until the port is open | 20 | 7.127 (7.121 to 7.248) | 7.338 (7.208 to 8.972) | +3.0 | +2.4 | search run |
| first request of a fresh process | 20 | 34.273 (34.234 to 34.425) | 35.177 (34.582 to 37.028) | +2.6, ranges apart | +1.4 | evidence |
| request on a reused version, 7 lines | 5,000 | 0.153 (0.146 to 0.159) | 0.168 (0.165 to 0.170) | +9.8, ranges apart | -10.2 | search run |
| request after an edit, 7 lines | 300 | 42.363 (6.181 to 44.652) | 7.192 (6.446 to 7.917) | -83.0 | +0.4 | evidence³ |
| request after an edit, 59 lines | 300 | 23.040 (7.973 to 45.960) | 9.010 (8.154 to 9.982) | -60.9 | +0.2 | evidence³ |
| request after an edit, type error | 300 | 39.769 (9.969 to 47.383) | 12.697 (10.988 to 13.064) | -68.1 | +0.1 | evidence³ |
| request fib(27) interpreted | 30 | 33.568 (33.343 to 34.997) | 32.934 (32.744 to 46.048) | -1.9 | +5.0 | search run |
| fib(27) native Rust, in process | 300 | 0.653 (0.614 to 0.660) | 0.662 (0.606 to 0.719) | +1.4 | +7.5 | search run |
| request stopped by the step limit | 10 | 539.596 (522.599 to 540.614) | 536.848 (515.232 to 621.084) | -0.5 | +3.1 | search run |
| request after an edit, 196 lines | 300 | 38.371 (37.531 to 40.760) | 37.490 (36.032 to 37.645) | -2.3 | -0.6 | evidence |
| request after an edit of a module, 101 lines | 300 | 31.064 (25.739 to 33.798) | 27.075 (26.003 to 47.545) | -12.8 | +0.1 | evidence |
| form that stores a case (`sync_all`) | 300 | 178.389 (157.413 to 255.492) | 225.941 (155.729 to 245.551) | +26.7 | +15.2, ranges apart | search run |
| form for a case that is stored already | 300 | 0.415 (0.408 to 0.423) | 0.420 (0.408 to 0.462) | +1.2 | -1.7 | evidence |
| list read from the store | 300 | 0.390 (0.384 to 0.394) | 0.384 (0.378 to 0.462) | -1.5 | -7.3 | search run |
| `doubled.rs` | 2,000 | 0.152 (0.150 to 0.165) | 0.152 (0.147 to 0.155) | +0.0 | -5.4 | search run |
| `numbers.rs` | 2,000 | 0.452 (0.447 to 0.466) | 0.450 (0.442 to 0.455) | -0.4 | +1.8 | evidence |
| `shapes.rs` | 2,000 | 0.363 (0.362 to 0.383) | 0.366 (0.356 to 0.368) | +0.8 | +1.9, ranges apart | search run |
| `collections.rs` | 2,000 | 1.066 (1.060 to 1.082) | 1.033 (1.020 to 1.047) | -3.1, ranges apart | +2.5 | search run |
| `abstractions.rs` | 2,000 | 0.379 (0.372 to 0.393) | 0.371 (0.363 to 0.376) | -2.1 | +1.9 | evidence |
| `system.rs` | 2,000 | 0.494 (0.491 to 0.508) | 0.473 (0.466 to 0.491) | -4.3 | +3.1 | search run |
| `waiting.rs` | 2,000 | 0.222 (0.212 to 0.230) | 0.212 (0.207 to 0.222) | -4.5 | +6.5, ranges apart | search run |
| `details.rs` | 2,000 | 0.820 (0.819 to 0.862) | 0.807 (0.794 to 0.850) | -1.6 | +1.4 | evidence |
| `math.rs` | 2,000 | 3.327 (3.273 to 3.377) | 3.225 (3.187 to 3.284) | -3.1 | -1.2 | evidence |
| `integers.rs` | 2,000 | 8.883 (8.871 to 8.988) | 8.768 (8.719 to 8.836) | -1.3, ranges apart | +0.0 | evidence |
| `vorgaenge.rs` with `records.rs` | 2,000 | 0.345 (0.345 to 0.375) | 0.339 (0.326 to 0.341) | -1.7, ranges apart | +0.0 | evidence |

³ The control holds, but the distance does not come from the version: in two of the three runs of
0.1.47 the requests after an edit waited for the disk (42.363 and 44.652 ms beside 6.181 ms for 7
lines), and the runs of 0.1.48 minutes later did not. Why the disk stalled then is not known.

- **The first request of a fresh process is slower by 2.1 to 2.6 percent.** 35.410 beside 34.675 ms
  and 35.177 beside 34.273 ms with the libraries dropped, the second with ranges apart, and 34.594
  beside 33.708 ms with the libraries written in the second measurement; the control lay 0.8, 1.4
  and 0.9 percent apart. In the fourth table (first measurement, libraries written) it is 34.351
  beside 34.279 ms, 0.2 percent, where the control does not hold. Below the threshold of 4 percent,
  and three times in the same direction. No cause was looked for (M20 in `CONTRIBUTING.md`).
- **fib(27) lies below 0.1.47 in all four tables,** 1.9 to 3.7 percent, as in the rounds above; the
  control of this form holds for it in two of the four (1.6 and 0.1 percent) and not in the other
  two (3.4 and 5.0 percent between the same bytes).
- **The process start until the port is open has two levels,** about 7.1 to 7.4 ms and about 8.2 to
  8.8 ms, with both programs and in the control (10.9 percent between the same bytes in the first
  measurement with the libraries written). The rows read +16.8 and +3.0 percent with the libraries
  dropped and -9.7 and +12.7 percent with them written: no direction. The phase `pause` below does
  not show a difference either.
- **The request after an edit of 7 lines in the second measurement is a stall of the disk, not a
  gain.** With 0.1.47 two of the three runs gave 42.363 and 44.652 ms where the third gave 6.181 ms,
  and the type error 39.769 and 47.383 beside 9.969 ms; with 0.1.48, run minutes later, 6.446 to
  7.917 ms. The rows read -83.0, -60.9 and -68.1 percent and say nothing about the versions.
- **The request after an edit of 196 lines** reads +6.3 and -2.3 percent with the libraries dropped
  and -16.5 and -5.3 percent with them written: the two levels of M19, in both directions.
- **`integers.rs`,** which 0.1.47 had found 2.7 percent slower than 0.1.46, lies 1.1 and 1.3 percent
  below 0.1.47 here, the second with ranges apart.
- **With the libraries written again before each run** the tables are `table-a-written.txt` and
  `table-b-written.txt` beside the raw output.

The phases that measure one program have no second arm and so no control. Both measurements
together, under the load named above:

- **`endurance`, six runs:** a preparation of 196 lines takes 31.4 to 36.5 ms in median with one
  client and 37.1 to 43.4 ms with four clients on four pages, and 96.9 to 105.6 ms while every
  processor is busy. After 5,001 preparations of one client the analysis process holds 47.4
  to 67.1 MiB of anonymous memory, where 0.1.47 held 47.5 to 65.9 MiB.
- **24 pages, each asked once and edited twice, with the interface:** the server holds 43.5 MiB of
  anonymous memory at the end with both programs in both measurements, the analysis process 105.8
  and 105.1 MiB with 0.1.48 and 106.8 and 105.5 MiB with 0.1.47.
- **The long run, four clients on four pages:** 100,000 preparations with 0.1.48 and 20,000 with
  0.1.47. After 100,000 the server and its four analysis processes hold 235.0 and 248.8 MiB of
  anonymous memory, with the highest value 241.9 MiB at 88,000 and 251.7 MiB at 96,000
  preparations; 0.1.47 held 239.8 MiB at the end and 244.9 MiB at most on 2026-12-30. After 20,000
  it is 221.4 and 224.0 MiB with 0.1.48 beside 245.3 and 206.4 MiB with 0.1.47.
- **The interface, six runs:** the first request after a change of the page of 8 lines takes 5.659
  to 7.087 ms in median over the four ways, of the page of 196 lines 29.025 to 34.697 ms.
- **The playground, six runs of 15 sessions:** a save until the preview shows it takes 18.36 to
  19.23 ms in median; both processes of a session hold 133.4 to 133.6 MiB after its first preview,
  as with 0.1.47. Measured with the release build of the checkout of `eb81b35c`, whose `src` is that
  of the candidate, as the phase does.
- **A project with a crate, six runs:** the first start prepares the dependencies in 413 to 663 ms,
  later starts take 135.88 to 159.51 ms; the request after a change of the page takes 7.02 to 7.08
  ms in median, after a change of `Cargo.toml` 133.91 to 135.63 ms. With one package of other
  overflow checks the first preparation takes 713 to 1,268 ms, later starts 247.90 to 250.66 ms and
  the request after a change of `Cargo.toml` 246.09 to 248.42 ms.

### The start of 0.1.48

The phase `pause`, 15 starts per pause before the first request, medians in milliseconds, less is
better, without a control of its own; in the two controls the two files of 0.1.47 gave 34.6 and 34.7
ms and 33.3 and 34.2 ms without a pause and 22.9 to 24.8 ms with one:

| Pause before the first request, s | 0.1.47, first measurement | 0.1.48, first measurement | 0.1.47, second measurement | 0.1.48, second measurement |
| ---: | ---: | ---: | ---: | ---: |
| 0.0 | 33.7 | 33.6 | 43.9 | 43.9 |
| 0.2 | 22.7 | 23.9 | 29.2 | 27.3 |
| 0.5 | 23.2 | 23.3 | 28.4 | 28.1 |
| 1.0 | 23.7 | 23.3 | 28.6 | 28.5 |

The second measurement lies on a higher level for both programs. No difference between the versions
is shown.

### One removal by `cache prune`, counted

One run, and it is given with all its limits: `cache prune --all` of the debug build on a cache
folder with four folders of 0.1.47, under `strace -c`, which slows every call of the system, with
the folders warm in the memory of the system, under a foreign load of 16 and a pressure of the disk
of 4.5 percent over 60 s before and 7.1 percent after. It removed 488,461 entries of 1,160 MB in
253.7 s: 148.6 s went into adding up the folders and 105.1 s into removing them, about 4,600 entries
per second (`research/2026-12-30-0.1.48/c27/counted-removal.txt`). The line `removing <folder>` that
0.1.48 prints before a folder is added up is there because of the first number: without it the
command said nothing for 148.6 s. Not measured: a removal of folders the disk has not read lately,
with its entries counted; one such removal took at least 3,824 s once (C27 in `CONTRIBUTING.md`).

## 0.1.47

0.1.47 runs the threads of a page on Linux and starts the analysis process with two arenas of the
allocator. Neither is on the path of a request without threads; the second is on the path of every
preparation. Measured on 2026-12-30 and 2026-12-31 with the program installed from the packaged
crate, 2,872,096 bytes, the same bytes from the packages of `a24533e9`, `63235edd` and `d8d96761`
(sha256 `8e15968845bb440e`), as rounds in turn of installed programs, as rounds in turn of the
request after an edit, with the variable of the arenas set and left empty, and with every phase of
`measure.py`.

**The machine was not quiet, and no number of this section can be compared with a number of an older
section.** During the whole measurement another user of the machine ran 14 processes of one core
each: a steady foreign load of about 16 on 32 logical processors. The rule of the older sections, a
load below 0.9, could not be met in a day of waiting. So what decides here whether a comparison
counts is a control in the measurement itself: the same program runs twice, as two files with the
same bytes, in turn with the others, and a measurement counts as evidence when the two lie at most 2
percent apart in the median and their ranges overlap. Where the control does not hold, the row is
called a search run and nothing is concluded from it. Only the distance to 0.1.46 measured in the
same run counts; the absolute times lie about 5 percent above those of 2026-12-29. The load and the
pressure on the disk were written down every 10 s
(`research/2026-12-30-0.1.47/measurement/load.log`).

### The installed programs in turn in 0.1.47

| | |
| --- | --- |
| Date | 2026-12-30, 21:42 to 22:08 |
| Hardware | the Linux test machine, see "How to measure" |
| Programs | 0.1.40 and 0.1.46 as installed from crates.io; a copy of the file of 0.1.46; 0.1.47 installed from its packaged crate outside the checkout; and three builds each of 0.1.46 and of 0.1.47 that differ only in the length of one text (see "What the length of a text in the program is worth"), the unchanged one of 0.1.47 with the bytes of the packaged one |
| Load | `fib(27)`, 30 requests; 5 requests that the step limit ends; 300 requests of `/vorgaenge?status=offen` (`vorgaenge.rs` with `records.rs`); each program started anew in every round |
| Runs | 15 rounds in turn, twice, the second time in reverse order; the median of the medians of the rounds, for fib(27) with the lowest and the highest round |
| The machine | foreign steady load: 16.1 to 21.5 in the first run, 15.9 to 16.3 in the reversed one; pressure of the disk 4.0 to 5.1 percent over 300 s (`research/2026-12-30-0.1.47/measurement/`) |

| Program | fib(27), first run, ms | reversed, ms | step limit, first run, ms | reversed, ms | `vorgaenge.rs`, first run, ms | reversed, ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.1.40 as installed | 32.825 (32.456 to 33.647) | 32.651 (32.461 to 32.930) | 506.159 | 504.351 | 0.450 | 0.461 |
| 0.1.46 as installed | 33.274 (32.929 to 37.881) | 33.149 (32.865 to 33.640) | 513.670 | 510.594 | 0.455 | 0.457 |
| 0.1.46, a copy of the same file | 33.199 (32.955 to 35.259) | 33.071 (32.848 to 33.418) | 512.501 | 510.877 | 0.456 | 0.458 |
| 0.1.47 from its packaged crate | 32.894 (32.663 to 40.491) | 33.032 (32.662 to 33.299) | 509.778 | 509.670 | 0.458 | 0.451 |
| 0.1.46 built, text unchanged | 32.784 (32.538 to 33.841) | 32.819 (32.568 to 33.421) | 506.340 | 507.230 | 0.451 | 0.459 |
| 0.1.46 built, text longer | 33.099 (32.780 to 38.345) | 33.035 (32.850 to 33.628) | 510.587 | 510.309 | 0.447 | 0.457 |
| 0.1.46 built, text shorter | 32.698 (32.447 to 38.756) | 32.574 (32.301 to 32.957) | 504.659 | 502.528 | 0.457 | 0.459 |
| 0.1.47 built, text unchanged | 33.036 (32.730 to 40.125) | 32.889 (32.622 to 33.696) | 509.902 | 510.038 | 0.448 | 0.458 |
| 0.1.47 built, text longer | 32.945 (32.624 to 45.679) | 32.787 (32.423 to 33.338) | 510.322 | 505.641 | 0.455 | 0.459 |
| 0.1.47 built, text shorter | 33.119 (32.596 to 42.052) | 32.906 (32.684 to 33.447) | 513.738 | 509.676 | 0.452 | 0.458 |

- **The control holds.** The two files of 0.1.46 lie 0.2 percent apart for fib(27) in both runs
  (33.274 and 33.199 ms, 33.149 and 33.071 ms) and 0.2 and 0.1 percent for the step limit; the two
  files of 0.1.47 lie 0.4 percent apart for fib(27) (32.894 and 33.036 ms, 33.032 and 32.889 ms) and
  0.02 and 0.07 percent for the step limit. All ranges overlap.
- **fib(27):** 0.1.47 lies 1.1 and 0.4 percent below 0.1.46 as installed, and 0.2 and 1.2 percent
  above the fixed version 0.1.40.
- **The request stopped by the step limit:** 0.8 and 0.2 percent below 0.1.46, 0.7 and 1.1 percent
  above 0.1.40.
- **The length of a text moves as much as the version.** The three builds of 0.1.46 take 32.574 to
  33.099 ms for fib(27), 1.6 percent between the lowest and the highest; the three of 0.1.47 take
  32.787 to 33.119 ms, 1.0 percent, nearly the same range. No difference this measurement can tell,
  and all far below the threshold of 4 percent.
- **`vorgaenge.rs`:** 0.447 to 0.461 ms with every program, with the same 9957 steps.
- Single rounds of the first run lie high, up to 45.679 ms for fib(27) and 732.204 ms at the step
  limit: the load rose from 16 to 21.5 between 21:44 and 21:47. The medians of the rounds are not
  moved by them.

### The request after an edit in turn in 0.1.47

The full measurement below could not tell the request after an edit of two versions apart under this
load: with three runs the same program lay 2.0 percent from itself for 196 lines, with ranges apart.
So this request was measured as rounds in turn, and that took two attempts. Both are given.

| | |
| --- | --- |
| Date | 2026-12-31, 02:23 to 02:41 |
| Programs | 0.1.46 as installed, a copy of its file, 0.1.47 from its packaged crate, and the build of 0.1.47 with the same bytes; each copied to a path of the same length (`bin/arm-a/rusterpret` to `bin/arm-d/rusterpret`) |
| Load | 100 requests after an edit of `doubled.rs` (7 lines), of `scope.rs` (59 lines) and of `abstractions.rs` (196 lines); 100 after an edit of `records.rs` beside `vorgaenge.rs`; 20 after an edit of the page of the project of `research/2026-12-04-first-crate/`; a server started anew for each of the three in every round; one folder of the page for all programs, the cache folders with names of the same length |
| Runs | one round that does not count, then 30 rounds in one piece; the order of the four programs drawn anew in every round, with the seed 20261231 written down before the run; the median of the medians of the rounds with the lowest and the highest round |
| The machine | foreign steady load 15.9 to 17.3; pressure of the disk 3.5 to 4.6 percent over 300 s (`research/2026-12-30-0.1.47/measurement/edits/`) |

| Request after an edit of | 0.1.46, ms | 0.1.46, copy, ms | 0.1.47, ms | 0.1.47, same bytes, ms |
| --- | ---: | ---: | ---: | ---: |
| 7 lines | 5.598 (5.506 to 6.040) | 5.583 (5.473 to 6.046) | 5.597 (5.365 to 6.066) | 5.566 (5.388 to 6.073) |
| 59 lines | 6.846 (6.735 to 7.544) | 6.814 (6.708 to 7.590) | 6.834 (6.714 to 7.420) | 6.813 (6.704 to 7.548) |
| 196 lines | 29.038 (28.654 to 35.237) | 28.907 (28.467 to 33.510) | 29.022 (28.634 to 33.839) | 28.952 (28.460 to 34.000) |
| a module, page and module of 101 lines | 19.798 (19.518 to 23.189) | 19.680 (19.429 to 23.378) | 19.860 (19.441 to 23.300) | 19.809 (19.355 to 23.263) |
| the page of a project with a crate | 6.400 (6.236 to 6.968) | 6.346 (6.238 to 6.903) | 6.368 (6.269 to 6.923) | 6.340 (6.275 to 6.933) |

Distances of the medians in percent:

| Request after an edit of | 0.1.46 against its copy | 0.1.47 against the same bytes | 0.1.47 against 0.1.46 |
| --- | ---: | ---: | ---: |
| 7 lines | -0.27 | -0.56 | -0.02 |
| 59 lines | -0.46 | -0.30 | -0.17 |
| 196 lines | -0.45 | -0.24 | -0.06 |
| a module, page and module of 101 lines | -0.60 | -0.26 | +0.31 |
| the page of a project with a crate | -0.84 | -0.44 | -0.50 |

- **The control holds for all five.** Both pairs of the same bytes lie less than 1 percent apart,
  and every range overlaps.
- **0.1.47 against 0.1.46:** between 0.50 percent below and 0.31 percent above, less than the same
  program differs from itself. Below the threshold of 2 percent for the request after an edit.
- **The first attempt did not hold, and why is not shown.** At 00:47 to 01:07 the same four programs
  ran from their own paths of different lengths, with arms named `pub046`, `pub046-same`, `cand047`
  and `c47`, a folder of the page per arm, 15 rounds in a fixed order and 15 reversed. The same
  bytes lay 3 to 8 percent apart, and not by chance: in both orders and round after round the same
  two arms lay high and the same two low, one of each version (table below). With arms of names of
  the same length in another order, 8 rounds at 01:08, the two files of 0.1.46 lay together (6.156
  and 6.151 ms for 7 lines) and the two of 0.1.47 4.6 percent apart (5.901 and 6.172 ms), all on a
  third, higher level, 34.1 to 35.2 ms for 196 lines. With paths of the same length, one folder of
  the page and a drawn order the distance was gone. That fits the length of a path as one cause; it
  was not varied alone and is not claimed.
- **The level also changes with the time, for all programs at once.** In the 30 rounds the request
  after an edit of 196 lines took 31.9 to 35.2 ms in the rounds 1 to 5 with 0.1.46 as installed,
  28.7 to 29.1 ms in the rounds 6 to 23, and 33.6 to 34.0 ms in three of the rounds 24 to 27; the
  other three programs moved in the same rounds. Seen, not examined (M19 in `CONTRIBUTING.md`).

The first attempt, medians of 15 rounds in milliseconds, first run and reversed, no evidence:

| Request after an edit of | 0.1.46 | 0.1.46, copy | 0.1.47 | 0.1.47, same bytes |
| --- | ---: | ---: | ---: | ---: |
| 7 lines | 5.899 and 6.026 | 5.622 and 5.679 | 5.640 and 5.684 | 5.910 and 6.007 |
| 59 lines | 7.204 and 7.611 | 6.842 and 6.956 | 6.846 and 7.139 | 7.249 and 7.544 |
| 196 lines | 30.651 and 34.687 | 29.194 and 32.231 | 29.241 and 32.291 | 30.901 and 33.350 |
| a module, page and module of 101 lines | 21.531 and 23.691 | 19.975 and 21.999 | 20.101 and 20.591 | 21.576 and 23.149 |
| the page of a project with a crate | 6.599 and 6.789 | 6.419 and 6.640 | 6.385 and 6.471 | 6.629 and 6.755 |

### The full measurement of 0.1.47

Measured from 23:17 on 2026-12-30 to 00:47 on 2026-12-31, after a control from 22:42 to 23:16. Every
phase of `measure.py` ran with both programs installed, 0.1.46 from crates.io by the one-line
installer with 2,839,256 bytes and 0.1.47 from its packaged crate with 2,872,096 bytes. `measure.py`
repeats a run during which other processes used more than 0.25 processors, and waits for a load
below 0.9; under a steady load of 16 no repetition finds a quieter run. So it was started through
`research/2026-12-30-0.1.47/measurement/measure047.py`, which sets both limits to 24 and changes
nothing else, and with `--load 24`. Its log names what other processes used in every run: 13.1 to
14.2 processors in the 30 runs of the measurement, 14.1 to 14.9 in the 12 of the control. The load
was 16.1 to 20.5 outside the phase `endurance`, which loads every processor itself (up to 41.0), the
pressure of the disk 2.9 to 6.7 percent over 300 s.

The control is the same measurement with 0.1.46 as installed against a copy of its file, for the
phases that compare two programs. Its column says how far the same program lay from itself. With
three runs it holds for 13 of the 25 rows with the libraries dropped from the page cache before each
run and for 7 of 25 with the libraries written again before each run: the rows of several
milliseconds of computing hold, the rows below 1 ms, the rows of the disk and the larger edits do
not. A row whose control does not hold is a search run, whatever it shows. The median of the medians
of three runs in turn with the lowest and the highest, milliseconds, libraries dropped:

| Measurement | Samples | 0.1.46, median of three runs | 0.1.47, median of three runs | 0.1.47 against 0.1.46, percent | the same program twice, percent | counts as |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| process start until the port is open | 20 | 7.157 (7.133 to 7.193) | 7.168 (7.120 to 7.241) | +0.2 | +0.5 | evidence |
| first request of a fresh process | 20 | 35.744 (35.663 to 35.826) | 34.370 (34.247 to 34.450) | -3.8, ranges apart | +0.6 | evidence |
| request on a reused version, 7 lines | 5,000 | 0.156 (0.148 to 0.170) | 0.162 (0.151 to 0.181) | +3.8 | +2.5 | search run |
| request after an edit, 7 lines | 300 | 6.183 (6.018 to 6.209) | 6.188 (6.060 to 6.364) | +0.1 | -1.0 | evidence |
| request after an edit, 59 lines | 300 | 7.608 (7.604 to 7.848) | 7.833 (7.764 to 8.001) | +3.0 | +0.9 | evidence |
| request after an edit, type error | 300 | 10.234 (9.970 to 10.298) | 10.486 (9.888 to 10.646) | +2.5 | +1.6 | evidence |
| request fib(27) interpreted | 30 | 32.976 (32.878 to 33.139) | 32.780 (32.408 to 33.127) | -0.6 | +0.2 | evidence |
| fib(27) native Rust, in process | 300 | 0.655 (0.637 to 0.660) | 0.643 (0.630 to 0.643) | -1.8 | +2.9 | search run |
| request stopped by the step limit | 10 | 512.532 (509.059 to 521.020) | 512.989 (510.328 to 535.971) | +0.1 | +0.4 | evidence |
| request after an edit, 196 lines | 300 | 35.192 (32.301 to 35.926) | 35.263 (31.867 to 36.041) | +0.2 | +2.0, ranges apart | search run |
| request after an edit of a module, 101 lines | 300 | 22.601 (22.528 to 24.199) | 24.262 (22.299 to 24.668) | +7.3 | +2.1 | search run |
| form that stores a case (`sync_all`) | 300 | 155.964 (133.894 to 167.208) | 156.031 (144.842 to 167.110) | +0.0 | +39.8 | search run |
| form for a case that is stored already | 300 | 0.433 (0.423 to 0.435) | 0.410 (0.403 to 0.425) | -5.3 | -2.7 | search run |
| list read from the store | 300 | 0.399 (0.387 to 0.414) | 0.398 (0.396 to 0.487) | -0.3 | -3.3, ranges apart | search run |
| `doubled.rs` | 2,000 | 0.172 (0.142 to 0.182) | 0.148 (0.145 to 0.166) | -14.0 | -5.7 | search run |
| `numbers.rs` | 2,000 | 0.468 (0.444 to 0.469) | 0.447 (0.445 to 0.451) | -4.5 | +2.0 | evidence |
| `shapes.rs` | 2,000 | 0.381 (0.356 to 0.387) | 0.359 (0.358 to 0.362) | -5.8 | +1.7 | evidence |
| `collections.rs` | 2,000 | 1.052 (1.041 to 1.065) | 1.061 (1.052 to 1.085) | +0.9 | -0.8 | evidence |
| `abstractions.rs` | 2,000 | 0.387 (0.369 to 0.396) | 0.369 (0.366 to 0.370) | -4.7 | -2.1 | search run |
| `system.rs` | 2,000 | 0.495 (0.482 to 0.507) | 0.483 (0.478 to 0.486) | -2.4 | +1.0 | evidence |
| `waiting.rs` | 2,000 | 0.224 (0.194 to 0.226) | 0.202 (0.191 to 0.210) | -9.8 | -10.3 | search run |
| `details.rs` | 2,000 | 0.823 (0.814 to 0.845) | 0.826 (0.820 to 0.842) | +0.4 | +0.0 | evidence |
| `math.rs` | 2,000 | 3.267 (3.202 to 3.280) | 3.297 (3.243 to 3.352) | +0.9 | -2.1 | search run |
| `integers.rs` | 2,000 | 8.732 (8.728 to 8.827) | 8.972 (8.906 to 9.013) | +2.7, ranges apart | -0.8 | evidence |
| `vorgaenge.rs` with `records.rs` | 2,000 | 0.341 (0.324 to 0.352) | 0.331 (0.330 to 0.332) | -2.9 | -5.2 | search run |

- **The first request of a fresh process is faster,** 34.370 ms beside 35.744 ms with ranges apart,
  3.8 percent, where the same program lay 0.6 percent from itself; with the libraries written again
  33.324 beside 35.189 ms, 5.3 percent, at a control of 1.0 percent. No cause was looked for; the
  two arenas are the only change on this path.
- **`integers.rs` is slower,** 8.972 ms beside 8.732 ms with ranges apart, 2.7 percent, and 9.005
  beside 8.805 ms, 2.3 percent, with the libraries written; the control lay 0.8 percent below and
  1.9 percent above. Below the threshold of 4 percent, and fib(27) and the step limit, which run the
  same interpreter, lie 0.6 percent below and 0.1 percent above. No cause is claimed.
- **The form that stores a case** shows what three runs are worth under this load: the same program
  took 111.557 and 155.910 ms in the median of three runs, 39.8 percent apart, with single runs
  between 111.5 and 156.0 ms.
- **The requests after an edit** of 7 lines and the type error are evidence here and lie 0.1 and 2.5
  percent above; 59 lines lie 3.0 percent above with ranges that overlap, and 0.5 percent with the
  libraries written. The rounds in turn above were made for this question and give at most 0.31
  percent.
- **With the libraries written again before each run** the control holds for 7 rows; the table is
  `main-pairs-written.txt` beside the raw output. Of those rows the first request of a fresh process
  lies apart below, and `collections.rs` (3.6 percent) and `integers.rs` (2.3 percent) apart above.

The phases that measure one program have no second arm and so no control. They ran under the load
named with each and stand beside the numbers of 0.1.46 only with this note:

- **`endurance`, three runs, without a control, load 16.2 to 41.0:** a preparation of 196 lines
  takes 31.2 to 34.7 ms in median with one client and 40.3 to 41.6 ms with four clients on four
  pages, and 98.0 to 101.3 ms while every processor is busy. After 5,001 preparations of one client
  the analysis process holds 47.5 to 65.9 MiB of anonymous memory, where 0.1.46 held 63.2 to 63.8
  MiB on 2026-12-29.
- **24 pages, each asked once and edited twice, with the interface, without a control, load 19.3 to
  19.9:** the server holds 43.5 MiB of anonymous memory at the end with both programs, the analysis
  process 105.8 MiB with 0.1.47 and 132.4 MiB with 0.1.46.
- **The long run, four clients on four pages, without a control, load 19 to 21:** 100,000
  preparations with 0.1.47 and 20,000 with 0.1.46. After 20,000 the analysis processes together hold
  186.6 MiB of anonymous memory where 0.1.46 holds 337.5 MiB, and 212.4 MiB after 100,000; with the
  server 212.4, 363.1 and 239.8 MiB. The highest value of the server and its four analysis processes
  was 244.9 MiB at 40,000 preparations. This is the program of 0.1.47 setting the two arenas itself,
  and it agrees with the four runs below, where the variable was set by hand.
- **The interface, three runs, without a control, load 20.8:** the first request after a change of
  the page of 8 lines takes 6.029 to 7.107 ms in median over the four ways and three runs, where
  0.1.46 gave 5.976 to 6.633 ms on a quiet machine.
- **The playground, three runs of 15 sessions, without a control, load 16.8:** a save until the
  preview shows it takes 18.81 to 21.22 ms in median; both processes of a session hold 133.4 to
  133.6 MiB after its first preview, where 0.1.46 held 131.1 to 131.2 MiB. Measured with the release
  build of the checkout of `4cd32035`, whose `src` is that of the candidate, as the phase does.
- **A project with a crate, three runs, without a control, load 16.5:** the first start prepares the
  dependencies in 562 to 1,928 ms, later starts take 134.59 to 136.11 ms; the request after a change
  of the page takes 7.06 to 7.08 ms in median, after a change of `Cargo.toml` 132.88 to 134.29 ms.
  With one package of other overflow checks the first preparation takes 824 to 876 ms, later starts
  248.82 to 249.96 ms and the request after a change of `Cargo.toml` 246.46 to 248.14 ms. The first
  preparation runs cargo and its compilers beside the foreign load; 0.1.46 took 435 to 443 ms for it
  on a quiet machine, and the two were not run in turn here.

### The start of 0.1.47

The process start until the port is open takes 7.168 ms beside 7.157 ms in the table above. The
phase `pause`, 15 starts per pause before the first request, medians in milliseconds, without a
control, load 16.2; in the control the two files of 0.1.46 gave 34.9 and 35.5 ms without a pause and
24.9 to 25.6 ms with one:

| Pause before the first request, s | 0.1.46 | 0.1.47 |
| ---: | ---: | ---: |
| 0.0 | 35.8 | 34.9 |
| 0.2 | 25.5 | 24.4 |
| 0.5 | 25.5 | 24.5 |
| 1.0 | 26.0 | 24.3 |

### What the two arenas cost in time with 0.1.47

0.1.46 measured the price of a bound of the arenas with the variable set by hand. Here the candidate
itself was measured in three settings in turn: the variable not set in the environment of the
server, so that Rusterpret sets two arenas (twice, A and B, the control), and the variable set empty
by the operator, which reaches the analysis process unchanged and bounds nothing. 2026-12-30, 22:11
to 22:39, 15 rounds in turn and 15 reversed, with
`research/2026-12-30-0.1.47/measurement/arenas047.py`; load 18.6 to 20.8, of which the measurement
itself makes about 4, pressure of the disk 2.9 to 4.5 percent over 300 s. The median of the rounds
with the lowest and the highest:

| Measurement | Order | set by Rusterpret, A | empty from the operator | set by Rusterpret, B | A against B, percent |
| --- | --- | ---: | ---: | ---: | ---: |
| request after an edit of a page of 196 lines beside the largest program, ms | first | 34.31 (29.94 to 35.13) | 34.36 (33.21 to 35.38) | 34.48 (30.51 to 35.11) | 0.5 |
| request after an edit of a page of 196 lines beside the largest program, ms | reversed | 30.89 (29.63 to 34.90) | 31.16 (29.80 to 35.13) | 30.73 (30.13 to 35.20) | 0.5 |
| first request for the largest program, ms | first | 113.19 (103.62 to 118.03) | 116.48 (114.87 to 120.79) | 112.62 (103.83 to 120.05) | 0.5 |
| first request for the largest program, ms | reversed | 109.28 (102.05 to 119.87) | 111.84 (104.81 to 131.08) | 105.12 (101.56 to 131.87) | 4.0 |
| request after an edit of the page of a project with a crate, ms | first | 6.62 (6.32 to 7.07) | 6.69 (6.47 to 7.27) | 6.96 (6.48 to 7.37) | 5.2 |
| request after an edit of the page of a project with a crate, ms | reversed | 6.65 (6.43 to 7.17) | 6.71 (6.57 to 7.31) | 6.75 (6.52 to 7.19) | 1.5 |
| preparations per second, four clients on four pages | first | 95.17 (89.25 to 97.17) | 94.98 (91.80 to 97.03) | 95.30 (88.71 to 99.19) | 0.1 |
| preparations per second, four clients on four pages | reversed | 92.33 (85.38 to 97.15) | 93.45 (89.89 to 96.62) | 92.19 (86.74 to 98.12) | 0.2 |
| preparations per second, eight clients on eight pages | first | 94.41 (90.35 to 95.77) | 91.85 (89.59 to 94.87) | 93.94 (92.54 to 96.76) | 0.5 |
| preparations per second, eight clients on eight pages | reversed | 92.95 (90.95 to 95.18) | 90.74 (86.08 to 93.05) | 91.52 (90.22 to 97.16) | 1.6 |

- **The control holds in both orders for three of the five:** the request after an edit and the two
  with several clients. For the first request of the largest program it holds in the first order
  (0.5 percent) and not in the reversed one (4.0 percent), for the project with a crate in the
  reversed order (1.5 percent) and not in the first (5.2 percent); those two halves are search runs.
- **The request after an edit:** 34.36 beside 34.31 and 34.48 ms, and 31.16 beside 30.89 and 30.73
  ms. No distance.
- **The first request of the largest program, first order:** with two arenas 112.62 and 113.19 ms,
  without a bound 116.48 ms, 2.9 to 3.4 percent more without the bound; the ranges overlap.
- **Eight clients on eight pages:** with two arenas 94.41 and 93.94 preparations per second, without
  a bound 91.85, and 92.95 and 91.52 beside 90.74. Read as preparations per second the bound is 0.9
  to 2.8 percent faster here, not slower; the control lies at 0.5 and 1.6 percent.
- **No clear price.** Nothing in this measurement shows that the two arenas cost time. What it
  cannot rule out is a small difference in either direction at eight preparations at the same time.
- **The request after an edit has two levels.** Its median is 34.3 to 34.5 ms in the first order and
  30.7 to 31.2 ms in the reversed one, with the same range of about 30 to 35 ms in both. Seen, not
  examined (M19).

### Two arenas for the analysis process on Linux

0.1.46 measured what it costs in time to bound the arenas of glibc in the analysis process, and
found that two arenas cost nothing ("The arenas of the analysis process" under 0.1.46). The second
part of that rule was left open: the memory after 100,000 preparations with two arenas against none.
Measured on 2026-12-30 from 11:02 to 12:39 with 0.1.46 as installed by the one-line installer
(2,839,256 bytes), the phase `long` of `measure.py`: four clients on four pages, each preparation an
edit of a page of 196 lines, 100,000 preparations per run, the memory read after every 4,000.
`MALLOC_ARENA_MAX` was set for the server and so inherited by its four analysis processes. Four runs
in the order none, 2, 2, none (`research/2026-12-30-0.1.47/arenas/memory/`). Anonymous memory in
MiB:

| Run | one analysis process, highest | server and four analysis processes, highest | server and four analysis processes, at the end |
| --- | ---: | ---: | ---: |
| no bound, first | 124.0 | 469.2 | 355.7 |
| `MALLOC_ARENA_MAX=2`, first | 56.7 | 247.9 | 200.8 |
| `MALLOC_ARENA_MAX=2`, second | 56.9 | 243.2 | 239.2 |
| no bound, second | 110.0 | 431.6 | 430.5 |

With two arenas the server and its four analysis processes held 243.2 and 247.9 MiB at most, without
a bound 431.6 and 469.2 MiB: 43 to 48 percent less, and no run with two arenas reached a run
without. One analysis process held at most 56.9 MiB against 110.0 and 124.0 MiB.

The times of these four runs do not count and are not given: the work of another user held the load
of the machine, 17 to 28 at the ends of the runs. The pressure on the disk over 300 s was 5 to 22
percent. A first run without a bound was stopped and is not among the four, because a folder with
its cache was being deleted beside it.

By the rule, two is the smallest number of arenas without a price in time, and it takes 43 to 48
percent of the memory away. So from 0.1.47 the server starts its analysis process on Linux with
`MALLOC_ARENA_MAX=2` when the variable is not set in its own environment. A value the operator sets,
also an empty one, reaches the analysis process unchanged. The memory was measured with the variable
set by hand for 0.1.46, not with the program of 0.1.47; what the first request after a change costs
with the candidate itself is in the rounds of this version. Nothing is set on macOS: nothing was
measured there with this variable.

## 0.1.46

0.1.46 raises the limit of open files of the server at its start, removes what an ended server of
the same process number left in the cache folder, and lets the shell that starts cargo set the
limit of `--analysis-memory`. None of it is on the path of the interpreter; the last is on the path
of every call of cargo. Measured on `a17d97c7`, whose `src` is that of the candidate `88d3e346`, as
rounds in turn of installed programs, as the price of the limit for cargo, with every phase of
`measure.py`, and with the arenas of the analysis process that were left open by 0.1.45.

### The installed programs in turn in 0.1.46

| | |
| --- | --- |
| Date | 2026-12-29, 20:27 to 20:33 |
| Hardware | the Linux test machine, see "How to measure" |
| Programs | 0.1.40 and 0.1.45 as installed from crates.io, 0.1.46 installed from its packaged crate of `a17d97c7` outside the checkout, 2,839,176 bytes, the same bytes as a release build of the checkout |
| Load | `fib(27)`, 30 requests; 5 requests that the step limit ends; 300 requests of `/vorgaenge?status=offen` (`vorgaenge.rs` with `records.rs`); each program started anew in every round |
| Runs | 15 rounds in turn, twice, the second time in reverse order; the median of the medians of the rounds |
| The machine | quiet: load 0.93 to 1.96, pressure of the disk at most 9.3 percent over 300 s (`research/2026-12-29-0.1.46/rounds/`) |

| Program | fib(27), first run, ms | reversed, ms | step limit, first run, ms | reversed, ms | `vorgaenge.rs`, first run, ms | reversed, ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.1.40 | 31.558 (31.088 to 32.078) | 31.407 (30.955 to 31.740) | 478.137 | 478.544 | 0.434 | 0.434 |
| 0.1.45 | 31.498 (31.095 to 34.898) | 31.545 (31.115 to 32.340) | 477.627 | 480.040 | 0.434 | 0.434 |
| 0.1.46 | 31.548 (31.129 to 32.026) | 31.633 (31.235 to 32.449) | 481.770 | 473.865 | 0.435 | 0.434 |

- **fib(27):** 0.1.46 lies 0.2 and 0.3 percent above 0.1.45; beside the fixed version 0.1.40 it lies
  0.03 percent below and 0.7 percent above.
- **The request stopped by the step limit:** 0.9 percent above and 1.3 percent below 0.1.45, 0.8
  percent above and 1.0 percent below 0.1.40. All below the threshold of 4 percent: no difference
  this measurement can tell.
- **`vorgaenge.rs`:** the three versions take 0.434 to 0.435 ms with the same 9957 steps. The 2.7 to
  6.0 percent by which 0.1.45 lay above 0.1.44 in its full measurement did not come again; M18 in
  `CONTRIBUTING.md` is closed with it.

### The full measurement of 0.1.46

Measured from 20:46 to 22:25 on 2026-12-29 on a quiet machine, before the tag. Every phase of
`measure.py` ran with both programs installed, 0.1.45 from crates.io with 2,830,128 bytes and 0.1.46
from its packaged crate with 2,839,176 bytes (`research/2026-12-29-0.1.46/measurement/`). All 30
waits for a load below 0.9 reached it, the longest after 285 s, and other processes used up to 0.10
processors during a run. The pressure of input and output the kernel reports was read by hand about
every five minutes: 0.1 to 13.3 percent over 300 s, and at most 45.0 percent over 10 s. The lowest
and the highest median and p95 of three runs in turn, with the libraries dropped from the page cache
before each, milliseconds.

| Measurement | Samples | 0.1.45 median | 0.1.45 p95 | 0.1.46 median | 0.1.46 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 6.997 to 7.311 | 8.180 to 11.377 | 7.068 to 7.201 | 7.848 to 8.171 |
| first request of a fresh process | 20 | 35.705 to 37.110 | 44.177 to 59.278 | 36.459 to 37.914 | 49.530 to 57.041 |
| request on a reused version, 7 lines | 5,000 | 0.148 to 0.168 | 0.183 to 0.229 | 0.150 to 0.162 | 0.188 to 0.225 |
| request after an edit, 7 lines | 300 | 6.282 to 6.403 | 7.329 to 9.128 | 6.272 to 6.375 | 7.085 to 9.417 |
| request after an edit, 59 lines | 300 | 7.936 to 8.070 | 8.894 to 11.032 | 7.917 to 8.168 | 8.571 to 11.116 |
| request after an edit, type error | 300 | 10.476 to 10.597 | 11.764 to 15.763 | 10.401 to 10.448 | 11.093 to 14.923 |
| request after an edit, 196 lines | 300 | 35.375 to 35.526 | 43.731 to 46.322 | 35.508 to 35.813 | 45.976 to 47.815 |
| request after an edit of a module, 101 lines | 300 | 24.610 to 24.863 | 32.120 to 33.874 | 24.678 to 24.789 | 31.890 to 33.917 |
| request fib(27) interpreted | 30 | 30.489 to 31.093 | 32.079 to 32.649 | 31.459 to 31.646 | 32.876 to 33.165 |
| request stopped by the step limit | 10 | 464.662 to 480.367 | 482.516 to 490.815 | 480.947 to 490.833 | 492.264 to 504.371 |
| form that stores a case (`sync_all`) | 300 | 78.066 to 78.204 | 79.087 to 79.418 | 77.936 to 78.194 | 79.072 to 113.157 |
| form for a case that is stored already | 300 | 0.401 to 0.422 | 0.487 to 0.754 | 0.437 to 0.439 | 0.773 to 0.780 |
| list read from the store | 300 | 0.375 to 0.398 | 0.400 to 0.458 | 0.374 to 0.403 | 0.430 to 0.458 |

- **The requests after an edit overlap,** for 7, 59 and 196 lines and the module; the type error
  lies lower, 10.401 to 10.448 ms beside 10.476 to 10.597 ms, 0.7 to 1.4 percent less. The 1.1 to
  4.0 percent by which 0.1.45 lay above 0.1.44 in these rows (M18) were taken apart before with
  programs built alike, 20 rounds in turn and 20 reversed: 1.0 and 1.2 percent for 7 lines, below
  the threshold of 2 percent (`CONTRIBUTING.md`).
- **The rows of the interpreter lie apart in this measurement:** fib(27) 31.459 to 31.646 ms beside
  30.489 to 31.093 ms, 1.8 to 3.2 percent more, and the request stopped by the step limit 480.947 to
  490.833 ms beside 464.662 to 480.367 ms, 2.2 to 3.5 percent more. Below the threshold of 4
  percent. The rounds in turn above, made for this question, give 0.2 and 0.3 percent for fib(27);
  and 0.1.45 took 31.078 to 31.655 ms in its own full measurement the day before. No cause is
  claimed.
- **The eleven example programs overlap,** `vorgaenge.rs` with `records.rs` 0.323 to 0.369 ms with
  0.1.46 beside 0.334 to 0.369 ms with 0.1.45, with the same steps.
- **The form for a case that is stored already** takes 0.437 to 0.439 ms beside 0.401 to 0.422 ms,
  ranges apart, 0.017 to 0.036 ms more; the list read from the same store overlaps. This measurement
  did not run the programs in turn. In rounds in turn of the installed 0.1.40, 0.1.45 and 0.1.46,
  the same 15 rounds and 15 reversed as `vorgaenge.rs` and with the same page of `examples/ablage`,
  the median of 300 such forms per round takes 0.526 and 0.524 ms with 0.1.46, 0.528 and 0.525 ms
  with 0.1.45 and 0.526 and 0.525 ms with 0.1.40, and the list 0.494 and 0.491 ms, 0.494 and 0.493
  ms, 0.495 and 0.494 ms; no difference (`research/2026-12-29-0.1.46/form/`). The client of those
  rounds is a script in Python and not the test, so its times are not those of the table.
- **The binary is 9,048 bytes larger** than that of 0.1.45 as installed, 2,839,176 beside 2,830,128
  bytes; no cause is claimed.
- **`endurance`, three runs:** a preparation of 196 lines takes 35.1 to 35.4 ms in median with one
  client and 35.6 to 35.8 ms with four clients on four pages on a quiet machine, and 100.1 to 100.9
  ms while every processor is busy. After 5,001 preparations of one client the analysis process
  holds 63.2 to 63.8 MiB of anonymous memory.
- **24 pages, each asked once and edited twice, with the interface:** the server holds 43.5 MiB of
  anonymous memory at the end with both programs, the analysis process 134.2 MiB with 0.1.46 and
  136.1 MiB with 0.1.45.
- **The long run, four clients on four pages,** 100,000 preparations with 0.1.46 and 20,000 with
  0.1.45: after 20,000 the analysis processes together hold 290.7 MiB of anonymous memory where
  0.1.45 holds 292.5 MiB, and 314.1 MiB after 100,000; with the server 316.8, 318.2 and 344.4 MiB.
  One analysis process held 73.5 MiB at 44,000 preparations and 93.0 MiB at 52,000, and stayed near
  that, a step of the kind described under 0.1.44 (M1).
- **The interface:** the first request after a change of the page of 8 lines takes 5.976 to 6.633 ms
  in median over the four ways and three runs, where 0.1.45 gave 5.985 to 6.776 ms.
- **The playground, three runs of 15 sessions:** a save until the preview shows it takes 21.30 to
  21.56 ms in median; both processes of a session hold 131.1 to 131.2 MiB after its first preview.
  Measured with the release build of the checkout of `a17d97c7`, as the phase does.
- **A project with a crate, three runs:** the first start prepares the dependencies in 435 to 443
  ms, later starts take 134.71 to 138.18 ms; the request after a change of the page takes 6.87 to
  7.02 ms in median, after a change of `Cargo.toml` 133.35 to 134.08 ms. With one package of other
  overflow checks later starts take 250.61 to 252.41 ms and the request after a change of
  `Cargo.toml` 246.81 to 247.12 ms. The first preparation of the dependencies took 396 to 423 ms
  with 0.1.45 the evening before, and this measurement did not run the two in turn. In 15 rounds in
  turn and 15 reversed, each start with a fresh cache folder, a fresh project and a fresh
  `CARGO_HOME` (the prepared standard library linked into the fresh folder), the first preparation
  of the dependencies takes 412.0 and 400.0 ms in the median of the rounds with 0.1.46 and 422.0 and
  415.0 ms with 0.1.45, 2.4 and 3.6 percent less; one start took 2.2 s with 0.1.46 in the first run
  and one 2.6 s with 0.1.45 in the reversed run, both counted
  (`research/2026-12-29-0.1.46/crate-start/`).

### The start of 0.1.46

The start raises the limit of open files with two calls of the system; the measurement shows no
change: the process start until the port is open takes 7.068 to 7.201 ms beside 6.997 to 7.311 ms,
the first request of a fresh process 36.459 to 37.914 ms beside 35.705 to 37.110 ms. The phase
`pause`, 15 starts per pause before the first request, medians in milliseconds:

| Pause before the first request, s | 0.1.45 | 0.1.46 |
| ---: | ---: | ---: |
| 0.0 | 36.2 | 36.5 |
| 0.2 | 24.8 | 24.8 |
| 0.5 | 24.7 | 24.6 |
| 1.0 | 24.8 | 24.8 |

### The price of the limit of memory for cargo (H8)

Every call of cargo now goes through a shell that sets the limit or, without the option, nothing.
The installed 0.1.45, the installed 0.1.46, and 0.1.46 with `--analysis-memory 4096`, on the project
with one crate of `research/2026-12-04-first-crate/project`: 15 rounds in turn after one to warm
up, then 15 in reverse order; per round the first request after the start of a server and the
median of 10 requests after an edit of `Cargo.toml`, which runs cargo again
(`research/2026-12-29-0.1.46/h8-price/`). Medians of the rounds, milliseconds.

| Program | after an edit of `Cargo.toml`, first run | reversed | first request, first run | reversed |
| --- | ---: | ---: | ---: | ---: |
| 0.1.45 | 124.9 | 125.6 | 37.8 | 38.6 |
| 0.1.46 | 125.6 | 125.8 | 37.3 | 37.7 |
| 0.1.46 with `--analysis-memory 4096` | 126.4 | 125.9 | 38.0 | 38.5 |

The request after an edit of `Cargo.toml` takes 0.2 and 0.6 percent more without the option and 0.2
and 1.2 percent more with it. The first start with an empty cache folder, which prepares the
standard library through the same shell, until the answer `42`, three times in turn: 14.14, 15.06
and 15.07 s with 0.1.45, 14.96, 14.95 and 14.79 s with 0.1.46, 15.00, 14.73 and 14.82 s with the
option; no difference the measurement can show, with three runs.

### The arenas of the analysis process

Measured for the question left open by 0.1.45 (M1 in `CONTRIBUTING.md`): what it costs in time to
bound the arenas of glibc in the analysis process with `MALLOC_ARENA_MAX`. Nothing was changed in
0.1.46; these are measurements. The installed 0.1.45 from its packaged crate of `e27d2df0`, the
variable set for the server and so inherited by the analysis process, five settings per round: none,
1, 2, 4 and none again, the two without as the control. 15 rounds and 15 more in reverse order, on
2026-12-29 from 19:36 to 20:23, the pressure of the disk at most 10.6 percent over 300 s
(`research/2026-12-29-0.1.46/arenas/`). Per round: the first request of a fresh process that
prepares `forms.rs`, the largest program of the tests, the median of 30 edits of a page of 196
lines, the median of 10 edits of the page of the project with a crate, and the preparations per
second of four and of eight clients, each on a page of its own. A setting has a price when it is
worse than the mean of the two controls by more than they lie apart.

| Setting | edit, ms | first request, ms | edit with a crate, ms | four clients, per s | eight clients, per s |
| --- | ---: | ---: | ---: | ---: | ---: |
| none (A), first run / reversed | 34.64 / 34.71 | 113.08 / 114.52 | 7.06 / 6.97 | 109.33 / 108.57 | 103.63 / 103.56 |
| none (B) | 35.05 / 34.54 | 114.00 / 114.61 | 6.91 / 6.93 | 109.68 / 108.87 | 104.67 / 103.79 |
| 1 | 39.53 / 39.52 | 127.28 / 127.55 | 6.87 / 6.98 | 97.62 / 97.53 | 94.72 / 94.88 |
| 2 | 34.10 / 34.58 | 112.40 / 110.68 | 6.98 / 6.89 | 109.36 / 110.10 | 107.51 / 106.71 |
| 4 | 34.66 / 34.81 | 114.07 / 114.60 | 6.92 / 7.01 | 108.75 / 108.40 | 103.78 / 103.56 |

The two controls lie 0.08 to 2.07 percent apart. One arena costs 8.5 to 14.1 percent in every
measure but the edit with a crate. Two arenas cost nothing in any measure and either order: −3.4 to
+0.1 percent, and eight clients prepare 2.9 and 3.2 percent more per second. Four arenas lie within
the distance of the controls. By the rule, two is the smallest number without a price. The second
part of the rule, the memory after 100,000 preparations with two arenas against none, was not
measured; it decides whether 0.1.47 sets the variable for the analysis process.

## 0.1.45

0.1.45 changes which values a page and a crate read from the environment, how a few limits of a
project are answered, and what the interpreter writes out of the buffer of standard output after
it stops a page (W6). That rescue needs the places of the fields of the buffer, which the analysis
finds in the layout of the standard library, so it touches the path of a preparation. Measured on
the code of the tag, `e27d2df0`, as rounds in turn of installed programs and with every phase of
`measure.py`; the arenas of the analysis process were not measured for this version.

### The installed programs in turn in 0.1.45

| | |
| --- | --- |
| Date | 2026-12-28, 22:53 to 22:59 |
| Hardware | the Linux test machine, see "How to measure" |
| Programs | 0.1.40 and 0.1.44 as installed from crates.io, 0.1.45 installed from its packaged crate of `e27d2df0` outside the checkout, 2,830,048 bytes, the same bytes as a release build of the checkout |
| Load | `fib(27)`, 30 requests after 3 to warm up, and 5 requests that the step limit ends; each program started anew in every round |
| Runs | 15 rounds in turn, twice, the second time in reverse order; the median of the medians of the rounds |
| The machine | quiet: no other process above 1 percent of a processor, load 0.95 to 0.97, pressure of the disk 0.01 to 0.16 percent over 60 s (`research/2026-12-28-0.1.45/measurement/`) |

| Program | fib(27), first run, ms | reversed, ms | step limit, first run, ms | reversed, ms |
| --- | ---: | ---: | ---: | ---: |
| 0.1.40 | 31.501 (31.034 to 31.868) | 31.496 (31.368 to 31.692) | 466.291 | 478.431 |
| 0.1.44 | 31.955 (31.579 to 32.515) | 32.124 (31.727 to 32.879) | 483.788 | 485.420 |
| 0.1.45 | 31.788 (31.475 to 32.612) | 31.884 (31.668 to 32.328) | 482.883 | 483.691 |

- **fib(27):** 0.1.45 lies 0.5 and 0.7 percent below 0.1.44, and 0.9 and 1.2 percent above the
  fixed version 0.1.40.
- **The request stopped by the step limit:** 0.2 and 0.4 percent below 0.1.44; beside 0.1.40, 483.3
  ms against 472.4 ms as the median of the medians, 2.3 percent higher (3.6 and 1.1 percent in the
  two runs). All below the threshold of 4 percent: no difference this measurement can tell.

### The full measurement of 0.1.45

Measured from 23:00 on 2026-12-28 to 00:37 on a quiet machine, before the tag. Every phase of
`measure.py` ran with both programs installed, 0.1.44 from crates.io with 2,762,608 bytes and 0.1.45
from its packaged crate with 2,830,048 bytes (`research/2026-12-28-0.1.45/measurement/`). All 37
waits for a load below 0.9 reached it, the longest after 125 s, and other processes used up to 0.11
processors during a run. The pressure of input and output the kernel reports, read every 30 s
through the whole run, was 0.1 percent of the last 10 s in median, 28.4 percent at the p95 and 55.2
percent at most. The lowest and the highest median and p95 of three runs in turn, with the
libraries dropped from the page cache before each, milliseconds.

| Measurement | Samples | 0.1.44 median | 0.1.44 p95 | 0.1.45 median | 0.1.45 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 6.974 to 7.784 | 9.999 to 11.043 | 7.028 to 7.173 | 7.685 to 11.003 |
| first request of a fresh process | 20 | 35.262 to 37.382 | 49.304 to 58.307 | 36.252 to 36.917 | 50.879 to 59.642 |
| request on a reused version, 7 lines | 5,000 | 0.167 to 0.200 | 0.197 to 0.252 | 0.148 to 0.176 | 0.181 to 0.231 |
| request after an edit, 7 lines | 300 | 6.143 to 6.203 | 9.105 to 9.381 | 6.208 to 6.450 | 7.504 to 8.737 |
| request after an edit, 59 lines | 300 | 7.769 to 7.912 | 8.497 to 8.912 | 7.876 to 8.159 | 9.009 to 11.254 |
| request after an edit, type error | 300 | 10.445 to 10.482 | 11.168 to 11.411 | 10.469 to 10.522 | 13.318 to 15.243 |
| request after an edit, 196 lines | 300 | 35.239 to 35.772 | 44.437 to 47.943 | 35.422 to 35.684 | 42.924 to 47.300 |
| request after an edit of a module, 101 lines | 300 | 24.710 to 24.878 | 32.844 to 34.179 | 24.653 to 24.690 | 33.160 to 34.858 |
| request fib(27) interpreted | 30 | 31.613 to 32.749 | 33.185 to 37.940 | 31.078 to 31.655 | 32.827 to 33.251 |
| request stopped by the step limit | 10 | 475.449 to 491.510 | 495.587 to 503.619 | 476.523 to 486.511 | 492.364 to 579.681 |
| form that stores a case (`sync_all`) | 300 | 67.011 to 67.030 | 68.068 to 78.263 | 67.008 to 67.049 | 67.997 to 92.767 |
| form for a case that is stored already | 300 | 0.408 to 0.444 | 0.772 to 0.785 | 0.433 to 0.442 | 0.701 to 0.803 |
| list read from the store | 300 | 0.378 to 0.398 | 0.424 to 0.671 | 0.376 to 0.436 | 0.432 to 0.477 |

- **The request after an edit of a small page lies above 0.1.44,** the lowest median against the
  lowest and the highest against the highest: 6.208 to 6.450 ms beside 6.143 to 6.203 ms for 7
  lines, 7.876 to 8.159 ms beside 7.769 to 7.912 ms for 59 lines, 0.065 to 0.247 ms or 1.1 to 4.0
  percent more. With the libraries written to the page cache just before, 5.496 to 5.643 ms beside
  5.461 to 5.566 ms and 7.266 to 7.369 ms beside 7.181 to 7.269 ms, 0.035 to 0.100 ms or 0.6 to 1.4
  percent more. The search for the address of standard output that is left in every preparation
  explains about 0.05 ms by the probe below; the rest is not explained and is open for 0.1.46 (M18
  in `CONTRIBUTING.md`). The price of 4 to 5 ms the first state of W6 had is gone; see "A price
  found before the tag".
- **The rows of the interpreter overlap or lie lower:** fib(27) takes 31.078 to 31.655 ms beside
  31.613 to 32.749 ms, the request stopped by the step limit 476.523 to 486.511 ms beside 475.449 to
  491.510 ms. It agrees with the rounds in turn above.
- **Of the eleven example programs one lies outside,** `vorgaenge.rs` with `records.rs`: 0.335 to
  0.340 ms with 0.1.45 beside 0.316 to 0.331 ms with 0.1.44, with the same steps, 2.7 to 6.0 percent
  more. The ranges do not overlap. In the measurement of `5fd440a0`, whose interpreter is the same
  code, it lay below 0.1.44 (0.327 to 0.342 ms beside 0.341 to 0.373 ms); that speaks for a spread
  between runs and does not show it. Not decided; it is open for 0.1.46 (M18 in `CONTRIBUTING.md`).
- **The first start with an empty cache folder** takes 14.25, 14.83 and 14.78 s with 0.1.45 and
  14.91, 14.98 and 14.58 s with 0.1.44, three starts each in turn.
- **The binary is 67,440 bytes larger** than that of 0.1.44 as installed, 2,830,048 beside 2,762,608
  bytes; no cause is claimed.
- **`endurance`, three runs:** a preparation of 196 lines takes 35.4 to 35.7 ms in median with one
  client and 35.5 to 35.7 ms with four clients on four pages on a quiet machine, and 100.3 to 102.5
  ms while every processor is busy. After 5,001 preparations of one client the analysis process
  holds 62.5 to 63.6 MiB of anonymous memory.
- **24 pages, each asked once and edited twice, with the interface:** the server holds 43.5 MiB of
  anonymous memory at the end with both programs, the analysis process 133.8 MiB with 0.1.45 and
  134.6 MiB with 0.1.44.
- **The long run, four clients on four pages,** 100,000 preparations with 0.1.45 and 20,000 with
  0.1.44: after 20,000 the analysis processes together hold 292.7 MiB of anonymous memory where
  0.1.44 holds 277.7 MiB, and 353.5 MiB after 100,000; with the server 319.9, 306.1 and 380.4 MiB.
  Single runs out of the spread described under 0.1.44 (M1); they show no difference between the
  versions.
- **The interface:** the first request after a change of the page of 8 lines takes 5.985 to 6.776 ms
  in median over the four ways and three runs, where the measurement of `5fd440a0` gave 10.078 to
  11.129 ms in its first run.
- **The playground, three runs of 15 sessions:** a save until the preview shows it takes 21.99 to
  22.33 ms in median; both processes of a session hold 131.0 to 131.1 MiB after its first preview.
  Measured with the release build of the checkout of `e27d2df0`, as the phase does.
- **A project with a crate, three runs:** the first start prepares the dependencies in 396 to 423
  ms, later starts take 134.16 to 137.40 ms; the request after a change of the page takes 6.86 to
  7.14 ms in median, after a change of `Cargo.toml` 132.59 to 133.25 ms. With one package of other
  overflow checks later starts take 246.58 to 255.86 ms and the request after a change of
  `Cargo.toml` 245.54 to 248.78 ms.

### The start of 0.1.45

0.1.45 changes nothing at the start of the server, and the measurement shows none: the process start
until the port is open takes 7.028 to 7.173 ms beside 6.974 to 7.784 ms, the first request of a
fresh process 36.252 to 36.917 ms beside 35.262 to 37.382 ms, the first start with an empty cache
folder 14.25 to 14.83 s beside 14.58 to 14.98 s. The phase `pause`, 15 starts per pause before the
first request, medians in milliseconds:

| Pause before the first request, s | 0.1.44 | 0.1.45 |
| ---: | ---: | ---: |
| 0.0 | 35.1 | 35.3 |
| 0.2 | 24.5 | 24.2 |
| 0.5 | 24.7 | 24.4 |
| 1.0 | 24.3 | 24.5 |

### A price found before the tag

The first candidate of 0.1.45, `5fd440a0`, was measured the same way on the same evening, from
17:46 (`research/2026-12-28-0.1.45/measurement-5fd440a0/`), and its request after an edit took
9.798 to 11.651 ms for 7 lines and 11.480 to 13.283 ms for 59 lines, where 0.1.44 took 5.457 to
6.189 ms and 7.235 to 8.022 ms. The rows of the interpreter, the start and the program of 196 lines
were unchanged. These numbers are not those of 0.1.45; they are the reason for the correction. The
cause was the first state of the rescue W6, which searched the layout of standard output at every
preparation and made the compiler compute the visible paths of every crate for the name of
`flush_buf`. Programs built alike from `164c2e36`, `ef90dc9e` and the correction, 5 rounds in turn of
100 edits each, median in milliseconds (`research/2026-12-28-0.1.45/edit/`):

| Program | before the rescue | the first state of the rescue | 0.1.45 |
| --- | ---: | ---: | ---: |
| 7 lines | 5.435 | 9.588 | 5.505 |
| 59 lines | 6.963 | 11.163 | 6.989 |
| 196 lines | 32.768 | 33.240 | 32.773 |

A probe of each part of the search, for the page of 7 lines, gave 2.97 ms for `visible_parent_map`
and 0.46 ms for the layout of the lock; for the page of 196 lines, whose preparation had computed
that map already, 0.32 ms in all. The search for the address that is left in every preparation took
0.05 ms there. How the program of 196 lines comes to compute the map earlier was not run apart.

### The arenas of the analysis process

Not measured for 0.1.45. A run on `5fd440a0` exists (`research/2026-12-28-0.1.45/measurement-5fd440a0/arenas/`)
and is not read as a result for this version; the measurement follows with 0.1.46.

### The memory of the analysis processes on macOS (0.1.44 as installed, measured for 0.1.45)

Run by the agent "Rusterpret Debugger" on a Mac17,6 (Apple M5 Max, 18 logical processors, 64 GiB),
macOS 27.3, on 2026-12-28 from 02:30, with `rusterpret` 0.1.44 installed by
`cargo +nightly-2026-11-14 install rusterpret@0.1.44 --locked`
(`research/2026-12-28-0.1.45/mac/memory/evidence/`). The procedure of the phase `long` of
`measure.py`: four clients, each saves its own copy of a page of 196 lines and asks it, 100,000
preparations in all, a sample after every 4,000. Two series. Every preparation was confirmed in the
journal of the server, no answer other than 200 and no error of transport. The whole Mac used 13.4
to 56.3 percent of its processors over 10 s, median 19.1, the measurement included.

macOS has no anonymous memory to read as Linux has. Two numbers stand in its place: the footprint
(`phys_footprint`, the memory the system charges a process for) and the resident size of `ps`.
Neither is comparable to the anonymous memory of the Linux rows above, and no sum here includes the
server.

| | series 1 | series 2 |
| --- | ---: | ---: |
| preparations, time | 100,000 in 1,237.3 s | 100,000 in 1,004.6 s |
| footprint of each analysis process from 20,000 preparations on, MiB | 24.8 to 31.8 | 28.4 to 33.1 |
| footprint of the four together at 20,000 and at 100,000, MiB | 108.4 and 105.8 | 117.3 and 115.2 |
| resident size of the four together at 20,000 and at 100,000, MiB | 433.2 and 501.5 | 481.3 and 533.7 |
| resident size of the server at 100,000, MiB | 50.7 | 52.3 |

The footprint stays between 24.8 and 33.1 MiB per process and shows no step by the rule of the
measurement (a distance of at least 1 MiB between two pairs of points whose own spread is at most
0.25 MiB); two processes in each series spread more than 3 MiB at single points and came back, which
the rule reads as open. The resident size rises in both series, by 12.3 to 20.3 MiB per process from
20,000 to 100,000 preparations, and does not level off within the run. What it is made of was not
looked into; it is open.

### 0.1.45 on a Mac, added on 2026-12-29

Single runs of the published 0.1.45 on a Mac with Apple Silicon (macOS 27.3,
`aarch64-apple-darwin`), taken by the agent "Rusterpret Debugger" in the acceptance of the tag, not
by `measure.py` and not on a machine known to be quiet
(`research/2026-12-28-0.1.45/mac/v0.1.45/`).

| What | Seconds | 0.1.44, two days before |
| --- | ---: | ---: |
| installer of the tag, into an empty place | 25.205 | 25.90 |
| `cargo install --locked rusterpret --version 0.1.45` | 23.674 | 18.87 |
| the one line of the README | 25.068 | 19.10 |
| first start with an empty cache folder, until the address is printed | 12.143 | 7.872 |
| the same start, until the first answer is complete | 12.347 | 8.015 |
| a second start with an empty cache folder, until the address is printed | 12.531 | not run |
| the same start, until the first answer is complete | 12.740 | not run |

The first start took 4.3 seconds longer than that of 0.1.44 two days before, and the two ways of
installing through cargo about 5 seconds longer. The two versions did not run in turn, and the
system's cache of files was not emptied before either; the reviewer reads no loss of a version
from it. On Linux the first start is the same with both versions (see "The full measurement of
0.1.45").

Both versions then ran in turn on that Mac (Mac17,6, Apple M5 Max, 18 processors, 64 GiB of
memory), each installed from its tag with `cargo install --locked --path`, by a script of the
reviewer and not by `measure.py` (`research/2026-12-28-0.1.45/mac/coldstart-ab/`). The page is
`pub fn run() -> i32 { 6 * 7 }`. Every start had a new empty cache folder, the system's cache of
files was left as it was, the order within a pair changed from pair to pair, and two starts per
series that warmed up are not counted. One series used the toolchain of rustup and one a copy of
it. Ten pairs per series, the median and the whole range in seconds; with ten runs no p95 is
given, and the change is computed from the medians before they were rounded. Every start answered
200 with `42`.

| Series | Until | 0.1.44 | Range | 0.1.45 | Range | Change |
| --- | --- | ---: | --- | ---: | --- | ---: |
| toolchain of rustup | the address is printed | 9.132 | 8.805 to 9.793 | 9.081 | 8.839 to 9.400 | −0.55 % |
| toolchain of rustup | the first answer is complete | 9.307 | 8.969 to 9.963 | 9.252 | 9.002 to 9.566 | −0.59 % |
| a copy of the toolchain | the address is printed | 8.868 | 8.659 to 10.297 | 8.824 | 8.680 to 9.553 | −0.50 % |
| a copy of the toolchain | the first answer is complete | 9.037 | 8.829 to 10.503 | 8.991 | 8.842 to 9.734 | −0.51 % |

No loss is to be seen on the Mac. The rule set before the run reads a loss from more than 5
percent in the median with ranges apart, and "not decided" as soon as foreign load is recognized
in a counted start. Virtual machines and a browser of other work ran during every one of the 40
counted starts, with a load of 7.4 to 12.6 over one minute, so the verdict by the rule is "not
decided". The 12.1 and 12.5 seconds of the acceptance did not belong to the version; the cause of
those two starts is not known.

## 0.1.44

0.1.44 changes what a page of a project answers in a few cases of an unstable feature and nothing
of the interpreter. Before the tag it was measured as rounds in turn of installed programs and with
the phase `crates` of `measure.py`; the full run of `measure.py` follows and is added to this
section.

### The installed programs in turn in 0.1.44

| | |
| --- | --- |
| Date | 2026-12-27, 16:07 to 16:14 |
| Hardware | the Linux test machine, see "How to measure" |
| Programs | 0.1.40 and 0.1.43 as installed from crates.io (0.1.43: 2,732,456 bytes), 0.1.44 installed from its packaged crate of `751b8159` outside the checkout, 2,762,512 bytes, the same bytes as a build installed from the checkout |
| Load | `fib(27)`, 30 requests after 3 to warm up, and 5 requests that the step limit ends; each program started anew in every round |
| Runs | 15 rounds in turn, twice, the second time in reverse order; the median of the medians of the rounds |
| The machine | disk quiet (pressure 0 to 3 percent); **not quiet otherwise:** a run of Miri of another user took one of 32 processors the whole time, load 2.0 to 2.1 |

| Program | fib(27), first run, ms | reversed, ms | step limit, first run, ms | reversed, ms |
| --- | ---: | ---: | ---: | ---: |
| 0.1.40 | 32.179 (31.981 to 32.681) | 32.084 (31.801 to 32.394) | 486.597 | 485.713 |
| 0.1.43 | 32.039 (31.595 to 32.323) | 31.978 (31.671 to 32.180) | 485.783 | 484.918 |
| 0.1.44 | 32.317 (32.061 to 32.749) | 32.331 (32.001 to 33.186) | 489.880 | 488.997 |

- **fib(27):** 0.1.44 lies 0.9 and 1.1 percent above 0.1.43 and 0.4 and 0.8 percent above the fixed
  version 0.1.40; the request stopped by the step limit 0.8 percent above 0.1.43 in both runs. All
  below the threshold of 4 percent: no difference this measurement can tell.
- **All three programs** took about 1.6 percent longer than on the quiet machine of the day before
  (0.1.40: 31.619 and 31.647 ms then). That is the processor another user held, or the day; it
  was not looked for.
  The absolute numbers cannot be compared with those of the day before; the distances inside the
  rounds can, because the programs ran in turn under the same load.
- **In all four runs 0.1.44 lies 0.4 to 1.1 percent above the versions it is compared with.** That
  is named and not read as a loss: nothing of the interpreter changed, and it is of the size M16
  shows for where the code comes to lie.
- No p95 is given for these rows: a round is the median of 30 requests, and the range of the 15
  rounds stands in brackets.

### A project with a crate in 0.1.44

A single measurement of the candidate, not rounds in turn: the phase `crates` of `measure.py`, three runs of 0.1.44 alone, 16:20 to 16:22 the same day, the
same program, load 1.0 to 1.3 from the same run of another user; none of the three waits for a load
below 0.9 reached it.

| Measurement | Count per run | Median, three runs, ms | p95, three runs, ms |
| --- | ---: | ---: | ---: |
| first start on the project, until the address is printed | 1 | 424.58 to 426.86 | the same |
| its preparation of the dependencies, as logged | 1 | 416 to 418 | the same |
| later starts on the same project | 4 | 132.63 to 135.04 | 134.53 to 136.31 |
| their preparation of the dependencies, as logged | 4 | 124 to 125 | 124 to 127 |
| an unchanged request | 2,000 | 0.42 to 0.43 | 0.51 to 0.56 |
| the first request after a change of the page | 200 | 6.50 to 6.66 | 7.27 to 9.76 |
| the first request after a change of `Cargo.toml` | 20 | 132.14 to 133.81 | 134.51 to 136.13 |

The full measurement of 0.1.43 gave 392 to 412 ms for the first preparation, 125 to 129 ms for the
later ones, 6.82 to 6.92 ms after a change of the page and 131.7 to 133.4 ms after a change of
`Cargo.toml`, on another day and on a quiet machine. The two were not measured in turn, so this is
no comparison.

### The memory of the analysis processes, measured again on 2026-12-27

A correction of what this file said about the memory of the analysis processes in the long run. It
named single runs: 319.7 MiB with 0.1.42 and 338.9 MiB with 0.1.43 after 20,000 preparations, 353.3
MiB after 100,000, and called them the memory of the analysis processes, though the server was
counted in. Those were points of a spread, and no difference between versions.

**This holds for every sum of the long run in this file up to the full measurement of 0.1.43:** where
a sentence says that the analysis processes hold a number of MiB after 20,000 or 100,000
preparations, the number is the column "anonymous sum" of `measure.py`, which since 0.1.1 adds the
anonymous memory of the server, 19 to 29 MiB in the runs of 2026-12-27, to that of the analysis
processes. Each such sentence points here. The numbers were not computed again; the tables of
the runs under `research/` have the value of each process.

Hardware as in "How to measure"; four clients on four pages of 196 lines, each preparation an edit;
the anonymous memory of the server and of its four analysis processes, read after every 4,000
preparations (the server holds 19 to 29 MiB of the sums below); 0.1.42,
0.1.43 and 0.1.44 as installed. 36 runs from 17:28 to 22:15 with the phase `long` of `measure.py`
(`research/2026-12-27-0.1.45/memory/`). The machine was not quiet, so no time of these runs is
given.

| What | Runs | The server and its four analysis processes, MiB | One analysis process, MiB |
| --- | ---: | --- | --- |
| 0.1.42 after 20,000 | 8 | 303.6 to 344.1 | 65.8 to 101.1 |
| 0.1.43 after 20,000 | 8 | 310.3 to 375.1 | 65.2 to 93.0 |
| 0.1.44 after 20,000 | 8 | 301.2 to 387.1 | 53.8 to 105.2 |
| 0.1.42 after 100,000 | 1 | 386.1 | 82.3 to 95.2 |
| 0.1.43 after 100,000 | 1 | 358.6 | 73.6 to 93.5 |
| 0.1.44 after 100,000 | 2 | 338.3 and 441.2 | 74.2 to 112.8 |
| 0.1.44 after 500,000 | 1 | 405.3 | 93.6 to 94.9 |
| 0.1.44 after 100,000 with `MALLOC_ARENA_MAX=1` | 2 | 169.5 and 169.6 | 37.5 to 37.6 |
| 0.1.44 after 100,000 with `MALLOC_ARENA_MAX=2` | 1 | 226.4 | 38.3 to 56.5 |
| 0.1.44 after 100,000 with `MALLOC_ARENA_MAX=4` | 1 | 333.8 | 75.8 to 78.4 |

- **No difference between the versions.** After 20,000 preparations each version spreads as far
  from run to run as the versions lie apart. Five of the runs had one fixed build beside them;
  the high values came without it as well.
- **The memory stands on steps.** A process stands near 73 MiB, near 93 or near 112, and changes
  the step at some time of the run, upward and also downward; the highest single value seen is
  113.3 MiB. So the number after 20,000 says too little: in each of the four runs over 100,000
  without a setting the sum rose further, by 2 to 27 percent.
- **The steps are arenas of the memory allocator of glibc.** With one arena each process holds 37.5
  MiB over 100,000 preparations, in both runs, without a step; with two arenas the steps are 38 and
  56 MiB. One arena more costs about 18 to 19 MiB, and the allocator makes one when two threads of
  the compiler ask at the same moment, which is why the height is a matter of timing.
- **No upper limit was seen.** Over 500,000 preparations no process went above 95.4 MiB, but one
  changed its step as late as after 400,000, and another run reached 112 MiB within 24,000.
  Rusterpret never renews an analysis process for its age, and `--analysis-memory` bounds address
  space from 1,024 MiB on, so it does not stop this.
- **For an operator:** without the interface for programs the server hands its environment on, and
  `MALLOC_ARENA_MAX` set for the server bounds the arenas of the analysis processes. What that
  costs in time was not measured: the runs with one arena took about 10 percent longer than the
  others and the run with two did not, on a machine that was not quiet. Behind the interface the
  variable does not reach the analysis process.
- **Measured on Linux with glibc.** Not measured on macOS, where that variable has no meaning.

### 0.1.44 on a Mac, added on 2026-12-27

Single runs of the published 0.1.44 on a Mac with Apple Silicon (macOS 27.3,
`aarch64-apple-darwin`), taken by the agent "Rusterpret Debugger" in the acceptance of the tag, not
by `measure.py` and not on a machine known to be quiet
(`research/2026-12-27-0.1.44/mac/v0.1.44/`).

| What | Seconds |
| --- | ---: |
| installer of the tag, into an empty place | 25.90 |
| `cargo install rusterpret@0.1.44 --locked` | 18.87 |
| the one line of the README | 19.10 |
| first start with an empty cache folder, until the address is printed | 7.872 |
| the same start, until the first answer is complete | 8.015 |

### The alignment of the loops (M16): found on Linux, not taken

Not a measurement of a release: a search for the cause of the spread that 0.1.43 found, with
programs built from the source of 0.1.42. Hardware and method as in "One function without meaning"
of 0.1.43: the Linux test machine, `fib(27)`, the programs asked in turn with `ab.py`, 15 rounds,
each run repeated once in reverse order; raw output in `research/2026-12-27-0.1.44/alignment/`.

| Build of the eleven sources (one unchanged, ten with one function without meaning) | Spread of the medians | Size of the program |
| --- | ---: | ---: |
| as released | 3.7 percent (0.1.43) | as released |
| loops aligned to 64 bytes (`-C llvm-args=-align-loops=64`) | 0.5 to 0.8 percent | 119 KB more |
| loops aligned to 32 bytes, three of the sources | 0.4 to 0.6 percent | 39 KB more |
| functions alone aligned to 64 bytes, five of the sources | 0.8 to 1.0 percent | not noted here, see the files |
| the hot function alone aligned by an attribute, five of the sources | as without it | as released |

- **What it says:** on this machine the time of the interpreter moves with where the machine code
  of its loops comes to lie, and a function added anywhere moves that. With 16 bytes the builds are
  byte for byte the usual ones.
- **Under which conditions:** the runs of the eleven sources with both flags, of functions and loops
  apart and of the attribute ran on a quiet machine between 02:48 and 04:19 on 2026-12-27. The run
  of the eleven sources with the loops alone and the run of the steps 32 and 64 ran from 04:27 to
  05:24 while the daily check of the system loaded the disk; they are searches, and the numbers of
  32 bytes above come from such a run.
- **On a Mac the same flag makes it worse.** Five of the sources, built on a Mac with Apple Silicon
  (`aarch64-apple-darwin`) by the agent "Rusterpret Debugger", 15 rounds, forward and reversed, on a
  machine that was not quiet (median load 3.5 and 2.1):

| Loops aligned to | Spread of the five medians, forward and reversed | Median, forward and reversed |
| --- | ---: | ---: |
| not at all | 0.983 and 1.108 ms (5.5 and 6.4 percent) | 18.240 and 17.471 ms |
| 32 bytes | 3.250 and 3.083 ms | 20.923 and 20.489 ms |
| 64 bytes | 3.030 and 2.697 ms | 18.719 and 18.125 ms |

- **So no build was changed.** A flag in a profile holds for every target, and a manifest that
  carries it stops every project below a checkout of Rusterpret (see the changelog). A release
  build of 0.1.44 is built as the one of 0.1.43.

### The threshold holds for Linux on x86_64 alone

The threshold of 4 percent rests on eleven builds on the Linux test machine. On the Mac the five
builds without a flag lay 5.5 and 6.4 percent apart, on a machine that was not quiet. Until a trial
on a quiet Mac gives its own number, this file compares the speed of the interpreter between two
versions on macOS in no statement below that spread (M17 of the inventory).

## 0.1.43

Measured on 2026-12-26 on the Linux machine described under 0.0.3, with the same toolchain. **Not
the full measurement of a release:** 0.1.43 corrects two wrong answers, and the coordinator decided
that it does not wait for `measure.py`, whose phases follow and are added below. What stands here
are rounds in turn of installed programs, and the trial behind the threshold the release procedure
has from this version on.

### The installed programs in turn in 0.1.43

15 rounds, each program started in turn, the median of 30 requests fib(27) and of 5 requests ended
by the step limit per round; the median of the rounds, milliseconds. Twice, the second time in
reverse order, from 21:18 to 21:27, at a load of 1.1 to 1.2. 0.1.40 to 0.1.42 as installed from
crates.io, 0.1.43 from its packaged crate of `084df2e4`, installed outside the checkout (2,732,376
bytes) (`research/2026-12-26-0.1.43/rounds/`).

| Program | fib(27), first run | fib(27), reversed | step limit, first run | step limit, reversed |
| --- | ---: | ---: | ---: | ---: |
| 0.1.40 | 31.619 | 31.647 | 477.877 | 480.983 |
| 0.1.41 | 31.908 | 31.997 | 485.836 | 484.701 |
| 0.1.42 | 31.919 | 31.936 | 483.655 | 482.837 |
| 0.1.43 | 31.737 | 32.028 | 483.645 | 485.103 |

- **0.1.43 beside 0.1.42:** fib(27) 0.6 percent lower and 0.3 percent higher, the step limit the
  same and 0.5 percent higher. Beside the fixed version 0.1.40: fib(27) 0.4 and 1.2 percent
  higher, the step limit 1.2 and 0.9 percent higher. All below the threshold of 4 percent: no
  difference this measurement can tell.
- **The 3 percent of 0.1.42 are not here.** The full measurement of 0.1.42 showed fib(27) about 3
  percent above 0.1.41, and the rounds of that afternoon 1 to 2.5 percent. In these rounds the two
  take 31.908 and 31.919 ms, then 31.997 and 31.936 ms. The programs are the same files as then.
- **One state of the program earlier,** before the last correction of the review, from 20:58 to
  21:07: 31.931, 31.986, 32.033 and 31.858 ms for the four versions, then 31.625, 31.977, 31.991
  and 31.937 ms (`research/2026-12-26-0.1.43/rounds/before-f25/`).

### One function without meaning (M16)

The question was how far the speed of one interpreter moves when code is added beside it. Eleven
programs were built from the source of 0.1.42 with `cargo install --locked --path`, one after the
other from the same folder: the source unchanged, and ten times the source with one function added
that nothing needs, a small one (one expression) or a large one (a loop with five arms that format
text), at one of five places of the file (in front of the interpreter, in front of the processes of
the analysis, in front of the preparation of crates, in front of the command line, at the end),
called once at the start of the program. The unchanged program has the bytes of the installed
0.1.42 from its packaged crate, and built twice it had the same bytes. It ran as two of the twelve
programs of a round. 15 rounds in turn, twice, the second time in reverse order, from 19:52 to
20:21, at a load of 1.1; fib(27), the median of the rounds, milliseconds
(`research/2026-12-26-0.1.43/one-function/`).

| Program | first run | reversed |
| --- | ---: | ---: |
| unchanged | 32.126 | 32.376 |
| unchanged, the same file again | 32.589 | 32.071 |
| small, in front of the interpreter | 31.426 | 31.464 |
| large, in front of the interpreter | 31.497 | 31.558 |
| small, in front of the processes of the analysis | 31.835 | 31.757 |
| large, in front of the processes of the analysis | 32.033 | 31.959 |
| small, in front of the preparation of crates | 31.785 | 31.810 |
| large, in front of the preparation of crates | 32.094 | 32.065 |
| small, in front of the command line | 31.865 | 31.897 |
| large, in front of the command line | 32.032 | 32.027 |
| small, at the end | 31.804 | 31.814 |
| large, at the end | 32.060 | 31.939 |

- **One program beside itself:** the two starts of the same file lie 1.4 percent apart in the first
  run and 1.0 percent in the second, and one of them moves by 1.6 percent between the runs.
- **One function moves the interpreter by about 2 percent:** with the function in front of the
  interpreter, small or large, fib(27) takes 31.4 to 31.6 ms in both runs, beside 32.1 to 32.6 ms
  of the unchanged program. The order of the programs in a round does not make it: the reversed
  run shows the same.
- **The whole spread** of the eleven programs is 31.426 to 32.589 ms, 3.7 percent of the lowest.
- **The threshold.** From 0.1.43 on, for a row whose time is the time of the interpreter, a
  difference between two versions counts as a loss or a gain only above 4 percent, in rounds in
  turn of installed programs, repeated once in reverse order. The rounds also run against one
  fixed version, 0.1.40 as installed, with the same threshold for the distance to it. The rule
  says what this measurement cannot tell apart; it does not say that nothing is there below it.
- **Not looked for:** which property of the machine code moves the time. The arms for it, the
  alignment of the loop and of functions and the order of the functions, are open (M16). **Looked
  for in 0.1.44:** on Linux it is where the loops come to lie, see "The alignment of the loops" in
  0.1.44, and the threshold is shown for Linux on x86_64 alone.

### The full measurement of 0.1.43, added on 2026-12-27

Measured from 23:04 on 2026-12-26 to 00:39 on a quiet machine, after the publication. Every phase of
`measure.py` ran with both programs as installed from crates.io, 0.1.42 with 2,713,472 bytes and
0.1.43 with 2,732,456 bytes; the log says "built alike"
(`research/2026-12-26-0.1.43/measurement-full/`). All 37 waits for a load below 0.9 reached it, the
longest after 125 s, and other processes used 0.02 to 0.06 processors during a run. The pressure of
input and output the kernel reports, read every 30 s through the whole run, was 0.1 percent of the
last 10 s in median, 32.5 percent at the p95 and 67.6 percent at most. The lowest and the highest
median and p95 of three runs in turn, milliseconds.

| Measurement | Samples | 0.1.42 median | 0.1.42 p95 | 0.1.43 median | 0.1.43 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.440 to 7.734 | 7.844 to 9.228 | 7.261 to 7.405 | 8.131 to 10.013 |
| first request of a fresh process | 20 | 36.762 to 43.773 | 55.036 to 59.571 | 36.113 to 38.825 | 45.850 to 53.892 |
| request on a reused version, 7 lines | 5,000 | 0.182 to 0.190 | 0.240 to 0.254 | 0.161 to 0.199 | 0.202 to 0.239 |
| request after an edit, 7 lines | 300 | 6.239 to 6.281 | 8.779 to 9.139 | 6.167 to 6.279 | 7.710 to 9.616 |
| request after an edit, 59 lines | 300 | 7.925 to 8.017 | 10.648 to 11.719 | 7.951 to 8.020 | 9.214 to 11.012 |
| request after an edit, type error | 300 | 10.395 to 10.568 | 11.598 to 14.906 | 10.399 to 10.516 | 12.537 to 15.151 |
| request after an edit, 196 lines | 300 | 35.620 to 36.155 | 45.862 to 48.930 | 35.727 to 36.115 | 45.803 to 50.111 |
| request after an edit of a module, 101 lines | 300 | 24.802 to 24.908 | 33.791 to 34.264 | 24.771 to 24.868 | 32.709 to 33.838 |
| request fib(27) interpreted | 30 | 31.549 to 32.250 | 33.128 to 34.580 | 31.696 to 31.764 | 32.655 to 33.166 |
| request stopped by the step limit | 10 | 484.081 to 491.646 | 496.290 to 505.831 | 477.198 to 486.877 | 486.261 to 507.262 |
| form that stores a case (`sync_all`) | 300 | 66.984 to 67.043 | 78.158 to 78.186 | 66.993 to 67.096 | 78.152 to 100.675 |
| form for a case that is stored already | 300 | 0.424 to 0.460 | 0.528 to 0.769 | 0.414 to 0.422 | 0.705 to 0.735 |

- **The medians of ten rows overlap with those of 0.1.42, two lie lower and none higher:** the
  process start, 7.261 to 7.405 ms beside 7.440 to 7.734 ms, and the form for a case that is stored
  already, 0.414 to 0.422 ms beside 0.424 to 0.460 ms. Nothing in 0.1.43 was changed for either, and
  neither is taken for a gain.
- **The rows of the interpreter overlap:** fib(27) takes 31.696 to 31.764 ms beside 31.549 to 32.250
  ms, the request stopped by the step limit 477.198 to 486.877 ms beside 484.081 to 491.646 ms. It
  agrees with the rounds in turn above.
- **Of the eleven example programs one lies outside,** `math.rs` with 3.267 to 3.315 ms beside 3.215
  to 3.252 ms, 1.6 percent higher with the same steps: below the threshold of 4 percent, named and
  not read as a loss.
- **The first start with an empty cache folder** takes 14.29 to 14.96 s with 0.1.43 and 14.61 to
  14.74 s with 0.1.42, three starts each in turn.
- **`endurance`, three runs:** a preparation of 196 lines takes 35.4 to 35.6 ms in median with one
  client and 35.5 to 35.7 ms with four clients on four pages on a quiet machine, and 100.9 to 101.6
  ms while every processor is busy. After 5,001 preparations of one client the analysis process
  holds 62.2 to 62.7 MiB of anonymous memory.
- **24 pages, each asked once and edited twice, with the interface:** the server holds 43.5 MiB of
  anonymous memory at the end with both programs, the analysis process 132.2 MiB with 0.1.43 and
  135.1 MiB with 0.1.42.
- **The long run of `measure.py`, four clients on four pages,** 100,000 preparations with 0.1.43 and
  20,000 with 0.1.42: after 20,000 the analysis processes hold 338.9 MiB of anonymous memory (the server counted in, see the correction of 2026-12-27 in 0.1.44) where
  0.1.42 holds 319.7 MiB, and 353.3 MiB after 100,000. One of the four of 0.1.43 stood at the higher
  step of about 93 MiB from 20,000 on, the others near 73 MiB, as the four of 0.1.42 (M1 of the
  inventory). **Corrected on 2026-12-27:** these are single runs out of a spread and show no
  difference between the versions; see "The memory of the analysis processes, measured again" in
  0.1.44.
- **The playground, three runs of 15 sessions:** a save until the preview shows it takes 20.9 to
  21.1 ms in median; both processes of a session hold 147.3 to 147.9 MiB after 200 saves.
- **A project with a crate, three runs:** the first start prepares the dependencies in 392 to 412
  ms, later starts take 125 to 129 ms; the request after a change of the page takes 6.82 to 6.92 ms
  in median, after a change of `Cargo.toml` 131.7 to 133.4 ms. With one package of other overflow
  checks later starts take 248.48 to 248.94 ms and the request after a change of `Cargo.toml` 246.29
  to 248.21 ms.

### 0.1.43 on a Mac, added on 2026-12-26

Single runs of the published 0.1.43 on a Mac with Apple Silicon (macOS 27.3,
`aarch64-apple-darwin`), taken by the agent "Rusterpret Debugger" in the acceptance of the tag, not
by `measure.py` and not on a machine known to be quiet: the first two installations ran side by side
for a while (`research/2026-12-26-0.1.43/mac-v0.1.43/`).

| What | Seconds |
| --- | ---: |
| installer of the tag, into an empty place | 18.62 |
| `cargo install rusterpret@0.1.43 --locked` | 18.62 |
| the one line of the README | 18.14 |
| update from 0.1.42 with `cargo install --locked` | 17.63 |
| first start with an empty cache folder, until the address is printed | 8.702 |
| the same start, until the first answer is complete | 8.864 |

## 0.1.42

Measured on 2026-12-26 on the Linux machine described under 0.0.3, with the same toolchain, from
15:39 to 17:18, on a quiet machine: the daily check of the system had ended an hour before, all 37
waits for a load below 0.9 reached it, the longest after 120 s, and other processes used 0.01 to
0.05 processors during a run. The pressure of input and output the kernel reports, read every
30 s, was 0.1 percent of the last 10 s in median, 43.4 percent at the p95 and 76.0 percent at
most. It is the first full measurement with both programs as a user installs them: every phase of
`measure.py` ran with 0.1.41 from crates.io (2,712,784 bytes) and 0.1.42 from its packaged crate,
installed outside the checkout (2,713,392 bytes). What changed on the way of a request: nothing;
the program differs from 0.1.41 in a field of `about` and in what it does on macOS
(`research/2026-12-26-0.1.42/measurement/`).

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-25 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with `codegen-units = 1`, installed from the packaged crate of `55c3be90`, 2,713,392 bytes |
| Compared with | `rusterpret` 0.1.41 as installed from crates.io, 2,712,784 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | all 37 waits for a load below 0.9 reached it; other processes used 0.01 to 0.05 processors during a run; no run was repeated |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

### Requests in 0.1.42

Three runs of the benchmark per program in turn, without the interface, the library dropped from
the page cache before every run. The lowest and the highest median and p95 of the three runs,
milliseconds.

| Measurement | Samples | 0.1.41 median | 0.1.41 p95 | 0.1.42 median | 0.1.42 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.063 to 7.211 | 8.012 to 11.171 | 7.008 to 7.579 | 10.160 to 10.706 |
| first request of a fresh process | 20 | 36.958 to 43.299 | 58.220 to 61.837 | 34.421 to 36.118 | 46.112 to 49.371 |
| request on a reused version, 7 lines | 5,000 | 0.147 to 0.197 | 0.177 to 0.257 | 0.147 to 0.211 | 0.180 to 0.277 |
| request after an edit, 7 lines | 300 | 6.119 to 6.278 | 7.072 to 9.016 | 6.165 to 6.304 | 8.214 to 8.867 |
| request after an edit, 59 lines | 300 | 7.862 to 7.965 | 10.226 to 11.810 | 7.748 to 7.936 | 8.565 to 10.705 |
| request after an edit, type error | 300 | 10.369 to 10.468 | 12.930 to 14.543 | 10.408 to 10.444 | 11.381 to 14.196 |
| request after an edit, 196 lines | 300 | 35.498 to 35.687 | 45.312 to 47.789 | 35.496 to 35.578 | 44.973 to 47.931 |
| request after an edit of a module, 101 lines | 300 | 24.590 to 24.927 | 32.646 to 34.094 | 24.713 to 24.769 | 33.436 to 34.465 |
| request fib(27) interpreted | 30 | 31.123 to 31.776 | 32.700 to 32.940 | 32.400 to 32.751 | 33.493 to 34.334 |
| request stopped by the step limit | 10 | 477.383 to 493.654 | 493.527 to 506.611 | 485.802 to 496.059 | 504.489 to 508.129 |
| form that stores a case (`sync_all`) | 300 | 77.609 to 89.265 | 79.053 to 101.091 | 77.990 to 144.610 | 79.044 to 223.396 |
| form for a case that is stored already | 300 | 0.427 to 0.447 | 0.541 to 0.766 | 0.410 to 0.440 | 0.729 to 0.786 |

- **fib(27) lies higher with 0.1.42, and no line of the interpreter changed:** 32.400 to
  32.751 ms beside 31.123 to 31.776 ms, about 3 percent. Looked at once more with the installed
  programs in turn, 15 rounds, the median of the rounds, twice: 31.563 ms with 0.1.40, 31.887 ms
  with 0.1.41 and 32.679 ms with 0.1.42, and in the second pass 31.451, 31.773 and 32.122 ms; the
  build of the checkout of 0.1.42 took 32.120 ms in that pass, the same as the installed one. So
  the interpreter became 1 to 2.5 percent slower with each of the two versions whose changes lie
  elsewhere. One unit made the build the same in every folder, as the two builds of 0.1.42 show;
  it did not keep the speed of the interpreter apart from code added elsewhere, which 0.1.40 said
  it would. The cause was not looked for (M16 of the inventory).
- **The request stopped by the step limit overlaps,** 485.802 to 496.059 ms beside 477.383 to
  493.654 ms, and in the rounds in turn it took 478.736, 476.336 and 481.956 ms, then 474.455,
  477.209 and 485.617 ms: it leans the same way, by less.
- **The first request of a fresh process lies lower,** 34.421 to 36.118 ms beside 36.958 to
  43.299 ms; not taken for a gain. The ten other rows overlap.
- **Of the eleven example programs two lie lower and one higher:** `doubled.rs` with 0.148 to
  0.162 ms beside 0.167 to 0.199 ms, `abstractions.rs` with 0.375 to 0.386 ms beside 0.414 to
  0.433 ms, and `details.rs` with 0.836 to 0.857 ms beside 0.805 to 0.813 ms.
- **The first start with an empty cache folder** takes 14.57 to 14.86 s with 0.1.42 and 14.73 to
  14.83 s with 0.1.41, three starts each in turn.
- **`endurance`, three runs:** a preparation of 196 lines takes 35.3 to 35.7 ms in median with one
  client and 35.4 to 35.7 ms with four clients on four pages on a quiet machine, and 98.6 to
  100.9 ms while every processor is busy.
- **24 pages, each asked once and edited twice, with the interface:** the server holds 43.5 MiB of
  anonymous memory at the end with both programs, the analysis process 133.2 MiB with 0.1.42 and
  133.1 MiB with 0.1.41.
- **The long run of `measure.py`, four clients on four pages,** 100,000 preparations with 0.1.42
  and 20,000 with 0.1.41: after 100,000 the four analysis processes of 0.1.42 hold 94.0, 75.4, 68.0
  and 93.5 MiB of anonymous memory, 358.6 MiB with the server; after 20,000 those of 0.1.41 hold
  72.3, 73.8, 73.4 and 72.4 MiB, 317.5 MiB with the server (M1 of the inventory).
- **The playground, three runs of 15 sessions:** a save until the preview shows it takes 20.7 to
  21.0 ms in median; both processes of a session hold 148.3 to 148.4 MiB after 200 saves.

### A page of a project in 0.1.42

- **A project whose packages share the checks of the page, three runs:** the first start prepares
  the dependencies in 436 to 458 ms, later starts in 126 to 127 ms; the request after a change of
  the page takes 6.78 to 6.93 ms in median, after a change of `Cargo.toml` 132.0 to 133.3 ms.
- **A project in which one package has other overflow checks, three runs:** the first start takes
  703.50 to 735.94 ms until the address is printed, later starts 245.98 to 249.25 ms in median, the
  request after a change of `Cargo.toml` 245.05 to 247.57 ms.

### 0.1.42 on a Mac, added on 2026-12-26

Single runs of the published 0.1.42 on a Mac with Apple Silicon (macOS 27.3,
`aarch64-apple-darwin`), taken by the agent "Rusterpret Debugger" in the acceptance of the tag, not
by `measure.py` and not on a machine known to be quiet: some of the installations overlapped with
the build of a test (`research/2026-12-26-0.1.42/mac-v0.1.42/`).

| What | Seconds |
| --- | ---: |
| installer of the tag, into an empty place | 17.080 |
| `cargo install rusterpret@0.1.42 --locked` | 17.056 |
| the one line of the README | 18.650 |
| update from 0.1.41 with `cargo install --locked` | 15.540 |
| first start with an empty cache folder, until the address is printed | 7.455 |
| the same start, until the first answer is complete | 7.594 |

The first start of 0.1.41 with an empty cache folder took 7.484 s there until the address was
printed, one start as well.

## 0.1.41

**Not on a quiet machine, and not the full measurement of the release.** The daily check of the
system (`aide`) loaded the disk from 04:24 on 2026-12-26 into the afternoon: none of the 12 waits
for a load below 0.9 reached it, and the pressure of input and output the kernel reports, read
every 30 s, was 67.6 percent of the last 10 s in median, 91.5 percent at the p95 and 94.5 percent
at most. 0.1.41 corrects a fault of security, and the coordinator decided that it does not wait
for a quiet disk. What stands here are the phases `benchmarks`, `crates` and `instances` of
`measure.py`, from 12:07 to 12:40; other processes used 0.02 to 0.08 processors during a run. The
full measurement follows on a quiet disk and is added below.

It is the first measurement with both programs as a user installs them: 0.1.40 from crates.io
(2,705,784 bytes) and 0.1.41 from its packaged crate, installed outside the checkout (2,712,704
bytes); the log names both with the first digits of their hashes and says "built alike"
(`research/2026-12-26-0.1.41/measurement-under-pressure/`). What changed on the way of a request:
the closing of the standard library runs after a page was stopped at a limit; the rest is refusals
before a preparation and an option that is off.

### Requests in 0.1.41

Three runs of the benchmark per program in turn, without the interface, the library dropped from
the page cache before every run. The lowest and the highest median and p95 of the three runs,
milliseconds, under the pressure named above.

| Measurement | Samples | 0.1.40 median | 0.1.40 p95 | 0.1.41 median | 0.1.41 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 6.917 to 6.997 | 7.660 to 11.367 | 6.957 to 7.094 | 7.827 to 10.442 |
| first request of a fresh process | 20 | 36.049 to 37.556 | 48.926 to 50.612 | 35.254 to 35.891 | 37.749 to 59.295 |
| request on a reused version, 7 lines | 5,000 | 0.147 to 0.198 | 0.181 to 0.223 | 0.169 to 0.182 | 0.221 to 0.246 |
| request after an edit, 7 lines | 300 | 6.229 to 6.305 | 8.925 to 9.374 | 6.146 to 6.223 | 7.192 to 9.218 |
| request after an edit, 59 lines | 300 | 7.851 to 8.020 | 8.775 to 10.376 | 7.905 to 8.104 | 8.935 to 11.254 |
| request after an edit, type error | 300 | 10.390 to 10.648 | 13.710 to 14.866 | 10.472 to 10.543 | 12.977 to 15.384 |
| request after an edit, 196 lines | 300 | 35.588 to 35.919 | 46.752 to 48.629 | 35.513 to 35.815 | 47.568 to 49.943 |
| request after an edit of a module, 101 lines | 300 | 24.710 to 25.016 | 32.897 to 81.562 | 24.758 to 24.919 | 34.300 to 34.659 |
| request fib(27) interpreted | 30 | 31.258 to 31.627 | 32.412 to 33.679 | 31.302 to 31.817 | 33.108 to 34.488 |
| request stopped by the step limit | 10 | 482.519 to 491.702 | 494.629 to 534.813 | 472.963 to 491.730 | 492.743 to 500.573 |
| form that stores a case (`sync_all`) | 300 | 167.165 to 211.928 | 199.733 to 268.426 | 133.283 to 233.704 | 156.012 to 437.192 |
| form for a case that is stored already | 300 | 0.402 to 0.441 | 0.762 to 0.806 | 0.413 to 0.446 | 0.545 to 0.771 |

- **The medians of ten rows overlap with those of 0.1.40, two lie lower and none higher:** the
  first request of a fresh process, 35.254 to 35.891 ms beside 36.049 to 37.556 ms, and the request
  after an edit of 7 lines, 6.146 to 6.223 ms beside 6.229 to 6.305 ms. Under this pressure neither
  is taken for a gain.
- **The form that stores a case shows the disk:** 133 to 234 ms with 0.1.41 and 167 to 212 ms with
  0.1.40, where both take 78 ms on a quiet disk. It waits for `sync_all`.
- **Of the eleven example programs one lies higher,** `collections.rs` with 1.036 to 1.080 ms beside
  1.021 to 1.028 ms, with the same steps; not looked into.

### A page of a project in 0.1.41

- **A project whose packages share the checks of the page, three runs:** later starts take 132.70
  to 133.91 ms in median, the request after a change of the page 6.76 to 6.94 ms, after a change of
  `Cargo.toml` 132.18 to 137.93 ms; the first start took 673 to 1,485 ms until the address was
  printed, on the loaded disk.
- **A project in which one package has other overflow checks, three runs:** later starts take
  246.08 to 250.55 ms in median, the request after a change of `Cargo.toml` 244.83 to 246.76 ms: as
  with 0.1.39 and 0.1.40.
- **The limit of memory of an analysis** (`--analysis-memory 4096`): the start of the server until
  the first answer of a page took 41.47 ms in median with it and 40.23 ms without, 20 starts in
  turn on the build of the checkout, while the review ran its suite on the machine (a load of 5 to
  6). Repeated on a quiet machine in the full measurement below
  (`research/2026-12-26-0.1.41/analysis-memory/`).

### The full measurement of 0.1.41, added on 2026-12-26

Measured from 17:32 to 19:15 on the quiet machine, after the measurement of 0.1.42. Every phase of
`measure.py` ran with both programs as installed from crates.io, 0.1.40 with 2,705,784 bytes and
0.1.41 with 2,712,784 bytes; the log says "built alike"
(`research/2026-12-26-0.1.41/measurement-full/`). 34 of 37 waits for a load below 0.9 reached it.
The three that did not each followed a phase of the measurement itself that had kept every processor
busy: the second and the third run of `endurance` began at a load of 1.16 and 1.81, the first run of
`interface` at 2.02 after the long run. Other processes used 0.02 to 0.13 processors during a run.
The pressure of input and output the kernel reports, read every 30 s through the whole run, was 0.2
percent of the last 10 s in median, 53.6 percent at the p95 and 70.2 percent at most. The lowest and
the highest median and p95 of three runs in turn, milliseconds; these numbers replace the ones above
for a comparison, which were taken under pressure.

| Measurement | Samples | 0.1.40 median | 0.1.40 p95 | 0.1.41 median | 0.1.41 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 6.969 to 7.285 | 7.711 to 11.144 | 6.867 to 7.103 | 7.636 to 9.402 |
| first request of a fresh process | 20 | 36.399 to 38.035 | 53.353 to 61.046 | 35.968 to 37.815 | 52.196 to 53.458 |
| request on a reused version, 7 lines | 5,000 | 0.148 to 0.159 | 0.183 to 0.224 | 0.171 to 0.209 | 0.225 to 0.250 |
| request after an edit, 7 lines | 300 | 6.208 to 6.281 | 7.045 to 9.018 | 6.250 to 6.358 | 8.758 to 9.268 |
| request after an edit, 59 lines | 300 | 7.816 to 8.042 | 8.941 to 11.622 | 7.932 to 8.034 | 8.963 to 11.137 |
| request after an edit, type error | 300 | 10.401 to 10.522 | 14.464 to 16.102 | 10.415 to 10.555 | 11.620 to 15.281 |
| request after an edit, 196 lines | 300 | 35.716 to 36.236 | 45.387 to 49.581 | 35.406 to 36.746 | 44.068 to 50.033 |
| request after an edit of a module, 101 lines | 300 | 24.640 to 24.861 | 33.356 to 33.851 | 24.686 to 24.908 | 33.240 to 33.709 |
| request fib(27) interpreted | 30 | 31.234 to 31.744 | 32.498 to 33.248 | 31.099 to 31.846 | 32.641 to 34.058 |
| request stopped by the step limit | 10 | 471.059 to 482.168 | 487.590 to 499.204 | 483.371 to 489.046 | 491.090 to 502.126 |
| form that stores a case (`sync_all`) | 300 | 78.121 to 89.461 | 78.983 to 101.140 | 78.106 to 211.394 | 79.029 to 245.138 |
| form for a case that is stored already | 300 | 0.415 to 0.440 | 0.681 to 0.772 | 0.425 to 0.448 | 0.700 to 0.766 |

- **The medians of ten rows overlap with those of 0.1.40, two lie higher.** The request stopped by
  the step limit takes 483.371 to 489.046 ms beside 471.059 to 482.168 ms, about 1.5 percent more;
  fib(27) overlaps. The rounds in turn of 0.1.42 show the interpreter of 0.1.41 about 1 percent
  slower than the one of 0.1.40 (M16 of the inventory), and this row leans the same way.
- **The request on a reused version shows no difference of the programs:** it lies higher with
  0.1.41 here, 0.171 to 0.209 ms beside 0.148 to 0.159 ms, and the same program of 7 lines, asked in
  the table of the examples of the same runs, lies the other way round, 0.148 to 0.172 ms with
  0.1.41 beside 0.172 to 0.198 ms. In the measurement of 0.1.42 the same installed 0.1.41 took 0.147
  to 0.197 ms. The row moves between two levels from run to run (M5 of the inventory).
- **The form that stores a case shows the disk in one run of each program:** a median of 211.394 ms
  in the second run of 0.1.41 and of 89.461 ms in the third of 0.1.40, where the other runs take
  78.1 ms. It waits for `sync_all`.
- **Of the eleven example programs three lie outside:** `collections.rs` and `math.rs` lower with
  0.1.41, 1.030 to 1.037 ms beside 1.043 to 1.075 ms and 3.234 to 3.246 ms beside 3.279 to 3.300 ms,
  and `integers.rs` higher, 8.624 to 9.245 ms beside 8.499 to 8.542 ms, each with the same steps (M5
  of the inventory).
- **The first start with an empty cache folder** takes 14.70 to 14.81 s with 0.1.41 and 14.30 to
  14.92 s with 0.1.40, three starts each in turn.
- **`endurance`, three runs:** a preparation of 196 lines takes 35.3 to 35.7 ms in median with one
  client and 35.6 to 35.7 ms with four clients on four pages on a quiet machine, and 99.1 to 101.7
  ms while every processor is busy. After 5,001 preparations of one client the analysis process
  holds 61.9 to 63.9 MiB of anonymous memory.
- **24 pages, each asked once and edited twice, with the interface:** the server holds 43.5 MiB of
  anonymous memory at the end with both programs, the analysis process 134.9 MiB with 0.1.41 and
  132.3 MiB with 0.1.40.
- **The long run of `measure.py`, four clients on four pages,** 100,000 preparations with 0.1.41 and
  20,000 with 0.1.40: after 20,000 the analysis processes hold 321.1 MiB of anonymous memory (the server counted in, see the correction of 2026-12-27 in 0.1.44) where
  0.1.40 holds 331.9 MiB, and 364.1 MiB after 100,000 (M1 of the inventory).
- **The playground, three runs of 15 sessions:** a save until the preview shows it takes 21.8 to
  21.9 ms in median; both processes of a session hold 148.3 to 163.3 MiB after 200 saves.
- **A project with a crate, three runs:** the first start prepares the dependencies in 398 to 431
  ms, later starts take 123 to 125 ms; the request after a change of the page takes 6.80 to 6.91 ms
  in median, after a change of `Cargo.toml` 132.6 to 133.6 ms. With one package of other overflow
  checks later starts take 246.32 to 255.71 ms and the request after a change of `Cargo.toml` 244.51
  to 246.90 ms.
- **The limit of memory of an analysis on a quiet machine** (`--analysis-memory 4096`): the start of
  the server until the first answer of a page took 42.69 ms in median with it and 41.42 ms without,
  20 starts in turn with the installed 0.1.42, whose way on Linux is the one of 0.1.41
  (`research/2026-12-26-0.1.41/analysis-memory/price-quiet.txt`). About 1.3 ms per start of a
  server, as under load.

## 0.1.40

**Corrected after the publication:** the numbers of this section compare builds of checkouts.
The installed programs, asked afterwards in 15 rounds in turn, took 32.185 ms (0.1.38), 31.485 ms
(0.1.39) and 31.758 ms (0.1.40) for fib(27): with 16 units every build lands somewhere within
about 2.5 percent, and the loss named below was one of the build of the checkout of 0.1.39, not
of the program users installed (changelog, "Publication of 0.1.40").

Measured on 2026-12-25 and 2026-12-26 on the Linux machine described under 0.0.3, with the same
toolchain as 0.1.39, on a quiet machine. What changed: no line of the program; its release build
is one unit (`codegen-units = 1`) where it was cut into 16. For the first time the two programs of
a measurement are built the same way: every phase of `measure.py` ran on the release build of
`c674ffa8`, whose program is the one of the tag, against the release build of the checkout of
0.1.38 (`e5876431`), from 21:04 to 22:38: all 37 waits for a load below 0.9 reached it, the longest
after 115 s, and other processes used 0.01 to 0.04 processors during a run, counted in every phase
now (see the changelog). The pressure of input and output the kernel reports, read every 30 s, was
0.1 percent of the last 10 s in median, 38.9 percent at the p95 and 71.9 percent at most. The same
against the release build of 0.1.39 (`4dfd9470`, 3,081,352 bytes) ran from 00:25 to 02:05: all 38
waits reached the load, the longest after 185 s; one run of the phase `reread` was repeated,
because other processes had used 1.41 processors during it, and other processes used 0.02 to 0.04
processors during the runs that were kept; the pressure was 0.1 percent in median, 40.7 percent at
the p95 and 68.9 percent at most (`research/2026-12-25-0.1.40/`).

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-25 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with `codegen-units = 1`, binary of 2,705,688 bytes, the build of the commit `c674ffa8` |
| Compared with | the release builds of the checkouts of 0.1.38 (`e5876431`, 3,036,104 bytes) and of 0.1.39 (`4dfd9470`, 3,081,352 bytes), cargo defaults |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | all 37 and all 38 waits for a load below 0.9 reached it; other processes used 0.01 to 0.04 processors during the runs that were kept; in the second measurement one run of `reread` was repeated |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

### Requests in 0.1.40

Three runs of the benchmark per program in turn, without the interface, the library dropped from
the page cache before every run. The lowest and the highest median and p95 of the three runs,
milliseconds.

| Measurement | Samples | 0.1.38 median | 0.1.38 p95 | 0.1.40 median | 0.1.40 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 6.955 to 7.089 | 7.686 to 11.188 | 7.049 to 7.577 | 8.001 to 9.904 |
| first request of a fresh process | 20 | 36.181 to 43.890 | 51.057 to 61.108 | 35.597 to 44.195 | 50.947 to 55.521 |
| request on a reused version, 7 lines | 5,000 | 0.160 to 0.184 | 0.209 to 0.239 | 0.190 to 0.197 | 0.227 to 0.234 |
| request after an edit, 7 lines | 300 | 6.171 to 6.234 | 6.761 to 9.340 | 6.080 to 6.322 | 7.052 to 9.504 |
| request after an edit, 59 lines | 300 | 7.810 to 8.056 | 9.233 to 10.997 | 7.909 to 7.914 | 8.829 to 19.594 |
| request after an edit, type error | 300 | 10.374 to 10.582 | 11.533 to 12.017 | 10.464 to 10.625 | 11.568 to 13.794 |
| request after an edit, 196 lines | 300 | 35.543 to 36.896 | 45.275 to 50.656 | 35.370 to 35.937 | 43.212 to 48.640 |
| request after an edit of a module, 101 lines | 300 | 24.566 to 25.006 | 32.645 to 34.363 | 24.746 to 24.852 | 26.301 to 34.802 |
| request fib(27) interpreted | 30 | 31.138 to 32.143 | 32.538 to 42.855 | 31.251 to 31.602 | 32.593 to 32.647 |
| request stopped by the step limit | 10 | 476.649 to 487.668 | 489.447 to 519.144 | 476.515 to 482.145 | 484.635 to 494.499 |
| form that stores a case (`sync_all`) | 300 | 78.093 to 78.177 | 78.975 to 89.184 | 78.085 to 78.101 | 79.206 to 89.947 |
| form for a case that is stored already | 300 | 0.408 to 0.438 | 0.640 to 0.777 | 0.415 to 0.436 | 0.659 to 0.716 |

- **The medians of eleven rows overlap with those of 0.1.38,** among them fib(27), 31.251 to
  31.602 ms beside 31.138 to 32.143 ms, and the request stopped by the step limit, 476.515 to
  482.145 ms beside 476.649 to 487.668 ms: the two rows in which 0.1.39 lay 3.9 and 2.5 percent
  higher, build against build.
- **One row lies higher: the request on a reused version of 7 lines,** 0.190 to 0.197 ms beside
  0.160 to 0.184 ms. Of the eleven example programs two lie higher, `shapes.rs` with 0.372 to
  0.396 ms beside 0.346 to 0.369 ms and `integers.rs` with 8.563 to 8.638 ms beside 8.331 to
  8.476 ms, and the list read from the store, 0.392 to 0.404 ms beside 0.373 to 0.390 ms. Looked
  into with 15 rounds in turn per program, the three builds one after another in every round, the
  median of the rounds: the page of 7 lines 0.345 ms with 0.1.38, 0.344 ms with 0.1.39 and
  0.345 ms with 0.1.40; `shapes.rs` 0.538, 0.539 and 0.540 ms; `math.rs` 3.406, 3.372 and
  3.400 ms; `integers.rs` 8.723, 8.772 and 8.857 ms. So three of the four are the same, and
  `integers.rs` is 1.5 percent slower built as one unit than 0.1.38 and 1.0 percent slower than
  0.1.39, inside the spread of its rounds (8.648 to 9.116, 8.678 to 8.925 and 8.735 to 9.475 ms).
  One unit gives fib(27) and the step limit the speed of 0.1.38 back and does not make every
  program faster (`interpreter-speed/rounds-7-pages.txt`).

Against the release build of 0.1.39:

| Measurement | Samples | 0.1.39 median | 0.1.39 p95 | 0.1.40 median | 0.1.40 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.019 to 7.049 | 7.827 to 7.840 | 7.042 to 7.219 | 7.967 to 8.006 |
| first request of a fresh process | 20 | 37.140 to 39.416 | 47.076 to 59.883 | 36.040 to 46.635 | 49.816 to 59.186 |
| request on a reused version, 7 lines | 5,000 | 0.163 to 0.183 | 0.215 to 0.227 | 0.159 to 0.207 | 0.209 to 0.262 |
| request after an edit, 7 lines | 300 | 6.153 to 6.313 | 7.138 to 8.637 | 6.229 to 6.333 | 6.976 to 8.897 |
| request after an edit, 59 lines | 300 | 7.936 to 8.083 | 9.190 to 11.022 | 7.912 to 8.060 | 9.032 to 11.495 |
| request after an edit, type error | 300 | 10.352 to 10.613 | 11.123 to 15.514 | 10.316 to 10.501 | 11.000 to 11.784 |
| request after an edit, 196 lines | 300 | 35.883 to 36.007 | 47.265 to 49.326 | 35.720 to 35.817 | 43.931 to 49.109 |
| request after an edit of a module, 101 lines | 300 | 24.629 to 24.805 | 33.080 to 33.883 | 24.552 to 24.939 | 32.611 to 34.918 |
| request fib(27) interpreted | 30 | 31.692 to 32.241 | 32.830 to 36.758 | 31.089 to 31.117 | 32.559 to 32.773 |
| request stopped by the step limit | 10 | 486.391 to 491.181 | 493.962 to 506.474 | 472.841 to 477.433 | 484.453 to 490.227 |
| form that stores a case (`sync_all`) | 300 | 67.156 to 78.110 | 78.979 to 79.062 | 77.784 to 78.124 | 78.990 to 79.306 |
| form for a case that is stored already | 300 | 0.415 to 0.457 | 0.743 to 0.777 | 0.419 to 0.443 | 0.524 to 0.791 |

- **Three rows lie lower with 0.1.40 and none higher:** fib(27), 31.089 to 31.117 ms beside 31.692
  to 32.241 ms, the request stopped by the step limit, 472.841 to 477.433 ms beside 486.391 to
  491.181 ms, and the request after an edit of 196 lines, 35.720 to 35.817 ms beside 35.883 to
  36.007 ms. This is the loss of 0.1.39, given back.
- **Of the eleven example programs two lie higher than with 0.1.39:** `system.rs`, whose steps
  differ from run to run, with 0.495 to 0.519 ms beside 0.480 to 0.487 ms, and `math.rs` with 3.232
  to 3.250 ms beside 3.115 to 3.219 ms; against 0.1.38 `math.rs` overlapped, and in the 15 rounds
  in turn it took 3.400 ms beside 3.372 ms of 0.1.39, 0.8 percent more.
- **The first start with an empty cache folder** takes 14.49 to 14.79 s with 0.1.40 and 14.69 to
  14.85 s with 0.1.38, three starts each in turn; in the second measurement 14.49 to 14.79 s
  beside 14.64 to 14.83 s with 0.1.39.
- **`endurance`, three runs:** a preparation of 196 lines takes 35.3 to 35.6 ms in median with one
  client and 35.5 to 35.7 ms with four clients on four pages on a quiet machine, and 97.9 to
  101.7 ms while every processor is busy.
- **24 pages, each asked once and edited twice, with the interface:** the server holds 43.5 MiB of
  anonymous memory at the end with both programs, the analysis process 135.1 MiB with 0.1.40 and
  135.7 MiB with 0.1.38.
- **The long run of `measure.py`, four clients on four pages,** 100,000 preparations with 0.1.40
  and 20,000 with 0.1.38: after 100,000 the four analysis processes of 0.1.40 hold 75.0, 73.4,
  73.5 and 93.2 MiB of anonymous memory, 343.5 MiB with the server; after 20,000 those of 0.1.38
  hold 92.9, 73.9, 73.0 and 93.1 MiB, 361.0 MiB with the server. In the second measurement those of 0.1.40
  hold 92.4, 93.4, 92.2 and 87.0 MiB after 100,000, 393.4 MiB with the server, and those of 0.1.39 72.7,
  65.3, 57.0 and 86.9 MiB after 20,000: the same program, 50 MiB apart between two runs (M1 of the
  inventory: the steps of about 19 MiB come at another moment in every run).
- **The playground, three runs of 15 sessions:** a save until the preview shows it takes 20.8 to
  21.1 ms in median, and 21.5 to 21.7 ms in the second measurement; both processes of a session
  hold 147.6 to 162.6 MiB after 200 saves.

### A page of a project in 0.1.40

- **A project whose packages share the checks of the page, three runs:** the first start prepares
  the dependencies in 425 to 429 ms, later starts in 125 to 128 ms; the request after a change of
  the page takes 6.86 to 6.96 ms in median, after a change of `Cargo.toml` 131.8 to 132.2 ms.
- **A project in which one package has other overflow checks, three runs:** the first start takes
  707.99 to 805.61 ms until the address is printed, later starts 243.77 to 249.33 ms in median, the
  request after a change of the page 6.82 to 6.97 ms, after a change of `Cargo.toml` 245.94 to
  246.79 ms: as with 0.1.39.

### The build and the installation in 0.1.40

- **The build of the program** takes 23.5 s from an empty target directory where the build of
  0.1.39 took 16.9 s, one run each on the quiet machine.
- **An installation** with `cargo install --locked --path` into an empty directory, with an empty
  target directory, three times each in turn: 24.2 to 24.4 s with 0.1.40 and 17.1 to 17.5 s with
  0.1.39, 7 s or 41 percent more. The crate as packaged installs in 24.5 s outside the checkout,
  and its first start with an empty cache folder prints the address after 14.9 s
  (`research/2026-12-25-0.1.40/installation.txt`). The one-line installer downloads the crate
  before the same build; its time with 0.1.40 is in the changelog, under the publication.
- **Added on 2026-12-26, on a Mac** (M5 Max, `aarch64-apple-darwin`, on mains power, with other
  work on the machine and no quiet run for reference; `research/2026-12-25-0.1.40/mac-published/`):
  `cargo install --locked`, four paired installations each, the downloads warm, took 11.326 s with
  0.1.39 and 15.477 s with 0.1.40 in median, 4.157 s or 36.7 percent more. fib(27), 120 requests
  each to the two installed programs, took 21.637 ms with 0.1.39 and 20.668 ms with 0.1.40 in
  median, 22.945 and 21.909 ms at the p95: 4.1 percent less with one unit.

## 0.1.39

Measured on 2026-12-25 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.38, on a quiet machine, right after `testctl.py full`: all 12 waits for a load below 0.9 reached
it, the longest after 35 s, and other processes used 0.03 to 0.45 processors during a run. The
pressure of input and output the kernel reports, read every 30 s, was 0.9 percent of the last 10 s
in median and 55.6 percent at most, in moments when a run read the library it had dropped from the
page cache. What changed on the way of a request: nothing for a project whose packages share the
overflow checks of the page; for one whose packages differ, cargo is asked once per preparation of
the dependencies for the identity it gives each crate in a build, and starts no compiler for it. The
phases `benchmarks`, `crates` and `instances` of `measure.py` ran against 0.1.38 as installed from
crates.io, from 15:50 to 16:07, on the release build of `4dfd9470`, whose program is the one of the
tag. The phases `crates` and `instances` measure the new program alone, so they ran once more from
16:10 to 16:11 on the release build of `e5876431`, the program of 0.1.38
(`research/2026-12-25-0.1.39/measurement/`, there `older-0.1.38-build/`).

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-25 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 3,081,352 bytes, the build of the commit `4dfd9470` |
| Compared with | `rusterpret` 0.1.38 as installed from crates.io, 3,036,296 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | all 12 waits for a load below 0.9 reached it; other processes used 0.03 to 0.45 processors during a run; no run was repeated |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

### Requests in 0.1.39

Three runs of the benchmark per program in turn, without the interface, the library dropped from
the page cache before every run. The lowest and the highest median and p95 of the three runs,
milliseconds.

| Measurement | Samples | 0.1.38 median | 0.1.38 p95 | 0.1.39 median | 0.1.39 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.127 to 7.586 | 7.726 to 10.107 | 7.029 to 7.614 | 7.871 to 10.873 |
| first request of a fresh process | 20 | 37.561 to 38.710 | 40.800 to 60.001 | 37.694 to 39.608 | 51.813 to 62.215 |
| request on a reused version, 7 lines | 5,000 | 0.160 to 0.163 | 0.194 to 0.223 | 0.149 to 0.181 | 0.177 to 0.230 |
| request after an edit, 7 lines | 300 | 6.284 to 6.349 | 7.318 to 8.985 | 6.179 to 6.246 | 8.392 to 9.215 |
| request after an edit, 59 lines | 300 | 7.790 to 8.033 | 8.583 to 9.089 | 7.934 to 7.973 | 9.000 to 10.945 |
| request after an edit, type error | 300 | 10.397 to 10.475 | 11.384 to 14.649 | 10.381 to 10.471 | 11.826 to 15.251 |
| request after an edit, 196 lines | 300 | 35.289 to 35.610 | 43.203 to 47.128 | 35.655 to 36.062 | 45.438 to 48.703 |
| request after an edit of a module, 101 lines | 300 | 24.771 to 24.943 | 33.921 to 34.040 | 24.786 to 24.819 | 33.597 to 34.239 |
| request fib(27) interpreted | 30 | 31.762 to 31.955 | 32.996 to 33.581 | 31.993 to 32.148 | 32.905 to 38.998 |
| request stopped by the step limit | 10 | 479.142 to 485.841 | 489.443 to 500.221 | 481.632 to 494.895 | 500.155 to 523.376 |
| form that stores a case (`sync_all`) | 300 | 77.749 to 78.125 | 78.873 to 78.996 | 67.697 to 78.084 | 78.898 to 79.050 |
| form for a case that is stored already | 300 | 0.425 to 0.438 | 0.739 to 0.778 | 0.421 to 0.436 | 0.754 to 0.770 |

- **The medians of nine rows overlap with those of 0.1.38, one lies lower and two lie higher with
  0.1.39.** Lower: the request after an edit of 7 lines, 6.179 to 6.246 ms beside 6.284 to 6.349 ms.
  Higher: the request after an edit of 196 lines, 35.655 to 36.062 ms beside 35.289 to 35.610 ms,
  and fib(27), 31.993 to 32.148 ms beside 31.762 to 31.955 ms, 0.04 to 0.77 ms and 0.04 to 0.39 ms
  more, about 1 and 0.7 percent. Neither was looked into, and the cause is open (M13 of the
  inventory). For the size alone, not as an explanation, since both programs ran in the same
  window: the build of 0.1.38 took 35.376 to 35.884 ms and 30.232 to 31.088 ms in these two rows in
  the morning. Native fib(27) in the process of the test
  overlaps, 0.535 to 0.547 ms in the runs of 0.1.39 beside 0.523 to 0.556 ms in those of 0.1.38.
- **Repeated from 18:08 to 18:22, the phase `benchmarks` alone,** all 6 waits reached, other
  processes at 0.03 to 0.04 processors (`repeated/` in the folder of the measurement): the request
  after an edit of 196 lines overlaps, 35.483 to 35.874 ms beside 35.446 to 35.643 ms, and fib(27)
  overlaps by 0.05 ms, 31.783 to 32.417 ms beside 31.140 to 31.830 ms. Two rows that overlapped in
  the first measurement lie higher in this one: the request stopped by the step limit, 486.584 to
  486.645 ms beside 472.075 to 484.745 ms, and the process start, 7.282 to 7.464 ms beside 6.969 to
  7.071 ms. In both measurements the two requests that only interpret lean higher with 0.1.39, by
  1 percent at most; whether that is the program is open and is narrowed down in the next version
  (M13).
- **Corrected on 2026-12-26, after the publication of 0.1.40:** what follows holds for the two
  builds of the checkouts. As installed from crates.io, 0.1.39 took 31.485 ms for fib(27) and 0.1.38
  32.185 ms, the median of 15 rounds in turn: the installed 0.1.39 was not slower (changelog of
  0.1.40, "Publication").
- **Added on 2026-12-26, the cause:** with both programs built the same way, as release builds of
  their checkouts, 0.1.39 took 31.998 ms for fib(27) where 0.1.38 took 31.279 ms, the median of 15
  rounds in turn, and 482.641 ms beside 475.868 ms at the step limit. No line of the interpreter
  differs between the two; the new code of the preparation had moved how the compiler cuts the
  program into the 16 units of a release build. Built as one unit, 0.1.39 and 0.1.38 took
  31.374 and 31.336 ms. 0.1.40 is built as one unit (see there). The numbers of the table above compare the
  build of the checkout of 0.1.39 with 0.1.38 as installed, two builds that differ, which is why
  they showed less (`research/2026-12-25-0.1.40/interpreter-speed/`).
- **Of the eleven example programs two lie lower and none higher,** with the same steps:
  `abstractions.rs`, 0.377 to 0.381 ms beside 0.383 to 0.392 ms, and `math.rs`, 3.196 to 3.244 ms
  beside 3.259 to 3.310 ms.
- **The binary is 45,056 bytes larger** than that of 0.1.38 as installed.

### A page of a project in 0.1.39

Three runs each, milliseconds; a start is measured until the address is printed, the lowest and the
highest value of the three runs. "0.1.38" is the release build of `e5876431`, measured three
minutes after 0.1.39 with the same `measure.py`.

| Measurement | Samples | 0.1.38 | 0.1.39 |
| --- | ---: | ---: | ---: |
| packages share the checks of the page (`crates`): first start | 1 | 405.16 to 1,675.66 | 421.49 to 450.17 |
| later starts, median | 4 | 131.63 to 133.90 | 132.63 to 134.36 |
| an unchanged request, median | 2,000 | 0.42 to 0.44 | 0.42 to 0.51 |
| request after a change of the page, median | 200 | 6.83 to 6.99 | 6.77 to 6.92 |
| request after a change of `Cargo.toml`, median | 20 | 131.50 to 132.50 | 131.34 to 132.71 |
| one package with other overflow checks (`instances`): first start | 1 | 587.78 to 602.33 | 701.35 to 723.14 |
| later starts, median | 4 | 129.74 to 131.28 | 244.17 to 245.90 |
| an unchanged request, median | 2,000 | 0.43 to 0.44 | 0.42 to 0.55 |
| request after a change of the page, median | 200 | 6.86 to 6.92 | 6.75 to 6.96 |
| request after a change of `Cargo.toml`, median | 20 | 130.24 to 131.21 | 243.12 to 244.29 |

- **A project whose packages share the checks of the page pays nothing** for the choice of the
  exporter: every row overlaps. The first of the three first starts of 0.1.38 took 1,675.66 ms, the
  other two 405.16 and 429.34 ms; it was not looked into.
- **A project in which one package has other overflow checks pays about 113 ms per preparation of
  the dependencies** for the call that asks cargo for the identities: later starts take 244.17 to
  245.90 ms beside 129.74 to 131.28 ms, the request after a change of `Cargo.toml` 243.12 to
  244.29 ms beside 130.24 to 131.21 ms, the first start 701.35 to 723.14 ms beside 587.78 to
  602.33 ms. A request after a change of the page and an unchanged request pay nothing. This is the
  number M12 of the inventory asked for: the program is `examples/crates` with
  `[profile.dev.package.strsim] overflow-checks = false`, one dependency; a project with more
  packages was not measured.
- **The two programs do not do the same work in the second half of the table:** 0.1.38 chose the
  exporter of a shared instance otherwise than 0.1.39 and answered such an instance differently from
  start to start. The difference is the price of the call, not a loss of speed in the same work.

## 0.1.38

Measured on 2026-12-25 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.37, on a quiet machine: a restart at 05:31 had ended the daily check of the system, all 9 waits
for a load below 0.9 reached it, the longest after 30 s, and other processes used 0.03 to 0.45
processors during a run. The pressure of input and output the kernel reports, read every 30 s, was
2.1 percent of the last 10 s in median and 42.2 percent at most, in moments when a run read the
library it had dropped from the page cache. What changed on the way of a request: nothing for a
project whose packages share the overflow checks of the page; for one whose packages differ, the
compiler is asked for the instances each crate exports. The phases `benchmarks` and `crates` of
`measure.py` ran against 0.1.37 as installed from crates.io, from 08:40 to 08:54, on the release
build of `e5876431`, whose program is the one of the tag (`research/2026-12-24-0.1.38/measurement/`).

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-25 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 3,036,104 bytes, the build of the commit `e5876431` |
| Compared with | `rusterpret` 0.1.37 as installed from crates.io, 2,952,240 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | all 9 waits for a load below 0.9 reached it; other processes used 0.03 to 0.45 processors during a run; no run was repeated |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

### Requests in 0.1.38

Three runs of the benchmark per program in turn, without the interface, the library dropped from
the page cache before every run. The lowest and the highest median and p95 of the three runs,
milliseconds.

| Measurement | Samples | 0.1.37 median | 0.1.37 p95 | 0.1.38 median | 0.1.38 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 6.752 to 7.336 | 10.373 to 11.021 | 7.122 to 7.142 | 7.766 to 9.073 |
| first request of a fresh process | 20 | 35.607 to 37.700 | 46.288 to 51.981 | 37.050 to 49.078 | 58.654 to 59.400 |
| request on a reused version, 7 lines | 5,000 | 0.146 to 0.169 | 0.182 to 0.230 | 0.161 to 0.189 | 0.203 to 0.241 |
| request after an edit, 7 lines | 300 | 6.129 to 6.334 | 7.866 to 20.316 | 6.134 to 6.300 | 8.635 to 9.441 |
| request after an edit, 59 lines | 300 | 7.880 to 7.996 | 8.789 to 11.268 | 7.867 to 7.975 | 9.022 to 11.609 |
| request after an edit, type error | 300 | 10.423 to 10.568 | 11.734 to 25.377 | 10.391 to 10.432 | 11.078 to 14.910 |
| request after an edit, 196 lines | 300 | 35.474 to 35.578 | 45.376 to 46.983 | 35.376 to 35.884 | 44.233 to 49.116 |
| request after an edit of a module, 101 lines | 300 | 24.765 to 24.943 | 33.476 to 34.668 | 24.664 to 24.818 | 31.752 to 33.239 |
| request fib(27) interpreted | 30 | 31.199 to 31.603 | 32.820 to 37.698 | 30.232 to 31.088 | 31.599 to 32.729 |
| request stopped by the step limit | 10 | 468.910 to 487.772 | 494.761 to 498.330 | 475.254 to 480.590 | 482.513 to 487.034 |
| form that stores a case (`sync_all`) | 300 | 67.107 to 67.132 | 78.274 to 78.911 | 67.122 to 67.154 | 78.471 to 78.576 |
| form for a case that is stored already | 300 | 0.398 to 0.442 | 0.758 to 0.809 | 0.438 to 0.441 | 0.759 to 0.795 |

- **The medians of eleven rows overlap with those of 0.1.37, and one lies lower with 0.1.38:**
  fib(27), 30.232 to 31.088 ms beside 31.199 to 31.603 ms. Native fib(27) in the process of the
  test, which runs no code of Rusterpret, lies higher in the same runs, 0.662 to 0.669 ms beside
  0.633 to 0.649 ms, so this is no gain of 0.1.38 (M5 of the inventory). No row lies higher.
- **Of the eleven example programs none lies outside,** with the same steps.
- **The binary is 83,864 bytes larger** than that of 0.1.37; the analysis of the instances each crate
  exports is new code, no other cause is claimed.

### A page of a project in 0.1.38

- **The phase `crates`, three runs of the new program,** a project whose packages share the
  settings of the page: the first start prepares the dependencies in 383 to 611 ms, later starts in
  121 to 124 ms; the request after a change of the page takes 6.92 to 6.95 ms in median, after a
  change of `Cargo.toml` 127.8 to 128.7 ms, where 0.1.37 took 132.1 to 133.2 ms on the evening of
  2026-12-24; an unchanged request 0.44 to 0.54 ms.
- **A project whose packages have other overflow checks** was not measured: such a project was
  refused with 501 up to 0.1.37, so there is nothing to compare with, and its price, the compiler
  asked for the instances each crate exports in a build folder of its own, is open (M12 of the
  inventory).

### The full measurement of 0.1.38, added on 2026-12-25

Measured from 16:30 to 18:06 on the quiet machine. Every phase of `measure.py` ran against 0.1.37
as installed from crates.io, on the release build of `e5876431`, whose program is the one of the
tag, a binary of 3,036,104 bytes (`research/2026-12-24-0.1.38/measurement-full/`). All 34 waits for
a load below 0.9 reached it, the longest after 135 s. Other processes used 0.03 to 0.46 processors
during a run of the phases up to `long` and of `crates`. In the three runs of `interface` and of
`playground` `measure.py` counted 0.95 to 1.02 processors as used by others; both phases were run
again from 18:23 to 18:27 with the same count, 0.96 to 1.01, while the list of processes showed
no other work, so the count is one of the measurement and not of another program. Why it counts
so was not looked into (`repeated/`). The pressure of input and output the kernel reports, read
every 30 s through the whole run, was 0.1 percent of the last 10 s in median, 43.5 percent at the
p95 and 77.5 percent at most, in moments when a run read the library it had dropped from the page
cache. The lowest and the highest median and p95 of three runs in turn, milliseconds; these
numbers stand beside the ones above, which were taken on a quiet machine as well.

| Measurement | Samples | 0.1.37 median | 0.1.37 p95 | 0.1.38 median | 0.1.38 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.329 to 7.532 | 7.885 to 11.029 | 7.033 to 7.534 | 8.212 to 10.548 |
| first request of a fresh process | 20 | 37.635 to 37.808 | 50.510 to 56.503 | 37.178 to 44.109 | 51.383 to 60.904 |
| request on a reused version, 7 lines | 5,000 | 0.176 to 0.187 | 0.232 to 0.245 | 0.170 to 0.198 | 0.220 to 0.254 |
| request after an edit, 7 lines | 300 | 6.171 to 6.256 | 7.843 to 9.345 | 6.227 to 6.358 | 9.396 to 9.657 |
| request after an edit, 59 lines | 300 | 7.803 to 7.954 | 9.885 to 11.166 | 7.964 to 7.976 | 11.416 to 11.576 |
| request after an edit, type error | 300 | 10.446 to 10.585 | 11.508 to 14.637 | 10.412 to 10.612 | 11.478 to 14.798 |
| request after an edit, 196 lines | 300 | 35.674 to 35.928 | 45.602 to 47.815 | 35.700 to 35.996 | 46.077 to 48.457 |
| request after an edit of a module, 101 lines | 300 | 24.748 to 25.040 | 33.849 to 34.213 | 24.873 to 25.100 | 32.985 to 35.054 |
| request fib(27) interpreted | 30 | 30.852 to 33.396 | 32.373 to 38.930 | 31.188 to 31.475 | 32.391 to 33.357 |
| request stopped by the step limit | 10 | 479.547 to 510.676 | 488.802 to 532.450 | 478.779 to 479.909 | 486.494 to 495.580 |
| form that stores a case (`sync_all`) | 300 | 77.940 to 78.142 | 78.890 to 79.084 | 78.014 to 78.185 | 78.903 to 79.126 |
| form for a case that is stored already | 300 | 0.433 to 0.439 | 0.756 to 0.781 | 0.408 to 0.435 | 0.616 to 0.754 |

- **The medians of eleven rows overlap with those of 0.1.37.** The request after an edit of 59
  lines lies higher with 0.1.38, 7.964 to 7.976 ms beside 7.803 to 7.954 ms; in the measurement of
  the morning the two overlapped, 7.867 to 7.975 ms beside 7.880 to 7.996 ms, so the two together
  show no difference of the programs. fib(27), which lay lower with 0.1.38 in the morning,
  overlaps here.
- **Of the eleven example programs two lie outside,** both higher with 0.1.38: `abstractions.rs`
  with 0.380 to 0.384 ms beside 0.373 to 0.379 ms, with the same steps, and `system.rs` with 0.488
  to 0.524 ms beside 0.476 to 0.485 ms, whose steps differ from run to run. In the morning none
  lay outside (M5 of the inventory).
- **The first start with an empty cache folder** takes 14.12 to 14.63 s with 0.1.38 and 14.37 to
  14.56 s with 0.1.37, three starts each in turn.
- **`endurance`, three runs:** a preparation of 196 lines takes 35.3 to 35.5 ms in median with one
  client and 35.7 ms with four clients on four pages on a quiet machine, and 98.4 to 101.7 ms
  while every processor is busy. After 5,001 preparations of one client the analysis process holds
  62.6 to 63.6 MiB of anonymous memory.
- **24 pages, each asked once and edited twice, with the interface:** the server holds 43.5 MiB of
  anonymous memory at the end with both programs, the analysis process 131.3 MiB with 0.1.38 and
  130.7 MiB with 0.1.37.
- **The long run of `measure.py`, four clients on four pages,** 100,000 preparations with 0.1.38
  and 20,000 with 0.1.37: after 20,000 the analysis processes hold 345.5 MiB of anonymous memory (the server counted in, see the correction of 2026-12-27 in 0.1.44)
  where 0.1.37 holds 303.8 MiB, and 358.4 MiB after 100,000, where 0.1.37 held 383.2 MiB on
  2026-12-24. The anonymous memory of an analysis process moves in steps of about 19 MiB, most
  readings near 53, 73 and 92 MiB and single ones between two steps: after 20,000 the four of 0.1.37 stood at 73.2, 72.8, 59.8 and 72.4 MiB and
  the four of 0.1.38 at 72.8, 83.2, 73.9 and 92.1 MiB, one of them at 91.8 MiB from the first
  reading on; after 100,000 those of 0.1.38 stood at 73.2, 92.5, 74.1 and 92.5 MiB. One run each
  does not show whether 0.1.38 reaches a step sooner: with 0.1.37 three of four stood at the
  highest step after 100,000 on 2026-12-24 (M1 of the inventory).
- **The playground, three runs of 15 sessions:** a save until the preview shows it takes 20.8 to
  20.9 ms in median, where 0.1.37 took 22.0 to 22.2 ms on 2026-12-24; both processes of a session
  hold 147.6 to 163.1 MiB after 200 saves. Run again: 20.8 to 20.9 ms and 148.0 to 162.3 MiB.
- **A project with a crate, three runs:** the first start prepares the dependencies in 422 to 450
  ms, later starts in 124 to 125 ms, where 0.1.37 took 123 to 124 ms; the request after a change of
  the page takes 6.87 to 6.93 ms in median, after a change of `Cargo.toml` 131.0 to 132.1 ms, where
  0.1.37 took 132.1 to 133.2 ms.

## 0.1.37

Measured on 2026-12-24 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.36. What changed on the way of a request: a request after a change of the manifest or of a
configuration of cargo asks `cargo config get --show-origin` once more and writes the snapshot;
a request after a change of a page does not. **This measurement did not run on a quiet machine,
and it is not the full measurement of the release.** The system's daily check of its files
(`aide`) ran and loaded the disk (the pressure of input and output the kernel reports was 58 to
65 percent at the end), and none of the 9 waits for a load below 0.9 reached it. The phases
`benchmarks` and `crates` of `measure.py` ran against 0.1.36 as installed from crates.io, from
05:54 to 06:22, on the release build of `3760904c`, whose program is the one of the tag
(`research/2026-12-24-0.1.37/measurement/`). The two programs ran in turn, so the disk weighed on
both alike: **the medians can be compared, the p95 and the highest values cannot.** During the
first run of the older program the tests of another branch ran on the same machine for a few
minutes; other processes used 0.16 processors in that run. The full measurement, taken the same
evening without `aide`, is the last part of this section.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-10 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 2,951,976 bytes, the build of the commit `3760904c` |
| Compared with | `rusterpret` 0.1.36 as installed from crates.io, 2,875,848 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | none of the 9 waits for a load below 0.9 reached it, the load was 1.29 to 1.87 when a run began; other processes used 0.05 to 0.23 processors during a run; no run was repeated |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

### Requests in 0.1.37

Three runs of the benchmark per program in turn, without the interface, the library dropped from
the page cache before every run. The lowest and the highest median and p95 of the three runs,
milliseconds.

| Measurement | Samples | 0.1.36 median | 0.1.36 p95 | 0.1.37 median | 0.1.37 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.554 to 7.817 | 8.394 to 10.052 | 7.212 to 7.435 | 7.981 to 11.035 |
| first request of a fresh process | 20 | 36.120 to 45.146 | 48.248 to 60.048 | 36.451 to 44.995 | 49.482 to 60.851 |
| request on a reused version, 7 lines | 5,000 | 0.168 to 0.199 | 0.199 to 0.243 | 0.149 to 0.164 | 0.183 to 0.228 |
| request after an edit, 7 lines | 300 | 6.181 to 6.259 | 8.504 to 9.287 | 6.177 to 6.280 | 8.741 to 9.406 |
| request after an edit, 59 lines | 300 | 7.812 to 7.928 | 8.576 to 10.919 | 7.821 to 8.056 | 8.799 to 9.943 |
| request after an edit, type error | 300 | 10.492 to 10.553 | 14.803 to 16.040 | 10.336 to 10.534 | 13.489 to 15.456 |
| request after an edit, 196 lines | 300 | 35.599 to 36.169 | 44.948 to 55.345 | 35.384 to 36.098 | 47.123 to 49.515 |
| request after an edit of a module, 101 lines | 300 | 24.602 to 24.823 | 33.863 to 35.314 | 24.665 to 24.767 | 32.685 to 35.317 |
| request fib(27) interpreted | 30 | 31.471 to 31.710 | 32.802 to 34.769 | 30.843 to 31.467 | 32.255 to 32.595 |
| request stopped by the step limit | 10 | 481.791 to 488.226 | 491.775 to 496.542 | 471.717 to 484.402 | 485.967 to 491.291 |
| form that stores a case (`sync_all`) | 300 | 122.540 to 177.658 | 144.855 to 268.522 | 122.607 to 166.506 | 135.039 to 211.573 |
| form for a case that is stored already | 300 | 0.409 to 0.427 | 0.689 to 0.718 | 0.409 to 0.440 | 0.681 to 0.803 |

- **The medians of nine rows overlap with those of 0.1.36, and three lie lower with 0.1.37:** the
  process start, 7.212 to 7.435 ms beside 7.554 to 7.817 ms, the request on a reused version, 0.149
  to 0.164 ms beside 0.168 to 0.199 ms, and fib(27), 30.843 to 31.467 ms beside 31.471 to 31.710 ms.
  No row lies higher. Requests that only interpret move by a few percent between builds (M5 of the
  inventory), so this is no gain of 0.1.37.
- **The disk shows in both programs alike:** the form that stores a case takes 122.540 to 177.658
  ms and 122.607 to 166.506 ms in median, where it took 77 to 78 ms on the quiet machine.
- **Of the eleven example programs two lie outside,** with the same steps: `abstractions.rs` is
  higher with 0.1.37, 0.381 to 0.409 ms beside 0.375 to 0.379 ms, and `math.rs` lower, 3.103 to
  3.183 ms beside 3.192 to 3.224 ms. Native fib(27) in the process of the test, which runs no code
  of Rusterpret, lies higher as well, 0.547 to 0.552 ms beside 0.521 to 0.545 ms.
- **The binary is 76,128 bytes larger** than that of 0.1.36; no cause is claimed.

### A page of a project in 0.1.37

- **The phase `crates`, three runs of the new program:** the request after a change of
  `Cargo.toml` takes 134.74 to 135.34 ms in median, where 0.1.36 took 120.4 to 121.7 ms on the
  quiet machine; that is the price of the snapshot, one more call of cargo. Later starts prepare
  the dependencies in 129 to 200 ms (in two runs 129 ms, in one 200 ms), the request after a change
  of the page takes 6.85 to 7.04 ms, an unchanged request 0.42 to 0.50 ms.
- **On the way, before any release,** the measurement found that the first build of the snapshot
  started the analysis process anew at each change of `Cargo.toml`, 170 ms instead of 120 ms; the
  cause and the correction are under 0.1.37 in the changelog and in
  `research/2026-12-24-snapshot/pwd-and-the-analysis.md`.

### The full measurement of 0.1.37, added on 2026-12-24

Measured in the evening window, from 20:55 to 22:43, after the daily check of the system had
loaded the disk from the morning into the evening. Every phase of `measure.py` ran against 0.1.36
as installed from crates.io, on the release build of `3760904c`, whose program is the one of the
tag, a binary of 2,951,976 bytes (`research/2026-12-24-0.1.37/measurement-full/`). 32 of the 35
waits for a load below 0.9 reached it; the three that did not were before the second and third
run of `endurance` (load 1.26 and 3.46) and before the first run of `interface` (load 2.15), and
other processes used 0.02 to 0.40 processors during a run. The pressure of input and output the
kernel reports, read every 30 s through the whole run, was 2.8 percent of the last 10 s in median,
65 percent at the p95 and 81.6 percent at most; it was highest for five minutes after the first
run of `endurance`, while the second waited. The first pass ended at 21:14 in the phase
`written`: the analysis process of a server of 0.1.37 that had just been ended with KILL wrote
its seed into the cache folder that was being removed. Its three runs of the benchmark were kept
and the other phases run again; the cause is a finding for 0.1.38 (see the changelog). The lowest
and the highest median and p95 of three runs in turn, milliseconds; these numbers replace the
ones above, which were taken under the load of the disk.

| Measurement | Samples | 0.1.36 median | 0.1.36 p95 | 0.1.37 median | 0.1.37 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 6.928 to 7.174 | 8.019 to 10.885 | 7.410 to 7.529 | 10.661 to 11.400 |
| first request of a fresh process | 20 | 36.594 to 38.299 | 47.690 to 56.919 | 37.163 to 48.687 | 54.498 to 60.175 |
| request on a reused version, 7 lines | 5,000 | 0.149 to 0.192 | 0.188 to 0.244 | 0.148 to 0.179 | 0.193 to 0.249 |
| request after an edit, 7 lines | 300 | 6.118 to 6.216 | 6.807 to 9.192 | 6.174 to 6.353 | 6.711 to 10.064 |
| request after an edit, 59 lines | 300 | 7.803 to 7.942 | 8.471 to 9.156 | 7.713 to 7.969 | 8.237 to 22.775 |
| request after an edit, type error | 300 | 10.449 to 10.528 | 11.339 to 14.120 | 10.244 to 10.587 | 14.156 to 26.989 |
| request after an edit, 196 lines | 300 | 35.471 to 35.738 | 45.541 to 48.441 | 35.253 to 35.651 | 46.940 to 48.627 |
| request after an edit of a module, 101 lines | 300 | 24.593 to 24.770 | 33.307 to 33.936 | 24.492 to 24.638 | 33.110 to 34.033 |
| request fib(27) interpreted | 30 | 36.626 to 37.695 | 37.548 to 38.658 | 31.155 to 31.647 | 32.896 to 40.685 |
| request stopped by the step limit | 10 | 568.137 to 580.722 | 574.692 to 590.688 | 476.503 to 484.981 | 486.623 to 504.963 |
| form that stores a case (`sync_all`) | 300 | 67.886 to 78.123 | 78.884 to 80.250 | 67.864 to 78.121 | 78.920 to 79.050 |
| form for a case that is stored already | 300 | 0.413 to 0.436 | 0.747 to 0.765 | 0.406 to 0.438 | 0.678 to 0.768 |

- **The medians of nine rows overlap with those of 0.1.36.** The process start lies higher with
  0.1.37, 7.410 to 7.529 ms beside 6.928 to 7.174 ms; in the measurement of the morning it lay
  lower, 7.212 to 7.435 ms beside 7.554 to 7.817 ms, so the two together show no difference of
  the programs.
- **fib(27) and the request stopped by the step limit lie lower with 0.1.37,** 31.155 to 31.647 ms
  beside 36.626 to 37.695 ms and 476.503 to 484.981 ms beside 568.137 to 580.722 ms. That is not a
  gain of 0.1.37: the same installed 0.1.36 took 31.471 to 31.710 ms and 481.791 to 488.226 ms in
  the morning, and its build of the tag 31.609 to 32.701 ms and 477.603 to 489.563 ms on
  2026-12-23. In this evening all three runs of the installed 0.1.36 were slower in the requests
  that only interpret; no cause is claimed.
- **Of the eleven example programs two lie outside,** both lower with 0.1.37 and with the same
  steps: `doubled.rs` with 0.148 to 0.149 ms beside 0.160 to 0.195 ms, and `numbers.rs` with 0.442
  to 0.449 ms beside 0.452 to 0.490 ms (M5 of the inventory).
- **The first start with an empty cache folder** takes 14.59 to 15.02 s with 0.1.37 and 14.31 to
  15.22 s with 0.1.36, three starts each in turn.
- **`endurance`, three runs:** a preparation of 196 lines takes 35.0 to 35.5 ms in median with one
  client and 35.6 to 35.7 ms with four clients on four pages on a quiet machine, and 97.8 to
  99.9 ms while every processor is busy. After 5,001 preparations of one client the analysis
  process holds 62.6 to 81.8 MiB of anonymous memory; in one of the three runs it is about 20 MiB
  more than in the others (M1 of the inventory).
- **24 pages, each asked once and edited twice, with the interface:** the server holds 43.5 MiB of
  anonymous memory at the end with both programs, the analysis process 127.8 MiB with 0.1.37 and
  131.7 MiB with 0.1.36.
- **The long run of `measure.py`, four clients on four pages,** 100,000 preparations with 0.1.37
  and 20,000 with 0.1.36: after 20,000 the analysis processes hold 304.6 MiB of anonymous memory (the server counted in, see the correction of 2026-12-27 in 0.1.44)
  where 0.1.36 holds 315.5 MiB, and 383.2 MiB after 100,000, where 0.1.36 held 339.5 MiB on
  2026-12-23. In this run three of the four analysis processes of 0.1.37 held about 20 MiB more
  than the fourth at the end, the step of M1 of the inventory.
- **The playground, three runs of 15 sessions:** a save until the preview shows it takes 22.0 to
  22.2 ms in median, where 0.1.36 took 20.9 to 21.1 ms on 2026-12-23; both processes of a session
  hold 148.1 to 163.5 MiB after 200 saves.
- **A project with a crate, three runs:** the first start prepares the dependencies in 386 to 430
  ms, later starts in 123 to 124 ms, where 0.1.36 took 111 to 117 ms; the request after a change of
  the page takes 6.73 to 6.97 ms in median, after a change of `Cargo.toml` 132.1 to 133.2 ms, where
  0.1.36 took 120.4 to 121.7 ms: the price of the snapshot, as in the morning.

## 0.1.36

Measured on 2026-12-23 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.35. What changed on the way of a request: nothing is meant to; the calls of cargo carry more
overrides and the checked flags, the rule of hidden names reads a table, and the overflow checks
of the standard library follow the page. **This measurement did not run on a quiet machine, and it
is not the full measurement of the release.** The system's daily check of its files (`aide`) ran
since 03:34 and loaded the disk: the pressure of input and output the kernel reports
(`/proc/pressure/io`) was 33 to 50 percent and 90 percent at its end, and none of the 16 waits for
a load below 0.9 reached it. The phases `benchmarks`, `starts` and `crates` of `measure.py` ran
against 0.1.35 as installed from crates.io, from 12:36 to 13:15, on the build of `bbd8773e`, whose
program is the one of the tag (`research/2026-12-23-0.1.36/measurement/`). The two programs ran in
turn, so the disk weighed on both alike: **the medians can be compared, the p95 and the highest
values cannot.** The full measurement, taken the same evening without `aide`, is the last
part of this section.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-10 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 2,875,832 bytes, the build of the commit `bbd8773e` |
| Compared with | `rusterpret` 0.1.35 as installed from crates.io, 2,796,608 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | none of the 16 waits for a load below 0.9 reached it, the load was 1.55 to 6.95 when a run began; other processes used 0.13 to 0.90 processors during a run of the benchmark and 0.70 to 2.27 during one of `crates`; no run was repeated |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

### Requests in 0.1.36

Three runs of the benchmark per program in turn, without the interface, the library dropped from
the page cache before every run. The lowest and the highest median and p95 of the three runs,
milliseconds.

| Measurement | Samples | 0.1.35 median | 0.1.35 p95 | 0.1.36 median | 0.1.36 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.202 to 7.444 | 7.980 to 8.381 | 7.043 to 7.573 | 8.112 to 10.036 |
| first request of a fresh process | 20 | 37.002 to 39.542 | 48.318 to 52.061 | 35.817 to 38.213 | 51.747 to 61.092 |
| request on a reused version, 7 lines | 5,000 | 0.147 to 0.209 | 0.180 to 0.253 | 0.148 to 0.165 | 0.187 to 0.226 |
| request after an edit, 7 lines | 300 | 6.282 to 6.339 | 8.214 to 9.060 | 6.003 to 6.363 | 8.175 to 10.012 |
| request after an edit, 59 lines | 300 | 7.941 to 7.974 | 8.961 to 11.712 | 7.938 to 8.062 | 9.030 to 34.231 |
| request after an edit, type error | 300 | 10.484 to 10.710 | 13.714 to 14.785 | 9.962 to 10.636 | 11.056 to 44.530 |
| request after an edit, 196 lines | 300 | 35.897 to 37.926 | 48.367 to 116.833 | 35.075 to 36.395 | 46.690 to 51.749 |
| request after an edit of a module, 101 lines | 300 | 24.704 to 25.029 | 32.938 to 34.573 | 24.229 to 24.825 | 32.785 to 34.680 |
| request fib(27) interpreted | 30 | 31.690 to 32.252 | 32.831 to 34.761 | 31.920 to 32.178 | 33.454 to 34.775 |
| request stopped by the step limit | 10 | 485.179 to 491.650 | 499.208 to 503.501 | 490.350 to 496.424 | 499.143 to 505.397 |
| form that stores a case (`sync_all`) | 300 | 144.611 to 189.219 | 167.538 to 884.718 | 144.717 to 189.014 | 166.969 to 244.713 |
| form for a case that is stored already | 300 | 0.426 to 0.434 | 0.497 to 0.565 | 0.425 to 0.441 | 0.599 to 0.748 |

- **The medians of every row overlap with those of 0.1.35.** No row lies higher with 0.1.36.
- **The disk shows in both programs alike:** the form that stores a case takes 144.611 to 189.219 ms
  and 144.717 to 189.014 ms in median, where 0.1.34 and 0.1.33 took 78 ms on the quiet machine, and
  the p95 of several rows spread over a multiple of their median.
- **The eleven example programs** take the same steps with both programs. The medians of eight
  overlap, and three lie lower with 0.1.36: `integers.rs` with 8.508 to 8.560 ms beside 8.611 to
  8.937 ms, `collections.rs` with 1.024 to 1.029 ms beside 1.033 to 1.075 ms, and `details.rs` with
  0.809 to 0.810 ms beside 0.824 to 0.864 ms. Requests that only interpret move by a few percent
  between builds (M5 of the inventory), so this is no gain of 0.1.36.
- **The first start with an empty cache folder** took 15.12 to 17.80 s with 0.1.35 and 15.12 to
  17.83 s with 0.1.36, three starts each in turn, 104,914,179 bytes in the cache folder.

### A page of a project in 0.1.36

- **The phase `crates`, one run of three:** the request after a change of the page takes 7.15 ms in
  median, after a change of `Cargo.toml` 120.20 ms; later starts prepare the dependencies in
  115 ms, an unchanged request takes 0.48 ms. Other processes used 0.83 processors during that
  run. The two other runs were disturbed more, with 0.70 and 2.27 processors used by others and
  later starts of 336 ms and 1.5 s in median, and are not quoted; all three are in the folder of
  the measurement.

### The full measurement of 0.1.36, added on 2026-12-23

Measured in the evening window, from 20:15 to 21:56, on the quiet machine: the daily check of the
system had ended at 16:54, all 34 waits for a load below 0.9 reached it, the longest after 195 s,
and other processes used 0.02 to 0.06 processors during a run. Every phase of `measure.py` ran
against 0.1.35 as installed from crates.io, on the release build of the tag `5621704`, a binary of
2,875,832 bytes (`research/2026-12-23-0.1.36/measurement-full/`). The lowest and the highest
median and p95 of three runs in turn, milliseconds; these numbers replace the ones above, which
were taken under the load of the disk.

| Measurement | Samples | 0.1.35 median | 0.1.35 p95 | 0.1.36 median | 0.1.36 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.044 to 7.331 | 8.138 to 10.242 | 7.227 to 7.709 | 7.833 to 10.245 |
| first request of a fresh process | 20 | 37.063 to 39.879 | 52.815 to 61.550 | 37.534 to 44.512 | 56.206 to 60.976 |
| request on a reused version, 7 lines | 5,000 | 0.170 to 0.207 | 0.219 to 0.274 | 0.165 to 0.188 | 0.213 to 0.244 |
| request after an edit, 7 lines | 300 | 6.289 to 6.325 | 8.481 to 9.364 | 6.114 to 6.263 | 7.144 to 9.476 |
| request after an edit, 59 lines | 300 | 7.975 to 8.097 | 10.086 to 11.552 | 7.920 to 7.980 | 11.005 to 11.623 |
| request after an edit, type error | 300 | 10.448 to 10.558 | 14.825 to 15.614 | 10.408 to 10.542 | 11.649 to 15.565 |
| request after an edit, 196 lines | 300 | 35.400 to 36.327 | 45.798 to 51.973 | 35.667 to 35.874 | 47.533 to 48.794 |
| request after an edit of a module, 101 lines | 300 | 24.829 to 24.898 | 33.083 to 33.597 | 24.790 to 25.018 | 35.377 to 37.553 |
| request fib(27) interpreted | 30 | 31.476 to 31.882 | 32.949 to 40.521 | 31.609 to 32.701 | 34.136 to 39.423 |
| request stopped by the step limit | 10 | 487.992 to 492.727 | 492.865 to 509.213 | 477.603 to 489.563 | 494.104 to 510.528 |
| form that stores a case (`sync_all`) | 300 | 68.292 to 78.022 | 78.928 to 107.185 | 77.415 to 78.188 | 78.960 to 111.942 |
| form for a case that is stored already | 300 | 0.428 to 0.440 | 0.766 to 0.799 | 0.418 to 0.441 | 0.760 to 0.765 |

- **The medians of every row overlap with those of 0.1.35 but one,** which is lower with 0.1.36:
  the request after an edit of 7 lines, 6.114 to 6.263 ms beside 6.289 to 6.325 ms. The form that
  stores a case is back at 77.415 to 78.188 ms.
- **Of the eleven example programs two lie outside,** with the same steps: `collections.rs` is
  higher with 0.1.36, 1.062 to 1.080 ms beside 1.034 to 1.040 ms, and `waiting.rs` lower, 0.226
  to 0.236 ms beside 0.240 to 0.275 ms. Requests that only interpret move by a few percent between
  builds (M5 of the inventory).
- **The first start with an empty cache folder** takes 14.87 to 14.91 s with 0.1.36 and 14.87 to
  15.00 s with 0.1.35, three starts each in turn.
- **`endurance`, three runs:** a preparation of 196 lines takes 35.2 to 35.4 ms in median with one
  client and 35.7 ms with four clients on four pages on a quiet machine, and 97.6 to 100.9 ms
  while every processor is busy. After 5,001 preparations of one client the analysis process
  holds 62.3 to 63.5 MiB of anonymous memory.
- **24 pages, each asked once and edited twice, with the interface:** the server holds 43.5 MiB of
  anonymous memory at the end with both programs, the analysis process 133.9 MiB with 0.1.36 and
  134.2 MiB with 0.1.35.
- **The long run of `measure.py`, four clients on four pages,** 100,000 preparations with 0.1.36
  and 20,000 with 0.1.35: after 20,000 the analysis processes hold 317.7 MiB of anonymous memory (the server counted in, see the correction of 2026-12-27 in 0.1.44)
  where 0.1.35 holds 319.3 MiB, and 339.5 MiB after 100,000.
- **The playground, three runs of 15 sessions:** a save until the preview shows it takes 20.9 to
  21.1 ms in median; both processes of a session hold 147.4 to 147.9 MiB after 200 saves.
- **A project with a crate, three runs:** the first start prepares the dependencies in 406 to 422
  ms, later starts in 111 to 117 ms; the request after a change of the page takes 6.84 to 6.91 ms
  in median, after a change of `Cargo.toml` 120.4 to 121.7 ms.

## 0.1.35

Measured on 2026-12-23 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.34. What changed: the command `cache`, a lock `in-use` that every server and analysis process
holds, a line about the libraries of other versions after the address, and a second analysis when
the library is gone. **This is not the full measurement of the release.** The system's daily check
of its files (`aide`) ran from 03:33 for hours with load on the disk, so the phases of `measure.py`
were not run on the code of the tag. What stands here, as the coordinator decided:

- the phase `benchmarks` and `crates` of `measure.py` against 0.1.34 as installed from crates.io,
  from 02:57 to 03:23, before `aide`, on the build of `6dbfb71`; the way of a request has not
  changed since, the start has (`research/2026-12-23-0.1.35/measurement-6dbfb71/`);
- the start, measured in turn with 0.1.34 on the code of the tag, 60 starts each, while `aide` ran
  (`research/2026-12-23-0.1.35/start/`).

The full measurement, taken on the evening of the same day, is the last part of this section.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-10 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults; binary of 2,795,872 bytes on the code of the tag |
| Compared with | `rusterpret` 0.1.34 as installed from crates.io, 2,718,136 bytes |
| Load | in the phase `benchmarks` all 17 waits for a load below 0.9 reached it, other processes used 0.10 to 0.12 processors during a run; the starts in turn ran at a load of 2.3 to 2.4 while `aide` ran, the same for both programs |

### Requests in 0.1.35

Three runs of the benchmark per program in turn, without the interface, on `6dbfb71`; the lowest
and the highest median and p95 of the three runs, milliseconds. The row of the start is left out
here, see below.

| Measurement | Samples | 0.1.34 median | 0.1.34 p95 | 0.1.35 median | 0.1.35 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| first request of a fresh process | 20 | 35.317 to 36.434 | 37.439 to 53.234 | 35.808 to 36.207 | 43.733 to 50.666 |
| request on a reused version, 7 lines | 5,000 | 0.167 to 0.169 | 0.204 to 0.241 | 0.148 to 0.188 | 0.167 to 0.224 |
| request after an edit, 7 lines | 300 | 6.183 to 6.185 | 8.484 to 9.045 | 6.153 to 6.192 | 6.838 to 8.687 |
| request after an edit, 59 lines | 300 | 7.787 to 7.900 | 10.408 to 10.742 | 7.806 to 7.922 | 8.264 to 10.991 |
| request after an edit, type error | 300 | 10.413 to 10.612 | 11.019 to 14.625 | 10.596 to 10.651 | 11.016 to 14.749 |
| request after an edit, 196 lines | 300 | 35.316 to 35.776 | 44.566 to 49.141 | 35.805 to 37.762 | 49.237 to 50.450 |
| request after an edit of a module, 101 lines | 300 | 24.507 to 24.934 | 33.022 to 34.286 | 24.543 to 24.754 | 32.877 to 34.390 |
| request fib(27) interpreted | 30 | 31.895 to 32.140 | 33.120 to 33.788 | 31.094 to 31.774 | 32.634 to 42.595 |
| request stopped by the step limit | 10 | 469.032 to 486.033 | 495.650 to 502.575 | 477.896 to 485.999 | 486.603 to 497.005 |
| form that stores a case (`sync_all`) | 300 | 77.869 to 78.055 | 78.989 to 79.093 | 77.629 to 78.074 | 78.998 to 79.034 |
| form for a case that is stored already | 300 | 0.436 to 0.456 | 0.759 to 0.778 | 0.407 to 0.432 | 0.587 to 0.766 |

- **The medians overlap with 0.1.34 in every row but three.** Higher with 0.1.35 is the request
  after an edit of the program of 196 lines: 35.805 to 37.762 ms beside 35.316 to 35.776 ms, the
  lowest median 0.03 ms above the highest of 0.1.34, and its p95 with 49.237 to 50.450 beside
  44.566 to 49.141 ms. Lower are fib(27) interpreted, 31.094 to 31.774 beside 31.895 to 32.140 ms,
  and the form for a case that is stored already, 0.407 to 0.432 beside 0.436 to 0.456 ms. Nothing
  changed on these ways; the rows are not separated further here.
- **The eleven example programs** take the same steps, and every median overlaps.
- **The phase `crates`:** the request after a change of the page takes 6.86 to 6.97 ms in median,
  after a change of `Cargo.toml` 115.5 to 116.9 ms, an unchanged request 0.43 to 0.51 ms.

### The start in 0.1.35

The time from the start of the process until the address is printed, 60 starts of each program in
turn on the same page, milliseconds, on the code of the tag:

| Cache folder | 0.1.34 median / p95 / lowest | 0.1.35 median / p95 / lowest |
| --- | --- | --- |
| used: this version and 0.1.34 with the dependencies of many projects | 7.59 / 8.30 / 6.23 | 7.61 / 8.39 / 6.48 |
| one folder of another version | 7.63 / 8.27 / 6.41 | 7.61 / 8.17 / 6.76 |
| each version alone | 7.49 / 8.22 / 6.87 | 7.51 / 8.25 / 6.87 |

- **The start is as fast as with 0.1.34.** With the line about other versions before the
  address it was not: 8.68 / 9.20 / 7.77 ms in the used cache folder and 8.04 / 8.59 / 7.23 ms
  alone, and with the whole folders of other versions added up, 1,002 to 1,005 ms in the phase
  `benchmarks`. The port is open as early in every case, 7.54 to 7.64 ms in median.

### The full measurement of 0.1.35, added on 2026-12-23

Measured in the evening window of 2026-12-23, from 21:57 to 23:52, on the quiet machine, after the
measurement of 0.1.36: all 36 waits for a load below 0.9 reached it, the longest after 110 s, and
other processes used 0.02 to 0.45 processors during a run; one run of `endurance` was repeated for
that. Every phase of `measure.py` ran against 0.1.34 as installed from crates.io, on the release
build of the code of the tag, a binary of 2,795,872 bytes
(`research/2026-12-23-0.1.35/measurement-full/`). The first pass ended in the phase
`older_written`, when the analysis process of 0.1.34 laid a folder into the cache folder that was
being removed, which 0.1.35 no longer does; its three runs of the benchmark and of `written` were
kept and the other phases run again. The lowest and the highest median and p95 of three runs in
turn, milliseconds.

| Measurement | Samples | 0.1.34 median | 0.1.34 p95 | 0.1.35 median | 0.1.35 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.057 to 7.277 | 8.249 to 10.807 | 7.061 to 7.172 | 8.096 to 10.197 |
| first request of a fresh process | 20 | 35.558 to 36.049 | 47.246 to 48.381 | 35.965 to 43.713 | 49.696 to 58.220 |
| request on a reused version, 7 lines | 5,000 | 0.150 to 0.198 | 0.196 to 0.233 | 0.168 to 0.200 | 0.224 to 0.246 |
| request after an edit, 7 lines | 300 | 6.205 to 6.266 | 8.824 to 9.521 | 6.145 to 6.283 | 6.682 to 8.773 |
| request after an edit, 59 lines | 300 | 7.791 to 7.998 | 9.936 to 11.646 | 7.785 to 7.955 | 8.665 to 10.726 |
| request after an edit, type error | 300 | 10.299 to 10.606 | 11.571 to 15.582 | 10.260 to 10.438 | 10.986 to 12.047 |
| request after an edit, 196 lines | 300 | 35.338 to 35.862 | 43.377 to 48.786 | 35.520 to 35.708 | 45.043 to 48.296 |
| request after an edit of a module, 101 lines | 300 | 24.635 to 24.770 | 33.181 to 33.791 | 24.739 to 24.909 | 33.610 to 33.969 |
| request fib(27) interpreted | 30 | 31.370 to 32.299 | 32.837 to 39.577 | 30.454 to 31.091 | 31.465 to 32.505 |
| request stopped by the step limit | 10 | 485.772 to 490.188 | 491.559 to 503.514 | 466.326 to 474.515 | 478.916 to 482.372 |
| form that stores a case (`sync_all`) | 300 | 67.625 to 78.070 | 78.890 to 78.958 | 67.818 to 78.058 | 78.942 to 79.025 |
| form for a case that is stored already | 300 | 0.408 to 0.440 | 0.557 to 0.765 | 0.399 to 0.436 | 0.713 to 0.771 |

- **The medians of every row overlap with those of 0.1.34 but two,** both lower with 0.1.35:
  fib(27) with 30.454 to 31.091 ms beside 31.370 to 32.299 ms, and the request stopped by the
  step limit with 466.326 to 474.515 ms beside 485.772 to 490.188 ms. The request after an edit
  of 196 lines, which lay higher in the measurement before the tag, overlaps: 35.520 to 35.708 ms
  beside 35.338 to 35.862 ms.
- **Of the eleven example programs two lie outside,** both lower with 0.1.35 and with the same
  steps: `numbers.rs` with 0.441 to 0.449 ms beside 0.451 to 0.459 ms, and `collections.rs` with
  0.998 to 1.006 ms beside 1.030 to 1.064 ms (M5 of the inventory).
- **The first start with an empty cache folder** takes 14.58 to 14.95 s with 0.1.35 and 14.50 to
  14.74 s with 0.1.34, three starts each in turn.
- **`endurance`, three runs:** a preparation of 196 lines takes 35.3 to 35.6 ms in median with one
  client and 35.6 to 35.7 ms with four clients on four pages on a quiet machine, and 98.0 to
  101.3 ms while every processor is busy.
- **24 pages, each asked once and edited twice, with the interface:** the server holds 43.5 MiB of
  anonymous memory at the end with both programs, the analysis process 136.0 MiB with 0.1.35 and
  134.3 MiB with 0.1.34.
- **The long run of `measure.py`, four clients on four pages,** 100,000 preparations with 0.1.35
  and 20,000 with 0.1.34: after 20,000 the analysis processes hold 327.5 MiB of anonymous memory (the server counted in, see the correction of 2026-12-27 in 0.1.44)
  where 0.1.34 holds 317.1 MiB, and 361.8 MiB after 100,000. In this run two of the four analysis
  processes of 0.1.35 held about 20 MiB more than the others; in the run of 0.1.36 one did, after
  88,000 preparations (M1 of the inventory).
- **The playground, three runs of 15 sessions:** a save until the preview shows it takes 20.8 to
  21.0 ms in median.
- **A project with a crate, three runs:** the first start prepares the dependencies in 411 to 451
  ms, later starts in 109 to 110 ms; the request after a change of the page takes 6.80 to 6.96 ms
  in median, after a change of `Cargo.toml` 116.2 to 117.0 ms.

## 0.1.34

Measured on 2026-12-22 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.33. What changed: behind the interface the session of a page maps `/<placeholder>` to
`<placeholder>`, and an argument that is not UTF-8 is refused at the start; neither runs on the way
of a request without the interface. The phases `benchmarks` and `crates` of `measure.py` ran against
0.1.33 as installed from crates.io, from 23:02 to 23:19, on the build of `5571a8c`, whose program is
the one of the candidate. Two programs lay outside; three programs and then six, all built the same
way, were compared after it in turn (`research/2026-12-22-0.1.34/three-arms/`).

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-10 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 2,717,992 bytes, the build of the commit `5571a8c` |
| Compared with | `rusterpret` 0.1.33 as installed from crates.io, 2,713,144 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | all 9 waits for a load below 0.9 reached it, the longest after 75 s; other processes used 0.10 to 0.12 processors during a run of the benchmark and 0.01 to 0.03 during one of `crates`, and no run was repeated |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

### Requests in 0.1.34

Three runs of the benchmark per program in turn, without the interface, the library dropped from
the page cache before every run. The lowest and the highest median and p95 of the three runs,
milliseconds.

| Measurement | Samples | 0.1.33 median | 0.1.33 p95 | 0.1.34 median | 0.1.34 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 6.964 to 7.032 | 8.269 to 10.328 | 6.989 to 7.089 | 8.249 to 10.111 |
| first request of a fresh process | 20 | 34.948 to 36.442 | 51.165 to 52.440 | 35.162 to 36.531 | 48.529 to 52.470 |
| request on a reused version, 7 lines | 5,000 | 0.167 to 0.184 | 0.219 to 0.227 | 0.147 to 0.167 | 0.189 to 0.225 |
| request after an edit, 7 lines | 300 | 6.205 to 6.310 | 7.075 to 7.913 | 6.196 to 6.218 | 6.802 to 9.026 |
| request after an edit, 59 lines | 300 | 7.885 to 8.011 | 8.862 to 10.640 | 7.870 to 8.004 | 10.676 to 11.305 |
| request after an edit, type error | 300 | 10.411 to 10.445 | 11.435 to 15.476 | 10.329 to 10.463 | 11.123 to 15.016 |
| request after an edit, 196 lines | 300 | 35.219 to 35.470 | 44.595 to 46.087 | 35.244 to 35.757 | 40.631 to 48.344 |
| request after an edit of a module, 101 lines | 300 | 24.460 to 24.876 | 33.341 to 35.091 | 24.607 to 24.947 | 28.556 to 34.323 |
| request fib(27) interpreted | 30 | 30.618 to 30.803 | 31.885 to 34.906 | 30.758 to 32.084 | 32.114 to 36.194 |
| request stopped by the step limit | 10 | 470.065 to 480.351 | 485.464 to 506.744 | 475.533 to 499.927 | 481.583 to 511.830 |
| form that stores a case (`sync_all`) | 300 | 77.321 to 78.069 | 78.875 to 79.026 | 77.950 to 78.060 | 78.940 to 79.205 |
| form for a case that is stored already | 300 | 0.410 to 0.438 | 0.511 to 0.771 | 0.417 to 0.429 | 0.743 to 0.761 |

- **The medians of every row overlap with those of 0.1.33,** and the request on a reused version
  is lower with 0.1.34 but for the value they share: 0.147 to 0.167 ms beside 0.167 to 0.184 ms.
  One p95 lies outside: the request after an edit of 59 lines, 10.676 to 11.305 ms beside 8.862
  to 10.640 ms, with the same median.
- **Of the eleven example programs two lie outside,** both higher with 0.1.34: `collections.rs`
  with 1.043 to 1.052 ms beside 0.997 to 1.027 ms, and `integers.rs` with 8.544 to 9.272 ms beside
  8.425 to 8.452 ms in median. The steps are the same.
- **That follows the build, not the code.** Six programs built the same way, 300 unchanged
  requests per page and program, six rounds in turn at a load below 0.9: `integers.rs` takes 8.429
  to 8.863 ms with 0.1.33 as installed, 8.325 to 9.113 ms with 0.1.33 built from its tag, 8.532 to
  9.122 ms with the code of 0.1.33 and only the number 0.1.34, 8.620 to 9.124 ms with 0.1.34
  without the change of the arguments, 8.337 to 8.437 ms with 0.1.34 without the change behind the
  interface, and 8.515 to 8.666 ms with 0.1.34. The code of 0.1.33 under another number lies where
  0.1.34 lies, and 0.1.34 without its change behind the interface lies where 0.1.33 as built from
  its tag begins. This is the open point M5 of the
  inventory: requests that only interpret move by a few percent between builds.

### A page of a project in 0.1.34

- **The phase `crates`, three runs:** the request after a change of the page takes 6.89 to 6.99 ms
  in median, after a change of `Cargo.toml` 115.8 to 117.8 ms; later starts prepare the
  dependencies in 109 to 119 ms, an unchanged request takes 0.43 to 0.49 ms.

## 0.1.33

Measured on 2026-12-22 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.32. What changed: a page that is the file of a target of its package is compiled under the
name cargo gives that target. The phases `benchmarks` and `crates` of `measure.py` ran against
0.1.32 as installed from crates.io, from 20:36 to 20:53, on the program that is published; the
other phases did not run, because nothing they measure changed. Before it, the cost of the name
was measured on a page of a project in turn with 0.1.32 (`research/2026-12-22-0.1.33/cost/`).

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-10 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 2,712,920 bytes, the build of the commit `8c51c10`, the program that is published |
| Compared with | `rusterpret` 0.1.32 as installed from crates.io, 2,694,128 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | all 9 waits for a load below 0.9 reached it, the longest after 130 s; other processes used 0.03 to 0.05 processors during a kept run, and no run was repeated |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

### Requests in 0.1.33

Three runs of the benchmark per program in turn, without the interface, the library dropped from
the page cache before every run. The lowest and the highest median and p95 of the three runs,
milliseconds. These pages are single files and keep the name `rusterpret_source`.

| Measurement | Samples | 0.1.32 median | 0.1.32 p95 | 0.1.33 median | 0.1.33 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 6.936 to 7.001 | 8.088 to 11.212 | 6.957 to 7.705 | 7.672 to 10.816 |
| first request of a fresh process | 20 | 34.807 to 37.783 | 48.995 to 51.218 | 35.024 to 36.822 | 48.317 to 53.183 |
| request on a reused version, 7 lines | 5,000 | 0.164 to 0.206 | 0.228 to 0.246 | 0.161 to 0.203 | 0.224 to 0.234 |
| request after an edit, 7 lines | 300 | 6.194 to 6.257 | 7.999 to 9.430 | 6.160 to 6.319 | 8.585 to 8.933 |
| request after an edit, 59 lines | 300 | 7.915 to 8.064 | 9.574 to 11.746 | 7.949 to 8.044 | 9.071 to 11.170 |
| request after an edit, type error | 300 | 10.455 to 10.575 | 11.397 to 14.329 | 10.461 to 10.616 | 12.310 to 15.621 |
| request after an edit, 196 lines | 300 | 35.547 to 35.754 | 44.571 to 47.546 | 35.334 to 35.797 | 44.283 to 45.227 |
| request after an edit of a module, 101 lines | 300 | 24.892 to 25.008 | 34.189 to 35.367 | 24.890 to 25.070 | 33.218 to 34.461 |
| request fib(27) interpreted | 30 | 31.060 to 33.169 | 32.533 to 34.644 | 31.532 to 31.918 | 32.353 to 33.194 |
| request stopped by the step limit | 10 | 476.036 to 501.862 | 489.463 to 511.486 | 482.320 to 490.384 | 489.696 to 495.885 |
| form that stores a case (`sync_all`) | 300 | 67.744 to 78.030 | 78.995 to 79.045 | 67.700 to 77.731 | 79.007 to 79.081 |
| form for a case that is stored already | 300 | 0.412 to 0.434 | 0.701 to 0.762 | 0.404 to 0.436 | 0.568 to 0.766 |

- **Every row overlaps with 0.1.32.** The eleven example programs take the same number of steps in
  both, but for `system.rs`, whose number moves from run to run with both.

### A page of a project with a name of its own in 0.1.33

- **The phase `crates`, three runs,** a project with `strsim` whose page is its library and has the
  name `crate_page` since this version: the request after a change of the page takes 6.92 to
  7.01 ms in median, after a change of `Cargo.toml` 116.3 to 117.7 ms; later starts prepare the
  dependencies in 109 ms.
- **The cost of the name,** a page of a project with generic types of the library, three programs
  in turn, six rounds, the folders of the pages rotating among them: 0.1.32 as installed, 0.1.32
  built on this machine from its tag, and 0.1.33. The request after an edit takes 24.812 to
  25.510 ms, 24.660 to 25.827 ms and 24.645 to 26.068 ms in median, which overlap. The first
  request after a start takes 59.189 to 61.587 ms, 58.173 to 61.699 ms and 62.751 to 63.607 ms:
  2 to 4 ms more, once, because 104 instead of 61 functions of the library are translated.
  Two earlier runs with a folder of its own for each program gave the edit 1.5 ms lower and then
  1.2 ms higher with 0.1.33; that followed the folder.

## 0.1.32

Measured on 2026-12-22 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.31. What changed: how a start and a request wait for the preparation of the standard library;
a request to a server whose library is prepared runs the same code, but for one more look at the
state of the library. The phases `benchmarks`, `starts` and `pause` of `measure.py` ran against
0.1.31 as installed from crates.io, from 16:54 to 17:17, on the program that is published; the
other phases did not run, because nothing they measure changed. Afterwards a cold start and the
first request were measured in turn with 0.1.31, and the first request after a start without the
library (`research/2026-12-22-0.1.32/`).

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-10 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 2,694,152 bytes, the build of the commit `d2a08c3`, the program that is published |
| Compared with | `rusterpret` 0.1.31 as installed from crates.io, 2,684,312 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | all 14 waits for a load below 0.9 reached it, the longest after 75 s; other processes used 0.11 to 0.19 processors during a kept run (one run that saw 1.44 was repeated) |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

A first run of these phases from 16:14 was thrown away: the review built and tested on the machine
during it.

### Requests in 0.1.32

Three runs of the benchmark per program in turn, without the interface, the library dropped from
the page cache before every run. The lowest and the highest median and p95 of the three runs,
milliseconds.

| Measurement | Samples | 0.1.31 median | 0.1.31 p95 | 0.1.32 median | 0.1.32 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.066 to 7.523 | 7.541 to 10.254 | 6.933 to 7.046 | 7.868 to 8.059 |
| first request of a fresh process | 20 | 36.085 to 48.341 | 50.483 to 59.702 | 34.479 to 40.201 | 44.145 to 51.458 |
| request on a reused version, 7 lines | 5,000 | 0.169 to 0.205 | 0.237 to 0.257 | 0.189 to 0.207 | 0.244 to 0.255 |
| request after an edit, 7 lines | 300 | 6.154 to 6.252 | 8.403 to 9.638 | 6.192 to 6.276 | 8.466 to 9.327 |
| request after an edit, 59 lines | 300 | 7.829 to 7.954 | 8.736 to 10.011 | 7.840 to 7.943 | 8.701 to 9.038 |
| request after an edit, type error | 300 | 10.299 to 10.555 | 10.888 to 13.461 | 10.506 to 10.663 | 11.499 to 12.322 |
| request after an edit, 196 lines | 300 | 35.271 to 35.917 | 46.475 to 49.359 | 35.940 to 36.650 | 48.490 to 49.994 |
| request after an edit of a module, 101 lines | 300 | 24.822 to 25.034 | 33.782 to 35.144 | 24.504 to 24.817 | 28.492 to 35.079 |
| request fib(27) interpreted | 30 | 30.900 to 31.813 | 32.257 to 33.051 | 30.687 to 30.931 | 31.791 to 41.035 |
| request stopped by the step limit | 10 | 473.261 to 490.688 | 485.665 to 500.624 | 470.691 to 481.656 | 487.708 to 491.964 |
| form that stores a case (`sync_all`) | 300 | 67.111 to 77.522 | 79.033 to 100.813 | 67.188 to 68.250 | 78.952 to 112.097 |
| form for a case that is stored already | 300 | 0.428 to 0.444 | 0.730 to 0.769 | 0.414 to 0.437 | 0.500 to 0.765 |

- **Every row overlaps or lies lower with 0.1.32 but one:** the request after an edit of 196 lines
  lay 0.02 to 1.38 ms higher, 35.940 to 36.650 ms beside 35.271 to 35.917 ms. Looked at once more,
  three programs in turn on that row alone, five rounds of 300 edits each, the order changed
  every round (`research/2026-12-22-0.1.32/three-arms/`): 0.1.31 as installed, 0.1.31 built on
  this machine from its tag, and 0.1.32 gave medians of 32.860 to 34.925 ms, 32.684 to 34.450 ms
  and 32.552 to 34.239 ms. They overlap; it is the spread between runs.
- The eleven example programs take the same number of steps in both, but for `system.rs`, whose
  number moves from run to run with both.

### Starts in 0.1.32

- **The first start with an empty cache folder,** with the preparation of the standard library,
  took 14.58 to 14.95 s with 0.1.32 and 14.32 to 14.81 s with 0.1.31 in the phase `starts`, and
  14.736 to 14.785 s beside 14.923 to 15.054 s when measured in turn afterwards
  (`research/2026-12-22-0.1.32/cold/`). The first request after it took 116.9 to 124.4 ms with
  0.1.32 and 117.2 to 121.1 ms with 0.1.31. The start before the address is the same code in both.
- **A request that prepares the library after a start without it,** new in 0.1.32: a start that
  finds the lock held by another process for longer than `--cargo-limit 30` binds after 30.011 to
  30.049 s; once the lock is given back, the first request starts the preparation in the
  background and gets its answer after 14.807 to 15.124 s, the time of a preparation, and the next
  request after 0.454 to 0.505 ms. Three single runs.
- **The pause before the first request** is as with 0.1.31: 34.6 ms in median without a pause and
  25.2 to 25.5 ms after 0.2 to 1 second, beside 35.4 and 25.3 to 26.0 ms.

## 0.1.31

Measured on 2026-12-22 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.30. What changed: behind the interface no text of an answer is searched and replaced any more;
no line of the interpreter and of the preparation of a page changed. Every phase of `measure.py`
ran, against 0.1.30 as installed from crates.io, from 12:44 to 14:27; `install` did not run,
because neither the installer nor the toolchain changed.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-10 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 2,684,368 bytes, the build of the commit `bdb1562`, the program that is published |
| Compared with | `rusterpret` 0.1.30 as installed from crates.io, 2,686,800 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | all 35 waits for a load below 0.9 reached it, the longest after 130 s; other processes used 0.07 to 0.20 processors during a kept run (three runs were repeated) |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

The phases ran on a worktree of their own in which nothing was edited, and while they ran the
developer built and tested nothing. The raw output and the report are in
`research/2026-12-22-0.1.31/measurement/`.

### Requests in 0.1.31

Three runs of the benchmark per program in turn, without the interface, the library dropped from
the page cache before every run. The lowest and the highest median and p95 of the three runs,
milliseconds.

| Measurement | Samples | 0.1.30 median | 0.1.30 p95 | 0.1.31 median | 0.1.31 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 6.764 to 7.097 | 8.405 to 10.537 | 7.118 to 7.405 | 8.010 to 11.079 |
| first request of a fresh process | 20 | 34.671 to 37.335 | 41.169 to 58.245 | 36.426 to 42.127 | 50.427 to 51.618 |
| request on a reused version, 7 lines | 5,000 | 0.159 to 0.197 | 0.189 to 0.230 | 0.171 to 0.207 | 0.219 to 0.233 |
| request after an edit, 7 lines | 300 | 6.205 to 6.283 | 8.456 to 8.964 | 6.181 to 6.295 | 8.761 to 25.585 |
| request after an edit, 59 lines | 300 | 7.824 to 8.057 | 11.215 to 11.939 | 7.892 to 7.958 | 9.014 to 11.991 |
| request after an edit, type error | 300 | 10.434 to 10.583 | 14.819 to 27.453 | 10.399 to 10.595 | 12.804 to 16.100 |
| request after an edit, 196 lines | 300 | 35.550 to 36.546 | 45.105 to 52.464 | 35.360 to 36.137 | 46.021 to 48.693 |
| request after an edit of a module, 101 lines | 300 | 24.625 to 24.824 | 33.432 to 34.222 | 24.790 to 25.086 | 32.784 to 35.233 |
| request fib(27) interpreted | 30 | 30.593 to 31.087 | 32.379 to 43.819 | 31.341 to 31.717 | 32.417 to 42.063 |
| request stopped by the step limit | 10 | 472.433 to 474.635 | 478.384 to 492.987 | 478.006 to 485.586 | 490.520 to 492.748 |
| form that stores a case (`sync_all`) | 300 | 67.078 to 67.362 | 78.308 to 97.760 | 67.060 to 67.549 | 78.810 to 111.586 |
| form for a case that is stored already | 300 | 0.417 to 0.432 | 0.489 to 0.763 | 0.390 to 0.425 | 0.511 to 0.749 |

- **The request after an edit is as fast as with 0.1.30:** the ranges of the three runs overlap in
  all five rows of an edit. The eleven example programs take the same number of steps in both,
  but for `system.rs`, whose number moves from run to run with both.
- **Three rows lie higher with 0.1.31 and outside the ranges:** the start of the process by 0.02 to
  0.64 ms, fib(27) by 0.25 to 1.12 ms and the request stopped by the step limit by 3 to 13 ms.
  0.1.31 changes no line that a start or the interpreter runs. Looked at once more, three programs
  in turn, six rounds, the order changed every round (`research/2026-12-22-0.1.31/three-arms/`):
  0.1.30 as installed, 0.1.30 built on this machine from its tag, and 0.1.31. The medians of the
  start lie at 6.620 to 7.258 ms, 6.619 to 7.281 ms and 6.636 to 7.315 ms, those of fib(27) at
  30.578 to 31.560 ms, 31.327 to 32.088 ms and 31.139 to 31.921 ms. All overlap, and for fib(27)
  0.1.31 lies between the two builds of 0.1.30: the difference follows the build of the program,
  as in the measurements of 0.1.28 and 0.1.29, not the code. A request stopped by the step limit,
  run the same way afterwards with a page of its own, gave medians of 423.000 to 439.708 ms,
  423.369 to 437.587 ms and 429.373 to 437.976 ms, which overlap as well.
- In every run of both programs one first request of a fresh process took about one second
  (1,156 to 1,200 ms with 0.1.31), as in the versions before.
- The library written again took 14.21 to 14.91 s with 0.1.31 and 14.58 to 14.77 s with 0.1.30.

### Behind the interface, and a right guess beside a wrong one in 0.1.31

- **`interface`, three runs:** a write and a run of 8 lines through the HTTP API take 6.520 to
  6.575 ms in median, of 196 lines 34.398 to 34.538 ms (0.1.30 on its own measurement: 6.436 to
  6.657 ms and 33.322 to 34.619 ms); an unchanged page of 8 lines 0.416 to 0.423 ms. The search of
  every answer for paths is gone and shows in none of these numbers.
- **The time of a right guess beside a wrong one** (P9 of the inventory, never measured before;
  `research/2026-12-22-0.1.31/timing/`): through `evaluate` behind the interface, a page with the
  guessed path in a `compile_error!` and a page that names a file by it, for the cache folder, the
  cargo home and the toolchain, 1,000 pairs each in turn on a quiet machine. The medians lie at
  4.689 to 5.092 ms, and the median of the right guess differs from the one of the wrong guess by
  -0.021 to +0.013 ms, three times below 0.005 ms, with no direction: five of six differences say
  the right guess is faster, one says slower. A first run of 300 pairs under load gave -0.024 to
  +0.059 ms. No difference a program could read in a few thousand requests shows; a smaller one
  is not excluded by this.

### Endurance, the playground and a project with a crate in 0.1.31

- **`endurance`, three runs:** a preparation of 196 lines takes 35.2 to 35.5 ms in median with one
  client and 35.6 to 35.8 ms with four clients on four pages on a quiet machine, and 97.9 to 100.8
  ms while every processor is busy. After 5,001 preparations of one client the analysis process
  holds 62.2 to 63.5 MiB of anonymous memory.
- **24 pages, each asked once and edited twice, with the interface:** the server holds 43.5 MiB of
  anonymous memory at the end with both programs, the analysis process 134.6 MiB with 0.1.31 and
  137.2 MiB with 0.1.30.
- **The long run of `measure.py`, four clients on four pages,** 100,000 preparations with 0.1.31
  and 20,000 with 0.1.30: after 20,000 the analysis processes hold 311.3 MiB of anonymous memory (the server counted in, see the correction of 2026-12-27 in 0.1.44)
  where 0.1.30 holds 337.6 MiB, and 343.5 MiB after 100,000. What the processes hold more since
  0.1.27 is unchanged and not explained (M1 of the inventory).
- **The playground, three runs of 15 sessions:** a save until the preview shows it takes 21.7 to
  22.2 ms in median; both processes of a session hold 130.5 to 130.6 MiB after the first preview.
- **A project with a crate, three runs:** the first start prepares the dependencies in 381 to 417
  ms, later starts in 106 to 110 ms; the request after a change of the page takes 6.85 to 6.94 ms
  in median, after a change of `Cargo.toml` 116.2 to 116.6 ms.

## 0.1.30

Measured on 2026-12-22 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.29. What changed: the place of a payload thrown inside a crate is read from the library, which
adds two functions of the library to the seed, and an item in `.ctors` or `.dtors` is refused.
Every phase of `measure.py` ran, against 0.1.29 as installed from crates.io, from 02:44 to 04:26;
`install` did not run, because neither the installer nor the toolchain changed.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-10 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 2,687,080 bytes, the build of the commit `9a0ad0c`; the published program differs from it in the place of a payload thrown where the caller is tracked, which no measured request takes, and in one sentence of the description of the output schema, 2,686,760 bytes |
| Compared with | `rusterpret` 0.1.29 as installed from crates.io, 2,682,048 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | all 35 waits for a load below 0.9 reached it, the longest after 145 s; other processes used 0.02 to 0.08 processors during a kept run (one run that saw 0.65 was repeated) |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

The phases ran on a worktree of their own in which nothing was edited, and while they ran the
developer built and tested nothing. The raw output and the report are in
`research/2026-12-22-0.1.30/measurement/`.

### Requests in 0.1.30

Three runs of the benchmark per program in turn, without the interface, the library dropped from
the page cache before every run. The lowest and the highest median and p95 of the three runs,
milliseconds.

| Measurement | Samples | 0.1.29 median | 0.1.29 p95 | 0.1.30 median | 0.1.30 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.287 to 7.571 | 8.120 to 11.395 | 6.973 to 7.587 | 8.173 to 10.882 |
| first request of a fresh process | 20 | 35.516 to 42.543 | 51.285 to 57.866 | 35.068 to 42.250 | 48.937 to 50.911 |
| request on a reused version, 7 lines | 5,000 | 0.145 to 0.171 | 0.181 to 0.227 | 0.147 to 0.171 | 0.190 to 0.220 |
| request after an edit, 7 lines | 300 | 6.187 to 6.284 | 7.074 to 8.829 | 6.151 to 6.162 | 6.625 to 8.792 |
| request after an edit, 59 lines | 300 | 7.944 to 8.043 | 11.206 to 11.706 | 7.881 to 8.014 | 9.072 to 11.433 |
| request after an edit, type error | 300 | 10.332 to 10.527 | 11.733 to 13.676 | 10.407 to 10.495 | 11.343 to 14.744 |
| request after an edit, 196 lines | 300 | 35.294 to 35.997 | 43.898 to 48.903 | 35.295 to 36.017 | 45.284 to 48.325 |
| request after an edit of a module, 101 lines | 300 | 24.789 to 24.997 | 32.481 to 33.119 | 24.587 to 24.785 | 32.456 to 33.759 |
| request fib(27) interpreted | 30 | 31.585 to 32.115 | 33.054 to 33.608 | 31.843 to 33.747 | 32.679 to 51.376 |
| request stopped by the step limit | 10 | 479.079 to 494.404 | 493.574 to 500.550 | 487.900 to 493.148 | 491.964 to 499.315 |
| form that stores a case (`sync_all`) | 300 | 67.075 to 67.392 | 78.366 to 104.258 | 67.038 to 67.184 | 78.059 to 78.598 |
| form for a case that is stored already | 300 | 0.409 to 0.450 | 0.645 to 0.749 | 0.410 to 0.441 | 0.584 to 0.784 |

- **No request is slower than with 0.1.29:** the ranges of the three runs overlap in every row but
  two, the request after an edit of 7 lines and of a module, where 0.1.30 lies 0.03 and 0.004 ms
  lower. The eleven example programs take the same number of steps in both, but for `system.rs`,
  whose number moves from run to run with both.
- In every run of both programs one first request of a fresh process took about one second
  (1,163 to 1,204 ms with 0.1.30), as in the versions before.
- The library written again took 14.64 to 14.90 s with 0.1.30 and 14.47 to 14.79 s with 0.1.29.

### The requests on the final code of 0.1.30

The measurement above ran on `9a0ad0c`, before the correction of F8, which changed two places of the interpreter that run only after a panic; its absolute numbers stay those of the table above. The phase `benchmarks` ran twice more on the final code (`2415a1f`, the program of `dba962d`), in turn with 0.1.29 as installed, three runs each (`research/2026-12-22-0.1.30/measurement-final/`, `measurement-quiet/`):

- **Under load on the disk,** 08:26 to 08:48, while the daily check of the system (`aide`) read the disk: the pressure on it was 30 to 92 percent for some process (median 65), none of the six waits for a load below 0.9 reached it (1.00 to 1.67), and other processes used 0.08 to 0.10 processors. Its times are no numbers for this table. The eleven example programs take the same number of steps as with 0.1.29; thirteen of fourteen rows overlap or lie lower with 0.1.30, and the request after an edit of 59 lines lay higher, 7.988 to 8.028 ms in median beside 7.826 to 7.927 ms.
- **On a quiet machine,** 10:22 to 10:37, all six waits reached their threshold: the same row lay 0.003 ms apart, 7.933 to 8.051 ms beside 7.866 to 7.930 ms; every other row overlaps or lies lower with 0.1.30 (fib(27) 31.375 to 31.422 ms beside 32.068 to 32.426 ms). In the first quiet run, on `9a0ad0c`, that row lay the other way round, 7.881 to 8.014 ms beside 7.944 to 8.043 ms.
- **Three programs in turn on that row alone,** 10:38 to 10:40: 0.1.29 as installed, the build of `9a0ad0c` and the one of `dba962d`, five rounds of 300 edits each, the order changed every round, a page served as one file, with a load of 1.94 to 2.10 that is mostly the run itself (`research/2026-12-22-0.1.30/three-arms/`). The medians of the rounds lie at 6.823 to 6.945 ms, 6.856 to 6.894 ms and 6.845 to 6.968 ms, and overlap. The request after an edit of 59 lines is as fast as with 0.1.29; what the runs before showed is the spread between runs, about 0.1 ms.

### Endurance, the interface, the playground and a project with a crate in 0.1.30

- **`endurance`, three runs:** a preparation of 196 lines takes 35.3 to 35.7 ms in median with one
  client and 35.6 ms with four clients on four pages on a quiet machine, and 97.9 to 102.0 ms
  while every processor is busy. After 5,001 preparations of one client the analysis process
  holds 62.3 to 63.6 MiB of anonymous memory.
- **24 pages, each asked once and edited twice, with the interface:** the server holds 43.5 MiB of
  anonymous memory at the end with both programs. The analysis process holds 140.5 MiB with 0.1.30
  and 170.9 MiB with 0.1.29 in this run, where 0.1.29 held 134.8 MiB in its own measurement: that
  number moves between runs of the same program by more than the two programs differ.
- **The long run of `measure.py`, four clients on four pages,** 100,000 preparations with 0.1.30
  and 20,000 with 0.1.29: after 20,000 the analysis processes hold 339.5 MiB of anonymous memory (the server counted in, see the correction of 2026-12-27 in 0.1.44)
  where 0.1.29 holds 308.3 MiB, and 361.6 MiB after 100,000 (0.1.29 in its own measurement: 335.9
  and 379.1 MiB). Two of the four processes stand at about 93 MiB and two at 74 MiB; what the
  processes hold more since 0.1.27 is unchanged and not explained (M1 of the inventory).
- **`interface`, three runs:** a write and a run of 8 lines through the HTTP API take 6.436 to
  6.657 ms in median, of 196 lines 33.322 to 34.619 ms; an unchanged page of 8 lines 0.422 to
  0.423 ms.
- **The playground, three runs of 15 sessions:** a save until the preview shows it takes 22.0 to
  22.3 ms in median; both processes of a session hold 130.7 to 130.8 MiB after the first preview.
- **A project with a crate, three runs:** the first start prepares the dependencies in 376 to 423
  ms, later starts in 107 to 110 ms; the request after a change of the page takes 6.83 to 6.88 ms
  in median, after a change of `Cargo.toml` 115.3 to 116.7 ms.

### A hash table as in the native program, measured and not taken

The standard library is prepared with `--cfg miri`, under which `hashbrown` takes its generic group
of 8 bytes. An arm that prepares `hashbrown` without that mark (`research/2026-12-22-0.1.30/hashbrown/`)
gives the table of the native program: a set of 1 to 7 elements has a capacity of 14 as natively
where it has 7 now, and a map with a fixed hasher is walked in the native order also from 100
entries on. The page of the arm, which fills a `HashMap` and a `HashSet`, took with x = 1,000 17.9 ms with the arm and 12.3
to 12.6 ms without, 42 to 45 percent more, because the SSE2 group runs as interpreted vector
operations. Not taken: Rust promises neither value.

## 0.1.29

Measured on 2026-12-21 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.28. What changed: behind the interface the analysis uses a second prepared library whose files
name the toolchain by the placeholder, and the loader leads that placeholder to the sources of the
library; without the interface nothing changed. Every phase of `measure.py` ran, against 0.1.28 as
installed from crates.io, from 18:56 to 20:41; `install` did not run, because neither the installer
nor the toolchain changed. Before it, the costs of the second library and the request after a save
behind the interface were measured in turn (`research/2026-12-21-0.1.29/arms/`).

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-10 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 2,679,920 bytes, the build of the commit `388afb0` |
| Compared with | `rusterpret` 0.1.28 as installed from crates.io, 2,674,992 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | all 35 waits for a load below 0.9 reached it, the longest after 120 s; other processes used 0.02 to 0.13 processors during a kept run (one run that saw 0.87 was repeated) |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

The phases ran on a worktree of their own in which nothing was edited, and while they ran the
developer built and tested nothing. The raw output and the report are in
`research/2026-12-21-0.1.29/measurement/`.

### Requests in 0.1.29

Three runs of the benchmark per program in turn, without the interface, the library dropped from
the page cache before every run. The lowest and the highest median and p95 of the three runs,
milliseconds.

| Measurement | Samples | 0.1.28 median | 0.1.28 p95 | 0.1.29 median | 0.1.29 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.095 to 7.104 | 8.254 to 11.053 | 6.949 to 7.511 | 7.780 to 11.301 |
| first request of a fresh process | 20 | 35.507 to 36.591 | 51.382 to 55.106 | 35.776 to 48.184 | 46.919 to 57.695 |
| request on a reused version, 7 lines | 5,000 | 0.176 to 0.208 | 0.233 to 0.253 | 0.163 to 0.189 | 0.219 to 0.260 |
| request after an edit, 7 lines | 300 | 6.200 to 6.276 | 7.738 to 9.163 | 6.245 to 6.309 | 7.106 to 9.258 |
| request after an edit, 59 lines | 300 | 7.945 to 8.016 | 9.402 to 11.289 | 7.802 to 7.975 | 9.181 to 9.533 |
| request after an edit, type error | 300 | 10.459 to 10.604 | 11.294 to 14.736 | 10.417 to 10.532 | 12.316 to 21.480 |
| request after an edit, 196 lines | 300 | 35.721 to 36.549 | 48.569 to 49.085 | 35.255 to 35.928 | 44.695 to 48.794 |
| request after an edit of a module, 101 lines | 300 | 24.810 to 25.060 | 33.400 to 35.015 | 24.780 to 25.057 | 30.652 to 34.022 |
| request fib(27) interpreted | 30 | 30.361 to 30.930 | 31.957 to 37.162 | 31.493 to 31.909 | 32.972 to 52.726 |
| request stopped by the step limit | 10 | 463.834 to 471.770 | 478.719 to 485.665 | 477.124 to 479.737 | 485.871 to 507.706 |
| form that stores a case (`sync_all`) | 300 | 67.097 to 67.123 | 78.291 to 78.840 | 67.112 to 67.151 | 78.257 to 100.647 |
| form for a case that is stored already | 300 | 0.398 to 0.429 | 0.516 to 0.733 | 0.427 to 0.433 | 0.740 to 0.765 |

- **The request after an edit is as fast as with 0.1.28;** without the interface the program takes
  the same library and the same path.
- **Two requests that only interpret are slower in this run:** fib(27) by about 1 ms (31.5 to 31.9
  beside 30.4 to 30.9 ms) and the request stopped by the step limit by about 10 ms (477.1 to 479.7
  beside 463.8 to 471.8 ms). 0.1.29 changes no line of the interpreter; in the measurement of 0.1.28
  the request stopped by the step limit was slower for 0.1.28 beside 0.1.27 in the same way, with no
  change of the interpreter either, and fib(27) overlapped. It was looked at once more and not
  followed further: the difference follows the build of the program, not the code of a request.
- In every run of both programs one first request of a fresh process took about one second, as in
  the versions before.
- The first start with an empty cache folder took 14.79 to 14.95 s with 0.1.29 and 14.78 to 15.09 s
  with 0.1.28, three starts each in turn without the interface; 104,914,179 bytes in the cache
  folder with both. A release build from a clean target folder took 14.78 s.

### The two prepared libraries in 0.1.29

Three rounds in turn with 0.1.28 as installed (`arms/starts.txt`), each start with a page of 3 lines,
seconds until the address is printed, load 1.8 to 6.5:

| Case | 0.1.28 | 0.1.29 |
| --- | ---: | ---: |
| first start, without the interface | 14.78 to 14.86 | 14.68 to 15.04 |
| first start, with the interface | 14.57 to 14.88 | 14.69 to 14.97 |
| a start in the other way after the first | 0.01 | 14.55 to 15.00 |
| a later start in either way | 0.01 | 0.01 |
| the cache folder after both ways | 106,497,245 bytes | 211,147,114 bytes |
| a start after an update from 0.1.28, without the interface | | 14.19 to 14.84 |
| the same, with the interface | | 14.29 to 14.90 |

After an update from 0.1.28 with both ways used, the cache folder holds 317,644,359 bytes: the folder
of 0.1.28 and both of 0.1.29.

### Behind the interface in 0.1.29

In turn with 0.1.28, with the interface, milliseconds, median and p95 of all requests pooled
(`arms/`):

| Measurement | Requests | 0.1.28 | 0.1.29 |
| --- | ---: | ---: | ---: |
| save and request, 8 lines | 1,800 | 6.070 / 7.080 | 6.079 / 6.808 |
| save and request, 190 lines | 1,800 | 10.236 / 11.197 | 10.268 / 11.173 |
| save and request, a type error that quotes a line of the library | 1,200 | 12.26 to 12.76 in median per round | 12.25 to 12.43 in median per round |
| 24 pages saved in turn, median of the blocks | 6,000 | 14.864 / 16.710 | 14.984 / 16.694 |

The analysis processes hold the same memory, 80.5 to 94.4 MiB beside 80.9 to 94.7 MiB anonymous
after 1,000 preparations of 24 pages. The three runs of `interface` give 6.484 to 6.591 ms in median
for a write and a run through the HTTP API of 8 lines.

### Endurance, the playground and a project with a crate in 0.1.29

- **`endurance`, three runs:** a preparation of 196 lines takes 35.4 to 35.6 ms in median with one
  client and with four clients on four pages on a quiet machine, and 98.4 to 100.8 ms while every
  processor is busy.
- **24 pages, each asked once and edited twice, with the interface:** the server holds 43.4 MiB of
  anonymous memory at the end, as 0.1.28 does; the analysis process 134.8 MiB beside 138.0 MiB.
- **The long run of `measure.py`, four clients on four pages,** 100,000 preparations with 0.1.29
  and 20,000 with 0.1.28: after 20,000 the analysis processes hold 335.9 MiB of anonymous memory (the server counted in, see the correction of 2026-12-27 in 0.1.44)
  where 0.1.28 holds 319.1 MiB, and 379.1 MiB after 100,000, with three of the four processes at
  about 93 MiB; the fourth arena of the allocator of 0.1.27 is still there.
- **The playground, three runs of 15 sessions:** a save until the preview shows it takes 21.7 to
  22.1 ms in median; both processes of a session hold 130.6 MiB after the first preview.
- **A project with a crate, three runs:** the first start prepares the dependencies in 375 to 410
  ms, later starts in 108 to 135 ms; the request after a change of the page takes 6.85 to 6.95 ms
  in median, after a change of `Cargo.toml` 115.8 to 117.8 ms.

### The fourth arena of the allocator, measured after the publication of 0.1.29

Since 0.1.27 the analysis processes of four clients on four pages hold more memory than with 0.1.26.
Measured on 2026-12-22 from 00:05 to 02:02 (`research/2026-12-22-0.1.30/`):

- **Where the fourth arena comes from.** For every analysis the analysis process starts three
  threads: a helper of the jobserver, the thread of the compiler and a second thread of its pool;
  the thread of the compiler sends the early answer, and the closing answer follows when the
  analysis has returned. In two rounds of six minutes, about 39,000 preparations each, no analysis
  process of 0.1.26 took a fourth arena of glibc, and five of eight of 0.1.29 did, after 4,676 to
  31,808 requests; in three of the five, three threads of the compiler lived at that moment where
  one analysis has two. The thread of the pool of the last analysis was still alive when the next
  analysis started its threads. Until 0.1.26 the server got its answer only after the program had
  been written, which left that thread the time to end.
- **An arm that waits for those threads,** at most 5 ms before every analysis, measured in turn
  with 0.1.29 and 0.1.26, 55,000 preparations each, two rounds: no analysis process took a fourth
  arena, and the four held 323.0 and 287.3 MiB of anonymous memory at the end where 0.1.29 held
  346.6 and 307.1 MiB and 0.1.26 259.3 and 269.7 MiB. A copy with a counter waited before 211 of
  55,000 analyses, 146 µs in median and at most 1.8 ms. The request after a save was as fast;
  four clients without a pause on one page took 0.4 ms more in median and 1 ms more at the p95 in
  both rounds.
- **Not taken:** with three arenas an analysis process still holds 73 to 82 MiB where 0.1.26 held
  54 to 71 MiB, so the fourth arena is only a part of the difference, and the arm costs a little
  where four clients share one page. The rest of the difference was not explained; no version was
  published for it.

## 0.1.28

Measured on 2026-12-21 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.27. What changed in the path of a request: an analysis process notes the hash of every crate and
translates a page again when a crate was compiled again, and the loader reads the type of a file at
its handle and, when the file does not open, from its metadata. Every phase of `measure.py` ran,
against 0.1.27 as installed from crates.io, from 15:47 to 17:25; `install` did not run, because
neither the installer nor the toolchain changed. The measurements of memory over 100,000
preparations and of the arm of two arenas follow the tables.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-10 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 2,674,800 bytes, the build of the commit `3f7c208`, whose program is the one of `d3e909d` with the number 0.1.28 |
| Compared with | `rusterpret` 0.1.27 as installed from crates.io, 2,652,520 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | all 34 waits for a load below 0.9 reached it, the longest after 115 s; other processes used 0.03 to 0.20 processors during a run |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

The phases ran on a worktree of their own in which nothing was edited, and while they ran the
developer built and tested nothing. The raw output and the report are in
`research/2026-12-21-0.1.28/measurement/`.

### Requests in 0.1.28

Three runs of the benchmark per program in turn, the library dropped from the page cache before
every run. The lowest and the highest median and p95 of the three runs, milliseconds.

| Measurement | Samples | 0.1.27 median | 0.1.27 p95 | 0.1.28 median | 0.1.28 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 6.967 to 7.429 | 7.990 to 8.927 | 6.956 to 7.319 | 7.965 to 9.970 |
| first request of a fresh process | 20 | 35.257 to 35.670 | 49.913 to 51.976 | 35.445 to 37.257 | 47.426 to 51.407 |
| request on a reused version, 7 lines | 5,000 | 0.172 to 0.181 | 0.228 to 0.239 | 0.157 to 0.205 | 0.189 to 0.229 |
| request after an edit, 7 lines | 300 | 6.109 to 6.205 | 7.167 to 9.090 | 6.110 to 6.256 | 6.903 to 8.486 |
| request after an edit, 59 lines | 300 | 7.866 to 8.019 | 8.834 to 10.654 | 7.917 to 8.020 | 10.707 to 10.897 |
| request after an edit, type error | 300 | 10.397 to 10.583 | 11.804 to 15.274 | 10.440 to 10.544 | 11.425 to 14.598 |
| request after an edit, 196 lines | 300 | 35.719 to 35.914 | 46.193 to 48.754 | 35.573 to 35.818 | 45.520 to 48.097 |
| request after an edit of a module, 101 lines | 300 | 24.509 to 24.773 | 29.116 to 33.654 | 24.687 to 24.871 | 32.534 to 33.756 |
| request fib(27) interpreted | 30 | 30.909 to 31.215 | 32.128 to 32.516 | 30.979 to 31.710 | 32.614 to 32.695 |
| request stopped by the step limit | 10 | 468.167 to 477.335 | 475.801 to 517.916 | 477.806 to 484.861 | 490.605 to 493.063 |
| form that stores a case (`sync_all`) | 300 | 67.064 to 67.088 | 78.125 to 78.167 | 67.050 to 67.079 | 78.030 to 78.300 |
| form for a case that is stored already | 300 | 0.393 to 0.431 | 0.492 to 0.756 | 0.399 to 0.435 | 0.730 to 0.762 |

- **The request after an edit is as fast as with 0.1.27:** the ranges of the medians overlap in
  every row of an edit; for the module of 101 lines the median is 0.1 to 0.2 ms higher (24.687 to 24.871
  beside 24.509 to 24.773 ms), and for 59 lines the p95 is higher (10.707 to 10.897 beside 8.834
  to 10.654 ms). The request stopped by the step limit took 477.8 to 484.9 ms in median beside
  468.2 to 477.3 ms; nothing of this version touches the interpreter.
- In every run of both programs one first request of a fresh process took about one second, as in
  the versions before (the highest value, 1,023 to 1,087 ms with 0.1.28).
- The first start with an empty cache folder took 14.06 to 14.95 s with 0.1.28 and 14.74 to 14.98 s
  with 0.1.27, three starts each in turn, at a load of 1.0 to 1.8; 104,914,179 bytes in the cache
  folder with both. A release build from a clean target folder took 14.74 s at a load of 1.0.

### Endurance, many pages and the long run in 0.1.28

- **`endurance`, three runs:** a preparation of 196 lines takes 35.3 to 35.6 ms in median with
  one client and 35.5 to 35.8 ms with four clients on four pages on a quiet machine, and 97.9 to
  101.0 ms while every processor is busy.
- **24 pages, each asked once and edited twice, with the interface:** the server holds 43.4 MiB
  of anonymous memory at the end, as 0.1.27 does in the same run; the analysis process 139.3 MiB
  beside 134.7 MiB.
- **The long run of `measure.py`, four clients on four pages,** for 100,000 preparations with
  0.1.28 and 20,000 with 0.1.27: after 20,000 the analysis processes together hold 342.9 MiB of
  anonymous memory where 0.1.27 holds 355.8 MiB; over 100,000 the sum moves between 296.5 and
  382.5 MiB, with three of the four processes at about 93 MiB at the end.
- **The same load in turn with 0.1.26 and 0.1.27, 100,000 preparations each, two rounds**
  (`research/2026-12-21-0.1.28/long/hundred-thousand.txt`, a page of 196 lines on four pages, the
  sum of the anonymous memory of the four analysis processes, median of the last 50,000):

| Round | 0.1.26 | 0.1.27 |
| ---: | ---: | ---: |
| 1 | 301.4 MiB | 359.2 MiB |
| 2 | 287.9 MiB | 348.2 MiB |

  0.1.27 is 19 to 21 percent higher and highest at the end; the plateau is higher, not only reached
  earlier. In two or three of the four processes of 0.1.27 the allocator of glibc keeps a fourth
  arena of threads, which no process of 0.1.26 has at any point. 0.1.28 does not change this.

### The same call through four ways in 0.1.28

Three runs of `interface` with 0.1.28 alone. The request after a save through the HTTP API takes
6.170 to 6.258 ms in median for 8 lines and 35.081 to 35.166 ms for 196 lines; an unchanged
request through MCP over standard input 0.098 to 0.102 ms for 8 lines. All three runs and the times
of every way are in `research/2026-12-21-0.1.28/measurement/`.

### The playground and a project with a crate in 0.1.28

- **The playground, three runs of 15 sessions:** a save until the preview shows it takes 22.8 to
  23.0 ms in median, beside 22.7 to 22.9 ms for the same page from `serve`; both processes of a
  session hold 130.8 MiB after the first preview.
- **A project with a crate, three runs:** the first start prepares the dependencies in 393 to 422
  ms, later starts prepare them in 108 to 110 ms; the request after a change of the page takes 6.82
  to 7.00 ms in median, after a change of `Cargo.toml` 116.2 to 117.1 ms.

### A crate compiled again in 0.1.28

The project of `research/2026-12-21-0.1.28/recompiled/`, a crate of a directory source whose
description and body change, five starts per program in turn, the preparation of the page after the
change as the server logs it (`research/2026-12-21-0.1.28/reset/prepared.txt`):

| Program | First preparation | After the crate was compiled again | Library functions translated again |
| --- | ---: | ---: | ---: |
| 0.1.27 | 135 to 143 ms | 18 to 23 ms, with the old code | 0 |
| 0.1.28 | 133 to 141 ms | 93 to 120 ms | 1,006 |

The price of the correction is 75 to 100 ms once, after cargo has compiled a crate again: the
analysis process translates the seed and the page anew. The time cargo itself takes for the crate
comes on top, with both programs.

### The arm of two arenas, measured and not taken

`MALLOC_ARENA_MAX=2` for the analysis process, set by the server where the operator has not set it,
measured in turn against the candidate `d3e909d` from 13:38 to 14:42
(`research/2026-12-21-0.1.28/arena/`). Milliseconds, median and p95, all requests of all rounds
pooled:

| Measurement | Requests | Candidate | Arm |
| --- | ---: | ---: | ---: |
| save and request, 8 lines, no pause | 1,800 | 6.066 / 6.983 | 6.266 / 6.989 |
| save and request, 190 lines, no pause | 1,800 | 10.235 / 10.962 | 10.371 / 11.658 |
| save and request, 8 lines, 0.2 s pause | 600 | 7.711 / 9.055 | 7.876 / 8.965 |
| save and request, 190 lines, 0.2 s pause | 600 | 11.710 / 12.549 | 11.751 / 12.800 |
| 24 pages saved in turn, median of the blocks | 6,000 | 14.896 / 16.541 | 14.964 / 16.901 |

With the arm each analysis process keeps one arena of threads, and four clients on four pages
hold 182.1 and 194.1 MiB over 50,000 preparations where the candidate holds 320.5 and 295.7 MiB and
0.1.26 308.4 and 264.9 MiB. A new page (13.2 to 14.6 beside 14.0 to 15.3 ms) and the first request
after a start (33.0 beside 34.5 to 35.2 ms) were faster with the arm, an unchanged request the
same. The request after a save without a pause was slower in median in every one of six rounds,
by 0.1 to 0.2 ms, which is the step a developer repeats; the arm was left out.

## 0.1.27

Measured on 2026-12-21 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.26. What changed: an analysis process answers before the compiler tears down its session, the
server keeps the library functions of the seed once per analysis process, and the wait for the
teardown of the last analysis is bounded to one second. Every phase of `measure.py` ran, against
0.1.26 as installed from crates.io, from 04:08 to 06:21; `install` did not run, because neither
the installer nor the toolchain changed. Before it, each change was measured in turn against the
version before it with the scripts of `research/2026-12-21-0.1.27/`, and those numbers follow the
tables of `measure.py`.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-10 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 2,652,456 bytes, the build of the commit `786a9b9`, whose program is the one of `3da49fa` |
| Compared with | `rusterpret` 0.1.26 as installed from crates.io, 2,610,768 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | of 35 waits for a load below 0.9, 7 reached it and 28 measured after 60 s (one after 300 s) at a load of 1.1 to 3.9; other processes used 0.05 to 0.38 processors during a run. From about 04:05 to 05:30 the daily check of AIDE read the disk |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

The phases ran on a worktree of their own in which nothing was edited, and while they ran the
developer built and tested nothing. The background limit of the session ended the run in the
second run of `playground`; `playground` and `crates` then ran again in full. The raw output and
the report are in `research/2026-12-21-0.1.27/measurement/`.

### Requests in 0.1.27

Three runs of the benchmark per program in turn, the library dropped from the page cache before
every run. The lowest and the highest median and p95 of the three runs, milliseconds.

| Measurement | Samples | 0.1.26 median | 0.1.26 p95 | 0.1.27 median | 0.1.27 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 6.925 to 7.208 | 7.519 to 8.069 | 6.966 to 7.364 | 8.395 to 10.255 |
| first request of a fresh process | 20 | 36.594 to 49.597 | 52.487 to 54.824 | 36.341 to 43.904 | 49.786 to 51.099 |
| request on a reused version, 7 lines | 5,000 | 0.172 to 0.198 | 0.215 to 0.239 | 0.145 to 0.172 | 0.180 to 0.231 |
| request after an edit, 7 lines | 300 | 6.515 to 6.869 | 7.788 to 9.141 | 6.123 to 6.320 | 7.809 to 9.359 |
| request after an edit, 59 lines | 300 | 8.260 to 8.534 | 9.269 to 11.615 | 7.840 to 8.038 | 10.693 to 11.474 |
| request after an edit, type error | 300 | 10.481 to 10.551 | 11.343 to 16.096 | 10.406 to 10.570 | 11.456 to 12.423 |
| request after an edit, 196 lines | 300 | 36.825 to 37.214 | 43.351 to 48.528 | 35.560 to 35.962 | 45.387 to 47.603 |
| request after an edit of a module, 101 lines | 300 | 25.541 to 25.787 | 28.147 to 32.438 | 24.710 to 24.836 | 32.867 to 34.833 |
| request fib(27) interpreted | 30 | 31.136 to 31.843 | 33.251 to 33.888 | 31.236 to 31.431 | 32.310 to 47.791 |
| request stopped by the step limit | 10 | 476.739 to 481.643 | 485.687 to 498.060 | 475.698 to 479.679 | 486.841 to 503.020 |
| form that stores a case (`sync_all`) | 300 | 67.069 to 67.081 | 77.843 to 78.173 | 67.058 to 167.697 | 78.216 to 201.163 |
| form for a case that is stored already | 300 | 0.413 to 0.428 | 0.749 to 0.764 | 0.393 to 0.429 | 0.556 to 0.754 |

- **The request after an edit is 0.4 to 1.3 ms faster in median,** the step of the early answer:
  6.515 to 6.869 ms became 6.123 to 6.320 ms for 7 lines and 36.825 to 37.214 ms became 35.560 to
  35.962 ms for 196 lines. The p95 is about the same; for the module of 101 lines it is higher
  (32.867 to 34.833 beside 28.147 to 32.438 ms).
- **The form that stores a case** took 167.7 ms in median in one run of 0.1.27 and 67 ms in the
  others; it waits for `sync_all` on the turning disk, and 0.1.26 took 111 to 134 ms in median in
  its runs with the library written again (`older_written`), while AIDE read that disk. It was
  not looked into further: nothing of this version touches the store of a form.
- In every run of both programs one first request of a fresh process took 964 to 1,034 ms, as in
  the versions before.
- The first start with an empty cache folder took 14.71 to 15.48 s with 0.1.27 and 14.77 to 15.26 s
  with 0.1.26, three starts each in turn, at a load of 1.9 to 4.0; 104,914,179 bytes in the cache
  folder with both. A release build from a clean target folder took 14.64 s at a load of 2.7.

### Endurance, many pages and the long run in 0.1.27

- **`endurance`, three runs:** a preparation of 196 lines takes 35.3 to 35.7 ms in median with
  one client and 35.6 to 35.8 ms with four clients on four pages on a quiet machine, and 98.3 to
  100.7 ms while every processor is busy.
- **24 pages, each asked once and edited twice, with the interface:** the server holds 43.4 MiB
  of anonymous memory at the end where 0.1.26 holds 82.7 MiB in the same run; the analysis process
  132.7 MiB beside 136.3 MiB. During the first pass the server grows by 1.3 MiB per page where 0.1.26
  grows by 3.0 MiB.
- **The long run, four clients on four pages,** for 100,000 preparations with 0.1.27 and 20,000
  with 0.1.26: after 20,000 the analysis processes together hold 322.1 MiB of anonymous memory
  where 0.1.26 holds 279.0 MiB, and the server 51.5 MiB beside 45.9 MiB. Over 100,000 the sum moves
  between 277.4 and 387.8 MiB, in steps of about 19 MiB in one process at a time that partly go
  down again, and ends at 385.1 MiB; 0.1.0 moved between 312.7 and 360.0 MiB in its own run of
  this kind. Why 0.1.27 is higher after 20,000 was not found. With one client and one page
  (`endurance`) the analysis process holds 61.6 to 62.3 MiB from the 1,000th to the 3,000th
  preparation, and in one of three runs it takes one such step of about 20 MiB after that.

### The same call through four ways in 0.1.27

Three runs of `interface` with 0.1.27 alone. The first request after a change through the HTTP
API takes 6.810 ms in median for 8 lines in the first run and 37.131 ms for 196 lines; the pass of
0.1.26 had 7.237 to 7.622 ms and 37.044 to 37.541 ms, three runs, measured on another day. All
three runs and the times of every way are in `research/2026-12-21-0.1.27/measurement/`.

### The playground and a project with a crate in 0.1.27

- **The playground, three runs of 15 sessions:** a save until the preview shows it takes 22.7 to
  22.9 ms in median, beside 22.7 to 22.9 ms for the same page from `serve`; both processes of a
  session hold 130.6 to 130.7 MiB after the first preview.
- **A project with a crate, three runs:** the first start prepares the dependencies in 459 to 530
  ms, later starts in 109 to 111 ms in median; the request after a change of the page takes 6.81
  to 6.89 ms in median, after a change of `Cargo.toml` 115.7 to 116.6 ms.

### On a Mac in 0.1.27

The agent "Rusterpret Debugger" measured on a MacBook with Apple M5 Max (macOS 27.3) in turn
against 0.1.26 as installed from crates.io, the candidate `6992aa6`, whose program differs from the
released one only in the two corrections of the review, with the scripts of this section
(`research/2026-12-21-0.1.27/mac-6992aa6/`). Median and p95 in ms, 0.1.26 → 0.1.27:

| Measurement | Requests | Median | p95 |
| --- | ---: | ---: | ---: |
| 8 lines, no pause | 1,800 | 2.435 → 2.322 | 3.043 → 2.496 |
| 190 lines, no pause | 1,800 | 4.930 → 4.799 | 5.232 → 5.589 |
| 8 lines, 0.2 s pause | 600 | 13.446 → 12.835 | 15.330 → 14.610 |
| 190 lines, 0.2 s pause | 600 | 19.334 → 18.527 | 21.223 → 20.260 |
| 8 lines, 1 s pause | 240 | 14.582 → 13.912 | 15.803 → 15.232 |
| 190 lines, 1 s pause | 240 | 20.329 → 19.420 | 21.880 → 20.812 |
| the first request of a new page | 240 | 8.055 → 6.676 | 9.437 → 7.903 |
| 24 pages in turn | 3,000 | 8.540 → 7.069 | 9.057 → 7.698 |

The median is lower everywhere; the p95 is lower in every row but one: 190 lines without a pause,
5.232 → 5.589 ms. The resident memory of the server after 1,000 changes of 24 pages was 86.0 to
87.2 MiB with 0.1.26 and 34.8 to 34.9 MiB with 0.1.27, three runs each; macOS gives no anonymous
memory.

### The request after a save in turn, 0.1.26 and 0.1.27

Not a phase of `measure.py`: the script `turn27.py` of `research/2026-12-21-0.1.27/early/` starts
one program after the other at the same port, in an order that changes with every round, saves a
page through the HTTP API and times the request after it; every answer is checked for its status
and for `fresh`. The pages have 8 and 190 lines. A pause before every save lets the processor
lower its clock, as it does while a developer reads. Pooled over all rounds, milliseconds,
0.1.26 as built from its commit beside the program of each step.

The answer before the teardown (`fe70317` beside 0.1.26), 21 December 01:00 to 01:29, load 0.06 to
2.25:

| Pause | Page | Requests | Median | p95 | p99 |
| --- | --- | ---: | ---: | ---: | ---: |
| none | 8 lines | 1,800 | 6.579 → 6.053 | 7.379 → 7.071 | 9.314 → 8.922 |
| none | 190 lines | 1,800 | 11.024 → 10.181 | 11.856 → 10.971 | 15.321 → 14.511 |
| 0.2 s | 8 lines | 600 | 8.820 → 7.339 | 12.461 → 9.980 | 13.404 → 10.832 |
| 0.2 s | 190 lines | 600 | 12.858 → 11.277 | 19.063 → 12.692 | 19.711 → 16.066 |
| 1 s | 8 lines | 240 | 8.791 → 7.936 | 12.032 → 10.344 | 13.037 → 11.632 |
| 1 s | 190 lines | 240 | 13.068 → 11.804 | 19.211 → 13.274 | 19.677 → 16.291 |

The seed held once per analysis process (`5ec3c32` beside `6480c9c`, which has the answer before
the teardown), 21 December 02:13 to 02:27, load 0.05 to 2.3:

| Measurement | Requests | Median | p95 | p99 |
| --- | ---: | ---: | ---: | ---: |
| one page of 8 lines, no pause | 1,800 | 6.140 → 6.143 | 7.295 → 6.880 | 9.367 → 8.908 |
| one page of 190 lines, no pause | 1,800 | 10.324 → 10.305 | 11.238 → 11.048 | 14.860 → 14.903 |
| one page of 8 lines, 0.2 s pause | 600 | 7.929 → 7.794 | 10.714 → 9.753 | 11.703 → 11.461 |
| one page of 190 lines, 0.2 s pause | 600 | 11.843 → 11.714 | 13.259 → 13.775 | 15.956 → 16.788 |
| the first request of a new page | 240 | 18.965 → 15.102 | 22.529 → 17.416 | 28.725 → 19.949 |

With 24 pages saved in turn, three runs of 1,000 preparations per program, the median of a block
of 250 fell from 16.9 to 17.9 ms to 13.3 to 15.3 ms and the p95 from 19.7 to 20.5 ms to 16.1 to
17.4 ms: until 0.1.26 every one of these preparations sent the seed again, because an analysis
process keeps the stock of 16 pages.

What was seen and not explained:

- One request of the program with the seed took 315 ms and one 34 ms, for the page of 8 lines
  without a pause, 2 of 1,800; the highest of the other program there was 10.7 ms. In 3,600
  more requests of six runs none took more than 20 ms, and the server log shows no restart and no
  page asked again. Observed, not repeatable.
- One request of the laboratory form of the early answer took 110 ms, 1 of 1,800.
- With the answer before the teardown, the p95 of the page of 190 lines without a pause was higher
  than that of 0.1.26 in 6 of 16 rounds of 300 saves, up to 14.9 ms beside at most 12.7 ms, though
  lower over all rounds. Marks in the analysis process put the slow requests, about 4.5 ms each
  and often many in a row, into the analysis itself: its thread runs that much longer on the
  processor, waits no longer for one, has as many page faults and uses the same arenas of the
  allocator. Its core runs at 2.2 to 2.4 GHz from the start to the end of the analysis instead of
  4.3 GHz (governor `schedutil`). Why the early answer makes that more frequent was not found.

### After a teardown that does not end in 0.1.27

A gate holds the analysis process after its answer to one page, so that its teardown never ends;
then another page is asked. Ten runs with the release build of `6992aa6`, load 4.0 to 4.1: the
other page answers 200 with the right result after 1,039 to 1,056 ms, median 1,045.7 ms, which is
the limit of one second and a new analysis process, and the output of the server names the
teardown. The page asked before answers in 0.6 to 1.0 ms after that.

### Memory with many pages in 0.1.27

`memory27.py` of `research/2026-12-21-0.1.27/memory/` saves and asks pages in turn through the HTTP
API and reads `/proc/<pid>/status` of the server and of the analysis process after every block.

- **The analysis process does not grow.** One page saved 3,000 times with 0.1.26: 121.7 MiB
  resident and 55.7 MiB anonymous from the 250th preparation to the 3,000th. 24 pages in turn:
  134.6 to 135.3 MiB resident, 73.7 to 74.3 MiB anonymous. It holds about 11 MiB more after many
  preparations than after its first, and about 1.7 MiB per page it keeps the stock of.
- **The server held about 2.2 MiB per page until 0.1.26,** the seed copied for every page: 4.4 MiB
  anonymous before the first page and 57.2 MiB after 24 pages asked once; with 24 pages saved
  1,000 times, 60.4 to 110.0 MiB anonymous in six runs (86 to 136 MiB resident). With the seed
  held once per analysis process: 9.8 to 13.0 MiB anonymous (35 to 39 MiB resident) in six runs.
- **The analysis process with 24 pages, six runs per program, anonymous:** 70.9 to 80.4 MiB
  without the change and 68.6 to 94.7 MiB with it. The ranges overlap, the higher values of the
  new program came in the first three runs and the lower ones in the last three; a spread between
  runs whose cause was not looked for.

### What was measured and left out in 0.1.27

Each of these was measured before any of it was built into the program, and none is in 0.1.27;
the raw output is in `research/2026-12-21-0.1.27/`.

- **0.1.25 and 0.1.26 in turn** (`first/`): the request after a save differs by about 0.1 ms,
  inside the spread of the rounds. The section of 0.1.26 said of three slow preparations after a
  change of `Cargo.toml` that "0.1.25 has no such start among its ten". In turn both versions
  have such starts; they belong to the machine. That sentence was wrong to conclude anything
  from ten starts.
- **One canonical path per analysis, and no marks in the loader of a crate** (`arms/`): no gain
  that a measurement in turn shows.
- **jemalloc in a laboratory copy** (`allocator/`): the compiler of a crate inside Rusterpret as
  fast as the real one for `strsim` and half the way there for `base64`, the first start with a
  crate 6 to 9 ms faster, the analysis process with 47 percent less anonymous memory after 24
  pages (72.6 beside 136.3 MiB), and the request after a save 1.5 to 1.8 ms slower, an
  unchanged request 0.05 to 0.12 ms slower. Not taken: the request after a save is the step a
  developer repeats, and it would be a dependency with code in C.
- **The first start with `base64` stays 12 to 15 ms above 0.1.25,** the price of compiling a
  crate in a process of Rusterpret's own, measured for 0.1.26.
- **The phases of one preparation** (`phases/`), from marks in a laboratory copy, 196
  preparations: for a page of 8 lines 5.7 ms inside the compiler, of which the expansion and name
  resolution with the loading of the metadata of the standard library take 46 percent, the
  analysis 24 percent, the parser 12 percent, the teardown 10 percent and the translation of
  Rusterpret 6 percent; for 190 lines 10.2 ms with 28, 37, and 9 percent for the first, second and
  fourth of these and 13 percent for the translation. About 3.9 ms of a preparation do not depend
  on the page.
- **The settings of the allocator of glibc** (`memory/tunables.txt`), three rounds in turn:
  `arena_max=1` saves 15 MiB in the analysis process and costs 3.5 to 4.5 ms after a save with 24
  pages, a `trim_threshold` of 128 KiB saves about 10 MiB for 1 to 1.5 ms, both 21 MiB for 6 ms.
- **A new analysis process after a number of analyses** was not built: there is no growth to give
  back, and the request after it would be a cold one, 33 to 36 ms instead of 6.5 ms.

## 0.1.26

Measured on 2026-12-20 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.25. What changed concerns a server with the interface for programs: a crate is compiled by
Rusterpret itself in a process of its own, the loader of the analysis refuses an absolute path
from its form, and the text of a run is no longer replaced. Without the interface a request takes
the way it took. Measured were the two phases of `measure.py` that touch the analysis behind the
interface, `pages` with 0.1.25 as installed from crates.io in turn and `interface` with 0.1.26
alone, and the preparation of the dependencies behind the interface with both programs in turn.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-10 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 2,610,600 bytes, the build of the commit `611725d`, whose program is the one of `5d5ea17` |
| Compared with | `rusterpret` 0.1.25 as installed from crates.io, 2,595,656 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | one pass on 2026-12-20 from 21:32 to 21:45. The phase `pages` ran at a load of 2.9 to 3.5; every run of `interface` waited for a load below 0.9, which all three reached, the first after 95 s, and other processes used 0.06 to 0.10 processors during them; the starts with crates ran at a load of 2.6 to 2.8 |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Every phase was measured on the commit `611725d`, from a worktree of its own in which nothing was
edited, and while it ran the developer built and tested nothing. The benchmark and the phases
`written`, `older_written`, `reread`, `starts`, `pause`, `long`, `endurance`, `playground` and
`install` were not run. The raw output is in `research/2026-12-20-0.1.26/measurement/`.

### The same call through four ways in 0.1.26

Three runs of the phase `interface` with 0.1.26 alone: the same page asked 2,000 times and changed
200 times through each way. The table of 0.1.25 below comes from its own pass, three and a half
hours before, so the two are no comparison in turn.

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.316 to 0.365 | 0.398 to 0.418 | 0.891 to 0.923 |
| HTTP API: run | `/small` | 8 | 2000 | 0.409 to 0.422 | 0.445 to 0.482 | 0.681 to 0.756 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.438 to 0.444 | 0.470 to 0.512 | 0.694 to 0.818 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.102 to 0.114 | 0.116 to 0.212 | 0.144 to 1.554 |
| Browser: GET | `/large` | 196 | 2000 | 0.554 to 0.556 | 0.607 to 0.624 | 1.090 to 1.243 |
| HTTP API: run | `/large` | 196 | 2000 | 0.612 to 0.616 | 0.682 to 0.716 | 1.068 to 1.409 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.638 to 0.645 | 0.731 to 0.737 | 1.131 to 1.392 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.286 to 0.296 | 0.296 to 0.582 | 0.416 to 0.662 |

The first request after a change, with the save and the request apart.

| Way | Page | Change until the answer, median | Of it the save, median | The save, highest | Of it the request, median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 7.295 to 7.559 | 0.105 to 0.143 | 0.231 to 90.770 | 7.180 to 7.397 |
| HTTP API | `/small` | 7.758 to 9.047 | 0.500 to 0.670 | 0.675 to 1043.947 | 7.237 to 7.622 |
| MCP over HTTP | `/small` | 7.879 to 7.975 | 0.536 to 0.563 | 0.830 to 0.879 | 7.327 to 7.411 |
| MCP over standard input | `/small` | 7.030 to 7.106 | 0.114 to 0.130 | 23.166 to 37.976 | 6.905 to 6.973 |
| Browser | `/large` | 37.405 to 37.878 | 0.221 to 0.227 | 0.291 to 0.955 | 37.172 to 37.662 |
| HTTP API | `/large` | 37.883 to 38.357 | 0.807 to 0.817 | 1.145 to 8.611 | 37.044 to 37.541 |
| MCP over HTTP | `/large` | 38.032 to 38.377 | 0.828 to 0.861 | 1.122 to 38.420 | 37.209 to 37.500 |
| MCP over standard input | `/large` | 37.151 to 37.576 | 0.238 to 0.240 | 0.356 to 83.018 | 36.861 to 37.308 |

Beside the pass of 0.1.25, the request after a save through the HTTP API takes 7.237 to 7.622 ms
for the page of 8 lines where that pass had 7.078 to 7.168 ms, and 37.044 to 37.541 ms for the
page of 196 lines where it had 36.717 to 37.361 ms; the lowest median of every way is higher by
0.16 to 0.65 ms. The page of the measurement takes in no file, so of the new code a preparation runs
nothing but what 0.1.25 ran; whether the difference is the program or the hours between the
passes was not measured, and one save through the HTTP API took 1,044 ms in one run. A comparison
in turn belongs to 0.1.27.

### A project with a crate behind the interface in 0.1.26

The preparation of the dependencies as the server logs it, behind the interface, for a project
that uses `strsim` 0.11.1 (1,311 lines) and one that uses `base64` 0.22.1 without its default
features (6,967 lines in 21 files, its tests among them), each from a directory source, with
`measurement/crates26.sh`: five starts per program and project in turn, each with the prepared
standard library and nothing of the project compiled, and after the start three changes of
`Cargo.toml`, each followed by a request. In 0.1.25 the real compiler compiles the crate, in
0.1.26 Rusterpret in a process of its own. Milliseconds, the lowest and the highest of five
starts and of fifteen changes.

| Project | Program | First start | After a change of `Cargo.toml` |
| --- | --- | ---: | ---: |
| `strsim` | 0.1.25 | 237 to 266 | 98 to 103 |
| `strsim` | 0.1.26 | 246 to 257 | 98 to 432 |
| `base64` | 0.1.25 | 252 to 273 | 100 to 107 |
| `base64` | 0.1.26 | 264 to 288 | 100 to 163 |

Twelve of the fifteen changes with 0.1.26 take 98 to 105 ms in each project; three in a row in
one start of each project take 135, 432 and 172 ms and 130, 163 and 133 ms. What disturbed those
two starts was not found; 0.1.25 has no such start among its ten. The first start is within the
spread of the five for `strsim` and 12 to 15 ms higher at both ends for `base64`.

### A crate that asks for `HOME` behind the interface in 0.1.26

The measurement of 0.1.24, `research/2026-12-20-0.1.24/cascade.sh`: a crate of 1,311 lines above
one that asks `option_env!("HOME")`, eight starts with the interface and eight without, first with
0.1.25 as installed and then with 0.1.26. One pass.

| Program | Mode | First start | The seven starts after it |
| --- | --- | ---: | ---: |
| 0.1.25 | with the interface | 273 | 195 to 416 |
| 0.1.25 | without the interface, after the starts with it | 268 | 99 to 103 |
| 0.1.26 | with the interface | 277 | 99 to 114 |
| 0.1.26 | without the interface, after the starts with it | 270 | 101 to 102 |

With 0.1.26 nothing is compiled again after the first start behind the interface.

### Memory with 24 pages in 0.1.26

A folder of 24 pages, each asked once and edited twice, one run per version, with the interface.
0.1.25 had just prepared its standard library in that pass, the library of 0.1.26 was prepared
before, which is why the analysis process of 0.1.25 starts higher.

| After | 0.1.25, server | 0.1.26, server | 0.1.25, analysis process | 0.1.26, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 51.2 MiB | 27.2 MiB |
| 24 pages, first preparation of each | 76.4 MiB | 76.4 MiB | 115.4 MiB | 127.0 MiB |
| the first edit of every page | 82.5 MiB | 82.5 MiB | 133.4 MiB | 133.0 MiB |
| the second edit of every page | 82.7 MiB | 82.7 MiB | 137.4 MiB | 133.8 MiB |

## 0.1.25

Measured on 2026-12-20 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.24. What changed concerns a server with the interface for programs alone: the loader of the
analysis answers a refused file with a source text, the analysis process works in an empty folder
of the cache, which it checks before every preparation, and the place of a diagnostic is formed
from its name. Without the interface a request takes the way it took. So only the two phases of
`measure.py` that touch the analysis behind the interface ran: `pages`, with 0.1.24 as installed
from crates.io in turn, and `interface`, with 0.1.25 alone, as for 0.1.24.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-10 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 2,595,336 bytes, the build of the commit `55f4e1f`, whose program is the one of `60769f1` |
| Compared with | `rusterpret` 0.1.24 as installed from crates.io, 2,592,232 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | one pass of `measure.py` on 2026-12-20 from 18:05 to 18:14. The phase `pages` waits for nothing and ran at a load of 5.8 to 6.4, while other agents built on the machine; every run of `interface` waited for a load below 0.9, which all three reached, the first after 260 s, and other processes used 0.11 to 0.17 processors during them |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Every phase was measured with `measure.py` of the repository on the commit `55f4e1f`, from a
worktree of its own in which nothing was edited, and while it ran the developer built and tested
nothing. The benchmark and the phases `written`, `older_written`, `reread`, `starts`, `pause`,
`long`, `endurance`, `playground` and `install` were not run: none of them reaches the code that
changed but through the analysis behind the interface, which `interface` times. The raw output is
in `research/2026-12-20-0.1.25/measurement/`.

### The same call through four ways in 0.1.25

Three runs of the phase `interface` with 0.1.25 alone: the same page asked 2,000 times and changed
200 times through each way. The table of 0.1.24 below comes from its own pass, three hours before,
so the two are no comparison in turn.

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.319 to 0.366 | 0.369 to 0.405 | 0.694 to 0.875 |
| HTTP API: run | `/small` | 8 | 2000 | 0.383 to 0.421 | 0.414 to 0.477 | 0.690 to 0.738 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.437 to 0.446 | 0.470 to 0.530 | 0.684 to 0.872 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.115 to 0.119 | 0.193 to 0.207 | 0.253 to 0.268 |
| Browser: GET | `/large` | 196 | 2000 | 0.559 to 0.570 | 0.602 to 0.637 | 1.093 to 1.217 |
| HTTP API: run | `/large` | 196 | 2000 | 0.616 to 0.620 | 0.706 to 0.725 | 1.155 to 1.366 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.641 to 0.646 | 0.730 to 0.752 | 1.161 to 1.300 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.290 to 0.301 | 0.562 to 0.651 | 0.647 to 0.740 |

The first request after a change, with the save and the request apart.

| Way | Page | Change until the answer, median | Of it the save, median | The save, highest | Of it the request, median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 7.090 to 7.340 | 0.097 to 0.141 | 72.076 to 241.385 | 6.983 to 7.194 |
| HTTP API | `/small` | 7.563 to 7.711 | 0.477 to 0.543 | 0.701 to 120.320 | 7.078 to 7.168 |
| MCP over HTTP | `/small` | 7.711 to 7.767 | 0.532 to 0.574 | 83.293 to 141.677 | 7.147 to 7.196 |
| MCP over standard input | `/small` | 6.832 to 6.929 | 0.116 to 0.129 | 0.274 to 20.120 | 6.697 to 6.778 |
| Browser | `/large` | 37.003 to 38.072 | 0.224 to 0.227 | 0.288 to 0.923 | 36.791 to 37.858 |
| HTTP API | `/large` | 37.564 to 38.215 | 0.810 to 0.821 | 1.090 to 1.105 | 36.717 to 37.361 |
| MCP over HTTP | `/large` | 37.390 to 37.953 | 0.852 to 0.861 | 1.154 to 288.413 | 36.555 to 37.157 |
| MCP over standard input | `/large` | 36.499 to 36.660 | 0.236 to 0.262 | 0.375 to 0.895 | 36.230 to 36.432 |

Beside the pass of 0.1.24, the request after a save of the page of 8 lines through the HTTP API
takes 7.078 to 7.168 ms where that pass had 7.005 to 7.103 ms, and of the page of 196 lines
36.717 to 37.361 ms where it had 36.090 to 36.628 ms; over standard input 36.230 to 36.432 ms
where it had 37.389 to 39.914 ms. The new work of a preparation is one change of folder and one
look into an empty folder. Whether the differences come from that or from the hours between the
passes was not measured; a comparison in turn belongs to 0.1.27.

### Memory with 24 pages in 0.1.25

A folder of 24 pages, each asked once and edited twice, one run per version, with the interface.
0.1.24 had just prepared its standard library in that pass, the library of 0.1.25 was prepared
before, which is why the analysis process of 0.1.24 starts higher.

| After | 0.1.24, server | 0.1.25, server | 0.1.24, analysis process | 0.1.25, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 51.0 MiB | 27.2 MiB |
| 24 pages, first preparation of each | 76.4 MiB | 76.4 MiB | 126.2 MiB | 125.1 MiB |
| the first edit of every page | 82.5 MiB | 82.5 MiB | 130.6 MiB | 130.2 MiB |
| the second edit of every page | 82.7 MiB | 82.7 MiB | 134.4 MiB | 136.3 MiB |

## 0.1.24

Measured on 2026-12-20 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.23. What changed concerns a server with the interface for programs: there the analysis writes a
placeholder for a place outside the served folder, a crate is compiled with other arguments and an
emptied environment into a folder of cargo of its own, and the text of a diagnostic goes through the
replacement of paths. Without the interface a request takes the way it took. 0.1.24 is compared with
0.1.23 as installed from crates.io, in turn in the benchmark and the phases `pause` and `pages`,
where `measure.py` runs both programs, and at the start of a project whose crate is compiled again,
with `cascade.sh`.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-10 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 2,592,016 bytes, the build of the commit `d25421b` |
| Compared with | `rusterpret` 0.1.23 as installed from crates.io, 2,528,664 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | one pass of `measure.py` on 2026-12-20 from 13:56 to 14:49, with a threshold of 2.0 instead of 0.9, because a process of another user held one processor the whole time. All 30 waits reached the threshold, the longest after 100 seconds |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Every phase was measured with `measure.py` of the repository on the commit `d25421b`, from a
worktree of its own in which nothing was edited, and while it ran the developer built and tested
nothing; the commits after it change documents and records only. Every table gives the lowest and
the highest value of three runs, in milliseconds unless a column says otherwise, except the table of
the one-time setup, with one value per run, the table of the phase `pause`, with 15 starts per line,
and the one with 24 pages, with one run per version. The prepared libraries were dropped from the
page cache before every run of the benchmark. The phases `written`, `older_written`, `reread`,
`starts`, `long` and `endurance` were not run. A first pass was stopped before its first run: the
new program still carried the number 0.1.23 and would have shared the cache folder of the older one.
The raw output is in `research/2026-12-20-0.1.24/measurement/`.

### Requests in 0.1.24

The benchmark of `tests/acceptance.rs`, three runs against 0.1.23 and three against 0.1.24, in turn.
Another user's process kept one processor busy during the whole pass, both programs alike. The
benchmark serves without the interface. Where the two programs lie apart beyond the spread of their
runs, the changelog of 0.1.24 names the line.

| Measurement | Samples per run | 0.1.23 median | 0.1.23 p95 | 0.1.24 median | 0.1.24 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 7.067 to 7.558 | 9.100 to 10.398 | 6.924 to 7.322 | 7.508 to 10.134 |
| First request of a fresh process (includes the first preparation) | 20 | 36.240 to 37.085 | 47.019 to 47.647 | 37.057 to 37.984 | 49.461 to 54.439 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.164 to 0.203 | 0.219 to 0.248 | 0.153 to 0.203 | 0.199 to 0.227 |
| Request after an edit, 7-line program | 300 | 6.550 to 6.671 | 7.469 to 9.024 | 6.484 to 6.771 | 7.266 to 9.486 |
| Request after an edit, 59-line program | 300 | 8.297 to 8.370 | 9.342 to 11.745 | 8.238 to 8.431 | 9.280 to 11.298 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.459 to 10.558 | 11.444 to 15.438 | 10.365 to 10.398 | 10.948 to 14.947 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 36.644 to 38.472 | 47.430 to 50.482 | 37.075 to 39.309 | 47.396 to 49.829 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 25.547 to 25.725 | 27.482 to 34.886 | 25.556 to 25.616 | 30.211 to 34.776 |
| Request `fib(27)`, interpreted | 30 | 31.796 to 32.547 | 33.456 to 44.873 | 31.268 to 31.491 | 32.176 to 32.566 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.559 to 0.620 | 0.572 to 0.653 | 0.586 to 0.615 | 0.595 to 0.624 |
| Request stopped by the step limit | 10 | 490.649 to 497.616 | 501.025 to 504.651 | 483.336 to 484.534 | 489.046 to 494.029 |

| Measurement | Samples per run | 0.1.23 median | 0.1.23 p95 | 0.1.24 median | 0.1.24 p95 | 0.1.24 highest |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Form that stores a case: lock, new file, `sync_all`, `rename`, `sync_all` of the folder | 300 | 66.987 to 67.096 | 68.051 to 89.322 | 66.954 to 67.092 | 67.544 to 77.927 | 89.441 to 111.697 |
| Form for a case that is stored already: lock and read | 300 | 0.390 to 0.422 | 0.484 to 0.646 | 0.402 to 0.417 | 0.492 to 0.751 | 0.928 to 1.023 |
| List read from the store | 300 | 0.366 to 0.391 | 0.390 to 0.668 | 0.365 to 0.389 | 0.419 to 0.459 | 0.680 to 1.781 |

The first request after a pause, 15 starts per line.

| Pause before the first request | 0.1.23 median | 0.1.23 lowest and highest | 0.1.24 median | 0.1.24 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 36.3 | 35.0 to 863.1 | 36.3 | 35.0 to 53.2 |
| 0.2 seconds | 27.4 | 25.6 to 40.4 | 27.2 | 25.8 to 43.3 |
| 0.5 seconds | 27.2 | 25.5 to 39.7 | 27.2 | 25.9 to 30.1 |
| 1.0 seconds | 27.4 | 26.1 to 42.1 | 27.8 | 26.6 to 42.1 |

### Ordinary pages in 0.1.24

The pages of the tests, asked 2,000 times each.

| Program | Lines | Steps per request, 0.1.23 | Steps per request, 0.1.24 | 0.1.23 median | 0.1.24 median | 0.1.24 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 447 | 447 | 0.144 to 0.178 | 0.157 to 0.178 | 0.187 to 0.229 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.210 to 0.224 | 0.215 to 0.246 | 0.324 to 0.341 | 0.34 to 0.35 |
| `examples/vorgaenge`, page and module | 101 | 9957 | 9957 | 0.322 to 0.370 | 0.311 to 0.352 | 0.378 to 0.539 | 0.59 to 0.60 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.384 to 0.417 | 0.365 to 0.378 | 0.630 to 0.637 | 1.38 to 1.41 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.368 to 0.380 | 0.372 to 0.405 | 0.476 to 0.639 | 1.68 to 1.73 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.446 to 0.458 | 0.437 to 0.452 | 0.763 to 0.775 | 1.91 to 1.98 |
| `system.rs` | 101 | 39664 to 39887 | 39771 to 39911 | 0.479 to 0.491 | 0.472 to 0.518 | 0.515 to 0.838 | 1.31 to 1.34 |
| `details.rs` | 212 | 83337 | 83337 | 0.827 to 0.839 | 0.788 to 0.817 | 0.861 to 0.947 | 4.75 to 4.78 |
| `collections.rs` | 127 | 130905 | 130905 | 1.024 to 1.040 | 0.987 to 1.007 | 1.052 to 1.141 | 5.52 to 5.95 |
| `math.rs` | 189 | 392548 | 392548 | 3.221 to 3.346 | 3.117 to 3.214 | 3.253 to 4.340 | 26.78 to 27.07 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.646 to 8.713 | 8.373 to 8.431 | 9.610 to 9.755 | 83.35 to 91.26 |

### The same call through four ways in 0.1.24

Three runs of the phase `interface` with 0.1.24 alone: the same page asked 2,000 times and changed
200 times through each way.

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.309 to 0.362 | 0.378 to 0.403 | 0.660 to 0.805 |
| HTTP API: run | `/small` | 8 | 2000 | 0.383 to 0.411 | 0.415 to 0.437 | 0.583 to 0.737 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.404 to 0.432 | 0.434 to 0.462 | 0.742 to 1.054 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.101 to 0.116 | 0.109 to 0.123 | 0.156 to 0.247 |
| Browser: GET | `/large` | 196 | 2000 | 0.556 to 0.629 | 0.584 to 0.667 | 1.083 to 1.141 |
| HTTP API: run | `/large` | 196 | 2000 | 0.608 to 0.630 | 0.649 to 0.689 | 1.030 to 1.682 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.560 to 0.634 | 0.621 to 0.708 | 1.110 to 1.284 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.286 to 0.295 | 0.306 to 0.556 | 0.371 to 0.705 |

The first request after a change, with the save and the request apart.

| Way | Page | Change until the answer, median | Of it the save, median | The save, highest | Of it the request, median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 7.035 to 7.218 | 0.089 to 0.134 | 0.213 to 24.511 | 6.919 to 7.082 |
| HTTP API | `/small` | 7.455 to 7.606 | 0.443 to 0.508 | 0.662 to 53.714 | 7.005 to 7.103 |
| MCP over HTTP | `/small` | 7.435 to 7.744 | 0.480 to 0.547 | 0.662 to 0.902 | 6.968 to 7.168 |
| MCP over standard input | `/small` | 6.774 to 6.889 | 0.118 to 0.134 | 18.439 to 23.521 | 6.641 to 6.768 |
| Browser | `/large` | 36.349 to 37.457 | 0.165 to 0.184 | 0.311 to 0.549 | 36.154 to 37.225 |
| HTTP API | `/large` | 36.696 to 37.407 | 0.658 to 0.807 | 0.945 to 1.023 | 36.090 to 36.628 |
| MCP over HTTP | `/large` | 36.735 to 37.781 | 0.692 to 0.842 | 1.014 to 1.058 | 36.057 to 36.963 |
| MCP over standard input | `/large` | 37.645 to 40.130 | 0.229 to 0.236 | 0.351 to 0.462 | 37.389 to 39.914 |

### The playground in 0.1.24

Three runs of the phase `playground`, with 15 sessions.

| Measurement | Samples per run | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: |
| The start of a session: `POST /.rusterpret/playground/session` until its answer | 15 | 8.217 to 8.752 | 8.934 to 9.221 | 9.016 to 9.825 |
| The first preview of a session, which prepares its page | 15 | 73.202 to 73.706 | 75.519 to 81.256 | 76.858 to 91.931 |
| An unchanged preview | 2000 | 0.411 to 0.510 | 0.484 to 0.527 | 0.939 to 1.077 |
| A save through the interface until the preview shows it | 200 | 23.811 to 25.771 | 26.663 to 32.535 | 35.236 to 36.987 |
| A reset: the session ends and a new one starts | 15 | 10.590 to 11.265 | 11.335 to 11.821 | 11.577 to 16.007 |
| The first preview after a reset | 15 | 71.781 to 74.179 | 79.472 to 87.807 | 84.153 to 89.834 |
| The same page from `serve`: an unchanged `GET` | 2000 | 0.362 to 0.382 | 0.448 to 0.534 | 0.923 to 1.088 |
| The same page from `serve`: a save on the disk and the `GET` | 200 | 23.471 to 23.605 | 26.340 to 27.828 | 34.660 to 36.387 |

| Resident memory | Samples per run | Median |
| --- | ---: | ---: |
| The server of a session after its first preview | 15 | 32.8 MiB |
| The analysis process of a session after its first preview | 15 | 97.2 MiB |
| Both processes of a session after its first preview | 15 | 129.9 to 130.0 MiB |
| Both processes of a session after 200 saves | 1 | 144.2 to 145.3 MiB |
| The playground itself with 15 sessions | 1 | 29.5 MiB |

### A project with a library from crates.io in 0.1.24

The project of the first crate, `strsim` 0.11.1 from a directory source: the phase `crates` of the
pass, with 0.1.24 alone and without the interface. The same table of 0.1.23 was measured in its own
pass and is in its section; the two were not run in turn.

| Measurement | Samples per run | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: |
| The first start on the project, until the address is printed | 1 | 373.10 to 407.51 | 373.10 to 407.51 | 373.10 to 407.51 |
| Of it the preparation of the dependencies, as logged | 1 | 363.00 to 398.00 | 363.00 to 398.00 | 363.00 to 398.00 |
| The later starts on the same project | 4 | 117.86 to 128.58 | 125.05 to 128.71 | 125.05 to 128.71 |
| Of them the preparation of the dependencies, as logged | 4 | 108.00 to 112.00 | 110.00 to 113.00 | 110.00 to 113.00 |
| An unchanged request | 2000 | 0.40 to 0.46 | 0.57 to 0.60 | 39.10 to 40.19 |
| Save and `GET`, the first request after a change of the page | 200 | 7.46 to 7.65 | 8.34 to 10.16 | 11.77 to 38.61 |
| Save and `GET`, the first request after a change of `Cargo.toml` | 20 | 115.34 to 117.09 | 121.67 to 131.93 | 124.60 to 157.60 |

### A fresh installation on Linux in 0.1.24

A fresh installation of the checkout at `d25421b`, three runs: rustup, the toolchain, `cargo
install`, the first start and then the requests of two pages.

| Step | Run 1 | Run 2 | Run 3 |
| --- | ---: | ---: | ---: |
| rustup, downloaded and set up | 0.6 s | 0.6 s | 0.7 s |
| The toolchain, downloaded and installed | 23.4 s | 18.4 s | 23.8 s |
| Size of the toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 14.3 s | 14.2 s | 14.2 s |
| Size of the installed command | 2,596,632 bytes | 2,596,536 bytes | 2,596,584 bytes |
| First start with an empty cache folder, until the address is printed | 18.55 s | 14.84 s | 18.34 s |
| Of it the preparation of the standard library | 18.53 s | 14.83 s | 18.33 s |
| Size of the cache folder afterwards | 105,976,707 bytes | 105,976,770 bytes | 105,976,871 bytes |
| First request after the first start, `/calculator` | 113.22 ms | 124.06 ms | 125.68 ms |

| Measurement | Samples per run | `/calculator` median | `/calculator` p95 | `/vorgaenge` median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| First request after a start of the server | 15 | 31.19 to 31.87 | 32.75 to 40.54 | 50.11 to 52.09 | 52.00 to 56.88 |
| Unchanged request of the prepared page | 2000 | 0.289 to 0.294 | 0.357 to 0.360 | 0.449 to 0.504 | 0.506 to 0.641 |
| First request after a change, from the end of the save | 200 | 6.042 to 6.154 | 7.038 to 7.698 | 22.502 to 22.710 | 23.299 to 24.002 |
| The save itself | 200 | 0.076 to 0.078 | 5.201 to 15.590 | 0.077 to 0.081 | 0.157 to 0.246 |
| From before the save to the answer | 200 | 6.168 to 6.256 | 11.935 to 22.185 | 22.623 to 22.827 | 23.405 to 24.278 |

| Measurement | Samples per run | Median | p95 |
| --- | ---: | ---: | ---: |
| Start of the server with the prepared library, until the address is printed | 30 | 5 to 6 ms | 8 to 9 ms |
| Resident memory of the server after the run | 1 | 93.2 to 93.3 MiB |  |
| Resident memory of its analysis processes after the run | 1 | 160.6 to 162.4 MiB |  |

### Memory with 24 pages in 0.1.24

A folder of 24 pages, each asked once and edited twice, one run per version.

| After | 0.1.23, server | 0.1.24, server | 0.1.23, analysis process | 0.1.24, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 27.1 MiB | 27.0 MiB |
| 24 pages, first preparation of each | 76.4 MiB | 76.4 MiB | 123.4 MiB | 126.2 MiB |
| the first edit of every page | 82.5 MiB | 82.5 MiB | 133.8 MiB | 132.7 MiB |
| the second edit of every page | 82.8 MiB | 82.7 MiB | 138.2 MiB | 135.4 MiB |

### A crate compiled again behind the interface in 0.1.24

A page that uses a crate of 1,311 lines, the source of `strsim` 0.11.1 with one function more, which
depends on a crate of three lines that asks `option_env!("HOME")`, both in a directory source below
the cargo home, with `research/2026-12-20-0.1.24/cascade.sh`: eight starts of the server with the
interface and then eight without it, each with the prepared standard library, first with 0.1.23 as
installed and then with 0.1.24. The time is the one the server prints for the preparation of the
dependencies, in milliseconds. The first start of a program compiles the two crates. After it,
0.1.24 with the interface compiles both again at every start: the compiler of a crate no longer gets
`HOME`, cargo has it and takes the crate for stale, and the crate above it with it. Without the
interface, and with 0.1.23 in both modes, nothing is compiled again. 0.1.23 has one folder of cargo
for both modes, so its first start without the interface compiles nothing; 0.1.24 has one per mode
and compiles the crates once more there. One pass, after the pass of `measure.py` had ended;
`cascade.txt` and `cascade-0.1.23.txt` hold every start.

| Program | Mode | First start | The seven starts after it |
| --- | --- | ---: | ---: |
| 0.1.23 | with the interface | 268 | 99 to 103 |
| 0.1.23 | without the interface, after the starts with it | 101 | 100 to 103 |
| 0.1.24 | with the interface | 267 | 197 to 213 |
| 0.1.24 | without the interface, after the starts with it | 279 | 100 to 108 |

## 0.1.23

Measured on 2026-12-19 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.22. What changed concerns a request that fails: every function of a page and of a local library
carries the place of each of its instructions, every call notes where it was made, and a request
that fails builds the member `error` with its chain of calls. A request that answers takes the way
it took before, with one more store per call. 0.1.23 is compared with 0.1.22 as installed from
crates.io, in turn in the benchmark and the phases `pause` and `pages`, where `measure.py` runs both
programs, and in turn on pages that fail at every request, with `errors.py`.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-10 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 2,528,600 bytes, the build of the commit `873a999` |
| Compared with | `rusterpret` 0.1.22 as installed from crates.io, 2,471,544 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | one pass of `measure.py` on 2026-12-19 from 14:25 to 15:19, with a threshold of 2.0 instead of 0.9, because a process of another user held one processor the whole time. All 30 waits reached the threshold, the longest after 125 seconds |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Every phase was measured with `measure.py` of the repository on the commit `873a999`, from a
worktree of its own in which nothing was edited, and while it ran the developer built and tested
nothing; the commits after it change documents only. Every table gives the lowest and the highest
value of three runs, in milliseconds unless a column says otherwise, except the table of the
one-time setup, with one value per run, the table of the phase `pause`, with 15 starts per line, and
the one with 24 pages, with one run per version. The prepared libraries were dropped from the page
cache before every run of the benchmark. The phases `written`, `older_written`, `reread`, `starts`,
`long` and `endurance` were not run. A first pass, begun on `a07c2e6`, was stopped and thrown away,
because the developer built and ran tests while it measured. Two passes on `c2b8dc0` showed that the
first request after a change of a page took 2.6 ms longer than with 0.1.22; the cause was corrected
in `873a999` (`research/2026-12-19-0.1.23/regression/`), and this pass ran after it. The raw output
is in `research/2026-12-19-0.1.23/measurement/`.

### Requests in 0.1.23

The benchmark of `tests/acceptance.rs`, three runs against 0.1.22 and three against 0.1.23, in turn.
Another user's process kept one processor busy during the whole pass, both programs alike. Where the
two programs lie apart beyond the spread of their runs, the changelog of 0.1.23 names the line. One
line shows two levels that do not follow the program: an unchanged request of the 7-line page took
0.145 to 0.147 ms with 0.1.22 and 0.158 to 0.193 ms with 0.1.23 in this pass, and 0.190 to 0.196 ms
with 0.1.22 and 0.153 to 0.184 ms with the build of `c2b8dc0` in the pass before it, whose way of a
request is the same code. Of the twelve runs, five lie at 0.145 to 0.158 ms and seven at 0.168 to
0.196 ms, three and four of each program. The cause was not determined.

| Measurement | Samples per run | 0.1.22 median | 0.1.22 p95 | 0.1.23 median | 0.1.23 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 7.175 to 7.690 | 10.560 to 11.276 | 6.810 to 7.408 | 7.296 to 8.456 |
| First request of a fresh process (includes the first preparation) | 20 | 37.014 to 37.836 | 50.316 to 53.452 | 35.768 to 37.626 | 50.954 to 51.810 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.145 to 0.147 | 0.169 to 0.191 | 0.158 to 0.193 | 0.224 to 0.240 |
| Request after an edit, 7-line program | 300 | 6.443 to 6.688 | 7.274 to 8.781 | 6.520 to 6.650 | 7.609 to 9.921 |
| Request after an edit, 59-line program | 300 | 8.123 to 8.329 | 9.396 to 11.698 | 8.164 to 8.415 | 9.431 to 10.041 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.235 to 10.362 | 11.800 to 14.935 | 10.303 to 10.418 | 11.618 to 15.177 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 37.486 to 39.033 | 47.536 to 49.130 | 36.375 to 36.724 | 42.316 to 46.191 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 25.403 to 25.825 | 28.685 to 34.692 | 25.561 to 25.768 | 29.618 to 37.383 |
| Request `fib(27)`, interpreted | 30 | 33.129 to 34.294 | 34.379 to 35.507 | 31.855 to 32.231 | 32.933 to 45.046 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.535 to 0.559 | 0.544 to 0.566 | 0.542 to 0.552 | 0.549 to 0.560 |
| Request stopped by the step limit | 10 | 517.060 to 524.407 | 524.324 to 530.158 | 488.835 to 491.382 | 500.124 to 516.479 |

| Measurement | Samples per run | 0.1.22 median | 0.1.22 p95 | 0.1.23 median | 0.1.23 p95 | 0.1.23 highest |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Form that stores a case: lock, new file, `sync_all`, `rename`, `sync_all` of the folder | 300 | 66.998 to 67.074 | 67.500 to 68.194 | 67.044 to 67.140 | 68.288 to 101.954 | 78.652 to 200.877 |
| Form for a case that is stored already: lock and read | 300 | 0.401 to 0.417 | 0.486 to 0.704 | 0.389 to 0.418 | 0.496 to 0.695 | 0.954 to 1.320 |
| List read from the store | 300 | 0.375 to 0.382 | 0.411 to 0.672 | 0.361 to 0.386 | 0.425 to 0.673 | 0.684 to 0.764 |

The first request after a pause, 15 starts per line.

| Pause before the first request | 0.1.22 median | 0.1.22 lowest and highest | 0.1.23 median | 0.1.23 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 36.7 | 35.6 to 898.1 | 37.1 | 35.2 to 60.6 |
| 0.2 seconds | 31.4 | 25.8 to 43.7 | 27.5 | 25.8 to 42.0 |
| 0.5 seconds | 27.9 | 26.0 to 41.3 | 27.5 | 26.0 to 42.4 |
| 1.0 seconds | 28.3 | 26.2 to 42.3 | 27.5 | 26.4 to 43.4 |

### Ordinary pages in 0.1.23

The pages of the tests, asked 2,000 times each.

| Program | Lines | Steps per request, 0.1.22 | Steps per request, 0.1.23 | 0.1.22 median | 0.1.23 median | 0.1.23 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 447 | 447 | 0.176 to 0.196 | 0.146 to 0.197 | 0.176 to 0.257 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.214 to 0.253 | 0.240 to 0.258 | 0.289 to 0.336 | 0.33 to 0.35 |
| `examples/vorgaenge`, page and module | 101 | 9957 | 9957 | 0.329 to 0.340 | 0.335 to 0.355 | 0.359 to 0.564 | 0.51 to 0.53 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.379 to 0.382 | 0.369 to 0.403 | 0.478 to 0.633 | 1.29 to 1.34 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.365 to 0.415 | 0.354 to 0.417 | 0.534 to 0.627 | 1.63 to 1.68 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.458 to 0.493 | 0.437 to 0.441 | 0.529 to 0.763 | 1.86 to 1.93 |
| `system.rs` | 101 | 39664 to 39887 | 39664 to 39834 | 0.487 to 0.526 | 0.474 to 0.562 | 0.595 to 0.840 | 1.30 to 1.37 |
| `details.rs` | 212 | 83337 | 83337 | 0.819 to 0.859 | 0.795 to 0.840 | 0.820 to 0.939 | 4.56 to 4.67 |
| `collections.rs` | 127 | 130905 | 130905 | 1.054 to 1.101 | 1.012 to 1.026 | 1.063 to 1.201 | 5.34 to 5.53 |
| `math.rs` | 189 | 392548 | 392548 | 3.374 to 3.404 | 3.115 to 3.198 | 3.231 to 3.842 | 25.87 to 26.17 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.911 to 9.426 | 8.305 to 8.394 | 9.399 to 9.557 | 82.91 to 88.84 |

### The same call through four ways in 0.1.23

Three runs of the phase `interface` with 0.1.23 alone: the same page asked 2,000 times and changed
200 times through each way.

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.363 to 0.400 | 0.389 to 0.504 | 0.668 to 0.869 |
| HTTP API: run | `/small` | 8 | 2000 | 0.375 to 0.414 | 0.438 to 0.448 | 0.617 to 0.951 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.390 to 0.435 | 0.449 to 0.492 | 0.598 to 0.656 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.116 to 0.119 | 0.124 to 0.214 | 0.193 to 0.279 |
| Browser: GET | `/large` | 196 | 2000 | 0.554 to 0.619 | 0.589 to 0.899 | 1.014 to 1.219 |
| HTTP API: run | `/large` | 196 | 2000 | 0.569 to 0.609 | 0.660 to 0.684 | 1.039 to 1.122 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.631 to 0.638 | 0.701 to 0.781 | 1.212 to 1.378 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.285 to 0.302 | 0.541 to 0.548 | 0.635 to 0.654 |

The first request after a change, with the save and the request apart.

| Way | Page | Change until the answer, median | Of it the save, median | The save, highest | Of it the request, median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 7.124 to 7.288 | 0.121 to 0.136 | 0.218 to 37.779 | 6.992 to 7.149 |
| HTTP API | `/small` | 7.449 to 7.639 | 0.393 to 0.530 | 0.825 to 63.214 | 7.043 to 7.117 |
| MCP over HTTP | `/small` | 7.535 to 7.765 | 0.407 to 0.556 | 0.710 to 64.288 | 7.089 to 7.216 |
| MCP over standard input | `/small` | 6.825 to 6.987 | 0.117 to 0.137 | 18.174 to 35.742 | 6.686 to 6.841 |
| Browser | `/large` | 36.882 to 37.354 | 0.187 to 0.212 | 0.430 to 0.443 | 36.685 to 37.137 |
| HTTP API | `/large` | 37.236 to 37.497 | 0.759 to 0.792 | 1.021 to 1.063 | 36.424 to 36.673 |
| MCP over HTTP | `/large` | 37.096 to 37.680 | 0.816 to 0.828 | 1.013 to 189.366 | 36.294 to 36.918 |
| MCP over standard input | `/large` | 40.460 to 40.955 | 0.237 to 0.313 | 0.384 to 4.601 | 40.213 to 40.735 |

### The playground in 0.1.23

Three runs of the phase `playground`, with 15 sessions.

| Measurement | Samples per run | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: |
| The start of a session: `POST /.rusterpret/playground/session` until its answer | 15 | 8.142 to 8.603 | 8.879 to 9.275 | 9.168 to 10.337 |
| The first preview of a session, which prepares its page | 15 | 72.127 to 72.607 | 75.405 to 76.410 | 76.373 to 89.161 |
| An unchanged preview | 2000 | 0.511 to 0.590 | 0.530 to 0.773 | 1.083 to 1.243 |
| A save through the interface until the preview shows it | 200 | 24.302 to 24.485 | 27.815 to 33.815 | 35.303 to 43.314 |
| A reset: the session ends and a new one starts | 15 | 10.815 to 11.189 | 11.826 to 11.966 | 11.979 to 12.518 |
| The first preview after a reset | 15 | 70.851 to 72.585 | 72.543 to 85.809 | 72.552 to 86.312 |
| The same page from `serve`: an unchanged `GET` | 2000 | 0.374 to 0.389 | 0.448 to 0.462 | 0.863 to 1.019 |
| The same page from `serve`: a save on the disk and the `GET` | 200 | 23.314 to 23.693 | 26.668 to 30.857 | 32.359 to 35.304 |

| Resident memory | Samples per run | Median |
| --- | ---: | ---: |
| The server of a session after its first preview | 15 | 32.8 MiB |
| The analysis process of a session after its first preview | 15 | 97.1 to 97.2 MiB |
| Both processes of a session after its first preview | 15 | 129.9 to 130.0 MiB |
| Both processes of a session after 200 saves | 1 | 144.9 to 145.1 MiB |
| The playground itself with 15 sessions | 1 | 29.5 to 29.6 MiB |

### A project with a library from crates.io in 0.1.23

The project of the first crate, `strsim` 0.11.1 from a directory source: the phase `crates` of the
pass, with 0.1.23 alone. The same table of 0.1.22 was measured in its own pass and is above; the two
were not run in turn this time.

| Measurement | Samples per run | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: |
| The first start on the project, until the address is printed | 1 | 391.69 to 448.32 | 391.69 to 448.32 | 391.69 to 448.32 |
| Of it the preparation of the dependencies, as logged | 1 | 383.00 to 439.00 | 383.00 to 439.00 | 383.00 to 439.00 |
| The later starts on the same project | 4 | 114.85 to 125.31 | 116.30 to 127.26 | 116.30 to 127.26 |
| Of them the preparation of the dependencies, as logged | 4 | 106.00 to 108.00 | 107.00 to 108.00 | 107.00 to 108.00 |
| An unchanged request | 2000 | 0.39 to 0.41 | 0.49 to 0.53 | 39.04 to 39.46 |
| Save and `GET`, the first request after a change of the page | 200 | 7.46 to 7.59 | 7.94 to 8.52 | 10.57 to 35.36 |
| Save and `GET`, the first request after a change of `Cargo.toml` | 20 | 114.94 to 115.69 | 117.57 to 122.29 | 122.44 to 139.87 |

### A fresh installation on Linux in 0.1.23

A fresh installation of the checkout at `873a999`, three runs: rustup, the toolchain, `cargo
install`, the first start and then the requests of two pages.

| Step | Run 1 | Run 2 | Run 3 |
| --- | ---: | ---: | ---: |
| rustup, downloaded and set up | 0.7 s | 0.8 s | 0.7 s |
| The toolchain, downloaded and installed | 22.1 s | 20.4 s | 23.6 s |
| Size of the toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 14.4 s | 14.1 s | 14.5 s |
| Size of the installed command | 2,532,928 bytes | 2,532,880 bytes | 2,533,016 bytes |
| First start with an empty cache folder, until the address is printed | 18.16 s | 14.84 s | 19.23 s |
| Of it the preparation of the standard library | 18.15 s | 14.82 s | 19.21 s |
| Size of the cache folder afterwards | 105,969,160 bytes | 105,969,209 bytes | 105,969,259 bytes |
| First request after the first start, `/calculator` | 127.20 ms | 122.24 ms | 116.16 ms |

| Measurement | Samples per run | `/calculator` median | `/calculator` p95 | `/vorgaenge` median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| First request after a start of the server | 15 | 31.12 to 31.28 | 33.71 to 40.67 | 51.00 to 51.79 | 58.67 to 61.65 |
| Unchanged request of the prepared page | 2000 | 0.290 to 0.297 | 0.359 to 0.393 | 0.373 to 0.495 | 0.499 to 0.549 |
| First request after a change, from the end of the save | 200 | 5.990 to 6.253 | 6.658 to 7.301 | 22.735 to 23.389 | 24.411 to 31.303 |
| The save itself | 200 | 0.075 to 0.086 | 0.135 to 3.618 | 0.144 to 0.153 | 0.198 to 0.245 |
| From before the save to the answer | 200 | 6.101 to 6.343 | 6.964 to 11.959 | 22.895 to 23.504 | 24.500 to 31.429 |

| Measurement | Samples per run | Median | p95 |
| --- | ---: | ---: | ---: |
| Start of the server with the prepared library, until the address is printed | 30 | 6 ms | 9 to 10 ms |
| Resident memory of the server after the run | 1 | 93.2 MiB |  |
| Resident memory of its analysis processes after the run | 1 | 161.0 to 161.7 MiB |  |

### Memory with 24 pages in 0.1.23

A folder of 24 pages, each asked once and edited twice, one run per version.

| After | 0.1.22, server | 0.1.23, server | 0.1.22, analysis process | 0.1.23, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 27.1 MiB | 26.9 MiB |
| 24 pages, first preparation of each | 76.0 MiB | 76.4 MiB | 119.6 MiB | 126.1 MiB |
| the first edit of every page | 82.1 MiB | 82.5 MiB | 133.5 MiB | 134.9 MiB |
| the second edit of every page | 82.3 MiB | 82.8 MiB | 134.1 MiB | 135.0 MiB |

### A request that fails in 0.1.23

Pages that fail at every request beside one that answers, each asked through the browser's way and
through the HTTP API, 0.1.22 as installed and 0.1.23 in turn, three passes with
`research/2026-12-19-0.1.23/errors.py`: 2,000 calls of a page in a pass, 200 of the last one. `fine`
answers. `short` overflows in a function `run` calls. `chained` overflows below 100 nested calls.
`deep` calls itself until the limit of 1,000 calls. The table gives the lowest and the highest value
of the three passes; the bytes are those of the whole answer, which through the HTTP API holds the
member `error` in 0.1.23.

These three passes ran while another agent built on the machine, at a load average of 10.5 to 12.9;
they ran once and are no measurement of a quiet machine.

| Page | Way | Status | Bytes, 0.1.22 | Bytes, 0.1.23 | 0.1.22 median | 0.1.23 median | 0.1.23 p95 | Requests per second, 0.1.22 | Requests per second, 0.1.23 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fine` | Browser: GET | 200 | 1 | 1 | 0.293 to 0.343 | 0.340 to 0.342 | 0.358 to 0.360 | 2282 to 3251 | 2666 to 2862 |
| `fine` | HTTP API: run | 200 | 314 | 314 | 0.302 to 0.364 | 0.304 to 0.363 | 0.371 to 0.378 | 2686 to 3172 | 2682 to 3066 |
| `short` | Browser: GET | 500 | 93 | 93 | 0.354 to 0.409 | 0.349 to 0.420 | 0.437 to 0.525 | 2397 to 2717 | 2340 to 2630 |
| `short` | HTTP API: run | 500 | 496 | 873 | 0.372 to 0.431 | 0.444 to 0.501 | 0.459 to 0.563 | 2262 to 2452 | 1617 to 2249 |
| `chained` | Browser: GET | 500 | 94 | 94 | 0.409 to 0.486 | 0.390 to 0.503 | 0.468 to 0.565 | 1912 to 2393 | 1555 to 2401 |
| `chained` | HTTP API: run | 500 | 501 | 2697 | 0.434 to 0.503 | 0.435 to 0.552 | 0.502 to 0.612 | 1583 to 2321 | 1432 to 2182 |
| `deep` | Browser: GET | 500 | 70 | 70 | 0.319 to 0.379 | 0.325 to 0.371 | 0.344 to 0.528 | 2588 to 3041 | 2471 to 2982 |
| `deep` | HTTP API: run | 500 | 388 | 2468 | 0.334 to 0.397 | 0.358 to 0.461 | 0.370 to 0.501 | 2003 to 2471 | 2154 to 2730 |

The three passes were repeated on the same day after the publication, with 0.1.22 as installed and
the release build of 0.1.23 from the checkout, while nothing else of this project ran and one
process of another user held one core, at a load average of 1.9 to 2.3
(`research/2026-12-19-0.1.23/measurement/errors-quiet.tsv`). This is the measurement of this
section; the table above stays as it ran.

| Page | Way | Status | Bytes, 0.1.22 | Bytes, 0.1.23 | 0.1.22 median | 0.1.23 median | 0.1.23 p95 | Requests per second, 0.1.22 | Requests per second, 0.1.23 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fine` | Browser: GET | 200 | 1 | 1 | 0.290 to 0.344 | 0.344 to 0.345 | 0.361 to 0.363 | 2836 to 3317 | 2823 to 2831 |
| `fine` | HTTP API: run | 200 | 314 | 314 | 0.304 to 0.366 | 0.366 to 0.367 | 0.377 to 0.393 | 2671 to 3095 | 2638 to 2667 |
| `short` | Browser: GET | 500 | 93 | 93 | 0.410 to 0.442 | 0.417 to 0.422 | 0.437 to 0.444 | 2196 to 2392 | 2326 to 2335 |
| `short` | HTTP API: run | 500 | 496 | 873 | 0.432 to 0.439 | 0.446 to 0.447 | 0.458 to 0.468 | 2228 to 2273 | 2185 to 2195 |
| `chained` | Browser: GET | 500 | 94 | 94 | 0.409 to 0.425 | 0.444 to 0.452 | 0.468 to 0.485 | 2315 to 2491 | 2173 to 2268 |
| `chained` | HTTP API: run | 500 | 501 | 2697 | 0.382 to 0.448 | 0.422 to 0.491 | 0.500 to 0.509 | 2184 to 2445 | 2046 to 2223 |
| `deep` | Browser: GET | 500 | 70 | 70 | 0.318 to 0.389 | 0.330 to 0.413 | 0.362 to 0.430 | 2546 to 3079 | 2375 to 2928 |
| `deep` | HTTP API: run | 500 | 388 | 2468 | 0.334 to 0.408 | 0.364 to 0.454 | 0.397 to 0.580 | 2390 to 2920 | 2164 to 2653 |

## 0.1.22

Measured on 2026-12-19 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.21. What changed concerns the preparation of the dependencies of a project and what is watched
of it: a workspace may have members, the manifest of every member is watched by its bytes and the
folders a pattern lists by the names in them, and the manifest of a local library is watched without
following a link. The way of a request to a page did not change. 0.1.22 is compared with 0.1.21 as
installed from crates.io, in turn in the benchmark and the phases `pause` and `pages`, where
`measure.py` runs both programs, in turn again in the phase `crates`, with `side.py`, and in turn on
a project of five local libraries, as path dependencies and as members of a workspace, with
`members.py`.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-10 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 2,471,544 bytes, the build of the commit `8886800` |
| Compared with | `rusterpret` 0.1.21 as installed from crates.io, 2,407,208 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | one pass of `measure.py` on 2026-12-19 from 08:06 to 09:00, with a threshold of 2.0 instead of 0.9, because a process of another user held one processor the whole time. All 30 waits reached the threshold, the longest after 115 seconds |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Every phase was measured with `measure.py` of the repository on the commit `8886800`, from a
worktree of its own in which nothing was edited; the commits after it change tests and documents
only. Every table gives the lowest and the highest value of three runs, in milliseconds unless a
column says otherwise, except the table of the one-time setup, with one value per run, the table of
the phase `pause`, with 15 starts per line, the one with 24 pages, with one run per version, and the
tables of the workspace, with the median and the 95th percentile of 20 rounds. The prepared
libraries were dropped from the page cache before every run of the benchmark. The phases `written`,
`older_written`, `reread`, `starts`, `long` and `endurance` were not run. Two earlier passes are not
used: one begun on a state before the last correction of the first candidate, and one begun on
`2dc276b` and stopped after ten minutes, when the findings of the review arrived. The raw output is
in `research/2026-12-17-0.1.22/measurement/`.

### Requests in 0.1.22

The benchmark of `tests/acceptance.rs`, three runs against 0.1.21 and three against 0.1.22, in turn.
Another user's process kept one processor busy during the whole pass, both programs alike. Every
line of the two tables overlaps with what the other program showed. Among the pages of the tests
below, two lie outside: `system.rs` took 0.520 to 0.535 ms with 0.1.22 beside 0.498 to 0.506 ms, and
`doubled.rs` 0.146 to 0.159 ms beside 0.161 to 0.194 ms. What these come from was not looked into.

| Measurement | Samples per run | 0.1.21 median | 0.1.21 p95 | 0.1.22 median | 0.1.22 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.853 to 7.197 | 9.887 to 9.999 | 6.871 to 7.383 | 8.037 to 11.062 |
| First request of a fresh process (includes the first preparation) | 20 | 35.894 to 38.257 | 51.556 to 54.234 | 36.406 to 37.157 | 37.418 to 52.146 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.158 to 0.199 | 0.213 to 0.246 | 0.161 to 0.192 | 0.225 to 0.254 |
| Request after an edit, 7-line program | 300 | 6.571 to 6.807 | 7.519 to 10.350 | 6.437 to 6.799 | 9.474 to 10.310 |
| Request after an edit, 59-line program | 300 | 8.152 to 8.496 | 9.181 to 10.976 | 8.359 to 8.445 | 9.642 to 12.253 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.354 to 10.465 | 11.361 to 16.127 | 10.419 to 10.498 | 15.622 to 17.307 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 36.751 to 40.403 | 47.171 to 49.568 | 36.289 to 37.036 | 43.308 to 49.161 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 25.446 to 25.784 | 32.803 to 33.330 | 25.424 to 25.640 | 27.121 to 36.657 |
| Request `fib(27)`, interpreted | 30 | 33.666 to 33.742 | 34.721 to 42.092 | 33.457 to 34.684 | 35.042 to 51.382 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.591 to 0.621 | 0.600 to 0.628 | 0.598 to 0.612 | 0.603 to 0.622 |
| Request stopped by the step limit | 10 | 518.002 to 525.340 | 529.269 to 546.284 | 524.937 to 528.720 | 528.977 to 549.008 |

| Measurement | Samples per run | 0.1.21 median | 0.1.21 p95 | 0.1.22 median | 0.1.22 p95 | 0.1.22 highest |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Form that stores a case: lock, new file, `sync_all`, `rename`, `sync_all` of the folder | 300 | 57.044 to 66.915 | 67.049 to 78.260 | 56.255 to 66.617 | 67.256 to 67.349 | 78.352 to 89.813 |
| Form for a case that is stored already: lock and read | 300 | 0.422 to 0.425 | 0.502 to 0.717 | 0.394 to 0.431 | 0.502 to 0.738 | 0.939 to 1.390 |
| List read from the store | 300 | 0.383 to 0.424 | 0.435 to 0.679 | 0.381 to 0.433 | 0.408 to 0.774 | 0.428 to 0.825 |

The first request after a pause, 15 starts per line.

| Pause before the first request | 0.1.21 median | 0.1.21 lowest and highest | 0.1.22 median | 0.1.22 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 37.1 | 35.3 to 977.4 | 36.8 | 35.3 to 52.6 |
| 0.2 seconds | 27.0 | 25.8 to 40.2 | 27.0 | 24.8 to 44.2 |
| 0.5 seconds | 27.5 | 26.0 to 39.7 | 27.3 | 25.9 to 37.3 |
| 1.0 seconds | 26.8 | 25.4 to 43.3 | 27.7 | 26.1 to 43.2 |

### Ordinary pages in 0.1.22

The pages of the tests, asked 2,000 times each.

| Program | Lines | Steps per request, 0.1.21 | Steps per request, 0.1.22 | 0.1.21 median | 0.1.22 median | 0.1.22 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 447 | 447 | 0.161 to 0.194 | 0.146 to 0.159 | 0.161 to 0.225 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.213 to 0.232 | 0.222 to 0.259 | 0.319 to 0.336 | 0.33 to 0.35 |
| `examples/vorgaenge`, page and module | 101 | 9957 | 9957 | 0.318 to 0.353 | 0.325 to 0.361 | 0.561 to 0.583 | 0.49 to 0.53 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.386 to 0.423 | 0.380 to 0.463 | 0.646 to 0.683 | 1.31 to 1.39 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.370 to 0.458 | 0.373 to 0.380 | 0.621 to 0.643 | 1.67 to 1.71 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.459 to 0.535 | 0.459 to 0.504 | 0.558 to 0.816 | 1.87 to 1.90 |
| `system.rs` | 101 | 39664 to 39976 | 39692 to 39949 | 0.498 to 0.506 | 0.520 to 0.535 | 0.569 to 0.606 | 1.31 to 1.32 |
| `details.rs` | 212 | 83337 | 83337 | 0.840 to 0.853 | 0.828 to 0.880 | 0.922 to 1.014 | 4.56 to 4.58 |
| `collections.rs` | 127 | 130905 | 130905 | 1.063 to 1.116 | 1.060 to 1.107 | 1.157 to 1.222 | 5.38 to 5.52 |
| `math.rs` | 189 | 392548 | 392548 | 3.390 to 3.423 | 3.407 to 3.439 | 3.540 to 3.678 | 24.59 to 25.73 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.955 to 9.133 | 9.041 to 9.131 | 10.201 to 10.674 | 82.62 to 84.52 |

### The same call through four ways in 0.1.22

Three runs of the phase `interface` with 0.1.22 alone: the same page asked 2,000 times and changed
200 times through each way.

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.309 to 0.402 | 0.374 to 0.472 | 0.624 to 0.865 |
| HTTP API: run | `/small` | 8 | 2000 | 0.383 to 0.438 | 0.433 to 0.492 | 0.684 to 0.868 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.391 to 0.434 | 0.439 to 0.470 | 0.665 to 0.698 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.115 to 0.124 | 0.123 to 0.208 | 0.145 to 0.259 |
| Browser: GET | `/large` | 196 | 2000 | 0.567 to 0.645 | 0.606 to 0.717 | 1.032 to 1.230 |
| HTTP API: run | `/large` | 196 | 2000 | 0.621 to 0.623 | 0.684 to 0.704 | 1.363 to 1.437 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.643 to 0.645 | 0.685 to 0.731 | 1.105 to 1.442 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.303 to 0.315 | 0.562 to 0.612 | 0.674 to 0.726 |

The first request after a change, with the save and the request apart.

| Way | Page | Change until the answer, median | Of it the save, median | The save, highest | Of it the request, median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 7.058 to 7.358 | 0.093 to 0.137 | 0.219 to 19.331 | 6.946 to 7.222 |
| HTTP API | `/small` | 7.208 to 7.703 | 0.390 to 0.527 | 0.713 to 27.342 | 6.761 to 7.180 |
| MCP over HTTP | `/small` | 7.294 to 7.827 | 0.420 to 0.555 | 0.765 to 24.108 | 6.836 to 7.276 |
| MCP over standard input | `/small` | 6.877 to 6.943 | 0.113 to 0.141 | 0.216 to 21.485 | 6.731 to 6.808 |
| Browser | `/large` | 37.109 to 40.163 | 0.169 to 0.218 | 0.274 to 13.112 | 36.902 to 40.003 |
| HTTP API | `/large` | 37.730 to 37.792 | 0.794 to 0.807 | 1.017 to 1.067 | 36.926 to 36.991 |
| MCP over HTTP | `/large` | 37.642 to 37.695 | 0.825 to 0.844 | 1.107 to 1.123 | 36.803 to 36.854 |
| MCP over standard input | `/large` | 39.999 to 40.883 | 0.233 to 0.248 | 0.367 to 0.393 | 39.752 to 40.604 |

### The playground in 0.1.22

Three runs of the phase `playground`, with 15 sessions.

| Measurement | Samples per run | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: |
| The start of a session: `POST /.rusterpret/playground/session` until its answer | 15 | 7.824 to 8.561 | 8.735 to 9.169 | 9.367 to 12.329 |
| The first preview of a session, which prepares its page | 15 | 72.120 to 73.890 | 74.956 to 80.525 | 76.139 to 87.619 |
| An unchanged preview | 2000 | 0.501 to 0.562 | 0.536 to 0.783 | 0.974 to 1.185 |
| A save through the interface until the preview shows it | 200 | 23.928 to 24.410 | 27.844 to 32.735 | 35.027 to 35.133 |
| A reset: the session ends and a new one starts | 15 | 10.745 to 11.183 | 11.599 to 11.682 | 11.796 to 12.248 |
| The first preview after a reset | 15 | 71.916 to 72.219 | 73.809 to 80.713 | 73.928 to 83.649 |
| The same page from `serve`: an unchanged `GET` | 2000 | 0.381 to 0.439 | 0.478 to 0.536 | 0.908 to 1.012 |
| The same page from `serve`: a save on the disk and the `GET` | 200 | 23.426 to 23.804 | 30.145 to 33.936 | 34.796 to 91.545 |

| Resident memory | Samples per run | Median |
| --- | ---: | ---: |
| The server of a session after its first preview | 15 | 32.7 MiB |
| The analysis process of a session after its first preview | 15 | 96.9 to 97.0 MiB |
| Both processes of a session after its first preview | 15 | 129.6 MiB |
| Both processes of a session after 200 saves | 1 | 144.4 to 144.7 MiB |
| The playground itself with 15 sessions | 1 | 29.5 MiB |

### A project with a library from crates.io in 0.1.22

The project of the first crate, `strsim` 0.11.1 from a directory source. Both programs in turn on
the same project with `side.py`, three runs each on `8886800`. A later start takes 118.69 to 130.03
ms with 0.1.22 beside 115.96 to 125.19 ms with 0.1.21, the first request after a change of
`Cargo.toml` 115.19 to 116.92 ms beside 115.45 to 116.24 ms, an unchanged request 0.42 to 0.52 ms
beside 0.42 to 0.50 ms, and the first request after a change of the page 7.39 to 7.54 ms beside 7.49
to 7.63 ms. The first start was not compared: in the runs of `side.py` the folders of 0.1.21 had
been used before. The table below is the phase `crates` of the pass, with 0.1.22 alone.

| Measurement | Samples per run | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: |
| The first start on the project, until the address is printed | 1 | 353.85 to 412.83 | 353.85 to 412.83 | 353.85 to 412.83 |
| Of it the preparation of the dependencies, as logged | 1 | 344.00 to 403.00 | 344.00 to 403.00 | 344.00 to 403.00 |
| The later starts on the same project | 4 | 117.32 to 124.30 | 124.83 to 126.77 | 124.83 to 126.77 |
| Of them the preparation of the dependencies, as logged | 4 | 107.00 to 109.00 | 108.00 to 118.00 | 108.00 to 118.00 |
| An unchanged request | 2000 | 0.41 to 0.42 | 0.49 to 0.59 | 39.83 to 57.33 |
| Save and `GET`, the first request after a change of the page | 200 | 7.37 to 7.63 | 8.17 to 8.65 | 11.73 to 30.60 |
| Save and `GET`, the first request after a change of `Cargo.toml` | 20 | 115.23 to 115.81 | 117.92 to 131.86 | 118.14 to 133.34 |

### A fresh installation on Linux in 0.1.22

A fresh installation of the checkout at `8886800`, three runs: rustup, the toolchain,
`cargo install`, the first start and then the requests of two pages.

| Step | Run 1 | Run 2 | Run 3 |
| --- | ---: | ---: | ---: |
| rustup, downloaded and set up | 0.6 s | 0.6 s | 0.7 s |
| The toolchain, downloaded and installed | 39.5 s | 19.2 s | 21.6 s |
| Size of the toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 13.8 s | 13.8 s | 13.9 s |
| Size of the installed command | 2,476,080 bytes | 2,476,256 bytes | 2,476,160 bytes |
| First start with an empty cache folder, until the address is printed | 15.55 s | 15.65 s | 15.15 s |
| Of it the preparation of the standard library | 15.54 s | 15.63 s | 15.14 s |
| Size of the cache folder afterwards | 105,983,891 bytes | 105,983,721 bytes | 105,983,641 bytes |
| First request after the first start, `/calculator` | 117.09 ms | 115.24 ms | 113.51 ms |

| Measurement | Samples per run | `/calculator` median | `/calculator` p95 | `/vorgaenge` median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| First request after a start of the server | 15 | 31.09 to 31.79 | 32.67 to 40.33 | 49.10 to 51.26 | 51.79 to 54.98 |
| Unchanged request of the prepared page | 2000 | 0.278 to 0.292 | 0.355 to 0.391 | 0.448 to 0.506 | 0.562 to 0.634 |
| First request after a change, from the end of the save | 200 | 6.029 to 6.226 | 6.769 to 7.853 | 22.700 to 23.007 | 23.750 to 26.983 |
| The save itself | 200 | 0.081 to 0.082 | 0.147 to 27.415 | 0.138 to 0.159 | 0.210 to 0.258 |
| From before the save to the answer | 200 | 6.133 to 6.350 | 6.902 to 33.974 | 22.842 to 23.190 | 24.210 to 27.245 |

| Measurement | Samples per run | Median | p95 |
| --- | ---: | ---: | ---: |
| Start of the server with the prepared library, until the address is printed | 30 | 6 ms | 8 to 9 ms |
| Resident memory of the server after the run | 1 | 93.0 to 93.1 MiB |  |
| Resident memory of its analysis processes after the run | 1 | 160.8 to 161.1 MiB |  |

### Memory with 24 pages in 0.1.22

A folder of 24 pages, each asked once and edited twice, one run per version.

| After | 0.1.21, server | 0.1.22, server | 0.1.21, analysis process | 0.1.22, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 27.2 MiB | 27.2 MiB |
| 24 pages, first preparation of each | 76.0 MiB | 76.0 MiB | 117.9 MiB | 126.5 MiB |
| the first edit of every page | 82.1 MiB | 82.1 MiB | 132.6 MiB | 130.6 MiB |
| the second edit of every page | 82.3 MiB | 82.3 MiB | 133.8 MiB | 133.8 MiB |

### A workspace with members in 0.1.22

A page and five local libraries in a chain, each using the next, with
`research/2026-12-17-0.1.22/members.py`: four servers in turn for 20 rounds, the order reversed
every round. Each round starts the server with the prepared standard library, asks once, asks 50
times more, changes the leaf of the chain and asks again; every answer is checked. The first table
has the libraries as path dependencies without a `[workspace]`, with 0.1.21 and with 0.1.22. An
unchanged request takes 0.02 ms longer with 0.1.22: for the manifest of every local library the
server now asks whether it is a link before it reads it. The second table is 0.1.22 alone: the same
five libraries named as members, and then with 200 more folders with a package each below `m/`,
taken in by the pattern `m/*`. In its last line a member arrives, in `members` in the first form and
as a new folder below the pattern in the second. With 205 members an unchanged request takes 5.02 ms
where it takes 0.72 ms with five: before every request the server reads the manifest of every member
and the names in the folder of the pattern, about 0.02 ms a member, so that a change is seen
whatever its time and length say. That is the price of the decision not to trust the time of a file,
and it is paid by every request of such a project.

| Measure | 0.1.21 median | 0.1.21 p95 | 0.1.22 median | 0.1.22 p95 |
| --- | ---: | ---: | ---: | ---: |
| A start with the prepared standard library, until the address is printed | 313.30 | 678.10 | 312.62 | 320.45 |
| The first request after it | 73.88 | 86.70 | 76.87 | 96.45 |
| An unchanged request (median of 50 per round) | 0.61 | 0.65 | 0.63 | 0.67 |
| The first request after a change in the leaf | 41.87 | 46.12 | 43.21 | 46.17 |

| Measure | five members, median | five members, p95 | 205 members by a pattern, median | 205 members by a pattern, p95 |
| --- | ---: | ---: | ---: | ---: |
| A start with the prepared standard library, until the address is printed | 262.75 | 270.60 | 627.76 | 644.21 |
| The first request after it | 75.02 | 89.94 | 80.41 | 92.30 |
| An unchanged request (median of 50 per round) | 0.72 | 0.78 | 5.02 | 5.10 |
| The first request after a change in the leaf | 45.39 | 51.06 | 51.99 | 66.47 |
| The first request after a member arrived | 387.24 | 422.26 | 932.80 | 979.90 |


## 0.1.21

Measured on 2026-12-17 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.20. What changed concerns the preparation of the dependencies of a project: the copy of the
project that cargo works on holds the manifests of the libraries that are not built, and a lockfile
that names a local package the plan of cargo does not hold is given to cargo once more. The way of a
request did not change. 0.1.21 is compared with 0.1.20 as installed from crates.io, in turn in the
benchmark and the phases `pause` and `pages`, where `measure.py` runs both programs, in turn again
in the phase `crates`, with `side.py`, and in turn on a project of five local libraries, with
`five.py`.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-10 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 2,406,480 bytes, the build of the commit `1b94b9c` |
| Compared with | `rusterpret` 0.1.20 as installed from crates.io, 2,395,712 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | one pass of `measure.py` on 2026-12-17 from 14:38 to 15:34, with a threshold of 2.0 instead of 0.9, because a process of another user held one processor the whole time. All 30 waits reached the threshold, the longest after 235 seconds |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Every phase was measured with `measure.py` of the repository on the commit `1b94b9c`, from a
worktree of its own in which nothing was edited; the commits after it change tests, documents and
one check for a library that is not built, which runs only while the interface is on and which the
measured projects do not reach. Every table gives the lowest and the highest value of three runs, in
milliseconds unless a column says otherwise, except the table of the one-time setup, with one value
per run, the table of the phase `pause`, with 15 starts per line, the one with 24 pages, with one
run per version, and the tables of the five libraries, with the median and the 95th percentile of 20
rounds. The prepared libraries were dropped from the page cache before every run of the benchmark.
The phases `written`, `older_written`, `reread`, `starts`, `long` and `endurance` were not run. An
earlier pass on `057cfb3` and one begun on `52dc7f1` are not used: the first measured a form of the
check of the lockfile that was changed afterwards, and the program called itself 0.1.20 in both. The
raw output is in `research/2026-12-17-0.1.21/measurement/`.

### Requests in 0.1.21

The benchmark of `tests/acceptance.rs`, three runs against 0.1.20 and three against 0.1.21, in turn.
Another user's process kept one processor busy during the whole pass, both programs alike. Two lines
lie outside what the other program showed: the request stopped by the step limit, 525.09 to 529.08
ms with 0.1.21 beside 519.88 to 522.57 ms, about one percent, and one of the three runs of the first
request of a fresh process, 47.60 ms beside 36.53 to 37.70 ms, while the other two gave 36.21 and
36.72 ms. Measured again with four programs in turn, a build of 0.1.20 in the checkout is as slow as
0.1.21, and only the program `cargo install` builds is faster: the same source, another program.
Which property of that build it is was not determined. Every other line overlaps.

| Measurement | Samples per run | 0.1.20 median | 0.1.20 p95 | 0.1.21 median | 0.1.21 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.895 to 7.087 | 8.344 to 10.989 | 7.012 to 7.298 | 7.596 to 8.448 |
| First request of a fresh process (includes the first preparation) | 20 | 36.534 to 37.697 | 51.165 to 56.859 | 36.210 to 47.597 | 52.267 to 61.938 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.162 to 0.189 | 0.221 to 0.236 | 0.172 to 0.193 | 0.195 to 0.245 |
| Request after an edit, 7-line program | 300 | 6.635 to 6.717 | 7.405 to 9.011 | 6.477 to 6.667 | 7.076 to 8.016 |
| Request after an edit, 59-line program | 300 | 8.287 to 8.437 | 9.081 to 11.460 | 8.204 to 8.379 | 8.698 to 9.336 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.434 to 10.555 | 15.129 to 15.850 | 10.437 to 10.521 | 11.236 to 15.896 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 36.139 to 40.515 | 42.525 to 49.423 | 36.715 to 37.000 | 46.216 to 49.979 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 25.604 to 25.667 | 28.984 to 33.986 | 25.496 to 25.677 | 31.748 to 34.962 |
| Request `fib(27)`, interpreted | 30 | 33.572 to 33.750 | 34.759 to 35.193 | 33.711 to 34.032 | 34.769 to 35.234 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.644 to 0.686 | 0.652 to 0.694 | 0.659 to 0.673 | 0.667 to 0.679 |
| Request stopped by the step limit | 10 | 519.882 to 522.571 | 525.387 to 531.588 | 525.086 to 529.079 | 532.792 to 538.764 |

| Measurement | Samples per run | 0.1.20 median | 0.1.20 p95 | 0.1.21 median | 0.1.21 p95 | 0.1.21 highest |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Form that stores a case: lock, new file, `sync_all`, `rename`, `sync_all` of the folder | 300 | 66.654 to 67.048 | 67.400 to 67.469 | 66.963 to 67.052 | 67.260 to 67.575 | 68.775 to 85.237 |
| Form for a case that is stored already: lock and read | 300 | 0.392 to 0.409 | 0.515 to 0.709 | 0.390 to 0.435 | 0.694 to 0.717 | 0.932 to 1.132 |
| List read from the store | 300 | 0.383 to 0.391 | 0.669 to 0.683 | 0.390 to 0.437 | 0.678 to 0.705 | 0.725 to 0.794 |

The first request after a pause, 15 starts per line.

| Pause before the first request | 0.1.20 median | 0.1.20 lowest and highest | 0.1.21 median | 0.1.21 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 35.7 | 35.1 to 1089.6 | 37.7 | 35.4 to 56.8 |
| 0.2 seconds | 26.6 | 25.7 to 40.4 | 27.0 | 25.9 to 43.5 |
| 0.5 seconds | 27.1 | 25.4 to 40.4 | 27.3 | 26.1 to 40.4 |
| 1.0 seconds | 27.7 | 26.1 to 41.0 | 27.0 | 26.0 to 37.3 |

### Ordinary pages in 0.1.21

The pages of the tests, asked 2,000 times each.

| Program | Lines | Steps per request, 0.1.20 | Steps per request, 0.1.21 | 0.1.20 median | 0.1.21 median | 0.1.21 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 447 | 447 | 0.147 to 0.176 | 0.147 to 0.172 | 0.208 to 0.221 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.218 to 0.226 | 0.236 to 0.254 | 0.300 to 0.343 | 0.33 to 0.35 |
| `examples/vorgaenge`, page and module | 101 | 9957 | 9957 | 0.316 to 0.374 | 0.332 to 0.353 | 0.411 to 0.581 | 0.52 to 0.54 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.377 to 0.389 | 0.391 to 0.432 | 0.475 to 0.653 | 1.37 to 1.41 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.368 to 0.383 | 0.378 to 0.425 | 0.490 to 0.644 | 1.65 to 1.69 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.461 to 0.463 | 0.449 to 0.480 | 0.519 to 0.809 | 1.94 to 1.97 |
| `system.rs` | 101 | 39824 to 39901 | 39755 to 39915 | 0.497 to 0.531 | 0.499 to 0.503 | 0.562 to 0.875 | 1.33 to 1.36 |
| `details.rs` | 212 | 83337 | 83337 | 0.827 to 0.842 | 0.845 to 0.858 | 0.911 to 0.980 | 4.71 to 4.77 |
| `collections.rs` | 127 | 130905 | 130905 | 1.045 to 1.100 | 1.075 to 1.133 | 1.115 to 1.212 | 5.49 to 5.64 |
| `math.rs` | 189 | 392548 | 392548 | 3.281 to 3.412 | 3.439 to 3.497 | 3.554 to 4.435 | 26.40 to 27.10 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.937 to 9.375 | 9.100 to 9.211 | 10.414 to 10.669 | 86.05 to 87.35 |

### The same call through four ways in 0.1.21

Three runs of the phase `interface` with 0.1.21 alone: the same page asked 2,000 times and changed
200 times through each way.

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.312 to 0.392 | 0.375 to 0.452 | 0.603 to 0.804 |
| HTTP API: run | `/small` | 8 | 2000 | 0.370 to 0.412 | 0.408 to 0.460 | 0.572 to 0.939 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.394 to 0.437 | 0.446 to 0.487 | 0.625 to 1.013 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.101 to 0.115 | 0.109 to 0.123 | 0.142 to 0.605 |
| Browser: GET | `/large` | 196 | 2000 | 0.573 to 0.634 | 0.613 to 0.674 | 1.023 to 1.132 |
| HTTP API: run | `/large` | 196 | 2000 | 0.619 to 0.684 | 0.706 to 0.912 | 1.143 to 1.449 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.645 to 0.649 | 0.697 to 0.723 | 1.202 to 1.368 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.302 to 0.316 | 0.570 to 0.687 | 0.693 to 0.800 |

The first request after a change, with the save and the request apart.

| Way | Page | Change until the answer, median | Of it the save, median | The save, highest | Of it the request, median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 7.237 to 7.273 | 0.123 to 0.133 | 0.235 to 2.292 | 7.106 to 7.143 |
| HTTP API | `/small` | 7.401 to 7.632 | 0.382 to 0.512 | 0.705 to 75.808 | 6.893 to 7.130 |
| MCP over HTTP | `/small` | 7.356 to 7.758 | 0.405 to 0.543 | 0.598 to 0.795 | 6.949 to 7.198 |
| MCP over standard input | `/small` | 6.720 to 6.945 | 0.123 to 0.158 | 5.354 to 20.347 | 6.574 to 6.786 |
| Browser | `/large` | 36.709 to 37.914 | 0.185 to 0.218 | 0.300 to 0.517 | 36.575 to 37.674 |
| HTTP API | `/large` | 37.050 to 37.529 | 0.744 to 0.817 | 1.024 to 1.060 | 36.310 to 36.714 |
| MCP over HTTP | `/large` | 37.022 to 37.529 | 0.799 to 0.850 | 1.106 to 1.134 | 36.185 to 36.643 |
| MCP over standard input | `/large` | 38.033 to 41.075 | 0.232 to 0.238 | 0.408 to 0.491 | 37.813 to 40.840 |

### The playground in 0.1.21

Three runs of the phase `playground`, with 15 sessions.

| Measurement | Samples per run | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: |
| The start of a session: `POST /.rusterpret/playground/session` until its answer | 15 | 8.385 to 8.601 | 8.898 to 8.989 | 8.996 to 11.163 |
| The first preview of a session, which prepares its page | 15 | 71.702 to 72.650 | 73.097 to 82.297 | 73.230 to 85.603 |
| An unchanged preview | 2000 | 0.509 to 0.540 | 0.538 to 0.703 | 0.983 to 1.167 |
| A save through the interface until the preview shows it | 200 | 24.021 to 24.283 | 27.346 to 33.071 | 36.305 to 37.401 |
| A reset: the session ends and a new one starts | 15 | 10.760 to 11.129 | 11.313 to 12.233 | 11.637 to 12.383 |
| The first preview after a reset | 15 | 72.202 to 73.132 | 83.564 to 89.548 | 86.590 to 90.358 |
| The same page from `serve`: an unchanged `GET` | 2000 | 0.364 to 0.438 | 0.461 to 0.513 | 0.894 to 0.946 |
| The same page from `serve`: a save on the disk and the `GET` | 200 | 23.257 to 23.578 | 26.620 to 29.721 | 34.987 to 36.276 |

| Resident memory | Samples per run | Median |
| --- | ---: | ---: |
| The server of a session after its first preview | 15 | 32.6 to 32.7 MiB |
| The analysis process of a session after its first preview | 15 | 96.9 MiB |
| Both processes of a session after its first preview | 15 | 129.5 to 129.6 MiB |
| Both processes of a session after 200 saves | 1 | 144.5 to 144.7 MiB |
| The playground itself with 15 sessions | 1 | 29.5 MiB |

### A project with a library from crates.io in 0.1.21

The project of the first crate, `strsim` 0.11.1 from a directory source. Both programs in turn on
the same project with `side.py`, three runs each on `1b94b9c`. A later start takes 117.75 to 127.34
ms with 0.1.21 beside 115.45 to 124.78 ms with 0.1.20, the first start 372.03 ms beside 384.66 ms,
the medians of 10 starts in turn with `first.py`, each with a cache folder and a cargo home that
hold nothing of the project (in the runs of `side.py` the folders of 0.1.20 had been used before,
and its first start is not comparable there), the first request after a change of `Cargo.toml`
115.17 to 115.94 ms beside 114.77 to 115.42 ms, an unchanged request 0.42 to 0.44 ms beside 0.43 to
0.58 ms, and the first request after a change of the page 7.33 to 7.53 ms beside 7.41 to 7.67 ms.
The table below is the phase `crates` of the pass, with 0.1.21 alone.

| Measurement | Samples per run | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: |
| The first start on the project, until the address is printed | 1 | 391.26 to 411.86 | 391.26 to 411.86 | 391.26 to 411.86 |
| Of it the preparation of the dependencies, as logged | 1 | 382.00 to 403.00 | 382.00 to 403.00 | 382.00 to 403.00 |
| The later starts on the same project | 4 | 115.42 to 125.31 | 123.43 to 130.52 | 123.43 to 130.52 |
| Of them the preparation of the dependencies, as logged | 4 | 106.00 to 109.00 | 107.00 to 111.00 | 107.00 to 111.00 |
| An unchanged request | 2000 | 0.40 to 0.42 | 0.49 to 0.54 | 38.36 to 40.10 |
| Save and `GET`, the first request after a change of the page | 200 | 7.32 to 7.54 | 8.19 to 8.76 | 11.58 to 27.19 |
| Save and `GET`, the first request after a change of `Cargo.toml` | 20 | 115.02 to 115.33 | 117.08 to 119.64 | 117.58 to 135.89 |

### A fresh installation on Linux in 0.1.21

A fresh installation of the checkout at `1b94b9c`, three runs: rustup, the toolchain,
`cargo install`, the first start and then the requests of two pages.

| Step | Run 1 | Run 2 | Run 3 |
| --- | ---: | ---: | ---: |
| rustup, downloaded and set up | 0.9 s | 0.6 s | 0.6 s |
| The toolchain, downloaded and installed | 43.0 s | 19.6 s | 19.3 s |
| Size of the toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 13.3 s | 13.3 s | 13.5 s |
| Size of the installed command | 2,410,840 bytes | 2,410,824 bytes | 2,410,904 bytes |
| First start with an empty cache folder, until the address is printed | 14.79 s | 14.55 s | 15.97 s |
| Of it the preparation of the standard library | 14.77 s | 14.53 s | 15.95 s |
| Size of the cache folder afterwards | 105,980,121 bytes | 105,979,839 bytes | 105,979,937 bytes |
| First request after the first start, `/calculator` | 115.24 ms | 114.18 ms | 121.45 ms |

| Measurement | Samples per run | `/calculator` median | `/calculator` p95 | `/vorgaenge` median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| First request after a start of the server | 15 | 30.69 to 31.08 | 31.79 to 33.77 | 48.70 to 49.99 | 54.58 to 57.53 |
| Unchanged request of the prepared page | 2000 | 0.286 to 0.290 | 0.354 to 0.393 | 0.389 to 0.506 | 0.509 to 0.576 |
| First request after a change, from the end of the save | 200 | 6.124 to 6.350 | 6.920 to 8.835 | 22.472 to 22.824 | 24.160 to 31.382 |
| The save itself | 200 | 0.086 to 0.164 | 0.145 to 488.640 | 0.081 to 0.149 | 0.229 to 0.251 |
| From before the save to the answer | 200 | 6.269 to 6.557 | 7.126 to 498.553 | 22.658 to 22.947 | 24.418 to 31.544 |

| Measurement | Samples per run | Median | p95 |
| --- | ---: | ---: | ---: |
| Start of the server with the prepared library, until the address is printed | 30 | 5 to 6 ms | 9 ms |
| Resident memory of the server after the run | 1 | 93.1 MiB |  |
| Resident memory of its analysis processes after the run | 1 | 152.1 to 162.2 MiB |  |

### Memory with 24 pages in 0.1.21

A folder of 24 pages, each asked once and edited twice, one run per version.

| After | 0.1.20, server | 0.1.21, server | 0.1.20, analysis process | 0.1.21, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 27.2 MiB | 26.9 MiB |
| 24 pages, first preparation of each | 76.0 MiB | 76.0 MiB | 121.2 MiB | 125.8 MiB |
| the first edit of every page | 82.1 MiB | 82.1 MiB | 124.3 MiB | 131.4 MiB |
| the second edit of every page | 82.3 MiB | 82.3 MiB | 124.8 MiB | 133.8 MiB |

### A project of five local libraries in 0.1.21

A page and five local libraries in a chain, each using the next, with
`research/2026-12-17-0.1.21/measurement/five.py`: both programs in turn for 20 rounds, the order
reversed every round. Each round starts the server with the prepared standard library, asks once,
asks 50 times more, changes the leaf of the chain and asks again; every answer is checked. In the
second table the page also names a crate from a directory source under `cfg(windows)`, so the
lockfile names a package this target does not need. An earlier form of 0.1.21 asked cargo once more
about such a lockfile and started in 344.11 ms beside 317.11 ms with 0.1.20 there, the medians of 20
rounds with a build of that form beside both; the published form asks only about a local package.
Three passes of the first table gave a median of 41.88 to 45.29 ms with 0.1.21 and of 42.03 to 45.05
ms with 0.1.20 for the first request after a change in the leaf; the table is the first pass.

| Measure | 0.1.20 median | 0.1.20 p95 | 0.1.21 median | 0.1.21 p95 |
| --- | ---: | ---: | ---: | ---: |
| A start with the prepared standard library, until the address is printed | 310.08 | 318.08 | 310.19 | 316.73 |
| The first request after it | 73.09 | 83.85 | 73.75 | 90.87 |
| An unchanged request (median of 50 per round) | 0.61 | 0.62 | 0.61 | 0.62 |
| The first request after a change in the leaf | 42.14 | 45.60 | 45.29 | 49.35 |

| Measure | 0.1.20 median | 0.1.20 p95 | 0.1.21 median | 0.1.21 p95 |
| --- | ---: | ---: | ---: | ---: |
| A start with the prepared standard library, until the address is printed | 317.98 | 322.16 | 316.98 | 347.46 |
| The first request after it | 72.96 | 88.95 | 73.10 | 88.05 |
| An unchanged request (median of 50 per round) | 0.62 | 0.63 | 0.62 | 0.69 |
| The first request after a change in the leaf | 42.55 | 46.49 | 42.32 | 45.89 |


### Five local libraries on a Mac in 0.1.21

Measured by the agent "Rusterpret Debugger" on a MacBook with Apple M5 Max and macOS 27.3, on
battery, with a copy of `five.py` adapted for macOS: the build of the commit `0b3970f` beside a
build of 0.1.20, 20 pairs in turn, the median and the 95th percentile in milliseconds. The start is
the time from before the start of the program to the complete first answer. A second series with a
project that had not been prepared before gave 1076.69 and 1086.47 ms beside 1078.42 and 1103.29 ms
for the start. The extract of the archive is in `research/2026-12-17-0.1.21/mac-0b3970f/`.

| Measure | 0.1.20 median | 0.1.20 p95 | 0.1.21 median | 0.1.21 p95 |
| --- | ---: | ---: | ---: | ---: |
| A start, until the complete first answer | 1068.33 | 1123.30 | 1068.28 | 1072.62 |
| An unchanged request | 0.38 | 0.40 | 0.38 | 0.38 |
| The first request after a change in the leaf | 20.71 | 21.80 | 20.21 | 21.40 |

## 0.1.20

Measured on 2026-12-17 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.19. What changed: cargo's calls of the compiler go through Rusterpret as `RUSTC_WRAPPER`, so
every such call starts Rusterpret first, and the settings of a page and of a local library come from
the recorded calls. That concerns the preparation of the dependencies of a project, at a start and
after a change of `Cargo.toml` or of a configuration; the way of a request did not change. The first
start with an empty cache, which prepares the standard library, took 15.11 s with 0.1.20 and 14.83 s
with 0.1.19 (with the first candidate `30814c8`), one start each. 0.1.20 is compared with 0.1.19 as
installed from crates.io, in turn in the benchmark and the phases `pause` and `pages`, where
`measure.py` runs both programs, and in turn again in the phase `crates`, with `side.py`.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-10 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 2,395,616 bytes, the build of the commit `c094e85` |
| Compared with | `rusterpret` 0.1.19 as installed from crates.io, 2,291,880 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | three passes of `measure.py` on 2026-12-17, with a threshold of 2.0 instead of 0.9, because a process of another user held one processor the whole time: the benchmark and the phases `pause` and `pages` from 07:25 to 08:08, the phases `interface`, `playground` and `install` from 08:31 to 08:40, and the phase `crates` at 07:13, at a load of 1.7 to 3.7 in the lines of their logs. All 30 waits reached the threshold, the longest after 90 seconds; every run of the benchmark was repeated twice for that process |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Every phase was measured with `measure.py` of the repository on the commit `c094e85`, from a
worktree of its own in which nothing was edited; the commits after it change tests and documents
only. A first pass on earlier commits, and a first run of the phases `interface`, `playground` and
`install` on this one, met the load of others and are not used. Every table gives the lowest and the
highest value of three runs, in milliseconds unless a column says otherwise, except the table of the
one-time setup, with one value per run, the table of the phase `pause`, with 15 starts per line, and
the one with 24 pages, with one run per version. The prepared libraries were dropped from the page
cache before every run of the benchmark. The phases `written`, `older_written`, `reread`, `starts`,
`long` and `endurance` were not run. The raw output is in `research/2026-12-17-0.1.20/measurement/`.

### Requests in 0.1.20

The benchmark of `tests/acceptance.rs`, three runs against 0.1.19 and three against 0.1.20, in turn.
Another user's process kept one processor busy during the whole pass, so every run that was kept met
1.04 to 1.05 processors of other processes, both programs alike. No line of Rusterpret differs by
more than the runs of one program differ among themselves.

| Measurement | Samples per run | 0.1.19 median | 0.1.19 p95 | 0.1.20 median | 0.1.20 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.930 to 7.422 | 7.985 to 11.009 | 6.980 to 7.720 | 8.245 to 10.755 |
| First request of a fresh process (includes the first preparation) | 20 | 36.390 to 47.601 | 50.385 to 52.014 | 35.791 to 36.774 | 47.182 to 50.703 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.168 to 0.204 | 0.224 to 0.245 | 0.155 to 0.207 | 0.191 to 0.251 |
| Request after an edit, 7-line program | 300 | 6.545 to 6.655 | 7.309 to 8.349 | 6.501 to 6.733 | 7.884 to 8.613 |
| Request after an edit, 59-line program | 300 | 8.193 to 8.686 | 9.242 to 11.676 | 8.095 to 8.359 | 8.988 to 11.241 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.354 to 10.584 | 11.058 to 14.306 | 10.244 to 10.501 | 11.103 to 14.767 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 36.400 to 37.454 | 46.918 to 48.926 | 36.580 to 39.982 | 43.848 to 49.651 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 25.410 to 25.759 | 28.537 to 33.909 | 25.044 to 25.692 | 26.933 to 34.186 |
| Request `fib(27)`, interpreted | 30 | 33.634 to 33.802 | 34.749 to 34.949 | 33.984 to 35.082 | 35.895 to 52.312 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.527 to 0.543 | 0.533 to 0.552 | 0.523 to 0.551 | 0.530 to 0.559 |
| Request stopped by the step limit | 10 | 522.339 to 526.102 | 529.974 to 547.475 | 520.735 to 529.485 | 534.211 to 543.047 |

| Measurement | Samples per run | 0.1.19 median | 0.1.19 p95 | 0.1.20 median | 0.1.20 p95 | 0.1.20 highest |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Form that stores a case: lock, new file, `sync_all`, `rename`, `sync_all` of the folder | 300 | 55.991 to 56.029 | 67.176 to 67.713 | 55.968 to 56.034 | 67.119 to 78.172 | 100.340 to 155.921 |
| Form for a case that is stored already: lock and read | 300 | 0.393 to 0.410 | 0.528 to 0.715 | 0.395 to 0.426 | 0.553 to 0.702 | 0.845 to 1.140 |
| List read from the store | 300 | 0.375 to 0.392 | 0.422 to 0.693 | 0.369 to 0.418 | 0.410 to 0.681 | 0.698 to 0.824 |

The first request after a pause, 15 starts per line.

| Pause before the first request | 0.1.19 median | 0.1.19 lowest and highest | 0.1.20 median | 0.1.20 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 35.4 | 34.9 to 882.6 | 37.1 | 34.7 to 49.3 |
| 0.2 seconds | 26.6 | 25.7 to 41.7 | 26.9 | 25.6 to 39.1 |
| 0.5 seconds | 26.8 | 26.1 to 41.6 | 26.5 | 25.8 to 41.1 |
| 1.0 seconds | 27.7 | 26.8 to 42.5 | 27.4 | 25.3 to 39.9 |

### Ordinary pages in 0.1.20

The pages of the tests, asked 2,000 times each.

| Program | Lines | Steps per request, 0.1.19 | Steps per request, 0.1.20 | 0.1.19 median | 0.1.20 median | 0.1.20 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 447 | 447 | 0.164 to 0.189 | 0.144 to 0.148 | 0.162 to 0.169 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.216 to 0.231 | 0.218 to 0.260 | 0.263 to 0.359 | 0.34 to 0.36 |
| `examples/vorgaenge`, page and module | 101 | 9957 | 9957 | 0.339 to 0.347 | 0.331 to 0.369 | 0.555 to 0.587 | 0.53 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.391 to 0.423 | 0.378 to 0.394 | 0.637 to 0.668 | 1.32 to 1.39 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.379 to 0.387 | 0.378 to 0.417 | 0.638 to 0.652 | 1.64 to 1.71 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.461 to 0.490 | 0.459 to 0.495 | 0.574 to 0.753 | 1.93 to 2.00 |
| `system.rs` | 101 | 39664 to 39818 | 39692 to 39923 | 0.491 to 0.525 | 0.498 to 0.527 | 0.617 to 0.861 | 1.32 to 1.33 |
| `details.rs` | 212 | 83337 | 83337 | 0.839 to 0.861 | 0.826 to 0.859 | 0.957 to 0.975 | 4.74 to 4.81 |
| `collections.rs` | 127 | 130905 | 130905 | 1.063 to 1.093 | 1.070 to 1.074 | 1.145 to 1.229 | 5.58 to 5.66 |
| `math.rs` | 189 | 392548 | 392548 | 3.371 to 3.466 | 3.360 to 3.489 | 3.534 to 4.677 | 24.96 to 26.57 |
| `integers.rs` | 214 | 1148961 | 1148961 | 9.130 to 9.568 | 9.058 to 9.163 | 10.139 to 10.328 | 82.38 to 89.10 |

### The same call through four ways in 0.1.20

Three runs of the phase `interface` with 0.1.20 alone: the same page asked 2,000 times and changed
200 times through each way.

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.298 to 0.451 | 0.366 to 0.502 | 0.727 to 0.774 |
| HTTP API: run | `/small` | 8 | 2000 | 0.385 to 0.414 | 0.414 to 0.491 | 0.719 to 0.942 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.425 to 0.437 | 0.458 to 0.495 | 0.610 to 0.799 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.103 to 0.122 | 0.110 to 0.135 | 0.186 to 0.255 |
| Browser: GET | `/large` | 196 | 2000 | 0.569 to 0.582 | 0.601 to 0.687 | 1.127 to 1.347 |
| HTTP API: run | `/large` | 196 | 2000 | 0.613 to 0.623 | 0.655 to 0.696 | 1.095 to 1.212 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.647 to 0.686 | 0.722 to 0.955 | 1.158 to 1.686 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.312 to 0.314 | 0.485 to 0.612 | 0.626 to 0.751 |

The first request after a change, with the save and the request apart.

| Way | Page | Change until the answer, median | Of it the save, median | The save, highest | Of it the request, median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 7.102 to 7.340 | 0.084 to 0.132 | 0.221 to 451.392 | 7.004 to 7.207 |
| HTTP API | `/small` | 7.629 to 7.788 | 0.484 to 0.524 | 35.377 to 61.011 | 7.130 to 7.258 |
| MCP over HTTP | `/small` | 7.741 to 7.784 | 0.528 to 0.539 | 0.719 to 76.673 | 7.206 to 7.262 |
| MCP over standard input | `/small` | 6.908 to 6.969 | 0.125 to 0.130 | 30.747 to 141.930 | 6.782 to 6.825 |
| Browser | `/large` | 37.307 to 39.044 | 0.208 to 0.219 | 0.311 to 23.811 | 37.149 to 38.481 |
| HTTP API | `/large` | 37.412 to 37.650 | 0.771 to 0.813 | 1.045 to 28.071 | 36.618 to 36.899 |
| MCP over HTTP | `/large` | 37.200 to 37.856 | 0.840 to 0.855 | 1.095 to 2.084 | 36.327 to 36.963 |
| MCP over standard input | `/large` | 40.295 to 40.709 | 0.234 to 0.245 | 0.371 to 291.039 | 40.051 to 40.443 |

### The playground in 0.1.20

Three runs of the phase `playground`, with 15 sessions.

| Measurement | Samples per run | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: |
| The start of a session: `POST /.rusterpret/playground/session` until its answer | 15 | 8.260 to 8.646 | 9.009 to 12.295 | 9.028 to 12.365 |
| The first preview of a session, which prepares its page | 15 | 71.882 to 74.174 | 75.795 to 85.431 | 80.739 to 88.089 |
| An unchanged preview | 2000 | 0.518 to 0.602 | 0.552 to 0.669 | 1.137 to 1.253 |
| A save through the interface until the preview shows it | 200 | 24.240 to 24.338 | 27.221 to 34.111 | 35.615 to 69.782 |
| A reset: the session ends and a new one starts | 15 | 11.144 to 11.819 | 11.890 to 12.260 | 12.079 to 14.380 |
| The first preview after a reset | 15 | 71.913 to 75.623 | 78.341 to 86.653 | 82.187 to 88.411 |
| The same page from `serve`: an unchanged `GET` | 2000 | 0.369 to 0.451 | 0.456 to 0.550 | 0.952 to 1.081 |
| The same page from `serve`: a save on the disk and the `GET` | 200 | 23.312 to 23.500 | 26.137 to 30.507 | 36.527 to 37.965 |

| Resident memory | Samples per run | Median |
| --- | ---: | ---: |
| The server of a session after its first preview | 15 | 32.6 MiB |
| The analysis process of a session after its first preview | 15 | 96.6 to 96.8 MiB |
| Both processes of a session after its first preview | 15 | 129.2 to 129.4 MiB |
| Both processes of a session after 200 saves | 1 | 143.8 to 144.7 MiB |
| The playground itself with 15 sessions | 1 | 29.5 MiB |

### A project with a library from crates.io in 0.1.20

The project of the first crate, `strsim` 0.11.1 from a directory source. Both programs in turn on
the same project with `side.py`, three runs each on `c094e85`, from 07:11, beside 1.03 to 1.09
processors of other processes. With 0.1.20 the preparation of the dependencies takes about a third
of the time: a later start 114.61 to 118.42 ms beside 310.23 to 314.66 ms with 0.1.19, the first
start 357.90 to 375.04 ms beside 473.41 to 513.20 ms, the first request after a change of
`Cargo.toml` 112.55 to 114.14 ms beside 298.09 to 299.41 ms. An unchanged request, 0.41 to 0.50 ms
beside 0.42 to 0.44 ms, and the first request after a change of the page, 6.83 to 7.22 ms beside
7.26 to 7.34 ms, did not change. The cause: since 0.1.15 Rusterpret set `RUSTC_WORKSPACE_WRAPPER` to
an empty value for every call of cargo, which switches off cargo's cache of what the compiler tells
it, so cargo started the compiler about 27 times for one preparation. 0.1.20 empties the variable
only where a configuration or the environment names such a wrapper. Before that correction the
wrapper of 0.1.20 made the same preparation about 190 ms slower than 0.1.19, 490.43 to 523.66 ms at
a later start on `4ba1b91`, because each of those calls started Rusterpret first, which loads the
library of the compiler: `rustc -vV` took 9.3 ms directly and 16.3 ms through the wrapper, medians
of 30 runs, and an empty program linked against that library took 7.3 ms beside 0.7 ms. The table
has the three runs of the phase `crates` of `measure.py` with 0.1.20 alone, measured right after.

| Measurement | Samples per run | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: |
| The first start on the project, until the address is printed | 1 | 369.94 to 438.22 | 369.94 to 438.22 | 369.94 to 438.22 |
| Of it the preparation of the dependencies, as logged | 1 | 361.00 to 429.00 | 361.00 to 429.00 | 361.00 to 429.00 |
| The later starts on the same project | 4 | 115.48 to 128.99 | 118.71 to 144.19 | 118.71 to 144.19 |
| Of them the preparation of the dependencies, as logged | 4 | 104.00 to 120.00 | 107.00 to 125.00 | 107.00 to 125.00 |
| An unchanged request | 2000 | 0.40 to 0.49 | 0.50 to 0.59 | 37.35 to 46.53 |
| Save and `GET`, the first request after a change of the page | 200 | 6.89 to 7.15 | 7.61 to 8.11 | 10.18 to 26.56 |
| Save and `GET`, the first request after a change of `Cargo.toml` | 20 | 114.29 to 115.06 | 117.45 to 138.30 | 121.91 to 138.87 |

### A fresh installation on Linux in 0.1.20

A fresh installation of the checkout at `4ba1b91`, three runs: rustup, the toolchain,
`cargo install`, the first start and then the requests of two pages.

| Step | Run 1 | Run 2 | Run 3 |
| --- | ---: | ---: | ---: |
| rustup, downloaded and set up | 0.8 s | 0.8 s | 0.7 s |
| The toolchain, downloaded and installed | 19.5 s | 18.7 s | 18.7 s |
| Size of the toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 13.2 s | 13.1 s | 13.2 s |
| Size of the installed command | 2,400,296 bytes | 2,400,088 bytes | 2,400,416 bytes |
| First start with an empty cache folder, until the address is printed | 14.63 s | 15.01 s | 14.94 s |
| Of it the preparation of the standard library | 14.61 s | 14.99 s | 14.92 s |
| Size of the cache folder afterwards | 105,983,520 bytes | 105,983,679 bytes | 105,983,514 bytes |
| First request after the first start, `/calculator` | 116.77 ms | 116.51 ms | 126.35 ms |

| Measurement | Samples per run | `/calculator` median | `/calculator` p95 | `/vorgaenge` median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| First request after a start of the server | 15 | 31.14 to 32.25 | 40.19 to 43.90 | 50.57 to 51.58 | 57.80 to 67.18 |
| Unchanged request of the prepared page | 2000 | 0.287 to 0.290 | 0.354 to 0.379 | 0.381 to 0.490 | 0.444 to 0.573 |
| First request after a change, from the end of the save | 200 | 6.151 to 6.597 | 7.365 to 9.213 | 22.550 to 23.074 | 24.277 to 31.350 |
| The save itself | 200 | 0.087 to 0.189 | 104.222 to 265.237 | 0.087 to 0.161 | 0.198 to 0.260 |
| From before the save to the answer | 200 | 6.287 to 6.894 | 112.140 to 274.115 | 22.670 to 23.264 | 24.466 to 35.036 |

| Measurement | Samples per run | Median | p95 |
| --- | ---: | ---: | ---: |
| Start of the server with the prepared library, until the address is printed | 30 | 6 ms | 8 to 9 ms |
| Resident memory of the server after the run | 1 | 93.0 to 93.1 MiB |  |
| Resident memory of its analysis processes after the run | 1 | 161.0 to 162.1 MiB |  |

### Memory with 24 pages in 0.1.20

A folder of 24 pages, each asked once and edited twice, one run per version.

| After | 0.1.19, server | 0.1.20, server | 0.1.19, analysis process | 0.1.20, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 27.1 MiB | 26.8 MiB |
| 24 pages, first preparation of each | 76.0 MiB | 76.0 MiB | 120.4 MiB | 125.9 MiB |
| the first edit of every page | 82.1 MiB | 82.1 MiB | 131.9 MiB | 134.9 MiB |
| the second edit of every page | 82.3 MiB | 82.3 MiB | 131.9 MiB | 134.9 MiB |

### The project on a Mac in 0.1.20

The agent "Rusterpret Debugger" measured the same project on a Mac: a MacBook Pro with Apple M5 Max,
macOS 27.3 on arm64, release builds, on battery at 16 to 20 percent, 20 runs per line with both
programs in turn, the time until the answer in milliseconds. Before cargo's cache was switched on
again, the candidate `ac2c7d2` was 360 to 370 ms slower there than 0.1.19 at a later start, 869 ms
beside 495 ms without the project in the cache and 814 ms beside 455 ms with it. The table is the
state `a379021`; an extract of the raw output is in `research/2026-12-17-0.1.20/mac-a379021/`.

| Measurement | 0.1.19 median | 0.1.19 p95 | 0.1.20 median | 0.1.20 p95 |
| --- | ---: | ---: | ---: | ---: |
| A later start, the project not yet in the cache | 493.85 | 507.17 | 330.24 | 354.58 |
| A later start, the project in the cache | 452.88 | 470.04 | 152.63 | 154.05 |
| The first request after a change of `Cargo.toml` | 294.58 | 297.82 | 113.68 | 119.10 |
| The first start with an empty cache, the standard library included | 8193.15 | 8257.50 | 8033.04 | 8112.96 |

## 0.1.19

Measured on 2026-12-16 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.18. What changed on the way of a request: for every watched file of cargo the server asks once
what stands in its place, a folder, a link or a file, and reads a file only up to 16 MiB. What
changed beside it: the standard library is prepared by a cargo behind the guard, with an emptied
environment, after its configuration and its plan were read, and `Cargo.lock` is written where
`cargo run` writes it. The first start with an empty cache, which prepares the standard library,
took 15.34 s and 15.18 s with 0.1.19 and 15.09 s and 14.94 s with 0.1.18, one start each at the
beginning of the two passes. 0.1.19 is compared with 0.1.18 as installed from crates.io, in turn in
the benchmark and the phases `pause` and `pages`, where `measure.py` runs both programs.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-10 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 2,271,728 bytes for the commit `266200d`, of 2,287,280 bytes for `64273bf` and of 2,291,920 bytes for `e40c674` |
| Compared with | `rusterpret` 0.1.18 as installed from crates.io, 2,211,616 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | two passes of `measure.py` on 2026-12-16, with a threshold of 2.0 instead of 0.9, because a process of another user held one processor the whole time: from 21:31 to 22:18 on `266200d`, at a load of 1.7 to 5.2 in the lines of its log, and from 22:43 to 22:51 on `64273bf` for the phases `crates` and `install`, at 1.3 to 6.6; and a third on 2026-12-17 from 00:24 to 00:26 on `e40c674` for the phase `crates`, at 2.0 to 3.1. All 36 waits reached the threshold, the longest after 105 seconds |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

The benchmark and the phases `pause`, `pages`, `interface` and `playground` were measured with
`measure.py` of the repository on the commit `266200d`, from a worktree of its own in which nothing
was edited. The commits after it change only the way of cargo, so the phase `install` was measured
on `64273bf` and the phase `crates` once more on `e40c674`, whose code is the final one; the
prepared standard library is the same on both, checked by its hash. Every table gives the lowest and
the highest value of three runs, in milliseconds unless a column says otherwise, except the table of
the one-time setup, with one value per run, the table of the phase `pause`, with 15 starts per line,
and the one with 24 pages, with one run per version. The prepared libraries were dropped from the
page cache before every run of the benchmark. The phases `written`, `older_written`, `reread`,
`starts`, `long` and `endurance` were not run. The raw output is in
`research/2026-12-16-0.1.19/measurement/`. A configuration of cargo of 400 MiB was measured apart,
see the changelog.

### Requests in 0.1.19

The benchmark of `tests/acceptance.rs`, three runs against 0.1.18 and three against 0.1.19, in turn.
Another user's process kept one processor busy during the whole pass, so every run that was kept met
1.03 to 1.05 processors of other processes, both programs alike. No line of Rusterpret differs by
more than the runs of one program differ among themselves, except the form for a case that is stored
already, 0.02 ms lower in 0.1.19. The line of native Rust is 0.02 ms higher; it runs no code of
Rusterpret.

| Measurement | Samples per run | 0.1.18 median | 0.1.18 p95 | 0.1.19 median | 0.1.19 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.868 to 7.553 | 7.698 to 10.727 | 6.836 to 7.154 | 9.835 to 11.049 |
| First request of a fresh process (includes the first preparation) | 20 | 35.929 to 37.304 | 50.232 to 51.398 | 36.201 to 44.118 | 47.360 to 51.601 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.162 to 0.174 | 0.187 to 0.241 | 0.145 to 0.172 | 0.173 to 0.236 |
| Request after an edit, 7-line program | 300 | 6.623 to 6.699 | 7.449 to 8.515 | 6.571 to 6.719 | 7.415 to 8.530 |
| Request after an edit, 59-line program | 300 | 8.053 to 8.445 | 8.973 to 10.890 | 8.200 to 8.316 | 8.881 to 9.620 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.262 to 10.313 | 11.068 to 14.730 | 10.246 to 10.512 | 11.418 to 14.889 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 36.729 to 39.308 | 46.619 to 50.404 | 36.356 to 38.986 | 45.457 to 48.193 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 25.626 to 25.791 | 35.181 to 35.337 | 25.379 to 25.781 | 27.090 to 35.673 |
| Request `fib(27)`, interpreted | 30 | 33.873 to 35.039 | 36.236 to 58.966 | 33.807 to 34.144 | 35.342 to 38.500 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.607 to 0.627 | 0.615 to 0.636 | 0.630 to 0.641 | 0.638 to 0.650 |
| Request stopped by the step limit | 10 | 526.208 to 547.323 | 529.410 to 551.441 | 521.360 to 529.651 | 538.103 to 542.007 |

| Measurement | Samples per run | 0.1.18 median | 0.1.18 p95 | 0.1.19 median | 0.1.19 p95 | 0.1.19 highest |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Form that stores a case: lock, new file, `sync_all`, `rename`, `sync_all` of the folder | 300 | 55.917 to 56.012 | 57.214 to 89.390 | 55.902 to 55.982 | 66.971 to 78.118 | 89.446 to 111.512 |
| Form for a case that is stored already: lock and read | 300 | 0.407 to 0.430 | 0.497 to 0.550 | 0.392 to 0.402 | 0.518 to 0.715 | 0.917 to 0.989 |
| List read from the store | 300 | 0.372 to 0.388 | 0.402 to 0.437 | 0.371 to 0.384 | 0.413 to 0.472 | 0.684 to 0.702 |

The first request after a pause, 15 starts per line.

| Pause before the first request | 0.1.18 median | 0.1.18 lowest and highest | 0.1.19 median | 0.1.19 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 36.4 | 35.0 to 828.7 | 36.3 | 35.2 to 47.0 |
| 0.2 seconds | 27.8 | 26.6 to 41.6 | 27.5 | 25.5 to 41.4 |
| 0.5 seconds | 27.1 | 25.5 to 40.9 | 27.3 | 26.5 to 43.1 |
| 1.0 seconds | 27.2 | 26.3 to 41.4 | 27.8 | 26.6 to 41.3 |

### Ordinary pages in 0.1.19

The pages of the tests, asked 2,000 times each.

| Program | Lines | Steps per request, 0.1.18 | Steps per request, 0.1.19 | 0.1.18 median | 0.1.19 median | 0.1.19 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 447 | 447 | 0.146 to 0.183 | 0.161 to 0.197 | 0.187 to 0.242 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.218 to 0.262 | 0.215 to 0.227 | 0.263 to 0.329 | 0.34 to 0.35 |
| `examples/vorgaenge`, page and module | 101 | 9957 | 9957 | 0.320 to 0.353 | 0.314 to 0.336 | 0.410 to 0.566 | 0.52 to 0.54 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.378 to 0.385 | 0.384 to 0.387 | 0.456 to 0.668 | 1.37 to 1.38 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.372 to 0.423 | 0.373 to 0.377 | 0.629 to 0.642 | 1.66 to 1.74 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.461 to 0.513 | 0.468 to 0.482 | 0.545 to 0.811 | 1.95 to 1.99 |
| `system.rs` | 101 | 39775 to 39887 | 39692 to 39925 | 0.491 to 0.496 | 0.495 to 0.525 | 0.543 to 0.884 | 1.30 to 1.34 |
| `details.rs` | 212 | 83337 | 83337 | 0.849 to 0.906 | 0.856 to 0.906 | 0.950 to 1.006 | 4.73 to 4.83 |
| `collections.rs` | 127 | 130905 | 130905 | 1.069 to 1.114 | 1.072 to 1.116 | 1.194 to 1.258 | 5.48 to 5.56 |
| `math.rs` | 189 | 392548 | 392548 | 3.456 to 3.540 | 3.434 to 3.482 | 3.563 to 4.521 | 26.71 to 28.26 |
| `integers.rs` | 214 | 1148961 | 1148961 | 9.061 to 9.215 | 9.181 to 9.220 | 10.215 to 10.682 | 83.03 to 88.62 |

### The same call through four ways in 0.1.19

Three runs of the phase `interface` with 0.1.19 alone: the same page asked 2,000 times and changed
200 times through each way.

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.306 to 0.364 | 0.391 to 0.422 | 0.757 to 0.814 |
| HTTP API: run | `/small` | 8 | 2000 | 0.382 to 0.411 | 0.437 to 0.483 | 0.597 to 0.709 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.390 to 0.433 | 0.423 to 0.468 | 0.590 to 0.925 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.102 to 0.117 | 0.109 to 0.196 | 0.169 to 0.275 |
| Browser: GET | `/large` | 196 | 2000 | 0.566 to 0.568 | 0.596 to 0.606 | 1.208 to 1.316 |
| HTTP API: run | `/large` | 196 | 2000 | 0.620 to 0.625 | 0.695 to 0.700 | 1.200 to 1.265 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.644 to 0.649 | 0.703 to 0.740 | 1.119 to 1.355 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.311 to 0.313 | 0.537 to 0.609 | 0.644 to 0.721 |

The first request after a change, with the save and the request apart.

| Way | Page | Change until the answer, median | Of it the save, median | The save, highest | Of it the request, median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 7.045 to 7.291 | 0.096 to 0.135 | 0.248 to 38.358 | 6.938 to 7.144 |
| HTTP API | `/small` | 7.048 to 7.649 | 0.382 to 0.518 | 0.635 to 27.899 | 6.629 to 7.155 |
| MCP over HTTP | `/small` | 7.277 to 7.704 | 0.426 to 0.541 | 0.828 to 21.422 | 6.822 to 7.157 |
| MCP over standard input | `/small` | 6.740 to 6.954 | 0.119 to 0.126 | 0.241 to 1.838 | 6.608 to 6.822 |
| Browser | `/large` | 37.144 to 37.455 | 0.163 to 0.212 | 0.292 to 16.293 | 36.941 to 37.177 |
| HTTP API | `/large` | 37.133 to 37.244 | 0.777 to 0.794 | 1.033 to 1.067 | 36.338 to 36.471 |
| MCP over HTTP | `/large` | 37.178 to 37.321 | 0.822 to 0.838 | 1.012 to 1.074 | 36.320 to 36.483 |
| MCP over standard input | `/large` | 37.459 to 40.386 | 0.225 to 0.237 | 0.357 to 3.641 | 37.085 to 40.156 |

### The playground in 0.1.19

Three runs of the phase `playground`, with 15 sessions.

| Measurement | Samples per run | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: |
| The start of a session: `POST /.rusterpret/playground/session` until its answer | 15 | 8.020 to 8.367 | 8.796 to 10.389 | 8.916 to 10.750 |
| The first preview of a session, which prepares its page | 15 | 71.052 to 71.851 | 73.829 to 85.278 | 75.114 to 86.258 |
| An unchanged preview | 2000 | 0.457 to 0.557 | 0.623 to 0.782 | 1.026 to 1.236 |
| A save through the interface until the preview shows it | 200 | 23.868 to 24.162 | 26.551 to 32.457 | 34.931 to 37.042 |
| A reset: the session ends and a new one starts | 15 | 10.681 to 11.402 | 11.477 to 13.871 | 12.237 to 16.918 |
| The first preview after a reset | 15 | 71.285 to 73.785 | 85.226 to 87.815 | 87.681 to 89.737 |
| The same page from `serve`: an unchanged `GET` | 2000 | 0.370 to 0.435 | 0.463 to 0.553 | 0.889 to 1.015 |
| The same page from `serve`: a save on the disk and the `GET` | 200 | 23.261 to 24.236 | 26.120 to 34.193 | 33.854 to 36.207 |

| Resident memory | Samples per run | Median |
| --- | ---: | ---: |
| The server of a session after its first preview | 15 | 32.6 MiB |
| The analysis process of a session after its first preview | 15 | 96.9 MiB |
| Both processes of a session after its first preview | 15 | 129.5 MiB |
| Both processes of a session after 200 saves | 1 | 144.2 to 144.7 MiB |
| The playground itself with 15 sessions | 1 | 29.5 MiB |

### A project with a library from crates.io in 0.1.19

The project of the first crate, `strsim` 0.11.1 from a directory source: three runs of the phase
`crates` on `e40c674`, with 0.1.19 alone, each run beside 1.02 to 1.04 processors of other
processes. The medians lie where the section of 0.1.18 has them: a later start 295.76 to 308.68 ms
beside 301.00 to 308.59 ms, the first request after a change of `Cargo.toml` 296.80 to 298.35 ms
beside 293.55 to 298.41 ms, an unchanged request 0.39 to 0.49 ms beside 0.39 to 0.51 ms. The two
programs were not run in turn on this project.

| Measurement | Samples per run | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: |
| The first start on the project, until the address is printed | 1 | 479.56 to 509.10 | 479.56 to 509.10 | 479.56 to 509.10 |
| Of it the preparation of the dependencies, as logged | 1 | 470.00 to 501.00 | 470.00 to 501.00 | 470.00 to 501.00 |
| The later starts on the same project | 4 | 295.76 to 308.68 | 297.48 to 309.51 | 297.48 to 309.51 |
| Of them the preparation of the dependencies, as logged | 4 | 288.00 to 294.00 | 290.00 to 299.00 | 290.00 to 299.00 |
| An unchanged request | 2000 | 0.39 to 0.49 | 0.51 to 0.58 | 36.54 to 37.66 |
| Save and `GET`, the first request after a change of the page | 200 | 7.30 to 7.55 | 7.81 to 8.63 | 11.49 to 86.53 |
| Save and `GET`, the first request after a change of `Cargo.toml` | 20 | 296.80 to 298.35 | 304.48 to 305.36 | 305.76 to 311.33 |

### A fresh installation on Linux in 0.1.19

A fresh installation of the checkout at `64273bf`, three runs: rustup, the toolchain,
`cargo install`, the first start and then the requests of two pages.

| Step | Run 1 | Run 2 | Run 3 |
| --- | ---: | ---: | ---: |
| rustup, downloaded and set up | 0.8 s | 0.7 s | 0.6 s |
| The toolchain, downloaded and installed | 18.3 s | 19.1 s | 18.1 s |
| Size of the toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 12.7 s | 12.5 s | 12.8 s |
| Size of the installed command | 2,291,792 bytes | 2,291,712 bytes | 2,291,616 bytes |
| First start with an empty cache folder, until the address is printed | 14.74 s | 15.07 s | 15.05 s |
| Of it the preparation of the standard library | 14.72 s | 15.05 s | 15.04 s |
| Size of the cache folder afterwards | 105,983,658 bytes | 105,983,699 bytes | 105,983,698 bytes |
| First request after the first start, `/calculator` | 114.99 ms | 112.50 ms | 118.53 ms |

| Measurement | Samples per run | `/calculator` median | `/calculator` p95 | `/vorgaenge` median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| First request after a start of the server | 15 | 30.60 to 31.72 | 31.88 to 40.21 | 48.78 to 49.67 | 51.28 to 56.60 |
| Unchanged request of the prepared page | 2000 | 0.290 | 0.353 to 0.366 | 0.376 to 0.508 | 0.533 to 0.572 |
| First request after a change, from the end of the save | 200 | 6.248 to 6.309 | 8.571 to 9.345 | 22.722 to 22.868 | 24.054 to 29.580 |
| The save itself | 200 | 0.139 to 0.157 | 42.975 to 150.714 | 0.152 to 0.192 | 0.172 to 0.263 |
| From before the save to the answer | 200 | 6.435 to 6.490 | 49.783 to 160.434 | 22.881 to 23.083 | 24.216 to 32.448 |

| Measurement | Samples per run | Median | p95 |
| --- | ---: | ---: | ---: |
| Start of the server with the prepared library, until the address is printed | 30 | 5 to 6 ms | 8 to 9 ms |
| Resident memory of the server after the run | 1 | 92.9 to 93.1 MiB |  |
| Resident memory of its analysis processes after the run | 1 | 152.8 to 163.3 MiB |  |

### Memory with 24 pages in 0.1.19

A folder of 24 pages, each asked once and edited twice, one run per version.

| After | 0.1.18, server | 0.1.19, server | 0.1.18, analysis process | 0.1.19, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 27.0 MiB | 27.1 MiB |
| 24 pages, first preparation of each | 76.0 MiB | 76.0 MiB | 119.3 MiB | 121.5 MiB |
| the first edit of every page | 82.1 MiB | 82.1 MiB | 133.7 MiB | 132.9 MiB |
| the second edit of every page | 82.3 MiB | 82.3 MiB | 135.7 MiB | 134.8 MiB |

## 0.1.18

Measured on 2026-12-16 on the Linux machine described under 0.0.3, with the same toolchain as
0.1.17. What changed on the way of a request: before every call of cargo the server looks at the
files cargo reads, from the served folder up to the root, and a `Cargo.toml` above the served folder
and `Cargo.lock` stand in the mark of a project, which costs a few calls of `stat` at every request
of a project; every call of cargo is started by a guard, a shell; and the settings of a
configuration come from one call `cargo config get` where 0.1.17 made one or two. 0.1.18 is compared
with 0.1.17 as installed from crates.io, in turn in the benchmark and the phases `pause` and
`pages`, where `measure.py` runs both programs, and in turn again in the phase `crates`, with
`side.py`.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-10 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 2,211,920 bytes, the build of the commit `4f539ea` that was measured |
| Compared with | `rusterpret` 0.1.17 as installed from crates.io, 2,146,520 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | one pass of `measure.py` on 2026-12-16 from 17:58 to 18:47, at a load of 1.9 to 3.0 in the lines of its log, with a threshold of 2.0 instead of 0.9: a process of another user held one processor for the whole pass. All 30 waits reached the threshold, the longest after 30 s; every run of the benchmark was repeated twice for that process, and the kept runs met 1.03 to 1.04 processors of other processes. The runs of both programs in turn in the phase `crates` followed from 19:05 |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Everything in this section was measured with `measure.py` of the repository on the commit `4f539ea`,
from a worktree of its own in which nothing was edited; of the commits after it one changes code,
`058c277`, which the part about a project describes. Every table gives the lowest and the highest
value of three runs, in milliseconds unless a column says otherwise, except the table of the
one-time setup, with one value per run, the table of the phase `pause`, with 15 starts per line, and
the one with 24 pages, with one run per version. The prepared libraries were dropped from the page
cache before every run of the benchmark. The phases `written`, `older_written`, `reread`, `starts`,
`long` and `endurance` were not run, and the local library of 0.1.17 was not measured again. The raw
output is in `research/2026-12-16-0.1.18/measurement/`. A first pass in the night before ran partly
on code that was being rewritten in the same checkout and is not used; the changelog says what it
taught.

### Requests in 0.1.18

The benchmark of `tests/acceptance.rs`, three runs against 0.1.17 and three against 0.1.18, in turn.
Another user's process kept one processor busy during the whole pass, so every run met 1.03 to 1.04
processors of other processes, both programs alike. No line differs by more than the runs of one
program differ among themselves, except the form for a case that is stored already, 0.03 ms higher
in all three runs; its cause was not looked for.

| Measurement | Samples per run | 0.1.17 median | 0.1.17 p95 | 0.1.18 median | 0.1.18 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.859 to 7.319 | 7.756 to 10.048 | 6.977 to 7.391 | 9.929 to 10.335 |
| First request of a fresh process (includes the first preparation) | 20 | 36.309 to 36.555 | 50.040 to 55.198 | 35.360 to 36.956 | 50.124 to 51.753 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.158 to 0.189 | 0.223 to 0.243 | 0.159 to 0.187 | 0.186 to 0.232 |
| Request after an edit, 7-line program | 300 | 6.492 to 6.697 | 8.897 to 9.081 | 6.393 to 6.574 | 7.461 to 7.741 |
| Request after an edit, 59-line program | 300 | 8.121 to 8.346 | 8.925 to 9.358 | 8.179 to 8.222 | 9.210 to 9.642 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.279 to 10.340 | 11.061 to 15.410 | 10.233 to 10.402 | 13.178 to 15.788 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 36.049 to 37.330 | 44.071 to 50.190 | 36.579 to 37.181 | 45.463 to 48.805 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 25.077 to 25.823 | 27.177 to 34.847 | 25.171 to 25.700 | 27.168 to 34.926 |
| Request `fib(27)`, interpreted | 30 | 33.427 to 33.624 | 34.812 to 40.551 | 34.271 to 34.769 | 35.487 to 47.169 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.584 to 0.632 | 0.593 to 0.638 | 0.580 to 0.596 | 0.584 to 0.602 |
| Request stopped by the step limit | 10 | 519.788 to 526.373 | 522.226 to 552.320 | 524.723 to 529.324 | 535.003 to 550.894 |

| Measurement | Samples per run | 0.1.17 median | 0.1.17 p95 | 0.1.18 median | 0.1.18 p95 | 0.1.18 highest |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Form that stores a case: lock, new file, `sync_all`, `rename`, `sync_all` of the folder | 300 | 55.925 to 55.942 | 66.986 to 67.151 | 55.928 to 55.942 | 66.985 to 67.036 | 89.211 to 100.402 |
| Form for a case that is stored already: lock and read | 300 | 0.390 to 0.411 | 0.477 to 0.700 | 0.425 to 0.432 | 0.556 to 0.755 | 0.942 to 1.050 |
| List read from the store | 300 | 0.375 to 0.409 | 0.432 to 0.674 | 0.368 to 0.376 | 0.393 to 0.420 | 0.458 to 0.700 |

The first request after a pause, 15 starts per line.

| Pause before the first request | 0.1.17 median | 0.1.17 lowest and highest | 0.1.18 median | 0.1.18 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 36.5 | 34.8 to 945.7 | 37.3 | 35.1 to 50.9 |
| 0.2 seconds | 28.6 | 26.1 to 43.1 | 26.8 | 25.4 to 41.0 |
| 0.5 seconds | 27.2 | 25.2 to 42.6 | 26.7 | 25.8 to 39.7 |
| 1.0 seconds | 27.9 | 25.9 to 44.5 | 27.1 | 25.1 to 41.5 |

### Ordinary pages in 0.1.18

The pages of the tests, asked 2,000 times each.

| Program | Lines | Steps per request, 0.1.17 | Steps per request, 0.1.18 | 0.1.17 median | 0.1.18 median | 0.1.18 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 447 | 447 | 0.168 to 0.194 | 0.165 to 0.170 | 0.187 to 0.227 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.225 to 0.264 | 0.224 to 0.226 | 0.245 to 0.331 | 0.33 to 0.35 |
| `examples/vorgaenge`, page and module | 101 | 9957 | 9957 | 0.313 to 0.375 | 0.332 to 0.338 | 0.569 to 0.588 | 0.50 to 0.53 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.379 to 0.427 | 0.414 to 0.423 | 0.434 to 0.643 | 1.34 to 1.38 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.372 to 0.412 | 0.383 to 0.418 | 0.636 to 0.656 | 1.70 to 1.80 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.465 to 0.489 | 0.468 to 0.469 | 0.600 to 0.817 | 1.85 to 1.88 |
| `system.rs` | 101 | 39664 to 39901 | 39745 to 39930 | 0.502 to 0.539 | 0.493 to 0.525 | 0.546 to 0.869 | 1.31 to 1.32 |
| `details.rs` | 212 | 83337 | 83337 | 0.827 to 0.870 | 0.849 to 0.859 | 0.925 to 0.978 | 4.63 to 4.74 |
| `collections.rs` | 127 | 130905 | 130905 | 1.055 to 1.095 | 1.062 to 1.067 | 1.169 to 1.216 | 5.44 to 5.50 |
| `math.rs` | 189 | 392548 | 392548 | 3.364 to 3.449 | 3.415 to 3.443 | 4.304 to 4.553 | 24.09 to 25.23 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.955 to 9.071 | 9.026 to 9.070 | 10.148 to 10.301 | 81.60 to 85.81 |

### The same call through four ways in 0.1.18

Three runs of the phase `interface` with 0.1.18 alone: the same page asked 2,000 times and changed
200 times through each way.

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.303 to 0.316 | 0.379 to 0.400 | 0.657 to 0.794 |
| HTTP API: run | `/small` | 8 | 2000 | 0.375 to 0.419 | 0.409 to 0.457 | 0.580 to 0.845 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.399 to 0.439 | 0.456 to 0.499 | 0.596 to 0.681 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.100 to 0.115 | 0.110 to 0.212 | 0.171 to 0.294 |
| Browser: GET | `/large` | 196 | 2000 | 0.571 to 0.621 | 0.603 to 0.972 | 1.100 to 1.307 |
| HTTP API: run | `/large` | 196 | 2000 | 0.623 to 0.717 | 0.687 to 0.848 | 1.276 to 2.103 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.649 to 0.740 | 0.721 to 0.811 | 1.147 to 1.371 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.306 to 0.315 | 0.566 to 0.689 | 0.697 to 0.783 |

The first request after a change, with the save and the request apart.

| Way | Page | Change until the answer, median | Of it the save, median | The save, highest | Of it the request, median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 7.023 to 7.158 | 0.125 to 0.135 | 0.226 to 5.683 | 6.889 to 7.027 |
| HTTP API | `/small` | 7.393 to 7.621 | 0.385 to 0.515 | 0.721 to 22.671 | 7.002 to 7.090 |
| MCP over HTTP | `/small` | 7.462 to 7.726 | 0.406 to 0.543 | 0.685 to 0.776 | 7.050 to 7.178 |
| MCP over standard input | `/small` | 6.749 to 6.842 | 0.113 to 0.128 | 0.281 to 25.414 | 6.613 to 6.699 |
| Browser | `/large` | 36.852 to 37.663 | 0.166 to 0.203 | 0.272 to 0.326 | 36.629 to 37.409 |
| HTTP API | `/large` | 36.205 to 37.287 | 0.656 to 0.813 | 0.934 to 1.076 | 35.556 to 36.494 |
| MCP over HTTP | `/large` | 36.357 to 36.925 | 0.732 to 0.830 | 0.996 to 1.201 | 35.612 to 36.088 |
| MCP over standard input | `/large` | 38.173 to 39.302 | 0.242 to 0.250 | 0.379 to 0.397 | 37.951 to 39.052 |

### The playground in 0.1.18

Three runs of the phase `playground`, with 15 sessions.

| Measurement | Samples per run | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: |
| The start of a session: `POST /.rusterpret/playground/session` until its answer | 15 | 8.195 to 8.590 | 8.771 to 9.144 | 9.364 to 11.359 |
| The first preview of a session, which prepares its page | 15 | 71.324 to 72.946 | 76.786 to 86.262 | 81.731 to 86.664 |
| An unchanged preview | 2000 | 0.435 to 0.573 | 0.530 to 0.770 | 0.928 to 1.263 |
| A save through the interface until the preview shows it | 200 | 23.837 to 23.898 | 26.762 to 27.780 | 35.158 to 37.870 |
| A reset: the session ends and a new one starts | 15 | 10.431 to 11.495 | 11.672 to 12.274 | 11.881 to 12.275 |
| The first preview after a reset | 15 | 70.395 to 70.966 | 72.977 to 86.074 | 76.161 to 87.042 |
| The same page from `serve`: an unchanged `GET` | 2000 | 0.369 to 0.370 | 0.455 to 0.465 | 0.871 to 0.980 |
| The same page from `serve`: a save on the disk and the `GET` | 200 | 22.833 to 23.171 | 25.507 to 26.494 | 33.282 to 34.220 |

| Resident memory | Samples per run | Median |
| --- | ---: | ---: |
| The server of a session after its first preview | 15 | 32.5 MiB |
| The analysis process of a session after its first preview | 15 | 96.7 to 96.8 MiB |
| Both processes of a session after its first preview | 15 | 129.3 MiB |
| Both processes of a session after 200 saves | 1 | 144.1 to 144.6 MiB |
| The playground itself with 15 sessions | 1 | 29.4 MiB |

### A project with a library from crates.io in 0.1.18

The project of the first crate, `strsim` 0.11.1 from a directory source. First the three runs of the
phase `crates` on `4f539ea`. Then both programs in turn on the same project, three runs each, at
19:00, while no other thread of the developer built and the runs met 1.05 to 1.23 processors of
other processes. A later start and a change of `Cargo.toml` take 10 to 20 ms longer than in 0.1.17:
one more call of cargo, which names the path dependencies before anything is resolved, and a shell
around every call. An unchanged request of the project took 0.45 to 0.51 ms beside 0.38 ms: for
every watched file that is missing the server asked the system twice.

| Measurement | Samples per run | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: |
| The first start on the project, until the address is printed | 1 | 468.00 to 497.83 | 468.00 to 497.83 | 468.00 to 497.83 |
| Of it the preparation of the dependencies, as logged | 1 | 459.00 to 488.00 | 459.00 to 488.00 | 459.00 to 488.00 |
| The later starts on the same project | 4 | 301.00 to 308.59 | 307.02 to 316.80 | 307.02 to 316.80 |
| Of them the preparation of the dependencies, as logged | 4 | 288.00 to 296.00 | 292.00 to 308.00 | 292.00 to 308.00 |
| An unchanged request | 2000 | 0.39 to 0.51 | 0.50 to 0.59 | 37.76 to 38.96 |
| Save and `GET`, the first request after a change of the page | 200 | 7.38 to 7.79 | 8.06 to 8.54 | 11.28 to 29.69 |
| Save and `GET`, the first request after a change of `Cargo.toml` | 20 | 293.55 to 298.41 | 301.37 to 309.17 | 301.89 to 311.02 |

| Measurement, median | 0.1.17 | `4f539ea` |
| --- | ---: | ---: |
| The first start on the project | 396.05 to 799.81 | 459.86 to 531.92 |
| The later starts on the same project | 282.92 to 297.65 | 299.97 to 310.38 |
| Of them the preparation of the dependencies, as logged | 276.00 to 279.00 | 288.00 to 291.00 |
| An unchanged request | 0.38 | 0.45 to 0.51 |
| Save and `GET` after a change of the page | 7.58 to 7.86 | 7.39 to 7.69 |
| Save and `GET` after a change of `Cargo.toml` | 282.17 to 286.47 | 298.83 to 301.51 |

The commit `058c277` therefore asks once per watched file and changes nothing else. It was measured
only under the load of others: the three programs in turn from 19:05 to 19:26 met the build of
another agent, with 1.05 to 4.64 processors of other processes in a run, and the lines of one
program spread more than the programs differ. The table is an observation, not a comparison, and it
was not repeated on a quiet machine.

| Measurement, median | 0.1.17 | `4f539ea` | `058c277` |
| --- | ---: | ---: | ---: |
| The first start on the project | 452.45 to 558.24 | 465.36 to 511.70 | 463.11 to 549.16 |
| The later starts on the same project | 273.27 to 298.05 | 289.42 to 312.34 | 306.61 to 326.68 |
| Of them the preparation of the dependencies, as logged | 259.00 to 281.00 | 281.00 to 295.00 | 289.00 to 304.00 |
| An unchanged request | 0.39 to 0.49 | 0.43 to 0.55 | 0.39 to 0.42 |
| Save and `GET` after a change of the page | 7.00 to 28.91 | 7.02 to 7.81 | 6.80 to 7.11 |
| Save and `GET` after a change of `Cargo.toml` | 281.37 to 285.09 | 300.36 to 314.35 | 294.35 to 301.28 |

### A fresh installation on Linux in 0.1.18

A fresh installation of the checkout at `4f539ea`, three runs: rustup, the toolchain,
`cargo install`, the first start and then the requests of two pages.

| Step | Run 1 | Run 2 | Run 3 |
| --- | ---: | ---: | ---: |
| rustup, downloaded and set up | 0.8 s | 0.8 s | 0.7 s |
| The toolchain, downloaded and installed | 47.1 s | 20.9 s | 19.5 s |
| Size of the toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 12.3 s | 12.4 s | 12.3 s |
| Size of the installed command | 2,216,576 bytes | 2,216,432 bytes | 2,216,568 bytes |
| First start with an empty cache folder, until the address is printed | 14.97 s | 14.51 s | 14.77 s |
| Of it the preparation of the standard library | 14.96 s | 14.50 s | 14.77 s |
| Size of the cache folder afterwards | 105,760,261 bytes | 105,760,423 bytes | 105,759,893 bytes |
| First request after the first start, `/calculator` | 124.52 ms | 122.24 ms | 115.63 ms |

| Measurement | Samples per run | `/calculator` median | `/calculator` p95 | `/vorgaenge` median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| First request after a start of the server | 15 | 30.76 to 31.18 | 33.79 to 37.78 | 49.52 to 50.13 | 51.57 to 58.81 |
| Unchanged request of the prepared page | 2000 | 0.290 to 0.295 | 0.354 to 0.375 | 0.445 to 0.505 | 0.471 to 0.532 |
| First request after a change, from the end of the save | 200 | 6.221 to 6.398 | 6.979 to 8.564 | 22.573 to 22.820 | 23.380 to 31.524 |
| The save itself | 200 | 0.085 to 0.153 | 0.146 to 183.817 | 0.079 to 0.162 | 0.169 to 45.421 |
| From before the save to the answer | 200 | 6.313 to 6.564 | 7.165 to 191.452 | 22.761 to 23.003 | 23.499 to 68.160 |

| Measurement | Samples per run | Median | p95 |
| --- | ---: | ---: | ---: |
| Start of the server with the prepared library, until the address is printed | 30 | 5 to 6 ms | 8 to 9 ms |
| Resident memory of the server after the run | 1 | 92.9 to 93.0 MiB |  |
| Resident memory of its analysis processes after the run | 1 | 160.1 to 162.2 MiB |  |

### Memory with 24 pages in 0.1.18

A folder of 24 pages, each asked once and edited twice, one run per version.

| After | 0.1.17, server | 0.1.18, server | 0.1.17, analysis process | 0.1.18, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 27.1 MiB | 26.9 MiB |
| 24 pages, first preparation of each | 76.0 MiB | 76.0 MiB | 127.7 MiB | 117.9 MiB |
| the first edit of every page | 82.0 MiB | 82.1 MiB | 133.9 MiB | 123.7 MiB |
| the second edit of every page | 82.3 MiB | 82.3 MiB | 136.4 MiB | 135.0 MiB |

## 0.1.17

Measured on 2026-12-05 and 2026-12-06 on the Linux machine described under 0.0.3, with the same
toolchain and after the same start of the machine as 0.1.16, the restart of 2026-12-05 at 05:31.
What changed on the way of a request: a project may name its own libraries with a `path`, and the
analysis process compiles them itself; every preparation checks the page, and every crate outside
the toolchain whose check the analysis process does not hold yet, for what the interpreter would not
run as the native program does: a function the loader runs, assembly, a fixed symbol name, a native
library, and a global allocator in any crate; and a server without the interface asks cargo for the
table `env` of its configuration at every preparation of the dependencies. 0.1.17 is compared with
0.1.16 as installed from crates.io: in turn in the benchmark and the phases `starts`, `pause` and
`pages`, where `measure.py` runs both programs, in turn again in the phases `interface` and
`crates`, with `side.py` beside the raw output, and with the section of 0.1.16 for `playground` and
`install`. 0.1.16 serves no project with a local library, so that part is compared with `e8ab26d`,
the same code before the checks named above.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-05 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 2,141,872 bytes, the build of the commit `14eee82` that was measured; the final code builds 2,146,264 bytes |
| Compared with | `rusterpret` 0.1.16 as installed from crates.io, 1,945,224 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | one pass of `measure.py` on 2026-12-05 from 21:27 to 22:11, at a load of 0.12 to 1.96 in the lines of its log; all 25 waits for a load below 0.9 reached it, the longest after 55 s, and the kept runs met 0.02 to 0.04 processors of other processes. The phases `interface` and `crates` with both programs in turn from 22:46 to 23:11, at a load of 0.00 to 1.31. On 2026-12-06 the phase `crates` beside a build without one call from 03:42 to 03:43 and with three programs in turn from 04:21 to 04:22, at a load of 0.26 to 0.90, and the phase `install` again from 03:43 to 03:54 and from 04:12 to 04:16; during the pass of 03:43 another project of the machine built, with a load of up to 7.46 |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Everything in this section was measured with `measure.py` of the repository on the commit `14eee82`,
unless a part names another program. After it the commit `1ab95cf` changed how the command line is
read, once at the start of the program; no phase was repeated for that, and the last pass of the
phase `install` builds the final code. Every table gives the lowest and the highest value of three
runs, in milliseconds unless a column says otherwise, except the table of the one-time setup, with
one value per run, the table of the phase `pause`, with 15 starts per line, the one with 24 pages,
with one run per version, and the tables of the local library, which say what they hold. The
prepared libraries were dropped from the page cache before every run of the benchmark. The phases
`written`, `older_written`, `reread`, `long` and `endurance` were not run, as for 0.1.16. The raw
output is in `research/2026-12-05-0.1.17/measurement/` and, for the local library, in
`research/2026-12-05-local-library/results/`.

In the pass and in the runs of 2026-12-05 after it the folder of results lay inside the checkout,
against the rule of `CONTRIBUTING.md`. For the phase `install` that changed what was installed, as
its part says, and the phase was run again outside the checkout; so was the phase `crates`, whose
project lies in that folder, with times that agree with the runs inside it. `measure.py` now stops
when its folder of results lies inside the checkout.

### Requests in 0.1.17

The benchmark of `tests/acceptance.rs`, three runs against 0.1.16 and three against 0.1.17, in turn,
each with 0.03 to 0.04 processors of other processes.

| Measurement | Samples per run | 0.1.16 median | 0.1.16 p95 | 0.1.17 median | 0.1.17 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.596 to 6.736 | 7.836 to 10.871 | 6.647 to 7.210 | 8.263 to 10.576 |
| First request of a fresh process (includes the first preparation) | 20 | 34.930 to 37.199 | 48.677 to 53.470 | 35.930 to 36.800 | 49.664 to 57.332 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.168 to 0.184 | 0.230 to 0.243 | 0.144 to 0.185 | 0.171 to 0.260 |
| Request after an edit, 7-line program | 300 | 6.382 to 6.529 | 7.248 to 9.520 | 6.503 to 6.554 | 7.808 to 9.151 |
| Request after an edit, 59-line program | 300 | 7.995 to 8.093 | 9.306 to 11.208 | 8.069 to 8.233 | 8.752 to 11.625 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.359 to 10.563 | 11.218 to 16.102 | 10.289 to 10.349 | 11.035 to 13.611 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 36.172 to 36.893 | 44.627 to 45.658 | 36.411 to 36.576 | 41.340 to 43.993 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 25.137 to 25.620 | 27.136 to 33.628 | 25.338 to 25.633 | 26.739 to 27.289 |
| Request `fib(27)`, interpreted | 30 | 33.472 to 33.694 | 35.061 to 39.476 | 33.521 to 34.711 | 34.757 to 35.933 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.570 to 0.593 | 0.580 to 0.600 | 0.594 to 0.602 | 0.600 to 0.610 |
| Request stopped by the step limit | 10 | 514.370 to 520.456 | 522.161 to 529.299 | 514.971 to 517.280 | 525.097 to 530.594 |

- **Every line but two overlapped the range of 0.1.16 in the median.** The answer with a diagnostic
  lay just below it, 10.289 to 10.349 ms against 10.359 to 10.563 ms, and the native `fib(27)`, the
  same code of the test process in both, just above it, 0.594 to 0.602 ms against 0.570 to 0.593 ms.
- **A request after an edit lay at the upper end of the range:** 6.503 to 6.554 ms against 6.382 to
  6.529 ms for the 7-line program and 8.069 to 8.233 ms against 7.995 to 8.093 ms for the 59-line
  program. Every preparation now checks the page for what would run outside the interpreter; the
  phase `interface` below sets both programs side by side for it.

| Measurement | Samples per run | 0.1.16 median | 0.1.16 p95 | 0.1.17 median | 0.1.17 p95 | 0.1.17 highest |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Form that stores a case: lock, new file, `sync_all`, `rename`, `sync_all` of the folder | 300 | 67.062 to 67.137 | 77.629 to 78.374 | 67.027 to 67.123 | 69.020 to 78.322 | 79.093 to 112.814 |
| Form for a case that is stored already: lock and read | 300 | 0.400 to 0.429 | 0.540 to 0.747 | 0.418 to 0.432 | 0.728 to 0.769 | 1.033 to 1.343 |
| List read from the store | 300 | 0.374 to 0.408 | 0.411 to 0.461 | 0.381 to 0.417 | 0.412 to 0.470 | 0.473 to 0.733 |

The first request, sent a while after the address was printed, measured by the phase `pause`: 15
starts of the server with `examples/calculator.rs` per line.

| Pause before the first request | 0.1.16 median | 0.1.16 lowest and highest | 0.1.17 median | 0.1.17 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 35.3 | 33.7 to 955.6 | 35.3 | 34.1 to 42.7 |
| 0.2 seconds | 26.7 | 25.5 to 39.5 | 26.6 | 24.1 to 39.1 |
| 0.5 seconds | 26.8 | 25.6 to 29.2 | 27.0 | 25.6 to 40.3 |
| 1.0 seconds | 27.6 | 25.8 to 40.3 | 26.8 | 26.0 to 41.5 |

- **The first request takes as long as in 0.1.16,** within 0.8 ms in the median. One first request
  of 0.1.16 without a pause took 955.6 ms.

### Ordinary pages in 0.1.17

The test programs of the project and the acceptance example, each as a prepared page with `x=39` and
as the same function compiled natively into the test process, timed 2,000 times per run after 300 ms
of warming. The native times are in microseconds.

| Program | Lines | Steps per request, 0.1.16 | Steps per request, 0.1.17 | 0.1.16 median | 0.1.17 median | 0.1.17 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 447 | 447 | 0.177 to 0.191 | 0.165 to 0.168 | 0.204 to 0.226 | 0.03 to 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.218 to 0.232 | 0.215 to 0.261 | 0.289 to 0.336 | 0.32 to 0.35 |
| `examples/vorgaenge`, page and module | 101 | 9,957 | 9,957 | 0.326 to 0.366 | 0.314 to 0.332 | 0.370 to 0.556 | 0.49 to 0.50 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.389 to 0.431 | 0.367 to 0.414 | 0.407 to 0.452 | 1.31 to 1.36 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.381 to 0.385 | 0.370 to 0.408 | 0.468 to 0.623 | 1.61 to 1.72 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.472 to 0.477 | 0.451 to 0.456 | 0.500 to 0.555 | 1.79 to 1.92 |
| `system.rs` | 101 | 39,785 to 39,915 | 39,743 to 39,915 | 0.497 to 0.538 | 0.485 to 0.532 | 0.554 to 0.574 | 1.26 to 1.28 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.843 to 0.871 | 0.823 to 0.852 | 0.920 to 1.006 | 4.37 to 4.61 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.080 to 1.089 | 1.044 to 1.061 | 1.193 to 1.253 | 5.13 to 5.44 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.457 to 3.498 | 3.359 to 3.399 | 3.772 to 4.472 | 24.76 to 26.60 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 9.125 to 9.247 | 8.687 to 9.048 | 10.021 to 10.326 | 77.77 to 82.37 |

- **Six programs overlap the range of 0.1.16 and five answer below it:** `doubled.rs` with 0.165 to
  0.168 ms against 0.177 to 0.191 ms, and `numbers.rs`, `collections.rs`, `math.rs` and
  `integers.rs`, whose ranges end below where those of 0.1.16 begin. Every program takes the same
  number of steps; `system.rs` starts its `HashMap` from random bytes in both versions. Why these
  five lie lower was not looked into.

### The same call through four ways in 0.1.17

The phase `interface`, as in the section of 0.1.2: one server with `--api` and one with
`rusterpret mcp` on a folder of two pages, `examples/calculator.rs` with 8 lines and
`abstractions.rs` with 196 lines, asked through four ways by a client in Python. The phase measures
the new program only. In the pass it ran from 21:47 to 21:50, with 0.02 processors of other
processes.

An unchanged page:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.341 to 0.343 | 0.424 to 0.448 | 0.755 to 0.998 |
| HTTP API: run | `/small` | 8 | 2000 | 0.399 to 0.473 | 0.432 to 0.550 | 0.597 to 0.801 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.431 to 0.475 | 0.465 to 0.561 | 0.647 to 0.873 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.118 to 0.138 | 0.126 to 0.262 | 0.165 to 0.317 |
| Browser: GET | `/large` | 196 | 2000 | 0.592 to 0.672 | 0.689 to 0.727 | 1.201 to 1.396 |
| HTTP API: run | `/large` | 196 | 2000 | 0.649 to 0.650 | 0.749 to 0.762 | 1.141 to 1.223 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.678 to 0.682 | 0.763 to 0.782 | 1.327 to 1.480 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.330 to 0.337 | 0.360 to 0.571 | 0.642 to 0.738 |

The first request after a change, 200 changes per run, with the save and the request timed apart:

| Way | Page | Change until the answer, median | Of it the save, median | The save, highest | Of it the request, median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 7.095 to 7.268 | 0.084 to 0.099 | 2.447 to 25.195 | 6.996 to 7.156 |
| HTTP API | `/small` | 7.373 to 7.425 | 0.392 to 0.414 | 0.851 to 21.805 | 6.984 to 7.019 |
| MCP over HTTP | `/small` | 7.437 to 7.798 | 0.413 to 0.558 | 0.737 to 0.799 | 7.001 to 7.242 |
| MCP over standard input | `/small` | 6.859 to 6.979 | 0.117 to 0.119 | 4.758 to 21.742 | 6.726 to 6.853 |
| Browser | `/large` | 36.804 to 37.362 | 0.211 to 0.219 | 0.292 to 0.425 | 36.596 to 37.126 |
| HTTP API | `/large` | 37.460 to 37.661 | 0.789 to 0.799 | 1.063 to 1.083 | 36.699 to 36.866 |
| MCP over HTTP | `/large` | 37.327 to 37.763 | 0.822 to 0.834 | 1.082 to 1.136 | 36.553 to 36.930 |
| MCP over standard input | `/large` | 36.666 to 37.119 | 0.232 to 0.237 | 0.345 to 0.429 | 36.425 to 36.824 |

Both programs in turn, three runs each, from 22:46 to 22:51, with 0.02 processors of other
processes: an unchanged page, and the request after a save.

| Measurement | Way | Page | 0.1.16 median | 0.1.16 p95 | 0.1.17 median | 0.1.17 p95 |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| An unchanged page | Browser | `/small` | 0.339 to 0.424 | 0.436 to 0.506 | 0.358 to 0.453 | 0.410 to 0.513 |
| An unchanged page | HTTP API | `/small` | 0.458 to 0.500 | 0.491 to 0.580 | 0.436 to 0.463 | 0.503 to 0.538 |
| An unchanged page | MCP over HTTP | `/small` | 0.444 to 0.485 | 0.504 to 0.557 | 0.483 to 0.486 | 0.556 to 0.560 |
| An unchanged page | MCP over standard input | `/small` | 0.139 to 0.151 | 0.148 to 0.267 | 0.148 to 0.150 | 0.162 to 0.301 |
| An unchanged page | Browser | `/large` | 0.615 to 0.674 | 0.683 to 0.734 | 0.610 to 0.612 | 0.688 to 0.702 |
| An unchanged page | HTTP API | `/large` | 0.681 to 0.737 | 0.913 to 0.938 | 0.671 to 0.672 | 0.839 to 0.916 |
| An unchanged page | MCP over HTTP | `/large` | 0.706 to 0.707 | 0.808 to 0.822 | 0.699 to 0.705 | 0.800 to 0.957 |
| An unchanged page | MCP over standard input | `/large` | 0.343 to 0.351 | 0.580 to 0.617 | 0.334 to 0.342 | 0.571 to 0.824 |
| The request after a save | Browser | `/small` | 6.881 to 7.167 | 7.553 to 8.354 | 7.092 to 7.239 | 8.088 to 8.822 |
| The request after a save | HTTP API | `/small` | 7.059 to 7.166 | 7.467 to 8.002 | 7.223 to 7.275 | 7.986 to 8.076 |
| The request after a save | MCP over HTTP | `/small` | 6.979 to 7.231 | 7.481 to 8.155 | 7.269 to 7.335 | 8.148 to 8.257 |
| The request after a save | MCP over standard input | `/small` | 6.650 to 6.727 | 7.542 to 8.412 | 6.805 to 6.873 | 7.760 to 9.258 |
| The request after a save | Browser | `/large` | 36.241 to 37.075 | 42.765 to 43.872 | 36.799 to 37.036 | 43.666 to 45.181 |
| The request after a save | HTTP API | `/large` | 36.505 to 36.871 | 48.155 to 49.829 | 36.638 to 36.842 | 43.825 to 50.150 |
| The request after a save | MCP over HTTP | `/large` | 36.646 to 37.034 | 45.499 to 46.630 | 36.492 to 37.210 | 44.016 to 49.794 |
| The request after a save | MCP over standard input | `/large` | 36.186 to 36.489 | 40.093 to 42.307 | 36.237 to 36.682 | 42.401 to 45.053 |

- **After a change of the small page the request takes 0.1 to 0.2 ms more than in 0.1.16 on every
  way,** 6.805 to 7.335 ms against 6.650 to 7.231 ms, and on three of the four ways the ranges of
  the two programs do not overlap. It is the check of the page at every preparation.
- **The large page after a change overlaps the range of 0.1.16 on every way,** and so does an
  unchanged small page. An unchanged large page lay just below 0.1.16 on every way, by at most
  0.07 ms.
- **A save took 0.08 to 0.83 ms in the median in the pass, and single saves of the small page up to
  25.2 ms.** The save of about 20 ms in the median that the pass of 0.1.16 met did not come back.

### The playground in 0.1.17

The phase `playground`, as in the section of 0.1.13, three runs, each one playground for 15 sessions
without a border, with its previews at a second port. The page is `examples/playground/index.rs`,
124 lines. The runs met 0.02 to 0.03 processors of other processes.

| Measurement | Samples per run | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: |
| The start of a session: `POST /.rusterpret/playground/session` until its answer | 15 | 8.044 to 8.795 | 8.787 to 9.511 | 8.963 to 10.968 |
| The first preview of a session, which prepares its page | 15 | 72.181 to 74.275 | 75.027 to 87.610 | 82.145 to 89.599 |
| An unchanged preview | 2000 | 0.434 to 0.539 | 0.534 to 0.741 | 1.088 to 1.362 |
| A save through the interface until the preview shows it | 200 | 23.632 to 24.174 | 26.953 to 29.178 | 35.045 to 106.459 |
| A reset: the session ends and a new one starts | 15 | 11.059 to 11.641 | 12.158 to 12.257 | 12.328 to 12.989 |
| The first preview after a reset | 15 | 71.954 to 73.544 | 77.569 to 85.327 | 85.904 to 88.903 |
| The same page from `serve`: an unchanged `GET` | 2000 | 0.404 to 0.431 | 0.489 to 0.509 | 0.897 to 0.967 |
| The same page from `serve`: a save on the disk and the `GET` | 200 | 23.391 to 23.504 | 24.863 to 26.132 | 33.061 to 37.038 |

| Resident memory | Samples per run | Median |
| --- | ---: | ---: |
| The server of a session after its first preview | 15 | 32.4 MiB |
| The analysis process of a session after its first preview | 15 | 96.6 MiB |
| Both processes of a session after its first preview | 15 | 129.0 MiB |
| Both processes of a session after 200 saves | 1 | 143.6 to 158.5 MiB |
| The playground itself with 15 sessions | 1 | 29.1 to 29.3 MiB |

- **A session starts in 8.0 to 8.8 ms,** against 7.9 to 8.8 ms in the section of 0.1.16, and its
  first preview takes 72.2 to 74.3 ms, against 71.5 to 73.7 ms. A save until the preview shows it
  took 23.6 to 24.2 ms, against 24.2 to 25.2 ms, and the same page from `serve` 23.4 to 23.5 ms in
  the same runs.
- **A session holds 129.0 MiB in its two processes after its first preview,** 0.8 to 0.9 MiB more
  than in 0.1.16: the server 32.4 MiB against 32.1 MiB and the analysis process 96.6 MiB against
  96.1 to 96.2 MiB. After 200 saves a session held 143.6 and 144.1 MiB in two runs and 158.5 MiB in
  one, against 142.7 to 142.9 MiB in 0.1.16.

### A project with a library from crates.io in 0.1.17

The phase `crates`, as in the section of 0.1.15, three runs in the pass from 21:51 to 21:52, with
0.02 to 0.03 processors of other processes.

| Measurement | Samples per run | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: |
| The first start on the project, until the address is printed | 1 | 476.04 to 484.95 | | |
| Of it the preparation of the dependencies, as logged | 1 | 467 to 476 | | |
| The later starts on the same project | 4 | 276.97 to 289.56 | 284.39 to 291.94 | |
| Of them the preparation of the dependencies, as logged | 4 | 265 to 274 | 269 to 281 | |
| An unchanged request | 2000 | 0.39 to 0.51 | 0.48 to 0.59 | 36.82 to 37.71 |
| Save and `GET`, the first request after a change of the page | 200 | 7.52 to 7.72 | 8.29 to 9.29 | 11.07 to 36.07 |
| Save and `GET`, the first request after a change of `Cargo.toml` | 20 | 272.87 to 275.27 | 279.98 to 285.52 | 286.13 to 290.49 |

The medians of the same phase with three programs in turn, three runs each, on 2026-12-06 from
04:21 to 04:22, with the folder of results outside the checkout and 0.01 to 0.02 processors of
other processes: 0.1.16, 0.1.17, and a build of the code of 0.1.17 without the call
`cargo config get env`.

| Measurement, median | 0.1.16 | 0.1.17 | 0.1.17 without the call |
| --- | ---: | ---: | ---: |
| The first start on the project | 454.77 to 499.39 | 468.43 to 478.85 | 466.18 to 487.76 |
| The later starts on the same project | 267.21 to 272.82 | 273.82 to 285.10 | 263.32 to 271.56 |
| Of them the preparation of the dependencies, as logged | 256 to 259 | 265 to 271 | 255 to 259 |
| An unchanged request | 0.38 to 0.39 | 0.38 to 0.50 | 0.39 to 0.51 |
| Save and `GET` after a change of the page | 7.13 to 7.21 | 7.24 to 7.77 | 7.30 to 7.52 |
| Save and `GET` after a change of `Cargo.toml` | 263.63 to 264.40 | 273.18 to 276.23 | 262.06 to 265.42 |

- **A later start and a change of `Cargo.toml` take about 10 ms more than in 0.1.16,** 3 to 4
  percent: 273.82 to 285.10 ms against 267.21 to 272.82 ms, and 273.18 to 276.23 ms against 263.63
  to 264.40 ms. Since 0.1.17 a server without the interface asks cargo for the table `env` of its
  configuration at every preparation of the dependencies, one more process of cargo, so that a page
  that asks for a name of `[env]` is refused and does not get another value than `cargo run`. The
  build without that call reaches the times of 0.1.16, 263.32 to 271.56 ms and 262.06 to 265.42 ms.
- **A change of the page takes 7.24 to 7.77 ms,** against 7.13 to 7.21 ms for 0.1.16. The build
  without the call took 7.30 to 7.52 ms, so the call is not what a change of the page pays.
- **The first start on the project** took 468 to 479 ms against 455 to 499 ms.
- **Two pairs measured before it gave the same picture,** with the folder of results inside the
  checkout: 0.1.16 and 0.1.17 on 2026-12-05 at 23:10 with 265.00 to 271.10 ms and 274.68 to
  279.43 ms for a later start, and 0.1.17 and the build without the call on 2026-12-06 at 03:42
  with 275.34 to 283.36 ms and 267.07 to 273.95 ms (`side-by-side-22-50/` and
  `crates-without-env/` in the folder of the raw output).

### Your own libraries in 0.1.17

`research/2026-12-05-local-library/probe.py` on 2026-12-05 from 21:14 to 21:16, at a load of 0.7 to
1.2, release builds, 40 requests of each kind, one after the other, each change written just before
its request, one run per program. The code of 0.1.17 is set beside `e8ab26d`, because 0.1.16 serves
no project with a local library. Every answer was compared with the value `cargo run` prints.

| From the change to the answer | 0.1.17 median | 0.1.17 p95 | `e8ab26d` median | `e8ab26d` p95 |
| --- | ---: | ---: | ---: | ---: |
| `project/`, unchanged request | 0.5 | 0.7 | 0.4 | 0.6 |
| `project/`, a change of one function of the library | 16.3 | 18.3 | 16.4 | 20.2 |
| `project/`, a change of the page | 10.0 | 10.3 | 9.8 | 10.3 |
| `project/`, a change of `Cargo.toml`, with cargo | 202.0 | 210.6 | 202.2 | 208.0 |
| A library of 400 functions, the page calls 200: a change of one function | 100.6 | 112.5 | 100.1 | 111.1 |
| The same, a change of the page | 18.5 | 19.2 | 18.5 | 19.6 |
| A page with `pxfm` 0.1.30 (3,715 KiB of Rust), a change of the page | 9.0 | 12.7 | 8.9 | 9.9 |
| A page with `linux-raw-sys` 0.12.1 (16,495 KiB), a change of the page | 8.4 | 9.3 | 9.1 | 9.9 |

The first request after a start of the server, the median of 15 starts, in two rounds with the two
programs in turn, on 2026-12-06 at 04:10, at a load of 1.7 to 2.2:

| The first request after a start | 0.1.17 | `e8ab26d` |
| --- | ---: | ---: |
| A page with `pxfm` 0.1.30 | 315.8 and 317.3 | 276.9 and 277.4 |
| A page with `linux-raw-sys` 0.12.1 | 265.7 and 265.9 | 260.6 and 260.0 |

- **A change takes as long as before the checks.** Every median of the first table lies within 1 ms
  of `e8ab26d`; the p95 with `pxfm` lies 2.8 ms higher.
- **The first request after a start pays the check of a crate once:** 39 to 40 ms with `pxfm` and
  5 to 6 ms with `linux-raw-sys`. The check asks the MIR of every function of the crate, and the
  analysis process keeps its result under the crate hash.
- **Without that cache** a change of the page with `pxfm` took 39.6 ms and not 9.0 ms, and with
  `linux-raw-sys` 18.0 ms and not 8.9 ms (`results/check-without-cache.txt`), because every
  preparation checked every crate again.
- **What a change of a library costs depends on what the page uses of it.** Nothing of a local
  library is kept between preparations, so every preparation translates again what the page uses:
  with a library of 400 functions of which the page calls 200, 100.6 ms for a change of the library
  and 18.5 ms for a change of the page.

| Resident memory, a library of 400 functions | Server | Analysis process |
| --- | ---: | ---: |
| 0.1.17 after the first request | 33,780 KiB | 105,348 KiB |
| 0.1.17 after 100 changes of one function | 34,560 KiB | 133,768 KiB |
| 0.1.17 after 1,000 changes | 34,756 KiB | 135,212 KiB |
| `e8ab26d`, after the first request and after 100 changes | 33,688 and 34,468 KiB | 104,264 and 135,296 KiB |
| 0.1.17 in the same run, after the first request and after 100 changes | 33,872 and 34,652 KiB | 98,492 and 134,236 KiB |

- **The analysis process grows to 133,768 to 135,296 KiB in the first 100 changes and hardly after
  them,** in `e8ab26d` as in 0.1.17, so the checks and their cache do not change it. The cause was
  not looked into. The library functions the analysis process keeps stayed at 980, and no answer
  was wrong.

### A fresh installation on Linux in 0.1.17

The phase `install`, three runs, as described under 0.1.7, on 2026-12-06 from 04:12 to 04:16, from
the checkout at `e222cae`, whose code is the final one, at a load of 0.54 to 2.05; all three waits
of `measure.py` for a load below 0.9 reached it. Every answer was checked for its status, its
version, how it was prepared and its body. It is the third pass of this phase; the two before it
are named below the tables.

| Step | Run 1 | Run 2 | Run 3 |
| --- | ---: | ---: | ---: |
| rustup, downloaded and set up | 0.8 s | 0.6 s | 0.7 s |
| The toolchain, downloaded and installed | 21.0 s | 19.6 s | 19.4 s |
| Size of the toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 11.8 s | 11.8 s | 11.3 s |
| Size of the installed command | 2,151,264 bytes | 2,151,264 bytes | 2,151,304 bytes |
| First start with an empty cache folder, until the address is printed | 14.59 s | 14.51 s | 14.41 s |
| Of it the preparation of the standard library | 14.59 s | 14.50 s | 14.40 s |
| Size of the cache folder afterwards | 105,776,010 bytes | 105,776,401 bytes | 105,776,139 bytes |
| First request after the first start, `/calculator` | 114.06 ms | 113.44 ms | 110.54 ms |

| Measurement | Samples per run | `/calculator` median | `/calculator` p95 | `/vorgaenge` median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| First request after a start of the server | 15 | 30.41 to 31.09 | 31.88 to 41.76 | 48.38 to 50.31 | 52.08 to 54.32 |
| Unchanged request of the prepared page | 2000 | 0.287 to 0.300 | 0.364 to 0.377 | 0.429 to 0.516 | 0.475 to 0.573 |
| First request after a change, from the end of the save | 200 | 6.395 to 6.450 | 8.466 to 9.910 | 22.792 to 23.135 | 24.164 to 25.724 |
| The save itself | 200 | 0.152 to 0.155 | 171.392 to 351.857 | 0.079 to 0.186 | 0.228 to 0.250 |
| From before the save to the answer | 200 | 6.571 to 6.608 | 179.507 to 360.234 | 22.925 to 23.315 | 24.422 to 29.883 |

| Measurement | Samples per run | Median | p95 |
| --- | ---: | ---: | ---: |
| Start of the server with the prepared library, until the address is printed | 30 | 5 to 6 ms | 8 to 9 ms |
| Resident memory of the server after the run | 1 | 92.8 to 92.9 MiB | |
| Resident memory of its analysis processes after the run | 1 | 152.4 to 161.0 MiB | |

- **The one-time setup took 45.8 to 48.2 seconds,** against 46.0 to 48.4 seconds in 0.1.16: the
  toolchain 19.4 to 21.0 s against 20.6 to 22.6 s, the build 11.3 to 11.8 s against 10.3 to 10.4 s,
  and the first start 14.4 to 14.6 s against 14.3 to 14.6 s. The installed command has 2,151,264 to
  2,151,304 bytes, 201,456 to 201,656 bytes more than 0.1.16.
- **The first request after a change took 6.40 to 6.45 ms for `examples/calculator.rs`,** against
  6.2 to 6.8 ms, counted from the end of the save, and 22.8 to 23.1 ms for `examples/vorgaenge`
  against 22.5 to 23.1 ms. The save of the small file, the first page of each run, took 0.15 ms in
  the median and 171 to 352 ms in the p95; in the section of 0.1.16 its p95 took 47 to 470 ms.
- **The first pass, on 2026-12-05 from 21:52 to 22:11,** at a load of 0.12 to 1.39, met a slow
  download: rustup took 34.3 to 155.7 s and the toolchain 81.0 to 558.1 s. Its folder of results lay
  inside the checkout, and its toolchain had 1,551,792,329 bytes, 24,708,217 more, which is the size
  of the components rustfmt and clippy within 274 bytes; `rust-toolchain.toml` of the checkout names
  both for development. Which step installed them was not determined. With the folder outside the
  checkout, as in every section before, the toolchain has 1,527,084,112 bytes again. Its requests
  agree with the table: the first request after a change took 6.4 to 6.7 ms and 23.0 to 23.5 ms from
  the end of the save.
- **The second pass, on 2026-12-06 from 03:43 to 03:54,** ran its second and third run while
  another project of the machine built, at a load of up to 7.46, and does not carry: the first
  start of its third run took 20.34 s, and the save of the small file 18.5 ms in the median there.
  Its first run, at a load of 0.86 to 2.11, took 0.6 s, 21.1 s, 11.5 s and 14.26 s for the four
  steps of the setup.

### The first start and the size in 0.1.17

| Measurement | 0.1.16 | 0.1.17 |
| --- | ---: | ---: |
| First start with an empty cache folder until the address is printed, three starts each, in turn | 14.48 to 14.78 s | 14.39 to 14.75 s |
| Prepared standard library in the cache folder | 104,683,038 bytes | 104,683,038 bytes |
| Release binary | 1,945,224 bytes as installed | 2,141,872 bytes |
| `cargo build --release` from a clean target directory | 10.42 s in the section of 0.1.16 | 11.59 s, at a load of 0.9 |
| File of the translated library functions in the cache folder | 792,072 bytes | 792,072 bytes |
| Resident memory of the server before 2,000 further preparations | 34.3 to 34.4 MiB | 34.6 to 36.5 MiB |
| Resident memory of the server after them | 34.3 to 34.4 MiB | 34.6 to 36.5 MiB |

The first starts of the two versions overlap, and the prepared library is the same. The binary is
10.1 percent larger, 196,648 bytes more than 0.1.16 as installed, and the final code, which also
splits an option from its value, builds 2,146,264 bytes, 10.3 percent more; 0.1.17 adds the plan
and the compiling of local libraries, the environment cargo gives a package and the checks named
at the top of this section. Over the 2,000 preparations of the benchmark the server did not grow
in either version. It held 34.6 to 36.5 MiB, against 34.3 to 34.4 MiB for 0.1.16 in these runs and
34.2 to 36.2 MiB in the section of 0.1.16.

### Memory with 24 pages in 0.1.17

The phase `pages`, as in the section of 0.1.4, one run per version, at 21:47.

| After | 0.1.16, server | 0.1.17, server | 0.1.16, analysis process | 0.1.17, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 26.8 MiB | 27.1 MiB |
| 24 pages, first preparation of each | 75.9 MiB | 76.0 MiB | 127.4 MiB | 121.7 MiB |
| the first edit of every page | 82.1 MiB | 82.1 MiB | 129.5 MiB | 125.0 MiB |
| the second edit of every page | 82.3 MiB | 82.3 MiB | 133.7 MiB | 134.0 MiB |

- **The server takes as much memory as in 0.1.16.** The analysis process ends at 134.0 MiB against
  133.7 MiB after the second edit; after the 24 pages it lay 5.7 MiB below 0.1.16 in this run. One
  run per version does not separate the two.

## 0.1.16

Measured on 2026-12-05 on the Linux machine described under 0.0.3, with the same toolchain. What
changed on the way of a request: the analysis records the warnings and the diagnostics of the
compiler as data next to its text, and the answers of the interface carry them. The machine was
restarted on 2026-12-05 at 05:31, after the tables of 0.1.15 were measured. So 0.1.16 is compared
with 0.1.15 in turn where `measure.py` runs both programs, in the benchmark and the phases `starts`,
`pause` and `pages`, with the runs of 0.1.15 of the same day for `interface` and `playground`, and
with the section of 0.1.15 for `crates` and `install`.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, running since the restart of 2026-12-05 at 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 1,945,056 bytes |
| Compared with | `rusterpret` 0.1.15 as installed from crates.io, 1,881,296 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | one pass, from 16:42 to 17:34, at a load of 1.17 to 4.47 in the lines of its log; none of the 25 waits of `measure.py` for a load below 0.9 reached it. A run of Miri of another agent took about one processor during the benchmark: its kept runs met 1.02 to 1.08 processors of other processes, the later phases 0.10 to 0.14; the phase `crates` again alone from 19:20 to 19:21, at a load of 0.85 to 0.91, with `measure.py` of `2c629d6`, which changed only the phase `interface` |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Everything in this section was measured with `measure.py` of the repository on the commit `a97e2db`,
whose program is the published one. Every table gives the lowest and the highest value of three
runs, in milliseconds unless a column says otherwise, except the table of the one-time setup, with
one value per run, the table of the phase `pause`, with 15 starts per line, and the one with 24
pages, with one run per version. The prepared libraries were dropped from the page cache before
every run of the benchmark. The phases `written`, `older_written`, `reread`, `long` and `endurance`
were not run, as for 0.1.15. The raw output of the pass and of the runs after it is in
`research/2026-12-05-0.1.16/measurement/`.

### Requests in 0.1.16

The benchmark of `tests/acceptance.rs`, three runs against 0.1.15 and three against 0.1.16, in turn,
each with about one processor of other processes.

| Measurement | Samples per run | 0.1.15 median | 0.1.15 p95 | 0.1.16 median | 0.1.16 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.529 to 7.338 | 7.566 to 10.901 | 6.507 to 7.015 | 10.617 to 11.100 |
| First request of a fresh process (includes the first preparation) | 20 | 35.191 to 37.377 | 50.419 to 51.073 | 35.823 to 36.272 | 50.349 to 53.149 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.156 to 0.205 | 0.194 to 0.246 | 0.146 to 0.199 | 0.187 to 0.236 |
| Request after an edit, 7-line program | 300 | 6.349 to 6.622 | 7.412 to 8.525 | 6.462 to 6.525 | 8.189 to 9.051 |
| Request after an edit, 59-line program | 300 | 8.059 to 8.308 | 9.738 to 11.266 | 8.262 to 8.337 | 9.706 to 12.083 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.335 to 10.466 | 11.600 to 22.417 | 10.454 to 10.640 | 12.465 to 15.906 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 37.122 to 40.669 | 47.149 to 50.271 | 37.627 to 39.133 | 47.413 to 49.686 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 25.496 to 25.659 | 33.707 to 36.199 | 25.471 to 25.541 | 27.134 to 33.381 |
| Request `fib(27)`, interpreted | 30 | 33.721 to 34.148 | 34.965 to 35.206 | 33.926 to 34.404 | 35.578 to 41.065 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.601 to 0.615 | 0.611 to 0.630 | 0.607 to 0.633 | 0.615 to 0.643 |
| Request stopped by the step limit | 10 | 520.766 to 524.282 | 526.133 to 537.256 | 520.962 to 535.270 | 529.731 to 560.337 |

- **Every line overlapped the range of 0.1.15.** A request of a prepared 7-line page took 0.146 to
  0.199 ms in the median against 0.156 to 0.205 ms, and the first request after an edit of it 6.46 to
  6.53 ms against 6.35 to 6.62 ms.
- **The answer with a diagnostic lay at the upper end:** 10.454 to 10.640 ms against 10.335 to
  10.466 ms. It is the path on which the analysis now records the data of the diagnostic.

| Measurement | Samples per run | 0.1.15 median | 0.1.15 p95 | 0.1.16 median | 0.1.16 p95 | 0.1.16 highest |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Form that stores a case: lock, new file, `sync_all`, `rename`, `sync_all` of the folder | 300 | 67.063 to 67.082 | 78.150 to 89.571 | 67.054 to 67.057 | 68.307 to 78.387 | 91.014 to 133.961 |
| Form for a case that is stored already: lock and read | 300 | 0.394 to 0.421 | 0.481 to 0.675 | 0.416 to 0.427 | 0.506 to 0.709 | 0.905 to 1.124 |
| List read from the store | 300 | 0.373 to 0.386 | 0.395 to 0.671 | 0.365 to 0.391 | 0.384 to 0.679 | 0.473 to 0.728 |

The first request, sent a while after the address was printed, measured by the phase `pause`: 15
starts of the server with `examples/calculator.rs` per line.

| Pause before the first request | 0.1.15 median | 0.1.15 lowest and highest | 0.1.16 median | 0.1.16 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 41.3 | 33.5 to 1340.4 | 36.0 | 33.5 to 43.9 |
| 0.2 seconds | 27.0 | 24.9 to 41.8 | 26.5 | 25.5 to 42.3 |
| 0.5 seconds | 26.4 | 24.6 to 39.4 | 26.7 | 25.4 to 41.9 |
| 1.0 seconds | 26.5 | 25.5 to 43.6 | 26.3 | 25.1 to 41.9 |

- **The first request takes as long as in 0.1.15** within 0.5 ms in the median, apart from the line
  without a pause, where one first request of 0.1.15 took 1340.4 ms and its median lay at 41.3 ms.

### Ordinary pages in 0.1.16

The test programs of the project and the acceptance example, each as a prepared page with `x=39` and
as the same function compiled natively into the test process, timed 2,000 times per run after 300 ms
of warming. The native times are in microseconds.

| Program | Lines | Steps per request, 0.1.15 | Steps per request, 0.1.16 | 0.1.15 median | 0.1.16 median | 0.1.16 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 447 | 447 | 0.170 to 0.206 | 0.149 to 0.171 | 0.171 to 0.233 | 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.226 to 0.267 | 0.224 to 0.261 | 0.294 to 0.330 | 0.38 to 0.39 |
| `examples/vorgaenge`, page and module | 101 | 9,957 | 9,957 | 0.331 to 0.339 | 0.328 to 0.338 | 0.543 to 0.574 | 0.51 to 0.53 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.387 to 0.422 | 0.376 to 0.417 | 0.647 to 0.660 | 1.34 to 1.40 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.368 to 0.417 | 0.374 to 0.414 | 0.425 to 0.623 | 1.65 to 1.72 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.464 to 0.502 | 0.463 to 0.468 | 0.712 to 0.806 | 1.92 to 1.99 |
| `system.rs` | 101 | 39,775 to 39,959 | 39,775 to 39,915 | 0.505 to 0.528 | 0.496 to 0.505 | 0.669 to 0.871 | 1.33 to 1.36 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.821 to 0.867 | 0.857 to 0.868 | 0.951 to 0.952 | 4.64 to 4.79 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.042 to 1.096 | 1.050 to 1.098 | 1.153 to 1.248 | 5.29 to 5.60 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.422 to 3.481 | 3.317 to 3.437 | 3.945 to 4.247 | 26.51 to 27.24 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.945 to 9.015 | 8.887 to 9.213 | 10.125 to 10.424 | 88.89 to 90.29 |

- **Every program answers within the ranges of 0.1.15 or overlaps them,** with the same number of
  steps; `system.rs` starts its `HashMap` from random bytes in both versions.

### The same call through four ways in 0.1.16

The phase `interface`, as in the section of 0.1.2: one server with `--api` and one with
`rusterpret mcp` on a folder of two pages, `examples/calculator.rs` with 8 lines and
`abstractions.rs` with 196 lines, asked through four ways by a client in Python. The phase measures
the new program only. In the pass it ran from 17:15 to 17:20, with 0.10 to 0.12 processors of other
processes.

An unchanged page:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.295 to 0.374 | 0.351 to 0.401 | 0.794 to 0.915 |
| HTTP API: run | `/small` | 8 | 2000 | 0.384 to 0.389 | 0.397 to 0.414 | 0.715 to 0.816 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.408 to 0.410 | 0.423 to 0.450 | 0.738 to 0.853 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.114 to 0.123 | 0.198 to 0.239 | 0.276 to 0.323 |
| Browser: GET | `/large` | 196 | 2000 | 0.553 to 0.554 | 0.582 to 0.595 | 1.141 to 1.374 |
| HTTP API: run | `/large` | 196 | 2000 | 0.587 to 0.588 | 0.611 to 0.629 | 1.227 to 1.389 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.617 to 0.619 | 0.645 to 0.675 | 1.130 to 1.220 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.295 to 0.313 | 0.329 to 0.570 | 0.401 to 0.849 |

The first request after a change, in the pass, as measured:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: save and GET | `/small` | 8 | 200 | 23.330 to 25.822 | 37.450 to 47.108 | 59.595 to 85.128 |
| HTTP API: write and run | `/small` | 8 | 200 | 24.287 to 25.771 | 41.891 to 45.544 | 58.460 to 98.668 |
| MCP over HTTP: write and run | `/small` | 8 | 200 | 23.159 to 24.930 | 38.417 to 48.548 | 66.236 to 375.909 |
| MCP over standard input: write and run | `/small` | 8 | 200 | 20.314 to 23.596 | 33.916 to 36.992 | 51.522 to 56.091 |
| Browser: save and GET | `/large` | 196 | 200 | 37.076 to 37.229 | 43.454 to 49.564 | 51.542 to 258.187 |
| HTTP API: write and run | `/large` | 196 | 200 | 37.472 to 37.740 | 47.529 to 50.064 | 54.724 to 299.986 |
| MCP over HTTP: write and run | `/large` | 196 | 200 | 37.672 to 37.876 | 46.853 to 49.948 | 52.416 to 202.844 |
| MCP over standard input: write and run | `/large` | 196 | 200 | 36.439 to 36.632 | 42.009 to 43.638 | 46.528 to 269.204 |

- **After a change of the small page the pass took 20.3 to 25.8 ms,** where 0.1.15 took 6.13 to 6.78
  ms on the same day and 6.76 to 7.58 ms in its section. The large page took 36.4 to 37.9 ms, against
  34.0 to 34.7 ms and 36.6 to 37.7 ms. An unchanged page overlapped the ranges of 0.1.15.
- **The same program was not slower in any run after the pass.** Both programs side by side in the
  same loop of 100 changes, at 17:36: the small page 6.84 to 7.14 ms for 0.1.15 and 6.84 to 7.07 ms
  for 0.1.16, the large page 37.4 to 40.8 ms and 36.6 to 37.9 ms. The phase alone at 17:40, the
  phases `pages` and `interface` at 17:47, and `starts`, `pause`, `pages` and `interface` at 17:57,
  each with three runs: the small page 6.66 to 7.69 ms on every way, the large page 37.0 to 42.7 ms.
  These runs met 0.94 to 1.23 processors of other processes, more than the pass.
- **The phase `interface` timed the save and the request together.** The phase `install` of the same
  pass times them apart, with `examples/calculator.rs` as well: in its first run at 17:28 the save
  alone took 19.694 ms in the median and the request after it 6.801 ms; in its runs at 17:30 and
  17:32 the save took 0.159 and 0.152 ms. The phase `crates`, from 17:25 to 17:27, took 22.04 to
  24.79 ms for a save and a `GET` of a page of 6 lines, against 7.03 to 7.08 ms in 0.1.15. That
  the save made the difference in the phase `interface` itself is a conclusion from these phases, not
  a measurement of it. Why a save of a small file took about 20 ms in that window is not determined.

Since then the phase times the save and the request apart, keeps the logs of both servers and notes
the pressure on the disk from `/proc/pressure/io`. `measure.py` saves with `Path.write_text`, which
truncates, writes and closes without a sync, and `write` of the interface opens with `truncate` and
writes without `sync_all`. One run of the phase alone with that, from 18:21 to 18:31, with 1.02 to
1.03 processors of other processes, and 12 to 17 ms in which some process waited for the disk per
run:

| Way | Page | Change until the answer, median | Of it the save, median | The save, highest | Of it the request, median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 6.854 to 7.186 | 0.109 to 0.137 | 0.217 to 25.263 | 6.741 to 7.051 |
| HTTP API | `/small` | 6.907 to 7.578 | 0.379 to 0.536 | 0.706 to 18.218 | 6.529 to 7.044 |
| MCP over HTTP | `/small` | 6.929 to 7.614 | 0.393 to 0.537 | 0.749 to 29.651 | 6.520 to 7.072 |
| MCP over standard input | `/small` | 6.665 to 6.748 | 0.125 to 0.131 | 0.229 to 26.334 | 6.504 to 6.606 |
| Browser | `/large` | 37.205 to 40.264 | 0.162 to 0.217 | 0.300 to 1.264 | 36.965 to 40.033 |
| HTTP API | `/large` | 36.836 to 37.534 | 0.712 to 0.831 | 1.027 to 1.116 | 36.132 to 36.741 |
| MCP over HTTP | `/large` | 37.108 to 37.623 | 0.773 to 0.861 | 1.050 to 13.225 | 36.327 to 36.739 |
| MCP over standard input | `/large` | 40.112 to 40.811 | 0.239 to 0.247 | 0.389 to 0.718 | 39.836 to 40.588 |

- **In this run a save took about 0.1 to 0.9 ms in the median, and single saves of the small page up
  to 18 to 29 ms.**

### The playground in 0.1.16

The phase `playground`, as in the section of 0.1.13, three runs, each one playground for 15 sessions
without a border, with its previews at a second port. The page is `examples/playground/index.rs`,
124 lines. The runs met 0.13 to 0.14 processors of other processes.

| Measurement | Samples per run | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: |
| The start of a session: `POST /.rusterpret/playground/session` until its answer | 15 | 7.861 to 8.802 | 8.408 to 10.652 | 8.430 to 12.145 |
| The first preview of a session, which prepares its page | 15 | 71.541 to 73.710 | 82.742 to 87.227 | 87.631 to 89.821 |
| An unchanged preview | 2000 | 0.431 to 0.687 | 0.546 to 0.747 | 1.147 to 1.214 |
| A save through the interface until the preview shows it | 200 | 24.154 to 25.161 | 34.172 to 35.061 | 38.925 to 176.682 |
| A reset: the session ends and a new one starts | 15 | 10.842 to 11.110 | 11.503 to 14.960 | 11.555 to 15.686 |
| The first preview after a reset | 15 | 70.600 to 72.150 | 75.046 to 85.504 | 84.888 to 89.920 |
| The same page from `serve`: an unchanged `GET` | 2000 | 0.388 to 0.463 | 0.472 to 0.502 | 0.968 to 1.084 |
| The same page from `serve`: a save on the disk and the `GET` | 200 | 24.076 to 24.228 | 34.132 to 35.489 | 45.083 to 295.380 |

| Resident memory | Samples per run | Median |
| --- | ---: | ---: |
| The server of a session after its first preview | 15 | 32.1 MiB |
| The analysis process of a session after its first preview | 15 | 96.1 to 96.2 MiB |
| Both processes of a session after its first preview | 15 | 128.1 to 128.2 MiB |
| Both processes of a session after 200 saves | 1 | 142.7 to 142.9 MiB |
| The playground itself with 15 sessions | 1 | 28.9 to 29.0 MiB |

- **A session starts in 7.9 to 8.8 ms,** against 8.37 to 8.42 ms for 0.1.15 on the same day, and its
  first preview takes 71.5 to 73.7 ms, against 72.4 to 73.4 ms in its section. A save until the
  preview shows it took 24.2 to 25.2 ms, and the same page from `serve` 24.1 to 24.2 ms in the same
  runs.
- **A session holds 128.1 to 128.2 MiB in its two processes after its first preview,** as in 0.1.15
  with 128.1 to 128.3 MiB.

### A project with a library from crates.io in 0.1.16

The phase `crates`, as in the section of 0.1.15, three runs alone on 2026-12-05 from 19:20 to 19:21,
at a load of 0.85 to 0.91, with 0.03 to 0.04 processors of other processes. In the pass it ran from
17:25 to 17:27, in the window in which a save was slow, see the phase `interface` above; the points
below give those runs too.

| Measurement | Samples per run | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: |
| The first start on the project, until the address is printed | 1 | 465.90 to 493.00 | | |
| Of it the preparation of the dependencies, as logged | 1 | 458 to 485 | | |
| The later starts on the same project | 4 | 259.05 to 265.04 | 260.11 to 268.00 | |
| Of them the preparation of the dependencies, as logged | 4 | 248 to 252 | 250 to 253 | |
| An unchanged request | 2000 | 0.36 to 0.48 | 0.51 to 0.53 | 35.16 to 35.30 |
| Save and `GET`, the first request after a change of the page | 200 | 6.88 to 7.23 | 8.19 to 8.50 | 11.09 to 41.62 |
| Save and `GET`, the first request after a change of `Cargo.toml` | 20 | 260.19 to 263.49 | 265.82 to 268.54 | 270.21 to 275.04 |

- **The later starts and a change of `Cargo.toml` took as long as in 0.1.15:** 259 to 265 ms
  against 265 to 279 ms, and 260 to 263 ms against 262 to 265 ms; in the pass 267 to 275 ms and 258
  to 261 ms.
- **A change of the page took 6.88 to 7.23 ms,** against 7.03 to 7.08 ms in 0.1.15. In the pass it
  took 22.04 to 24.79 ms in the median and 34.86 to 43.69 ms in the p95.
- **The first start on the project took 466 to 493 ms,** against 405 to 467 ms in 0.1.15 and 506
  to 536 ms in the pass, with a new folder of the project in the cache folder in every run. Why was
  not looked into.

### A fresh installation on Linux in 0.1.16

The phase `install`, three runs, as described under 0.1.7, from the checkout at `a97e2db`, from
17:28 to 17:34. Every answer was checked for its status, its version, how it was prepared and its
body.

| Step | Run 1 | Run 2 | Run 3 |
| --- | ---: | ---: | ---: |
| rustup, downloaded and set up | 0.9 s | 0.7 s | 1.0 s |
| The toolchain, downloaded and installed | 22.6 s | 20.6 s | 21.3 s |
| Size of the toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 10.3 s | 10.4 s | 10.4 s |
| Size of the installed command | 1,949,696 bytes | 1,949,808 bytes | 1,949,648 bytes |
| First start with an empty cache folder, until the address is printed | 14.59 s | 14.31 s | 14.60 s |
| Of it the preparation of the standard library | 14.58 s | 14.30 s | 14.60 s |
| Size of the cache folder afterwards | 105,764,226 bytes | 105,764,337 bytes | 105,764,642 bytes |
| First request after the first start, `/calculator` | 112.15 ms | 115.70 ms | 109.60 ms |

| Measurement | Samples per run | `/calculator` median | `/calculator` p95 | `/vorgaenge` median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| First request after a start of the server | 15 | 30.46 to 31.09 | 33.10 to 39.76 | 48.85 to 49.32 | 52.15 to 54.39 |
| Unchanged request of the prepared page | 2000 | 0.281 | 0.365 to 0.381 | 0.381 to 0.499 | 0.490 to 0.632 |
| First request after a change, from the end of the save | 200 | 6.165 to 6.801 | 8.524 to 9.433 | 22.505 to 23.104 | 24.490 to 27.974 |
| The save itself | 200 | 0.152 to 19.694 | 46.946 to 469.553 | 0.146 to 0.242 | 0.237 to 10.826 |
| From before the save to the answer | 200 | 6.335 to 26.798 | 54.376 to 477.129 | 22.691 to 24.202 | 28.271 to 36.115 |

| Measurement | Samples per run | Median | p95 |
| --- | ---: | ---: | ---: |
| Start of the server with the prepared library, until the address is printed | 30 | 5 to 6 ms | 8 to 9 ms |
| Resident memory of the server after the run | 1 | 92.5 to 92.7 MiB | |
| Resident memory of its analysis processes after the run | 1 | 159.6 to 160.0 MiB | |

- **The one-time setup took 46.0 to 48.4 seconds,** against 42.9 to 44.3 seconds in 0.1.15: the
  toolchain 20.6 to 22.6 s against 18.2 to 19.9 s, the build 10.3 to 10.4 s against 9.3 to 9.7 s, and
  the first start 14.3 to 14.6 s against 14.3 to 14.6 s. The installed command has 1,949,648 to
  1,949,808 bytes, 80,792 to 81,056 bytes more than 0.1.15.
- **The first request after a change took 6.2 to 6.8 ms for `examples/calculator.rs`,** against 6.1
  to 6.3 ms, counted from the end of the save, and 22.5 to 23.1 ms for `examples/vorgaenge` against
  22.6 to 22.8 ms. The save itself took 19.7 ms in the median in the first run and 0.15 ms in the two
  others.

### The first start and the size in 0.1.16

| Measurement | 0.1.15 | 0.1.16 |
| --- | ---: | ---: |
| First start with an empty cache folder until the address is printed, three starts each, in turn | 14.94 to 15.37 s | 14.86 to 15.18 s |
| Prepared standard library in the cache folder | 104,683,038 bytes | 104,683,038 bytes |
| Release binary | 1,881,296 bytes as installed | 1,945,056 bytes |
| `cargo build --release` from a clean target directory | 9.50 s in the section of 0.1.15 | 10.42 s, at a load of 2.5 |
| File of the translated library functions in the cache folder | 792,072 bytes | 792,072 bytes |
| Resident memory of the server before 2,000 further preparations | 34.2 to 36.1 MiB | 34.2 to 36.2 MiB |
| Resident memory of the server after them | 34.2 to 36.1 MiB | 34.2 to 36.2 MiB |

The first starts of the two versions overlap, and the prepared library is the same. The binary is
3.4 percent larger, 63,760 bytes more than 0.1.15 as installed; 0.1.16 adds the emitter of the
diagnostics, its data and the checks of a hard link. Over the 2,000 preparations of the benchmark the
server did not grow in either version.

### Memory with 24 pages in 0.1.16

The phase `pages`, as in the section of 0.1.4, one run per version, at 17:14, and again in two
later runs at 17:47 and 18:11.

| After | 0.1.15, server | 0.1.16, server | 0.1.15, analysis process | 0.1.16, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 26.7 MiB | 27.0 MiB |
| 24 pages, first preparation of each | 75.9 MiB | 75.9 MiB | 118.0 MiB | 126.2 MiB |
| the first edit of every page | 82.0 MiB | 82.0 MiB | 120.7 MiB | 132.6 MiB |
| the second edit of every page | 82.3 MiB | 82.3 MiB | 121.7 MiB | 133.2 MiB |

- **The server takes as much memory as in 0.1.15.** The analysis process of 0.1.16 lay 8.2 to 11.9
  MiB above 0.1.15 in this run. In the two later runs it lay at 119.9 and 123.7 MiB after the 24
  pages, against 125.0 and 119.3 MiB for 0.1.15, and at 135.1 and 133.6 MiB after the second edit,
  against 133.4 and 134.9 MiB; in its own section 0.1.15 lay at 121.0 and 135.0 MiB. One run per
  version does not separate the two.

## 0.1.15

Measured on 2026-12-04 on the Linux machine described under 0.0.3, with the same toolchain and after
the same start of the machine as the measurements of 0.1.1 to 0.1.14. What changed on the way of a
request: a page of a folder with a `Cargo.toml` and a `Cargo.lock` can call the libraries of its
dependencies, which the server prepares with cargo before it prints its address and again after a
change of one of these files; the new phase `crates` measures that. For a folder without them the
benchmark and the phases `pause`, `pages`, `interface` and `playground` compare the new program with
0.1.14 and 0.1.13.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, running since the restart of 2026-11-28 at 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 1,864,200 bytes as measured; the published program, with the start check of `7d48808`, has 1,881,248 bytes |
| Compared with | `rusterpret` 0.1.14 as installed from crates.io, 1,733,984 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | one pass, from 21:49 to 22:30, at a load of 0.07 to 3.26 in the lines of its log; all 28 waits of `measure.py` for a load below 0.9 reached it, and the kept runs met 0.02 to 0.09 processors of other processes. The check of the port stopped the phase `crates` twice, at 22:14 and at 22:16, see the last part of this section |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Everything in this section was measured with `measure.py` of the repository on the commit `cf1472e`;
when the measurement began, the checkout stood at `1565303`, which differs from it only in
`README.md` and `CHANGELOG.md`. Its program is the published one apart from the start check of the
cache folder of `7d48808`, which came after the measurement and runs once when a server starts; the
phases `interface` and `playground` were run again with it, see the part on the start check below.
Every table gives the lowest and the highest value of three runs, in milliseconds unless a column
says otherwise, except the table of the one-time setup, with one value per run, the table of the
phase `pause`, with 15 starts per line, and the one with 24 pages, with one run per version. The
prepared libraries were dropped from the page cache before every run of the benchmark. The phases
`written`, `older_written`, `reread`, `long` and `endurance` were not run, as for 0.1.14. The phases
`crates` and `install` ran through a wrapper around `measure.py`, as the last part of this section
describes. The raw output, the wrapper and the reproduction of the port are in
`research/2026-12-04-first-crate/measurement/`.

### Requests in 0.1.15

The benchmark of `tests/acceptance.rs`, three runs against 0.1.14 and three against 0.1.15, in turn.
The kept runs met 0.09, 0.07 and 0.04 processors of other processes for 0.1.14 and 0.06, 0.04 and
0.04 for 0.1.15.

| Measurement | Samples per run | 0.1.14 median | 0.1.14 p95 | 0.1.15 median | 0.1.15 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.754 to 6.932 | 7.313 to 8.205 | 6.781 to 6.971 | 7.776 to 8.780 |
| First request of a fresh process (includes the first preparation) | 20 | 35.092 to 35.898 | 50.587 to 52.257 | 35.793 to 36.656 | 38.412 to 52.291 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.145 to 0.190 | 0.175 to 0.234 | 0.155 to 0.187 | 0.198 to 0.246 |
| Request after an edit, 7-line program | 300 | 6.500 to 6.637 | 7.726 to 9.202 | 6.439 to 6.592 | 7.994 to 9.168 |
| Request after an edit, 59-line program | 300 | 8.262 to 8.301 | 9.285 to 11.075 | 8.063 to 8.338 | 9.601 to 11.126 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.276 to 10.522 | 11.311 to 14.395 | 10.142 to 10.420 | 11.443 to 15.607 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 36.246 to 36.816 | 41.964 to 43.889 | 36.030 to 36.590 | 43.061 to 45.561 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 25.315 to 25.553 | 27.816 to 33.991 | 25.417 to 25.465 | 26.919 to 27.835 |
| Request `fib(27)`, interpreted | 30 | 33.239 to 33.537 | 34.643 to 41.899 | 33.423 to 38.567 | 34.617 to 42.918 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.601 to 0.620 | 0.622 to 0.631 | 0.589 to 0.599 | 0.597 to 0.618 |
| Request stopped by the step limit | 10 | 514.167 to 518.517 | 525.314 to 527.225 | 513.429 to 538.144 | 522.466 to 561.685 |

- **Every line overlapped the range of 0.1.14,** apart from `fib(27)` in native Rust, which runs in
  the test process and not in Rusterpret. A request of a prepared 7-line page took 0.155 to 0.187 ms
  in the median against 0.145 to 0.190 ms, and the first request after an edit of it 6.44 to 6.59 ms
  against 6.50 to 6.64 ms.
- **In the third run of 0.1.15 two lines lay higher:** `fib(27)` took 38.57 ms and the step limit
  538.1 ms in the median, where the two other runs took 33.42 to 34.22 ms and 513.4 to 520.5 ms, as
  0.1.14 did with 33.24 to 33.54 ms and 514.2 to 518.5 ms. The run met 0.04 processors of other
  processes, and why it lay higher was not looked into.
- **In every run one first request of a fresh process took 918.7 to 947.6 ms,** against 979.3 to
  983.7 ms in 0.1.14; which one was not looked into, as in the section of 0.1.14.

| Measurement | Samples per run | 0.1.14 median | 0.1.14 p95 | 0.1.15 median | 0.1.15 p95 | 0.1.15 highest |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Form that stores a case: lock, new file, `sync_all`, `rename`, `sync_all` of the folder | 300 | 66.987 to 67.079 | 67.967 to 89.588 | 66.999 to 67.051 | 68.003 to 89.627 | 102.063 to 122.453 |
| Form for a case that is stored already: lock and read | 300 | 0.402 to 0.419 | 0.568 to 0.801 | 0.419 to 0.433 | 0.746 to 0.777 | 1.055 to 1.313 |
| List read from the store | 300 | 0.364 to 0.387 | 0.431 to 0.638 | 0.370 to 0.384 | 0.402 to 0.578 | 0.697 to 0.711 |

- **Storing a case took 67.00 to 67.05 ms in the median,** against 66.99 to 67.08 ms. A case that is
  stored already took 0.419 to 0.433 ms against 0.402 to 0.419 ms, and the list 0.370 to 0.384 ms
  against 0.364 to 0.387 ms.

The first request, sent a while after the address was printed, measured by the phase `pause`: 15
starts of the server with `examples/calculator.rs` per line.

| Pause before the first request | 0.1.14 median | 0.1.14 lowest and highest | 0.1.15 median | 0.1.15 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 36.3 | 34.1 to 960.1 | 35.7 | 34.6 to 52.5 |
| 0.2 seconds | 27.3 | 25.8 to 39.1 | 27.3 | 26.3 to 37.1 |
| 0.5 seconds | 27.4 | 25.8 to 37.7 | 26.9 | 26.1 to 42.0 |
| 1.0 seconds | 27.3 | 26.3 to 42.8 | 27.5 | 26.0 to 29.3 |

- **The first request takes as long as in 0.1.14,** within 0.6 ms in the median on every line. One
  of the 15 first requests of 0.1.14 without a pause took 960.1 ms.

### Ordinary pages in 0.1.15

The test programs of the project and the acceptance example, each as a prepared page with `x=39` and
as the same function compiled natively into the test process, timed 2,000 times per run after 300 ms
of warming. The native times are in microseconds.

| Program | Lines | Steps per request, 0.1.14 | Steps per request, 0.1.15 | 0.1.14 median | 0.1.15 median | 0.1.15 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 447 | 447 | 0.148 to 0.185 | 0.146 to 0.184 | 0.169 to 0.237 | 0.03 to 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.219 to 0.259 | 0.219 to 0.252 | 0.268 to 0.329 | 0.32 to 0.35 |
| `examples/vorgaenge`, page and module | 101 | 9,957 | 9,957 | 0.328 to 0.370 | 0.311 to 0.340 | 0.353 to 0.557 | 0.51 to 0.53 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.380 to 0.419 | 0.381 to 0.427 | 0.443 to 0.494 | 1.26 to 1.34 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.370 to 0.376 | 0.370 to 0.417 | 0.469 to 0.626 | 1.54 to 1.62 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.460 to 0.498 | 0.456 to 0.496 | 0.499 to 0.545 | 1.77 to 1.87 |
| `system.rs` | 101 | 39,664 to 39,834 | 39,755 to 39,846 | 0.500 to 0.549 | 0.487 to 0.520 | 0.549 to 0.569 | 1.23 to 1.29 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.821 to 0.863 | 0.821 to 0.858 | 0.944 to 1.040 | 4.49 to 4.53 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.045 to 1.055 | 1.056 to 1.065 | 1.167 to 1.229 | 5.15 to 5.38 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.316 to 3.405 | 3.314 to 3.384 | 3.650 to 4.446 | 24.79 to 26.32 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.822 to 8.925 | 8.918 to 9.055 | 10.061 to 10.383 | 79.05 to 81.11 |

- **Ten of the eleven programs answer within the ranges of 0.1.14 or overlap them,** with the same
  number of steps; `system.rs` starts its `HashMap` from random bytes in both versions.
- **`collections.rs` lay higher in every run,** 1.056 to 1.065 ms against 1.045 to 1.055 ms, with
  the same steps. Why was not looked into.

### The same call through four ways in 0.1.15

The phase `interface`, as in the section of 0.1.2: one server with `--api` and one with
`rusterpret mcp` on a folder of two pages, `examples/calculator.rs` with 8 lines and
`abstractions.rs` with 196 lines, asked through four ways by a client in Python, with 0.02 to 0.04
processors of other processes. The phase measures the new program only; the numbers of 0.1.14 are
those of its section.

An unchanged page:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.291 to 0.354 | 0.367 to 0.370 | 0.836 to 0.912 |
| HTTP API: run | `/small` | 8 | 2000 | 0.321 to 0.383 | 0.397 to 0.405 | 0.558 to 0.688 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.406 to 0.453 | 0.423 to 0.511 | 0.582 to 0.700 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.099 to 0.113 | 0.105 to 0.206 | 0.261 to 0.613 |
| Browser: GET | `/large` | 196 | 2000 | 0.555 to 0.621 | 0.587 to 0.667 | 1.115 to 1.181 |
| HTTP API: run | `/large` | 196 | 2000 | 0.585 to 0.587 | 0.611 to 0.617 | 1.117 to 1.144 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.615 to 0.616 | 0.643 to 0.656 | 1.114 to 1.219 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.300 to 0.305 | 0.308 to 0.562 | 0.377 to 0.682 |

The first request after a change:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: save and GET | `/small` | 8 | 200 | 6.924 to 7.217 | 7.985 to 10.424 | 10.129 to 46.791 |
| HTTP API: write and run | `/small` | 8 | 200 | 7.250 to 7.498 | 7.817 to 10.360 | 9.165 to 44.615 |
| MCP over HTTP: write and run | `/small` | 8 | 200 | 7.388 to 7.584 | 8.119 to 8.490 | 10.655 to 26.348 |
| MCP over standard input: write and run | `/small` | 8 | 200 | 6.761 to 6.813 | 7.873 to 9.209 | 14.169 to 30.865 |
| Browser: save and GET | `/large` | 196 | 200 | 37.161 to 37.264 | 43.632 to 44.164 | 50.409 to 56.220 |
| HTTP API: write and run | `/large` | 196 | 200 | 37.350 to 37.529 | 47.669 to 50.923 | 52.140 to 53.581 |
| MCP over HTTP: write and run | `/large` | 196 | 200 | 37.455 to 37.648 | 47.613 to 48.356 | 52.676 to 53.935 |
| MCP over standard input: write and run | `/large` | 196 | 200 | 36.640 to 36.959 | 42.516 to 43.665 | 46.382 to 54.109 |

- **After a change every line overlapped the range of 0.1.14:** 6.76 to 7.58 ms for the small page,
  against 6.66 to 7.49 ms, and 36.64 to 37.65 ms for the large one, against 36.46 to 37.78 ms.
- **For an unchanged page two lines of the large page lay higher in every run:** the HTTP API took
  0.585 to 0.587 ms in the median against 0.580 to 0.582 ms, and MCP over HTTP 0.615 to 0.616 ms
  against 0.609 to 0.612 ms, 0.003 to 0.007 ms more. Why was not looked into. The other lines
  overlapped the ranges of 0.1.14.

### The playground in 0.1.15

The phase `playground`, as in the section of 0.1.13, three runs, each one playground for 15 sessions
without a border, with its previews at a second port. The page is `examples/playground/index.rs`,
124 lines. The runs met 0.03, 0.02 and 0.04 processors of other processes, at a load of 0.95 to 1.01
when they ended. The playground was not measured for 0.1.14; the numbers of 0.1.13 are those of its
section, which was measured on a busy machine.

| Measurement | Samples per run | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: |
| The start of a session: `POST /.rusterpret/playground/session` until its answer | 15 | 7.718 to 8.351 | 8.440 to 10.546 | 8.588 to 10.577 |
| The first preview of a session, which prepares its page | 15 | 72.355 to 73.354 | 74.635 to 86.284 | 79.814 to 86.892 |
| An unchanged preview | 2000 | 0.508 to 0.613 | 0.553 to 0.769 | 1.096 to 1.236 |
| A save through the interface until the preview shows it | 200 | 23.872 to 24.341 | 26.060 to 27.845 | 34.700 to 37.144 |
| A reset: the session ends and a new one starts | 15 | 10.751 to 10.764 | 11.549 to 11.910 | 11.578 to 12.382 |
| The first preview after a reset | 15 | 70.922 to 73.701 | 75.168 to 77.169 | 76.299 to 85.191 |
| The same page from `serve`: an unchanged `GET` | 2000 | 0.373 to 0.441 | 0.454 to 0.581 | 0.910 to 1.096 |
| The same page from `serve`: a save on the disk and the `GET` | 200 | 23.346 to 23.503 | 25.584 to 26.725 | 32.971 to 34.827 |

| Resident memory | Samples per run | Median |
| --- | ---: | ---: |
| The server of a session after its first preview | 15 | 31.9 to 32.0 MiB |
| The analysis process of a session after its first preview | 15 | 96.2 to 96.3 MiB |
| Both processes of a session after its first preview | 15 | 128.1 to 128.3 MiB |
| Both processes of a session after 200 saves | 1 | 142.6 to 142.8 MiB |
| The playground itself with 15 sessions | 1 | 28.8 MiB |

- **A session starts in about 8 ms, and its first preview takes 72 to 73 ms,** as in 0.1.13 with 7.8
  to 8.3 ms and 71 to 74 ms; a reset takes 10.8 ms and the first preview after it 71 to 74 ms.
- **An unchanged preview took 0.508 to 0.613 ms in the median,** 0.08 to 0.23 ms more than the same
  page from `serve` in the same run; in 0.1.13 it took 0.507 to 0.512 ms. **A save until the preview
  shows it took 23.9 to 24.3 ms,** 0.4 to 1.0 ms more than a save on the disk and a `GET` from
  `serve` in the same run.
- **A session holds 128.1 to 128.3 MiB in its two processes after its first preview,** against 127.8
  to 127.9 MiB in 0.1.13, and 142.6 to 142.8 MiB after 200 saves, against 142.4 to 142.5 MiB. The
  server of a session grew from 31.7 to 31.9 to 32.0 MiB.

### A project with a library from crates.io in 0.1.15

The phase `crates`, new in this version, three runs. Each copies the project of the acceptance,
`research/2026-12-04-first-crate/project/`, whose page of 6 lines calls `strsim` 0.11.1, into a
folder of its own, with a cargo home whose `config.toml` takes crates.io from the directory source
`tests/crates/`, so that nothing is downloaded. It starts the server five times on the project and
reads from its log how long the preparation of the dependencies took, then asks the page 2,000
times, saves the page 200 times, each save the other of the values `3` and `1`, and saves
`Cargo.toml` 20 times with a comment added, each save followed by one request. Every answer is
checked for its value, and every answer after a save for whether this request prepared it. The runs
met 0.02, 0.02 and 0.04 processors of other processes. A client in Python, a new connection for
every request.

| Measurement | Samples per run | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: |
| The first start on the project, until the address is printed | 1 | 405.27 to 466.72 | | |
| Of it the preparation of the dependencies, as logged | 1 | 398 to 459 | | |
| The later starts on the same project | 4 | 265.31 to 279.32 | 265.71 to 279.72 | |
| Of them the preparation of the dependencies, as logged | 4 | 257 to 261 | 258 to 272 | |
| An unchanged request | 2000 | 0.37 to 0.49 | 0.46 to 0.56 | 35.80 to 36.19 |
| Save and `GET`, the first request after a change of the page | 200 | 7.03 to 7.08 | 7.80 to 8.21 | 10.41 to 122.19 |
| Save and `GET`, the first request after a change of `Cargo.toml` | 20 | 262.29 to 265.05 | 268.01 to 270.03 | 268.49 to 281.17 |

- **A change of the page is as quick as on a folder without a `Cargo.toml`:** 7.03 to 7.08 ms from
  the save to the answer, where the small page of the phase `interface`, with 8 lines and no
  library, took 6.92 to 7.22 ms as a browser saves and asks. An unchanged request took 0.37 to 0.49
  ms.
- **A start on the project, and the first request after a change of `Cargo.toml`, take about a
  quarter of a second more,** for cargo: a later start took 265 to 279 ms until the address, 257 to
  261 ms of it the preparation of the dependencies, and a change of `Cargo.toml` 262 to 265 ms until
  the answer.
- **The first start of a run took 405.27, 466.72 and 461.73 ms,** 398, 459 and 454 ms of it the
  preparation. The cache folder keeps what cargo checked in one folder per project; in the second
  and the third run the folder of the project was new, while the folder of the first run had been
  prepared before, by the two attempts that the check of the port stopped and by the reproduction of
  the port. What the first start of the first run did beyond the later ones was not looked into.

### A fresh installation on Linux in 0.1.15

The phase `install`, three runs, as described under 0.1.7, from the checkout at `cf1472e`, from
22:25 to 22:30. A first start of the phase at 22:23 recorded the checkout as changed, because the
wrapper had left a folder of compiled Python, `__pycache__`, in it; it was stopped after its first
run, the folder was removed, and its numbers are not used. Every answer was checked for its status,
its version, how it was prepared and its body. The runs began at a load of 0.84 to 0.88.

| Step | Run 1 | Run 2 | Run 3 |
| --- | ---: | ---: | ---: |
| rustup, downloaded and set up | 0.8 s | 0.7 s | 0.7 s |
| The toolchain, downloaded and installed | 18.6 s | 18.2 s | 19.9 s |
| Size of the toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 9.5 s | 9.7 s | 9.3 s |
| Size of the installed command | 1,868,856 bytes | 1,868,776 bytes | 1,868,752 bytes |
| First start with an empty cache folder, until the address is printed | 14.57 s | 14.30 s | 14.44 s |
| Of it the preparation of the standard library | 14.56 s | 14.30 s | 14.43 s |
| Size of the cache folder afterwards | 105,764,329 bytes | 105,764,201 bytes | 105,764,605 bytes |
| First request after the first start, `/calculator` | 109.58 ms | 124.84 ms | 113.06 ms |

| Measurement | Samples per run | `/calculator` median | `/calculator` p95 | `/vorgaenge` median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| First request after a start of the server | 15 | 30.11 to 30.77 | 31.28 to 32.90 | 47.52 to 48.64 | 49.37 to 50.64 |
| Unchanged request of the prepared page | 2000 | 0.279 to 0.292 | 0.355 to 0.390 | 0.370 to 0.504 | 0.480 to 0.534 |
| First request after a change, from the end of the save | 200 | 6.111 to 6.317 | 8.627 to 9.428 | 22.556 to 22.759 | 24.346 to 27.285 |
| The save itself | 200 | 0.146 to 0.151 | 172.888 to 348.331 | 0.078 to 0.121 | 0.219 to 0.230 |
| From before the save to the answer | 200 | 6.271 to 6.490 | 182.588 to 355.903 | 22.743 to 22.866 | 24.620 to 27.369 |

| Measurement | Samples per run | Median | p95 |
| --- | ---: | ---: | ---: |
| Start of the server with the prepared library, until the address is printed | 30 | 5 to 6 ms | 6 to 8 ms |
| Resident memory of the server after the run | 1 | 92.5 to 92.6 MiB | |
| Resident memory of its analysis processes after the run | 1 | 156.3 to 160.4 MiB | |

What the numbers say, against the section of 0.1.14:

- **The one-time setup took 42.9 to 44.3 seconds,** against 43.9 to 44.7 seconds in 0.1.14: the
  toolchain 18.2 to 19.9 s against 20.3 to 21.0 s, the build 9.3 to 9.7 s against 8.8 to 8.9 s, and
  the first start 14.3 to 14.6 s against 13.9 to 14.4 s. The installed command has 1,868,752 to
  1,868,856 bytes, 130,176 to 130,480 bytes more than 0.1.14.
- **The first request after a start of the server took 30.1 to 30.8 ms for
  `examples/calculator.rs`,** against 29.7 to 30.1 ms, and 47.5 to 48.6 ms for `examples/vorgaenge`
  against 48.5 to 48.6 ms. The first request after a change took 6.1 to 6.3 ms against 6.1 to 6.3
  ms, counted from the end of the save, and an unchanged request 0.279 to 0.292 ms against 0.278 to
  0.377 ms.
- **The save itself took 0.15 ms in the median and 173 to 348 ms at p95** for the small page; the
  disk is a hard disk.

### The first start and the size in 0.1.15

| Measurement | 0.1.14 | 0.1.15 |
| --- | ---: | ---: |
| First start with an empty cache folder until the address is printed, three starts each, in turn | 14.03 to 14.71 s | 14.64 to 14.83 s |
| Prepared standard library in the cache folder | 104,683,038 bytes | 104,683,038 bytes |
| Release binary | 1,733,984 bytes as installed | 1,864,200 bytes |
| `cargo build --release` from a clean target directory | 8.80 s in the section of 0.1.14 | 9.50 s, at a load of 0.87 |
| File of the translated library functions in the cache folder | 792,072 bytes | 792,072 bytes |
| Resident memory of the server before 2,000 further preparations | 35.9 MiB | 34.1 to 36.1 MiB |
| Resident memory of the server after them | 35.9 MiB | 34.1 to 36.1 MiB |

The first starts of the two versions overlap. The prepared library is the same. The binary is 7.5
percent larger, 130,216 bytes more than 0.1.14 as installed; 0.1.15 adds the preparation of the
dependencies with cargo and its checks. Over the 2,000 preparations of the benchmark the server did
not grow in either version.

### Memory with 24 pages in 0.1.15

The phase `pages`, as in the section of 0.1.4, one run per version, at 22:10, at a load of 0.6 to
0.7.

| After | 0.1.14, server | 0.1.15, server | 0.1.14, analysis process | 0.1.15, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 26.3 MiB | 26.3 MiB |
| 24 pages, first preparation of each | 76.0 MiB | 75.9 MiB | 126.2 MiB | 121.0 MiB |
| the first edit of every page | 82.0 MiB | 82.0 MiB | 132.3 MiB | 133.9 MiB |
| the second edit of every page | 82.3 MiB | 82.3 MiB | 133.7 MiB | 135.0 MiB |

- **The server takes as much memory as in 0.1.14.** The analysis process lay 5.2 MiB below 0.1.14
  after the first preparation of the 24 pages and 1.6 and 1.3 MiB above it after the two edits, with
  one run each; in 0.1.14 the same lines had lain between 2.7 MiB below and 8.5 MiB above 0.1.13.

### The start check, measured again in 0.1.15

The start check of the cache folder changed after the measurement, up to `7d48808`: every start now
resolves the path of the cache folder once, and a start with the interface on walks it part by part.
The phases `interface` and `playground` start servers and sessions with the interface on and were
run again on `7d48808` on 2026-12-05, from 13:27 to 13:31, three runs each, with 0.02 to 0.04
processors of other processes. The machine had been restarted at 05:31 that day, so these runs do
not share the start of the machine with the tables above and do not replace them. The raw output is
in `research/2026-12-04-first-crate/measurement/start-check/`.

- **No request was slower.** Every line of the phase `interface` overlapped its table or lay below
  it: the first request after a change took 6.13 to 6.78 ms for the small page and 34.00 to 34.74 ms
  for the large one, against 6.76 to 7.58 ms and 36.64 to 37.65 ms. The same page from `serve`,
  without the interface, was faster as well, 21.15 to 21.40 ms for a save and a `GET` against 23.35
  to 23.50 ms, so the difference comes with the restart of the machine and not with the code.
- **The start of a session took 8.37 to 8.42 ms in the median,** against 7.72 to 8.35 ms, and a
  reset 10.87 to 10.90 ms against 10.75 to 10.76 ms. A session starts a server with the interface
  on, which makes the check. Whether the check or the restart of the machine accounts for the
  difference was not measured apart.

### The check of the port in 0.1.15

Before every server it starts, `measure.py` checks that its port is free. The phase `crates` starts
the server five times in a row and kills each start right after it printed its address. At 22:14 and
at 22:16 the check found the port taken about a second after the start of the phase, and the
measurement stopped. The reproduction in
`research/2026-12-04-first-crate/measurement/port-release.py` starts the server 50 times in the same
way: in 5 starts the listening socket was still bound after the kill and the wait for the process,
held by no process, and free again in less than a millisecond (`port-release.txt`); a first
reproduction that was not kept found 3 in 25. Many connections in the state `TIME-WAIT` do not cause
it: after 3,000 requests the port was free.

The phases `crates` and `install` then ran through
`research/2026-12-04-first-crate/measurement/measure-retry.py`, which wraps the check of the port of
`measure.py` so that it waits up to 2 seconds for the port; it waited twice, 10 ms each time, both
in the phase `crates`. `measure.py` got the same change after the measurement, in `e1536ad`, and the
phase `crates` then ran three times in a row without the wrapper. This concerns the measurement
only: no test starts a server twice on a fixed port, and a person does not start one again within a
millisecond.

## 0.1.14

Measured on 2026-12-04 on the Linux machine described under 0.0.3, with the same toolchain and
after the same start of the machine as the measurements of 0.1.1 to 0.1.13. What changed on the way
of a request: a server with the interface for programs on compares the header `Host` of a request
from the network with its own names before it answers; without the interface it checks only that
the interface is off. The interpreter, the preparation and the playground did not change.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, running since the restart of 2026-11-28 at 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 1,733,920 bytes |
| Compared with | `rusterpret` 0.1.13 as installed from crates.io, 1,727,488 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | one pass, from 18:27 to 18:55, at a load of 0.40 to 2.30; all 19 waits of `measure.py` for a load below 0.9 reached it, and the kept runs met 0.02 to 0.06 processors of other processes |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Everything in this section was measured with `measure.py` of the repository on the commit
`9311720`, whose program is the published one apart from the version number, which `Cargo.toml`
still gave as 0.1.13; the published version also changes one test. Every table gives the lowest and the highest value of three
runs, in milliseconds unless a column says otherwise, except the table of the one-time setup, with
one value per run, the table of the phase `pause`, with 15 starts per line, and the one with 24
pages, with one run per version. The prepared libraries were dropped from the page cache before
every run of the benchmark. The phases `written`, `long` and `endurance` were not run, because the
interpreter and the preparation did not change, and `playground` was not run, because the sessions
of a playground listen on no port and the playground answers its own requests. The raw output is in
`research/2026-12-04-clients/measure/`.

### Requests in 0.1.14

The benchmark of `tests/acceptance.rs`, three runs against 0.1.13 and three against 0.1.14, in turn.
The kept runs met 0.06, 0.04 and 0.04 processors of other processes for 0.1.13 and 0.04, 0.03 and
0.04 for 0.1.14.

| Measurement | Samples per run | 0.1.13 median | 0.1.13 p95 | 0.1.14 median | 0.1.14 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.867 to 6.883 | 9.165 to 10.820 | 6.788 to 7.148 | 7.564 to 10.814 |
| First request of a fresh process (includes the first preparation) | 20 | 35.705 to 36.788 | 49.160 to 53.057 | 35.577 to 37.553 | 46.033 to 58.433 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.145 to 0.185 | 0.177 to 0.222 | 0.156 to 0.186 | 0.209 to 0.239 |
| Request after an edit, 7-line program | 300 | 6.447 to 6.618 | 7.535 to 8.958 | 6.502 to 6.712 | 7.404 to 8.914 |
| Request after an edit, 59-line program | 300 | 7.998 to 8.352 | 8.895 to 12.225 | 8.189 to 8.329 | 9.321 to 9.567 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.286 to 10.407 | 11.099 to 15.307 | 10.330 to 10.393 | 11.079 to 16.363 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 36.403 to 36.738 | 43.328 to 46.736 | 36.591 to 36.785 | 43.066 to 43.514 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 25.248 to 25.423 | 27.169 to 27.758 | 25.323 to 25.428 | 26.698 to 27.121 |
| Request `fib(27)`, interpreted | 30 | 33.606 to 33.696 | 34.949 to 36.848 | 33.414 to 33.585 | 34.417 to 34.909 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.550 to 0.597 | 0.558 to 0.606 | 0.565 to 0.586 | 0.577 to 0.592 |
| Request stopped by the step limit | 10 | 515.185 to 521.239 | 521.624 to 569.365 | 512.346 to 516.297 | 521.449 to 528.140 |

- **Every line overlapped the range of 0.1.13 but one:** `fib(27)` took 33.41 to 33.59 ms in the
  median against 33.61 to 33.70 ms, with the interpreter unchanged; why it lay lower was not looked
  into. A request of a prepared 7-line page took 0.156 to 0.186 ms against 0.145 to 0.185 ms, and
  the first request after an edit of it 6.50 to 6.71 ms against 6.45 to 6.62 ms. In every run of
  both versions one first request of a fresh process took 869 to 942 ms; which one was not looked
  into.

| Measurement | Samples per run | 0.1.13 median | 0.1.13 p95 | 0.1.14 median | 0.1.14 p95 | 0.1.14 highest |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Form that stores a case: lock, new file, `sync_all`, `rename`, `sync_all` of the folder | 300 | 66.974 to 67.050 | 67.932 to 68.242 | 66.968 to 66.983 | 67.901 to 68.242 | 89.475 to 145.155 |
| Form for a case that is stored already: lock and read | 300 | 0.426 to 0.429 | 0.568 to 0.769 | 0.404 to 0.419 | 0.729 to 0.752 | 1.043 to 1.308 |
| List read from the store | 300 | 0.367 to 0.378 | 0.397 to 0.444 | 0.363 to 0.385 | 0.390 to 0.653 | 0.679 to 0.702 |

- **Storing a case took 66.97 to 66.98 ms in the median,** against 66.97 to 67.05 ms. A case that is
  stored already took 0.404 to 0.419 ms against 0.426 to 0.429 ms, and the list 0.363 to 0.385 ms
  against 0.367 to 0.378 ms.

The first request, sent a while after the address was printed, measured by the phase `pause`: 15
starts of the server with `examples/calculator.rs` per line.

| Pause before the first request | 0.1.13 median | 0.1.13 lowest and highest | 0.1.14 median | 0.1.14 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 36.9 | 34.1 to 48.2 | 37.4 | 34.4 to 50.9 |
| 0.2 seconds | 27.3 | 25.6 to 43.8 | 27.0 | 25.9 to 40.5 |
| 0.5 seconds | 27.3 | 26.2 to 27.8 | 27.2 | 25.9 to 38.1 |
| 1.0 seconds | 26.9 | 26.1 to 36.4 | 27.4 | 26.1 to 28.8 |

- **The first request takes as long as in 0.1.13,** within 0.5 ms in the median on every line.

### Ordinary pages in 0.1.14

The test programs of the project and the acceptance example, each as a prepared page with `x=39`
and as the same function compiled natively into the test process, timed 2,000 times per run after
300 ms of warming. The native times are in microseconds.

| Program | Lines | Steps per request, 0.1.13 | Steps per request, 0.1.14 | 0.1.13 median | 0.1.14 median | 0.1.14 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 447 | 447 | 0.144 to 0.191 | 0.153 to 0.171 | 0.189 to 0.219 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.253 to 0.262 | 0.220 to 0.230 | 0.248 to 0.315 | 0.36 to 0.39 |
| `examples/vorgaenge`, page and module | 101 | 9,957 | 9,957 | 0.330 to 0.364 | 0.321 to 0.384 | 0.414 to 0.472 | 0.51 to 0.55 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.378 to 0.431 | 0.378 to 0.422 | 0.479 to 0.626 | 1.29 to 1.37 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.371 to 0.422 | 0.377 to 0.402 | 0.459 to 0.622 | 1.60 to 1.70 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.458 to 0.466 | 0.460 to 0.495 | 0.492 to 0.534 | 1.79 to 1.93 |
| `system.rs` | 101 | 39,775 to 39,852 | 39,775 to 39,785 | 0.485 to 0.529 | 0.507 to 0.524 | 0.540 to 0.582 | 1.20 to 1.29 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.858 to 0.879 | 0.829 to 0.845 | 0.985 to 1.012 | 4.48 to 4.77 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.047 to 1.076 | 1.041 to 1.049 | 1.111 to 1.197 | 5.13 to 5.47 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.378 to 3.451 | 3.369 to 3.395 | 3.995 to 4.490 | 26.80 to 27.17 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 9.025 to 9.068 | 8.922 to 9.069 | 9.937 to 10.400 | 85.10 to 91.10 |

- **Nine of the eleven programs answer within the ranges of 0.1.13 or overlap them,** with the same
  number of steps; `system.rs` starts its `HashMap` from random bytes in both versions.
- **`waiting.rs` and `details.rs` lay lower in every run,** 0.220 to 0.230 ms against 0.253 to 0.262
  ms and 0.829 to 0.845 ms against 0.858 to 0.879 ms, with the same steps. The interpreter did not
  change, and why they lay lower was not looked into.

### The same call through four ways in 0.1.14

The phase `interface`, as in the section of 0.1.2: one server with `--api` and one with
`rusterpret mcp` on a folder of two pages, `examples/calculator.rs` with 8 lines and
`abstractions.rs` with 196 lines, asked through four ways by a client in Python, with 0.02 to 0.04
processors of other processes. The phase measures the new program only; the numbers of 0.1.13 are
those of its section. Both servers have the interface on, so every request of a browser and of the
HTTP API passes the comparison of its header `Host`.

An unchanged page:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.293 to 0.393 | 0.324 to 0.427 | 0.617 to 0.856 |
| HTTP API: run | `/small` | 8 | 2000 | 0.318 to 0.379 | 0.394 to 0.397 | 0.631 to 0.867 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.402 to 0.459 | 0.419 to 0.494 | 0.549 to 0.714 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.091 to 0.107 | 0.097 to 0.113 | 0.148 to 0.178 |
| Browser: GET | `/large` | 196 | 2000 | 0.548 to 0.617 | 0.578 to 0.648 | 1.037 to 1.253 |
| HTTP API: run | `/large` | 196 | 2000 | 0.580 to 0.582 | 0.606 to 0.618 | 1.141 to 1.210 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.609 to 0.612 | 0.640 to 0.653 | 1.037 to 1.270 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.298 to 0.307 | 0.317 to 0.566 | 0.390 to 0.671 |

The first request after a change:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: save and GET | `/small` | 8 | 200 | 6.656 to 7.106 | 7.343 to 8.398 | 10.631 to 59.537 |
| HTTP API: write and run | `/small` | 8 | 200 | 6.858 to 7.442 | 7.393 to 7.969 | 8.831 to 30.426 |
| MCP over HTTP: write and run | `/small` | 8 | 200 | 6.836 to 7.492 | 7.638 to 8.293 | 9.793 to 69.949 |
| MCP over standard input: write and run | `/small` | 8 | 200 | 6.754 to 6.786 | 7.748 to 8.392 | 12.054 to 45.564 |
| Browser: save and GET | `/large` | 196 | 200 | 36.405 to 37.408 | 43.195 to 45.344 | 52.074 to 58.543 |
| HTTP API: write and run | `/large` | 196 | 200 | 37.331 to 37.528 | 47.112 to 51.229 | 53.127 to 55.620 |
| MCP over HTTP: write and run | `/large` | 196 | 200 | 37.589 to 37.780 | 47.378 to 51.004 | 52.468 to 55.564 |
| MCP over standard input: write and run | `/large` | 196 | 200 | 36.460 to 36.686 | 42.825 to 43.798 | 50.379 to 52.657 |

- **After a change every line overlapped the range of 0.1.13 or lay below it:** 6.66 to 7.49 ms for
  the small page, against 6.82 to 7.59 ms, and 36.46 to 37.78 ms for the large one, against 36.59
  to 38.24 ms.
- **For an unchanged page the first run lay higher in three lines:** a `GET` took 0.393 ms for the
  small page and 0.617 ms for the large one in the median, where the two other runs took 0.293 to
  0.350 ms and 0.548 to 0.550 ms, as 0.1.13 did with 0.282 to 0.349 ms and 0.489 to 0.551 ms, and
  MCP over HTTP took 0.459 ms against 0.402 to 0.403 ms; the HTTP API took 0.318 ms in the same run,
  lower than in 0.1.13. The other lines lay within 0.012 ms of the ranges of 0.1.13. Whether the
  comparison of the header `Host` costs anything was not measured apart.

### A fresh installation on Linux in 0.1.14

The phase `install`, three runs, as described under 0.1.7, from the checkout at `9311720`, whose
program is the published one apart from the version number, which `Cargo.toml` still gave as
0.1.13; that is why the raw output names 0.1.13. Every answer was checked for its status, its version, how it was prepared and its
body. The runs began at a load of 0.83 to 0.84.

| Step | Run 1 | Run 2 | Run 3 |
| --- | ---: | ---: | ---: |
| rustup, downloaded and set up | 0.7 s | 0.7 s | 0.8 s |
| The toolchain, downloaded and installed | 21.0 s | 20.4 s | 20.3 s |
| Size of the toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 8.9 s | 8.8 s | 8.9 s |
| Size of the installed command | 1,738,576 bytes | 1,738,376 bytes | 1,738,536 bytes |
| First start with an empty cache folder, until the address is printed | 14.11 s | 14.36 s | 13.90 s |
| Of it the preparation of the standard library | 14.10 s | 14.35 s | 13.90 s |
| Size of the cache folder afterwards | 105,764,320 bytes | 105,764,447 bytes | 105,764,724 bytes |
| First request after the first start, `/calculator` | 115.80 ms | 110.47 ms | 112.79 ms |

| Measurement | Samples per run | `/calculator` median | `/calculator` p95 | `/vorgaenge` median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| First request after a start of the server | 15 | 29.69 to 30.09 | 30.86 to 39.72 | 48.54 to 48.58 | 50.60 to 53.27 |
| Unchanged request of the prepared page | 2000 | 0.278 to 0.377 | 0.350 to 0.407 | 0.503 to 0.505 | 0.533 to 0.541 |
| First request after a change, from the end of the save | 200 | 6.105 to 6.274 | 8.692 to 9.011 | 22.713 to 22.888 | 24.181 to 29.193 |
| The save itself | 200 | 0.090 to 0.155 | 181.182 to 258.586 | 0.078 to 0.145 | 0.154 to 0.197 |
| From before the save to the answer | 200 | 6.246 to 6.435 | 188.848 to 266.902 | 22.832 to 23.040 | 24.280 to 29.415 |

| Measurement | Samples per run | Median | p95 |
| --- | ---: | ---: | ---: |
| Start of the server with the prepared library, until the address is printed | 30 | 5 ms | 9 ms |
| Resident memory of the server after the run | 1 | 92.5 MiB | |
| Resident memory of its analysis processes after the run | 1 | 153.3 to 159.6 MiB | |

What the numbers say, against the section of 0.1.13, which was measured on a busy machine:

- **The one-time setup took 43.9 to 44.7 seconds,** against 52.2 to 62.2 seconds in 0.1.13: the
  toolchain 20.3 to 21.0 s against 25.0 to 30.1 s, the build 8.8 to 8.9 s against 9.7 to 11.5 s, and
  the first start 13.9 to 14.4 s against 16.6 to 16.9 s, at a lower load. The installed command has
  1,738,376 to 1,738,576 bytes, 6,208 to 6,448 bytes more than 0.1.13.
- **The first request after a start of the server and the first request after a change take as long
  as in 0.1.13 or less:** 29.7 to 30.1 ms against 30.1 to 30.4 ms, and 6.1 to 6.3 ms against 6.3 to
  8.0 ms for `examples/calculator.rs`, counted from the end of the save. An unchanged request took
  0.278 and 0.286 ms in two runs, as before, and 0.377 ms in the second.
- **The save itself took 0.09 to 0.16 ms in the median and 181 to 259 ms at p95** for the small page;
  the disk is a hard disk.

### The first start and the size in 0.1.14

| Measurement | 0.1.13 | 0.1.14 |
| --- | ---: | ---: |
| First start with an empty cache folder until the address is printed, three starts each, in turn | 14.61 to 14.77 s | 14.32 to 14.89 s |
| Prepared standard library in the cache folder | 104,683,038 bytes | 104,683,038 bytes |
| Release binary | 1,727,488 bytes as installed | 1,733,920 bytes |
| `cargo build --release` from a clean target directory | 8.62 s in the section of 0.1.13 | 8.80 s, at a load of 0.86 |
| File of the translated library functions in the cache folder | 792,072 bytes | 792,072 bytes |
| Resident memory of the server before 2,000 further preparations | 34.0 to 35.9 MiB | 34.0 to 35.9 MiB |
| Resident memory of the server after them | 34.0 to 35.9 MiB | 34.0 to 35.9 MiB |

The first starts of the two versions overlap. The prepared library is the same. The binary is 0.4
percent larger, 6,432 bytes more than 0.1.13 as installed. Over the 2,000 preparations of the
benchmark the server did not grow in either version.

### Memory with 24 pages in 0.1.14

The phase `pages`, as in the section of 0.1.4, one run per version, at 18:47, at a load of 0.6.

| After | 0.1.13, server | 0.1.14, server | 0.1.13, analysis process | 0.1.14, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 26.5 MiB | 27.0 MiB |
| 24 pages, first preparation of each | 76.0 MiB | 75.9 MiB | 118.2 MiB | 126.7 MiB |
| the first edit of every page | 82.0 MiB | 82.0 MiB | 134.2 MiB | 131.5 MiB |
| the second edit of every page | 82.3 MiB | 82.3 MiB | 134.8 MiB | 132.6 MiB |

- **The server takes as much memory as in 0.1.13.** The analysis process lay 8.5 MiB above 0.1.13
  after the first preparation of the 24 pages and 2.7 and 2.2 MiB below it after the two edits,
  with one run each. The code of the analysis process did not change; in 0.1.13 the same line had
  lain between 2.3 MiB below and 2.7 MiB above 0.1.12.

## 0.1.13

Measured on 2026-12-04 on the Linux machine described under 0.0.3, with the same toolchain and
after the same start of the machine as the measurements of 0.1.1 to 0.1.12, in two passes (see
the load below). What changed on the way of a request: for `serve` and `mcp`, only where the bytes
of the head of a request are kept while it is read, so that the answer to a request that cannot be
read can be given the headers of the door it reached; the server passes such an answer on
unchanged. The new part is the playground, which has a phase of its own.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, running since the restart of 2026-11-28 at 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 1,727,504 bytes |
| Compared with | `rusterpret` 0.1.12 as installed from crates.io, 1,516,368 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | two passes. The first, from 14:08 to 15:27, ran every phase while another project of the machine ran its tests and builds, with a load of the last minute of up to 54 (`rustc` and `rust-lld` for its crates); 2 of the 24 waits of `measure.py` for a load below 0.9 reached it. Its phases `benchmarks` and `starts` did not carry a comparison and were run again, together with `pause` and `interface`, in a second pass from 15:40 to 16:15, at a load of 0.4 to 3.5, in which 10 of 17 waits reached the threshold and the kept runs met 0.02 to 1.06 processors of other processes. The tables of these four phases are those of the second pass; the first pass is described at the end of this section and kept in `research/2026-12-04-playground/measure/` |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Everything in this section was measured with `measure.py` of the repository on the commit
`aa1e014`, whose code is the published code apart from the version number, which `Cargo.toml`
still gave as 0.1.12. Every table gives the lowest and the highest value of three runs, in
milliseconds unless a column says otherwise, except the table of the one-time setup, with one value
per run, the table of the phase `pause`, with 15 starts per line, and the one with 24 pages, with one
run per version. The prepared libraries were dropped from the page cache before every run of the
benchmark. The phases `written`, `long` and `endurance` were not run for 0.1.13: the code of the
interpreter and of the preparation did not change.

### Requests in 0.1.13

The benchmark of `tests/acceptance.rs`, three runs against 0.1.12 and three against 0.1.13, in turn,
in the second pass. The kept runs met 1.04, 1.06 and 0.51 processors of other processes for 0.1.12
and 0.75, 0.48 and 0.15 for 0.1.13.

| Measurement | Samples per run | 0.1.12 median | 0.1.12 p95 | 0.1.13 median | 0.1.13 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.860 to 7.330 | 10.145 to 11.102 | 6.742 to 7.330 | 7.583 to 9.914 |
| First request of a fresh process (includes the first preparation) | 20 | 36.009 to 37.749 | 46.652 to 52.253 | 35.191 to 41.117 | 38.647 to 51.099 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.160 to 0.174 | 0.206 to 0.259 | 0.159 to 0.186 | 0.224 to 0.228 |
| Request after an edit, 7-line program | 300 | 6.614 to 6.704 | 7.472 to 29.795 | 6.351 to 9.865 | 7.602 to 35.831 |
| Request after an edit, 59-line program | 300 | 8.278 to 8.543 | 9.355 to 36.347 | 7.949 to 22.450 | 11.102 to 39.586 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.287 to 14.336 | 11.785 to 38.417 | 10.278 to 24.108 | 10.997 to 39.159 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 36.243 to 38.483 | 46.623 to 51.133 | 36.647 to 37.899 | 45.588 to 49.275 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 25.301 to 25.611 | 30.756 to 34.832 | 25.419 to 25.990 | 26.751 to 35.791 |
| Request `fib(27)`, interpreted | 30 | 33.827 to 34.724 | 35.392 to 36.770 | 33.337 to 33.853 | 34.476 to 35.172 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.610 to 0.620 | 0.619 to 0.630 | 0.617 to 0.667 | 0.629 to 0.675 |
| Request stopped by the step limit | 10 | 525.397 to 532.090 | 545.978 to 552.805 | 516.398 to 527.815 | 524.712 to 555.037 |

- **A request of a prepared 7-line page took 0.159 to 0.186 ms in the median,** against 0.160 to
  0.174 ms, and every line overlapped the range of 0.1.12. In the first run of 0.1.13, with 0.75
  processors of other processes, three lines lay higher: the first request after an edit took 9.87,
  22.45 and 24.11 ms in the median for the 7-line program, the 59-line program and the type error,
  where its two other runs took 6.35 to 6.41, 7.95 to 8.12 and 10.28 to 10.36 ms, as 0.1.12 did
  with 6.61 to 6.70, 8.28 to 8.54 and 10.29 to 14.34 ms.

| Measurement | Samples per run | 0.1.12 median | 0.1.12 p95 | 0.1.13 median | 0.1.13 p95 | 0.1.13 highest |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Form that stores a case: lock, new file, `sync_all`, `rename`, `sync_all` of the folder | 300 | 67.079 to 111.681 | 86.514 to 177.960 | 67.036 to 68.028 | 68.298 to 189.929 | 100.287 to 823.904 |
| Form for a case that is stored already: lock and read | 300 | 0.404 to 0.438 | 0.491 to 0.756 | 0.405 to 0.432 | 0.482 to 0.683 | 0.922 to 1.205 |
| List read from the store | 300 | 0.376 to 0.398 | 0.426 to 0.698 | 0.366 to 0.427 | 0.409 to 0.447 | 0.697 to 0.745 |

- **Storing a case, which waits for the hard disk twice, took 67.04 to 68.03 ms in the median,**
  against 67.08 to 111.68 ms; the highest, the third run of 0.1.12, met 0.51 processors of other
  processes, and what slowed it was not looked into. A case that is stored already took 0.405 to
  0.432 ms against 0.404 to 0.438 ms, and the list 0.366 to 0.427 ms against
  0.376 to 0.398 ms.

The first request, sent a while after the address was printed, measured by the phase `pause` in the
second pass: 15 starts of the server with `examples/calculator.rs` per line.

| Pause before the first request | 0.1.12 median | 0.1.12 lowest and highest | 0.1.13 median | 0.1.13 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 37.8 | 34.6 to 44.5 | 35.5 | 34.2 to 50.1 |
| 0.2 seconds | 27.7 | 26.0 to 40.3 | 27.6 | 25.9 to 41.9 |
| 0.5 seconds | 27.9 | 26.6 to 43.0 | 27.6 | 26.8 to 38.4 |
| 1.0 seconds | 27.1 | 25.7 to 30.0 | 27.1 | 25.7 to 39.4 |

- **The first request takes as long as in 0.1.12,** within 0.3 ms after a pause and 35.5 ms against
  37.8 ms without one, which lies within the spread of both: in the first pass the same line was
  37.4 ms against 35.2 ms.

### Ordinary pages in 0.1.13

The test programs of the project and the acceptance example, each as a prepared page with `x=39`
and as the same function compiled natively into the test process, timed 2,000 times per run after
300 ms of warming, in the second pass. The native times are in microseconds.

| Program | Lines | Steps per request, 0.1.12 | Steps per request, 0.1.13 | 0.1.12 median | 0.1.13 median | 0.1.13 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 447 | 447 | 0.152 to 0.168 | 0.143 to 0.173 | 0.161 to 0.241 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.235 to 0.266 | 0.218 to 0.257 | 0.248 to 0.326 | 0.34 to 0.35 |
| `examples/vorgaenge`, page and module | 101 | 9,957 | 9,957 | 0.337 to 0.367 | 0.325 to 0.330 | 0.384 to 0.532 | 0.50 to 0.55 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.408 to 0.442 | 0.381 to 0.417 | 0.430 to 0.659 | 1.29 to 1.39 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.384 to 0.411 | 0.377 to 0.416 | 0.628 to 0.658 | 1.69 to 1.71 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.465 to 0.513 | 0.460 to 0.510 | 0.499 to 0.709 | 1.86 to 1.97 |
| `system.rs` | 101 | 39,743 to 39,908 | 39,775 to 39,915 | 0.500 to 0.516 | 0.494 to 0.535 | 0.535 to 0.875 | 1.31 to 1.34 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.843 to 0.899 | 0.844 to 0.869 | 0.947 to 0.997 | 4.46 to 4.61 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.095 to 1.109 | 1.058 to 1.084 | 1.135 to 1.206 | 5.36 to 5.49 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.418 to 3.493 | 3.347 to 3.497 | 3.907 to 4.679 | 26.45 to 27.43 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 9.136 to 9.167 | 8.714 to 8.907 | 9.844 to 10.115 | 81.68 to 85.60 |

- **Eight of the eleven programs answer within the ranges of 0.1.12 or overlap them,** with the
  same number of steps; `system.rs` starts its `HashMap` from random bytes in both versions.
- **`examples/vorgaenge`, `collections.rs` and `integers.rs` lay lower in every run,** 0.325 to
  0.330 ms against 0.337 to 0.367 ms, 1.058 to 1.084 ms against 1.095 to 1.109 ms and 8.71 to
  8.91 ms against 9.14 to 9.17 ms, with the same steps. The interpreter did not change, and why
  they lay lower was not looked into. In the first pass `examples/vorgaenge` lay lower as well,
  0.327 to 0.335 ms against 0.341 to 0.361 ms, while `collections.rs`, 1.054 to 1.082 ms against
  1.071 to 1.074 ms, and `integers.rs`, 8.87 to 9.32 ms against 9.09 to 9.19 ms, overlapped.

### The same call through four ways in 0.1.13

The phase `interface`, as in the section of 0.1.2: one server with `--api` and one with
`rusterpret mcp` on a folder of two pages, `examples/calculator.rs` with 8 lines and
`abstractions.rs` with 196 lines, asked through four ways by a client in Python, in the second
pass, with 0.02 to 0.04 processors of other processes. The phase measures the new program only.
The numbers of 0.1.12 are those of its section, which was measured on a busy machine.

An unchanged page:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.282 to 0.349 | 0.334 to 0.387 | 0.780 to 0.911 |
| HTTP API: run | `/small` | 8 | 2000 | 0.377 to 0.390 | 0.391 to 0.403 | 0.594 to 0.945 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.399 to 0.402 | 0.416 to 0.425 | 0.587 to 0.798 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.091 to 0.095 | 0.097 to 0.107 | 0.140 to 0.168 |
| Browser: GET | `/large` | 196 | 2000 | 0.489 to 0.551 | 0.566 to 0.597 | 1.137 to 1.225 |
| HTTP API: run | `/large` | 196 | 2000 | 0.579 | 0.603 to 0.608 | 1.193 to 1.318 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.608 to 0.609 | 0.634 to 0.638 | 1.186 to 1.368 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.289 to 0.299 | 0.298 to 0.594 | 0.458 to 0.696 |

The first request after a change:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: save and GET | `/small` | 8 | 200 | 6.995 to 7.100 | 7.579 to 8.058 | 11.921 to 56.627 |
| HTTP API: write and run | `/small` | 8 | 200 | 7.408 to 7.520 | 7.915 to 8.043 | 9.135 to 11.068 |
| MCP over HTTP: write and run | `/small` | 8 | 200 | 7.505 to 7.591 | 8.101 to 8.137 | 10.904 to 39.652 |
| MCP over standard input: write and run | `/small` | 8 | 200 | 6.824 to 6.871 | 7.708 to 9.456 | 33.949 to 65.633 |
| Browser: save and GET | `/large` | 196 | 200 | 37.231 to 37.476 | 43.457 to 44.519 | 51.933 to 58.017 |
| HTTP API: write and run | `/large` | 196 | 200 | 37.460 to 37.586 | 48.844 to 49.779 | 52.096 to 54.555 |
| MCP over HTTP: write and run | `/large` | 196 | 200 | 37.437 to 38.238 | 44.398 to 51.118 | 51.490 to 56.676 |
| MCP over standard input: write and run | `/large` | 196 | 200 | 36.587 to 37.077 | 41.088 to 43.207 | 49.751 to 50.772 |

- **Every line lay within the ranges of the section of 0.1.12 or below them,** for an unchanged
  page and after a change: 6.82 to 7.59 ms for the small page after a change, against 6.70 to 11.64
  ms, and 36.59 to 38.24 ms for the large one, against 37.36 to 136.10 ms.

### The playground in 0.1.13

The phase `playground`, new in this version, three runs, each one playground for 15 sessions
without a border, with its previews at a second port and the folders of its sessions on the hard
disk. Every run starts the 15 sessions one after another and asks each for its first preview,
reads the resident memory of both processes of every session and of the playground itself, asks
one session 2,000 times and saves its page 200 times, each save a new label
of the button, and resets every session. Then it serves the same page with `serve` and asks and
saves it as often, as the measure the playground is compared with. Every answer is checked for the
label it has to show and for whether this request prepared it. The page is
`examples/playground/index.rs`, 124 lines. The runs met 0.04, 0.89 and 1.05 processors of other
processes, at a load of 3.3 to 4.0 when they ended. A client in Python, a new connection for every
request.

| Measurement | Samples per run | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: |
| The start of a session: `POST /.rusterpret/playground/session` until its answer | 15 | 7.798 to 8.278 | 8.241 to 8.769 | 8.433 to 11.574 |
| The first preview of a session, which prepares its page | 15 | 71.027 to 74.184 | 76.057 to 81.528 | 80.605 to 89.293 |
| An unchanged preview | 2000 | 0.507 to 0.512 | 0.544 to 0.683 | 1.122 to 4.606 |
| A save through the interface until the preview shows it | 200 | 24.211 to 29.481 | 33.028 to 49.072 | 65.665 to 224.742 |
| A reset: the session ends and a new one starts | 15 | 10.734 to 11.067 | 11.336 to 14.659 | 12.168 to 191.696 |
| The first preview after a reset | 15 | 71.786 to 74.789 | 78.588 to 86.766 | 84.756 to 86.893 |
| The same page from `serve`: an unchanged `GET` | 2000 | 0.379 to 0.393 | 0.449 to 0.502 | 0.859 to 4.205 |
| The same page from `serve`: a save on the disk and the `GET` | 200 | 23.633 to 27.146 | 28.110 to 91.019 | 60.187 to 383.226 |

| Resident memory | Samples per run | Median |
| --- | ---: | ---: |
| The server of a session after its first preview | 15 | 31.7 MiB |
| The analysis process of a session after its first preview | 15 | 96.1 to 96.3 MiB |
| Both processes of a session after its first preview | 15 | 127.8 to 127.9 MiB |
| Both processes of a session after 200 saves | 1 | 142.4 to 142.5 MiB |
| The playground itself with 15 sessions | 1 | 28.8 MiB |

- **A session starts in about 8 ms, and its first preview takes 71 to 74 ms.** A session is a
  process of its own with an analysis process of its own, so its first preview prepares its page
  in a fresh analysis process; a reset is the same once more, 11 ms and 72 to 75 ms.
- **An unchanged preview takes 0.51 ms in the median, 0.12 to 0.13 ms more than the same page from
  `serve` in the same run.** The request crosses the playground and the session, and the answer
  comes back over a pipe as JSON.
- **A save until the preview shows it takes 24.2 to 29.5 ms in the median, 0.6 to 2.3 ms more than
  a save on the disk and a `GET` from `serve` in the same run.**
- **A session holds 128 MiB in its two processes after its first preview,** 31.7 MiB in its server
  and 96 MiB in its analysis process, and 142 MiB after 200 saves. The 15 sessions of a run held
  about 1.9 GiB together, and the 8 sessions a playground holds by default take about 1.0 GiB. The
  playground itself takes 28.8 MiB with 15 sessions.

### A fresh installation on Linux in 0.1.13

The phase `install`, three runs, as described under 0.1.7, from the checkout at `aa1e014`, whose
code is the published code apart from the version number, which `Cargo.toml` still gave as
0.1.12; that is why the table names 0.1.12. Every answer was checked for its status, its version,
how it was prepared and its body, and every answer is a line of a raw file. The runs began at a
load of 3.5, 5.8 and 11.5, the last during a build of another project of the machine.

| Step | Run 1 | Run 2 | Run 3 |
| --- | ---: | ---: | ---: |
| rustup, downloaded and set up | 0.8 s | 0.7 s | 3.7 s |
| The toolchain, downloaded and installed | 28.1 s | 25.0 s | 30.1 s |
| Size of the toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 11.4 s | 9.7 s | 11.5 s |
| Size of the installed command | 1,732,168 bytes | 1,732,128 bytes | 1,732,160 bytes |
| First start with an empty cache folder, until the address is printed | 16.59 s | 16.78 s | 16.86 s |
| Of it the preparation of the standard library | 16.58 s | 16.77 s | 16.86 s |
| Size of the cache folder afterwards | 105,767,704 bytes | 105,768,205 bytes | 105,768,126 bytes |
| First request after the first start, `/calculator` | 117.89 ms | 115.38 ms | 114.97 ms |

| Measurement | Samples per run | `/calculator` median | `/calculator` p95 | `/vorgaenge` median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| First request after a start of the server | 15 | 30.08 to 30.37 | 31.98 to 34.36 | 49.45 to 50.59 | 55.86 to 73.20 |
| Unchanged request of the prepared page | 2000 | 0.276 to 0.292 | 0.357 to 0.398 | 0.390 to 0.537 | 0.550 to 0.605 |
| First request after a change, from the end of the save | 200 | 6.292 to 8.002 | 7.469 to 10.944 | 23.024 to 23.251 | 25.153 to 25.959 |
| The save itself | 200 | 0.139 to 130.974 | 38.687 to 453.123 | 0.225 to 5.901 | 0.267 to 24.101 |
| From before the save to the answer | 200 | 6.471 to 139.651 | 45.312 to 461.034 | 23.328 to 28.859 | 27.484 to 51.409 |

| Measurement | Samples per run | Median | p95 |
| --- | ---: | ---: | ---: |
| Start of the server with the prepared library, until the address is printed | 30 | 5 to 6 ms | 8 to 9 ms |
| Resident memory of the server after the run | 1 | 92.5 MiB | |
| Resident memory of its analysis processes after the run | 1 | 155.1 to 162.2 MiB | |

What the numbers say, against the section of 0.1.12, which was measured on a busy machine too:

- **The one-time setup took 52.2 to 62.2 seconds,** against 44.9 and 47.5 seconds in two runs of
  0.1.12 and 102.5 in its third. The toolchain took 25.0 to 30.1 s to download and install, against
  20.5 to 23.1 s in the two calmer runs of 0.1.12, the build 9.7 to 11.5 s against 8.5 to 9.2 s, and
  the first start 16.6 to 16.9 s against 15.1 s. Which part of that is the load and which the new
  code was not measured apart; the first starts of the second pass, in turn with 0.1.12 at a
  lower load, overlap (below). The installed command has 1,732,128 to 1,732,168 bytes, 207,568 to
  207,688 bytes more than 0.1.12; 58,721 bytes of that are the files of the page of the playground
  and its example, which are compiled into it.
- **The first request after a start of the server, an unchanged request and the first request after
  a change take as long as in 0.1.12, within the ranges of the runs:** 30.1 to 30.4 ms against 30.1
  to 31.6 ms, 0.28 to 0.29 ms against 0.28 to 0.30 ms, and 6.3 to 8.0 ms against 6.5 to 7.4 ms for
  `examples/calculator.rs`, counted from the end of the save.
- **The save itself took 79 and 131 ms in the median in two runs,** for the small page, and 0.14 ms
  in the third; the disk is a hard disk that other projects of the machine wrote to at the same
  time. A save of 0.1.12 had taken 41 to 45 ms in one of its runs in the same way.

### The first start and the size in 0.1.13

| Measurement | 0.1.12 | 0.1.13 |
| --- | ---: | ---: |
| First start with an empty cache folder until the address is printed, three starts each, in turn, in the second pass | 14.41 to 14.77 s | 13.85 to 14.62 s |
| Prepared standard library in the cache folder | 104,683,038 bytes | 104,683,038 bytes |
| Release binary | 1,516,368 bytes as installed | 1,727,504 bytes |
| `cargo build --release` from a clean target directory | 7.87 s in the section of 0.1.12 | 8.62 s, at a load of 0.85 |
| File of the translated library functions in the cache folder | 792,072 bytes | 792,072 bytes |
| Resident memory of the server before 2,000 further preparations | 33.8 to 35.7 MiB | 34.0 MiB |
| Resident memory of the server after them | 33.8 to 35.7 MiB | 34.0 MiB |

The first starts of the two versions overlap. The prepared library is the same. The binary is 13.9
percent larger, 211,136 bytes more than 0.1.12 as installed. The files of the page of the
playground and its example, 58,721 bytes, are compiled into it; how the rest divides was not
measured. Over the 2,000 preparations of the benchmark the server did not grow in either version.

### Memory with 24 pages in 0.1.13

The phase `pages`, as in the section of 0.1.4, one run per version, at 15:08, at a load of 4.3.

| After | 0.1.12, server | 0.1.13, server | 0.1.12, analysis process | 0.1.13, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 26.6 MiB | 27.1 MiB |
| 24 pages, first preparation of each | 75.9 MiB | 75.9 MiB | 112.2 MiB | 114.9 MiB |
| the first edit of every page | 82.0 MiB | 82.0 MiB | 130.5 MiB | 130.3 MiB |
| the second edit of every page | 82.3 MiB | 82.3 MiB | 132.8 MiB | 130.5 MiB |

- **The server takes as much memory as in 0.1.12,** and the analysis process lies between 2.3 MiB
  below and 2.7 MiB above, with one run each, as between earlier versions.

### The first pass of the measurement of 0.1.13

The first pass ran all seven phases from 14:08 to 15:27, while another project of the machine ran
its tests and builds. Its numbers are kept with the log and the waits in
`research/2026-12-04-playground/measure/first-pass/`, the second pass in `second-pass/`. The
phases `pages`, `playground` and `install` above are from the first pass: the runs of the playground
met 0.04 to 1.05 processors of other processes and the comparison of `pages` is of memory. The
others were measured again, for these reasons:

- **`benchmarks`:** the third run of 0.1.13 began at a load of 3.3, ran into a build of the other
  project with a load of up to 54 and took 9 minutes instead of 2. `measure.py` ran it again twice
  and kept the run with 1.55 processors of other processes, in which the first request after an
  edit of the 196-line program took 121.8 ms in the median and a stored case 1085 ms. Runs of
  0.1.12 met 0.75 and 1.48 processors and lay higher in single lines in the same way.
- **`starts`:** the first start of 0.1.12 with an empty cache folder took 150.34 s once, at a load
  of 7.4, against 15.1 to 18.0 s in its two other starts and 14.9 to 15.9 s for 0.1.13, and the
  release build from a clean target directory took 46.26 s at a load of 5.2. These are the
  evidence of the load, not results.
- **`interface`:** in all three runs and through all four ways the first request after a change of
  the small page took 22.73 to 33.17 ms in the median, and once 97.14 ms through MCP over HTTP,
  with 0.31 to 0.94 processors of other processes, where the section of 0.1.12 had 6.70 to 11.64
  ms; the large page took 36.52 to 39.06 ms, as before. Side by side in the same folder, with
  `serve --api`, a `rusterpret mcp` beside it and 2,000 requests before the changes, both
  programs took 7.0 to 7.6 ms at a load of 5 to 7, and in the second pass the phase gave 6.8 to
  7.6 ms. What made the first pass slower for the
  small page was not found; it is not a property of the version.
- **`pause`** was run again because it takes a minute: without a pause it gave 37.4 ms against 35.2
  ms in the first pass and 35.5 ms against 37.8 ms in the second.

## 0.1.12

Measured on 2026-12-04 between 10:07 and 10:56 on the Linux machine described under 0.0.3, with
the same toolchain and after the same start of the machine as the measurements of 0.1.1 to 0.1.11,
on a busy machine (see the load below). What changed on the way of a request: the server reads the
source of a page at every request, and every file it delivers, from an open descriptor of the served
folder with `O_NOFOLLOW`, which is one `openat`, one `close` and one `lseek` more for every request
of a prepared page (see "One more open folder per request in 0.1.12"); the operations of the
interface walk their paths as the calls of a page do; and while the interface is on, the compiler
reads the files of a page through the same walk.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, running since the restart of 2026-11-28 at 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 1,520,104 bytes |
| Compared with | `rusterpret` 0.1.11 as installed from crates.io, 1,487,272 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | busy. The tests, the fuzzing and Miri of two other projects of the machine ran through the whole morning, on the same disk, and a wait for a quiet machine from 08:00 to 10:07 did not find one. Before every run `measure.py` waited for a load average of the last minute below 0.9, and printed the wait: of 19 waits, 9 reached the threshold and 10 did not, eight after 60 s and two after 300 s, with a load of 1.80 to 11.06 at their end, after which it measured anyway. Other processes used 0.34 to 1.33 processors during the runs of the benchmark against 0.1.11 and 0.05 to 0.61 during those of 0.1.12, and 0.12, 1.67 and 2.08 processors during the three runs of the phase `interface`. The phase `install` does not count them; its three runs began at a load of 4.75, 4.03 and 2.86 |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Everything in this section was measured with `measure.py` of the repository, with the phases
`benchmarks`, `starts`, `pause`, `pages`, `interface` and `install`, on the commit `3f7f65c`, whose
code is the published code. The comparisons side by side say how they were measured. Every table
gives the lowest and the highest value of three runs, in milliseconds unless a column says
otherwise, except the table of the one-time setup, with one value per run, the table of the phase
`pause`, with 15 starts per line, the one with 24 pages, with one run per version, and the
comparisons side by side. The prepared libraries were dropped from the page cache before every run
of the benchmark. The phases `written`, `long` and `endurance` were not run for 0.1.12: the
analysis processes read the files of a page in another way only while the interface is on, which
these phases do not use, and the numbers of `endurance` of 0.1.8 stand for them. Because of the
load, the numbers of this section are not those of a quiet machine. Where the two versions ran in
turn in the same phase, they met the same kind of load; where a line is compared with the section
of 0.1.11, which was measured on a quiet machine, the text says so.

### A fresh installation on Linux in 0.1.12

The phase `install`, three runs, as described under 0.1.7, from the checkout at `3f7f65c`. Every
answer was checked for its status, its version, how it was prepared and its body, and every answer
is a line of a raw file. All three runs met the load described above, the first the most.

| Step | Run 1 | Run 2 | Run 3 |
| --- | ---: | ---: | ---: |
| rustup, downloaded and set up | 0.9 s | 0.8 s | 0.8 s |
| The toolchain, downloaded and installed | 50.8 s | 20.5 s | 23.1 s |
| Size of the toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 9.2 s | 8.5 s | 8.5 s |
| Size of the installed command | 1,524,480 bytes | 1,524,520 bytes | 1,524,560 bytes |
| First start with an empty cache folder, until the address is printed | 41.58 s | 15.12 s | 15.12 s |
| Of it the preparation of the standard library | 41.57 s | 15.11 s | 15.11 s |
| Size of the cache folder afterwards | 105,752,850 bytes | 105,752,128 bytes | 105,752,064 bytes |
| First request after the first start, `/calculator` | 113.48 ms | 114.08 ms | 117.44 ms |

| Measurement | Samples per run | `/calculator` median | `/calculator` p95 | `/vorgaenge` median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| First request after a start of the server | 15 | 30.10 to 31.56 | 34.06 to 42.06 | 49.49 to 50.74 | 57.56 to 64.69 |
| Unchanged request of the prepared page | 2000 | 0.277 to 0.302 | 0.371 to 0.388 | 0.381 to 0.458 | 0.554 to 0.601 |
| First request after a change, from the end of the save | 200 | 6.486 to 7.358 | 9.258 to 12.039 | 23.344 to 24.294 | 26.730 to 34.536 |
| The save itself | 200 | 0.162 to 45.167 | 30.310 to 400.027 | 0.193 to 41.014 | 0.268 to 276.456 |
| From before the save to the answer | 200 | 6.774 to 53.834 | 39.210 to 410.190 | 23.550 to 66.202 | 27.200 to 301.836 |

| Measurement | Samples per run | Median | p95 |
| --- | ---: | ---: | ---: |
| Start of the server with the prepared library, until the address is printed | 30 | 6 ms | 8 to 9 ms |
| Resident memory of the server after the run | 1 | 81.1 to 92.3 MiB | |
| Resident memory of its analysis processes after the run | 1 | 156.6 to 160.8 MiB | |

What the numbers say, against the section of 0.1.11, which was measured on a quiet machine:

- **The one-time setup took 44.9 and 47.5 seconds in the second and the third run,** against 41.8
  to 43.4 seconds for 0.1.11, and 102.5 seconds in the first, whose toolchain took 50.8 s to
  download and install and whose first start took 41.6 s, at a load of 4.75 when it began. The
  standard library took 15.1 s at the first start in the other two runs, against 14.2 to 14.5 s,
  and the build 8.5 to 9.2 s, against 7.6 to 7.9 s. The installed command has 1,524,480 to
  1,524,560 bytes, against 1,491,808 to 1,491,880, and the cache folder is 11,246 to 12,392 bytes
  smaller, which was not looked into.
- **The first request after the first start takes 113 to 117 ms,** against 111 to 116 ms. After a
  later start of the server it takes 30.1 to 31.6 ms for the small page and 49.5 to 50.7 ms for the
  page with a module, against 29.5 to 30.1 ms and 47.9 to 49.6 ms.
- **An unchanged request takes 0.28 to 0.30 ms** for the small page, against 0.28 to 0.29 ms, and
  0.38 to 0.46 ms for the page with a module, against 0.39 to 0.51 ms, with the client in Python.
- **The first request after a change takes 6.5 to 7.4 ms** for the small page and 23.3 to 24.3 ms
  for the page with a module, counted from the end of the save, against 6.2 to 6.3 ms and 22.4 to
  22.7 ms. The save itself took 0.16 to 0.21 ms in the median in the first two runs and 41 to 45 ms
  in the third, whose cause was not looked into.

### Requests in 0.1.12

The benchmark of `tests/acceptance.rs`, three runs against 0.1.11 and three against 0.1.12, in turn.

| Measurement | Samples per run | 0.1.11 median | 0.1.11 p95 | 0.1.12 median | 0.1.12 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.739 to 7.209 | 10.148 to 11.518 | 6.734 to 7.085 | 7.442 to 10.777 |
| First request of a fresh process (includes the first preparation) | 20 | 34.960 to 35.518 | 47.221 to 50.534 | 34.982 to 47.973 | 48.951 to 56.515 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.144 to 0.198 | 0.173 to 0.250 | 0.179 to 0.206 | 0.220 to 0.270 |
| Request after an edit, 7-line program | 300 | 6.202 to 6.622 | 6.904 to 7.573 | 6.374 to 6.624 | 7.318 to 7.831 |
| Request after an edit, 59-line program | 300 | 8.189 to 8.268 | 9.418 to 36.969 | 8.037 to 8.339 | 8.773 to 11.660 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.326 to 10.693 | 15.387 to 46.151 | 10.257 to 10.410 | 15.108 to 15.968 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 37.358 to 40.291 | 50.003 to 52.240 | 36.686 to 37.178 | 43.347 to 50.052 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 25.592 to 25.952 | 29.091 to 38.784 | 25.389 to 33.583 | 27.894 to 119.152 |
| Request `fib(27)`, interpreted | 30 | 33.885 to 34.569 | 35.351 to 42.064 | 32.512 to 34.189 | 34.883 to 35.064 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.554 to 0.559 | 0.567 to 0.573 | 0.530 to 0.557 | 0.562 to 0.569 |
| Request stopped by the step limit | 10 | 518.741 to 524.226 | 524.431 to 537.178 | 506.139 to 525.614 | 524.977 to 544.513 |

- **A request of a prepared 7-line page took 0.179 to 0.206 ms in the median,** against 0.144 to
  0.198 ms, and its fastest request lay 6 to 16 µs above that of 0.1.11 in every pair of runs,
  0.140 to 0.151 ms against 0.134 to 0.135 ms. The reason is one more open folder per request,
  below.
- **The other lines take as long as in 0.1.11 or less, within the ranges of the runs,** for example
  6.37 to 6.62 ms against 6.20 to 6.62 ms after an edit of the 7-line program, 36.69 to 37.18 ms
  against 37.36 to 40.29 ms after an edit of the 196-line program, and 32.51 to 34.19 ms against
  33.89 to 34.57 ms for `fib(27)`. Two lines lay higher in some runs: the first request of
  a fresh process took 34.98 and 36.30 ms in the median in two runs and 47.97 ms in the third,
  whose fastest request took 34.20 ms, and the first request after an edit of a module took
  25.39 ms in one run and 30.23 and 33.58 ms in the two others, which met 0.59 and 0.61 processors
  of other processes and a p95 of 49.4 and 119.2 ms, against 25.59 to 25.95 ms for 0.1.11.

| Measurement | Samples per run | 0.1.11 median | 0.1.11 p95 | 0.1.12 median | 0.1.12 p95 | 0.1.12 highest |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Form that stores a case: lock, new file, `sync_all`, `rename`, `sync_all` of the folder | 300 | 78.128 to 78.525 | 134.608 to 301.749 | 67.220 to 137.792 | 78.817 to 226.415 | 100.593 to 1443.084 |
| Form for a case that is stored already: lock and read | 300 | 0.392 to 0.426 | 0.539 to 0.739 | 0.423 to 0.429 | 0.504 to 0.732 | 1.022 to 1.216 |
| List read from the store | 300 | 0.369 to 0.396 | 0.397 to 0.419 | 0.376 to 0.398 | 0.397 to 0.660 | 0.709 to 0.718 |

- **Storing a case, which waits for the hard disk twice, took 67.22 to 137.79 ms in the median**
  against 78.13 to 78.53 ms, where 0.1.11 had taken 67.00 to 67.02 ms in its own section, on a
  quiet machine. A case that is stored already took 0.423 to 0.429 ms against 0.392 to 0.426 ms,
  and the list 0.376 to 0.398 ms against 0.369 to 0.396 ms.

The first request, sent a while after the address was printed, measured by the phase `pause`: 15
starts of the server with `examples/calculator.rs` per line.

| Pause before the first request | 0.1.11 median | 0.1.11 lowest and highest | 0.1.12 median | 0.1.12 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 35.1 | 34.1 to 1254.5 | 35.9 | 34.5 to 49.5 |
| 0.2 seconds | 27.3 | 25.7 to 35.0 | 27.2 | 25.9 to 30.2 |
| 0.5 seconds | 26.6 | 25.8 to 29.2 | 27.5 | 26.4 to 44.0 |
| 1.0 seconds | 27.3 | 25.8 to 40.8 | 27.6 | 26.6 to 28.3 |

- **The first request takes as long as in 0.1.11 or up to 0.9 ms longer** in the median: 35.9 ms
  against 35.1 ms without a pause, and 27.2 to 27.6 ms against 26.6 to 27.3 ms after one.

### One more open folder per request in 0.1.12

0.1.11 read the source of a page at every request by its path. 0.1.12 opens the served folder by
its canonical path with `O_PATH` and `O_NOFOLLOW` and then the source relative to it, so that a
folder swapped for a link in between leads nowhere else. Counted with `strace` over 100 unchanged
requests of `tests/programs/doubled.rs`, after 3 requests of warming, with both versions built with
`cargo install --path` from their tag and commit, a request of 0.1.12 makes one `openat`, one
`close` and one `lseek` more than one of 0.1.11, and every other call of the system as often: 2
`openat` against 1, 3 `close` against 2, and the `lseek` that `read_to_string` makes on an open
file. Asked in turn over HTTP with a client in Python, in nine rounds of 300 requests at a load of
5.5 to 9.1, the installed 0.1.11 took 0.269 to 0.295 ms in the medians of the rounds, the code of
0.1.11 0.273 to 0.312 ms and the code of 0.1.12 0.273 to 0.306 ms, both built in the same way: a
difference of a few microseconds is smaller than the spread of that client. The benchmark, with
its client in Rust, shows a difference of 6 to 16 µs in the fastest requests; how much of it the
three calls take was not measured apart. Keeping the folder open between requests would save
them, and is open work (`research/2026-12-04-request-reads`).

### Ordinary pages in 0.1.12

The test programs of the project and the acceptance example, each as a prepared page with `x=39`
and as the same function compiled natively into the test process, timed 2,000 times per run after
300 ms of warming. The native times are in microseconds.

| Program | Lines | Steps per request, 0.1.11 | Steps per request, 0.1.12 | 0.1.11 median | 0.1.12 median | 0.1.12 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 447 | 447 | 0.143 to 0.192 | 0.177 to 0.193 | 0.220 to 0.249 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.204 to 0.247 | 0.229 to 0.271 | 0.329 to 0.372 | 0.34 to 0.36 |
| `examples/vorgaenge`, page and module | 101 | 9,957 | 9,957 | 0.323 to 0.357 | 0.335 to 0.349 | 0.399 to 0.545 | 0.54 to 0.55 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.389 to 0.395 | 0.390 to 0.427 | 0.450 to 0.692 | 1.26 to 1.35 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.379 to 0.389 | 0.372 to 0.388 | 0.430 to 0.652 | 1.67 to 1.70 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.461 to 0.483 | 0.469 to 0.478 | 0.507 to 0.740 | 1.87 to 1.90 |
| `system.rs` | 101 | 39,745 to 39,852 | 39,775 to 39,912 | 0.507 to 0.523 | 0.502 to 0.529 | 0.536 to 0.877 | 1.25 to 1.31 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.833 to 0.851 | 0.842 to 0.849 | 0.941 to 0.965 | 4.23 to 4.61 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.052 to 1.088 | 1.061 to 1.106 | 1.154 to 1.793 | 5.22 to 5.40 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.329 to 3.381 | 3.428 to 3.470 | 3.678 to 4.606 | 24.87 to 25.96 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.983 to 9.145 | 9.131 to 9.168 | 10.470 to 16.016 | 82.02 to 85.43 |

- **Ten of the eleven programs answer as fast as in 0.1.11.** Their ranges overlap, and every one
  of them executes the same number of steps as before; `system.rs` starts its `HashMap` from random
  bytes in both versions.
- **`math.rs` lay higher in every run,** with the same steps: 3.43 to 3.47 ms against 3.33 to
  3.38 ms. Side by side, in seven rounds of 200 requests with a client in Python at a load of 10.7
  to 11.0, the installed 0.1.11, the code of 0.1.11 and the code of 0.1.12, both built with
  `cargo install --path`, took 3.618 to 3.760, 3.579 to 3.760 and 3.568 to 3.723 ms in the medians
  of the rounds, with no order that follows the code, as for 0.1.11
  (`research/2026-12-04-request-reads`).

### The same call through four ways in 0.1.12

The phase `interface`, as in the section of 0.1.2: one server with `--api` and one with
`rusterpret mcp` on a folder of two pages, `examples/calculator.rs` with 8 lines and
`abstractions.rs` with 196 lines, asked through four ways by a client in Python. The phase
measures the new program only. The numbers of 0.1.11 are those of its section, measured on a quiet
machine.

An unchanged page:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.298 to 0.353 | 0.377 to 0.411 | 0.757 to 0.898 |
| HTTP API: run | `/small` | 8 | 2000 | 0.385 to 0.402 | 0.400 to 0.462 | 0.654 to 0.831 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.408 to 0.428 | 0.426 to 0.491 | 0.552 to 0.932 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.091 to 0.097 | 0.097 to 0.103 | 0.167 to 0.200 |
| Browser: GET | `/large` | 196 | 2000 | 0.561 to 0.589 | 0.626 to 0.916 | 1.240 to 2.524 |
| HTTP API: run | `/large` | 196 | 2000 | 0.591 to 0.638 | 0.623 to 1.072 | 1.204 to 4.480 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.622 to 0.676 | 0.659 to 1.329 | 1.188 to 3.763 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.293 to 0.315 | 0.560 to 0.564 | 0.692 to 0.717 |

The first request after a change:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: save and GET | `/small` | 8 | 200 | 7.111 to 7.904 | 7.808 to 9.005 | 9.055 to 50.419 |
| HTTP API: write and run | `/small` | 8 | 200 | 7.408 to 8.554 | 8.164 to 154.014 | 59.912 to 521.879 |
| MCP over HTTP: write and run | `/small` | 8 | 200 | 7.268 to 11.637 | 8.138 to 230.837 | 11.242 to 1014.234 |
| MCP over standard input: write and run | `/small` | 8 | 200 | 6.698 to 7.639 | 8.309 to 9.933 | 33.637 to 63.889 |
| Browser: save and GET | `/large` | 196 | 200 | 37.356 to 42.906 | 44.248 to 90.308 | 54.003 to 358.259 |
| HTTP API: write and run | `/large` | 196 | 200 | 37.709 to 51.374 | 50.273 to 232.571 | 54.640 to 527.526 |
| MCP over HTTP: write and run | `/large` | 196 | 200 | 38.018 to 62.001 | 49.198 to 250.643 | 52.443 to 657.871 |
| MCP over standard input: write and run | `/large` | 196 | 200 | 37.391 to 136.103 | 50.424 to 240.904 | 113.487 to 827.357 |

- **In the first run, with 0.12 processors of other processes, every line lay within the range of
  0.1.11 or at most 0.006 ms above it for an unchanged page:** 0.353, 0.385 and 0.408 ms for the
  small page through the browser, the HTTP API and MCP over HTTP, against at most 0.349, 0.380 and
  0.404 ms, and 0.622 ms against 0.616 ms for the large page through MCP over HTTP, a few
  microseconds as in the benchmark. **After a change it lay at most 0.38 ms above,** 37.391 ms
  against at most 37.010 ms for the large page through MCP over standard input.
- **The two other runs met 1.67 and 2.08 processors of other processes** and lay higher, up to
  0.676 ms for an unchanged page and up to 136.1 ms in the median after a change of the large page.

### The first start and the size in 0.1.12

| Measurement | 0.1.11 | 0.1.12 |
| --- | ---: | ---: |
| First start with an empty cache folder until the address is printed, three starts each, in turn | 14.07 to 14.80 s | 14.64 to 14.78 s |
| Prepared standard library in the cache folder | 104,683,038 bytes | 104,683,038 bytes |
| Release binary | 1,487,272 bytes as installed | 1,520,104 bytes |
| `cargo build --release` from a clean target directory | 7.75 s in the section of 0.1.11 | 7.87 s |
| File of the translated library functions in the cache folder | 792,072 bytes | 792,072 bytes |
| Resident memory of the server before 2,000 further preparations | 33.7 to 35.6 MiB | 33.8 to 35.7 MiB |
| Resident memory of the server after them | 33.7 to 35.6 MiB | 33.8 to 35.7 MiB |

The first starts of the two versions overlap; each waited for a load below 0.9 and reached it. The
prepared library is the same. The binary is 2.2 percent larger, 32,832 bytes more than 0.1.11 as
installed. 0.1.12 adds the walk for the operations of the interface and for the compiler, the
bound reads of the server, and the rule for a file without an extension. Over the 2,000
preparations of the benchmark the server did not grow in either version.

### Memory with 24 pages in 0.1.12

The phase `pages`, as in the section of 0.1.4, one run per version, at 10:47, at a load of 8.

| After | 0.1.11, server | 0.1.12, server | 0.1.11, analysis process | 0.1.12, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 26.4 MiB | 26.5 MiB |
| 24 pages, first preparation of each | 75.9 MiB | 75.9 MiB | 124.2 MiB | 124.0 MiB |
| the first edit of every page | 82.0 MiB | 82.0 MiB | 130.5 MiB | 129.2 MiB |
| the second edit of every page | 82.3 MiB | 82.3 MiB | 130.6 MiB | 135.4 MiB |

- **The server takes as much memory as in 0.1.11,** and the analysis process lies between 1.3 MiB
  below and 4.8 MiB above, with one run each; in 0.1.11 it lay 0.5 to 3.9 MiB above 0.1.10 in the
  same way.

## 0.1.11

Measured on 2026-12-03 between 23:34 and 00:02 of the next day on the Linux machine described under
0.0.3, with the same toolchain and after the same start of the machine as the measurements of 0.1.1
to 0.1.10. What changed on the way of a request: every call of a page that takes a path walks it
from an open descriptor of the served folder, a request opens that descriptor at its first such
call, and the interpreter answers `chdir`, `futimens` and `fsetattrlist`. A page that calls no file
function runs the same code as in 0.1.10. A first start of the measurement at 23:26 was stopped,
because the candidate still carried the number 0.1.10 and so shared its prepared library with the
older program; a stop that did not reach the measuring process left it running beside the second
start for six minutes. Both were stopped, the results folder was emptied, and everything in this
section comes from the start at 23:34.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, running since the restart of 2026-11-28 at 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 1,487,232 bytes |
| Compared with | `rusterpret` 0.1.10 as installed from crates.io, 1,442,272 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | quiet. Before every run `measure.py` waited for a load average of the last minute below 0.9, and printed the wait: 19 waits, each of which reached the threshold, the longest after 60 s. Other processes used 0.04 to 0.09 processors during every run of the benchmark. The phase `install` does not count them. Another project of the machine held back its heavy work for the window |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Everything in this section was measured with `measure.py` of the repository, with the phases
`benchmarks`, `starts`, `pause`, `pages`, `interface` and `install`, on the commit `e5d4f0e`, whose
code is the published code; the working tree held changes of the documents only. The comparisons
side by side say how they were measured. Every table gives the lowest and the highest value of
three runs, in milliseconds unless a column says otherwise, except the table of the one-time setup,
with one value per run, the table of the phase `pause`, with 15 starts per line, the one with 24
pages, with one run per version, and the comparisons side by side. The prepared libraries were
dropped from the page cache before every run of the benchmark. The phases `written`, `long` and
`endurance` were not run for 0.1.11: the analysis processes did not change, and the numbers of
`endurance` of 0.1.8 stand for them.

### A fresh installation on Linux in 0.1.11

The phase `install`, three runs, as described under 0.1.7, from the checkout at `e5d4f0e`. Every
answer was checked for its status, its version, how it was prepared and its body, and every answer
is a line of a raw file.

| Step | Run 1 | Run 2 | Run 3 |
| --- | ---: | ---: | ---: |
| rustup, downloaded and set up | 0.6 s | 0.7 s | 0.7 s |
| The toolchain, downloaded and installed | 20.6 s | 19.0 s | 20.5 s |
| Size of the toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 7.6 s | 7.7 s | 7.9 s |
| Size of the installed command | 1,491,808 bytes | 1,491,880 bytes | 1,491,808 bytes |
| First start with an empty cache folder, until the address is printed | 14.50 s | 14.42 s | 14.25 s |
| Of it the preparation of the standard library | 14.50 s | 14.42 s | 14.24 s |
| Size of the cache folder afterwards | 105,764,168 bytes | 105,764,096 bytes | 105,764,456 bytes |
| First request after the first start, `/calculator` | 111.41 ms | 115.40 ms | 116.21 ms |

| Measurement | Samples per run | `/calculator` median | `/calculator` p95 | `/vorgaenge` median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| First request after a start of the server | 15 | 29.54 to 30.13 | 31.76 to 33.06 | 47.93 to 49.58 | 50.16 to 67.46 |
| Unchanged request of the prepared page | 2000 | 0.280 to 0.292 | 0.349 to 0.354 | 0.388 to 0.506 | 0.483 to 0.534 |
| First request after a change, from the end of the save | 200 | 6.246 to 6.345 | 8.579 to 9.392 | 22.438 to 22.691 | 23.395 to 31.691 |
| The save itself | 200 | 0.152 to 0.185 | 459.439 to 506.471 | 0.081 to 0.148 | 0.179 to 0.249 |
| From before the save to the answer | 200 | 6.403 to 6.538 | 468.155 to 517.465 | 22.565 to 22.858 | 23.580 to 32.001 |

| Measurement | Samples per run | Median | p95 |
| --- | ---: | ---: | ---: |
| Start of the server with the prepared library, until the address is printed | 30 | 5 ms | 7 to 9 ms |
| Resident memory of the server after the run | 1 | 92.2 MiB | |
| Resident memory of its analysis processes after the run | 1 | 156.5 to 159.4 MiB | |

What the numbers say, against the section of 0.1.10:

- **The one-time setup takes 41.8 to 43.4 seconds on this machine,** against 42.2 to 42.6 seconds
  for 0.1.10: 0.6 to 0.7 s for rustup, 19.0 to 20.6 s for the toolchain of 1.5 GB, which depends
  on the network, 7.6 to 7.9 s for the build, against 7.3 to 7.5 s, and 14.2 to 14.5 s for the
  standard library at the first start. The installed command has 1,491,808 to 1,491,880 bytes,
  against 1,446,672 to 1,446,824, and the cache folder is 11,097 to 12,231 bytes larger, which was
  not looked into.
- **The first request after the first start takes 111 to 116 ms,** against 112 to 118 ms. After a
  later start of the server it takes 29.5 to 30.1 ms for the small page and 47.9 to 49.6 ms for the
  page with a module, against 29.6 to 30.3 ms and 47.8 to 49.1 ms.
- **An unchanged request takes 0.28 to 0.29 ms** for the small page, against 0.28 ms, and 0.39 to
  0.51 ms for the page with a module, against 0.38 to 0.50 ms, with the client in Python.
- **The first request after a change takes 6.2 to 6.3 ms** for the small page and 22.4 to 22.7 ms
  for the page with a module, counted from the end of the save, against 6.4 to 6.5 ms and 22.4 to
  22.9 ms. The save itself took 0.08 to 0.19 ms in the median, and its p95 for the small page lay at
  459 to 506 ms, on the hard disk of this machine, as for 0.1.10.

### Requests in 0.1.11

The benchmark of `tests/acceptance.rs`, three runs against 0.1.10 and three against 0.1.11, in turn.

| Measurement | Samples per run | 0.1.10 median | 0.1.10 p95 | 0.1.11 median | 0.1.11 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.813 to 7.016 | 7.727 to 10.241 | 6.955 to 7.148 | 8.153 to 10.149 |
| First request of a fresh process (includes the first preparation) | 20 | 35.422 to 35.751 | 51.149 to 53.446 | 35.092 to 35.971 | 50.187 to 52.572 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.174 to 0.194 | 0.233 to 0.257 | 0.144 to 0.165 | 0.181 to 0.223 |
| Request after an edit, 7-line program | 300 | 6.441 to 6.659 | 7.567 to 9.787 | 6.388 to 6.506 | 7.433 to 8.066 |
| Request after an edit, 59-line program | 300 | 8.260 to 8.370 | 10.478 to 12.398 | 8.091 to 8.170 | 10.952 to 11.779 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.149 to 10.582 | 15.641 to 16.663 | 10.275 to 10.316 | 14.278 to 16.299 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 36.412 to 37.202 | 42.812 to 47.380 | 36.304 to 36.663 | 43.179 to 43.964 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 25.303 to 25.844 | 26.812 to 33.023 | 25.265 to 25.507 | 27.747 to 28.831 |
| Request `fib(27)`, interpreted | 30 | 32.361 to 33.369 | 34.425 to 45.572 | 33.471 to 33.782 | 34.959 to 36.104 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.602 to 0.624 | 0.610 to 0.631 | 0.608 to 0.650 | 0.617 to 0.661 |
| Request stopped by the step limit | 10 | 497.417 to 514.858 | 520.192 to 544.723 | 499.488 to 517.631 | 530.534 to 546.586 |

- **The requests of this table take as long as in 0.1.10 or less, except `fib(27)`.** A request of a
  prepared 7-line page took 0.144 to 0.165 ms in the median against 0.174 to 0.194 ms, and the
  first request after an edit of the 59-line program 8.09 to 8.17 ms against 8.26 to 8.37 ms. The
  ranges of the medians overlap for every other line, for example 6.39 to 6.51 ms against
  6.44 to 6.66 ms after an edit of the 7-line program, 36.30 to 36.66 ms against 36.41 to 37.20 ms
  after an edit of the 196-line program, and 499.5 to 517.6 ms against 497.4 to 514.9 ms at the
  step limit.
- **`fib(27)` lay higher in every run,** 33.47 to 33.78 ms against 32.36 to 33.37 ms, 1.2 to 3.4
  percent, lowest against lowest and highest against highest. Side by side, in two series of seven
  rounds, each program answered the same page on a port of its own, in turn: 0.1.10 as installed
  from crates.io, and the code of 0.1.10 and the code of 0.1.11 each built with
  `cargo install --path` from a checkout, in both series; in the second series also the code of
  0.1.10 and the code of 0.1.11 each built from a packaged crate the way crates.io builds it, and
  in the first the release build of the checkout that was measured, with 32.35 ms. The medians of the rounds were
  31.55 and 31.38 ms for the installed 0.1.10, in the first and the second series, and so it was
  faster than every build of its own code that was made here: 32.26 and 33.34 ms from the checkout
  and 32.69 ms from the packaged crate. The code of 0.1.11 took 32.43 and 32.34 ms from the checkout
  and 32.58 ms from the packaged crate. Built in the same way, 0.1.11 is as fast as 0.1.10; the
  difference follows the build, as the open work describes for two builds of one interpreter
  (`research/2026-12-04-side-by-side`).

| Measurement | Samples per run | 0.1.10 median | 0.1.10 p95 | 0.1.11 median | 0.1.11 p95 | 0.1.11 highest |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Form that stores a case: lock, new file, `sync_all`, `rename`, `sync_all` of the folder | 300 | 67.016 to 67.326 | 100.594 to 129.209 | 66.996 to 67.020 | 68.313 to 100.326 | 111.753 to 156.160 |
| Form for a case that is stored already: lock and read | 300 | 0.477 to 0.507 | 0.841 to 0.910 | 0.415 to 0.420 | 0.553 to 0.768 | 1.151 to 1.274 |
| List read from the store | 300 | 0.385 to 0.413 | 0.436 to 0.469 | 0.388 to 0.390 | 0.458 to 0.666 | 0.716 to 0.728 |

- **Storing takes as long as in 0.1.10, and a case that is stored already less:** 67.00 to
  67.02 ms against 67.02 to 67.33 ms for a new case, 0.415 to 0.420 ms against 0.477 to 0.507 ms for
  a case that is stored already, and 0.388 to 0.390 ms against 0.385 to 0.413 ms for the list.

The first request, sent a while after the address was printed, measured by the phase `pause`: 15
starts of the server with `examples/calculator.rs` per line.

| Pause before the first request | 0.1.10 median | 0.1.10 lowest and highest | 0.1.11 median | 0.1.11 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 35.7 | 33.6 to 1229.5 | 35.3 | 33.8 to 49.2 |
| 0.2 seconds | 27.3 | 25.0 to 40.1 | 27.1 | 25.4 to 41.8 |
| 0.5 seconds | 26.8 | 26.3 to 41.4 | 26.9 | 26.1 to 42.4 |
| 1.0 seconds | 27.2 | 26.4 to 40.0 | 27.2 | 26.4 to 29.2 |

- **The first request takes as long as in 0.1.10** after every pause: 35.3 ms against 35.7 ms in
  the median without a pause, and 26.9 to 27.2 ms against 26.8 to 27.3 ms after one.

### Ordinary pages in 0.1.11

The test programs of the project and the acceptance example, each as a prepared page with `x=39`
and as the same function compiled natively into the test process, timed 2,000 times per run after
300 ms of warming. The native times are in microseconds.

| Program | Lines | Steps per request, 0.1.10 | Steps per request, 0.1.11 | 0.1.10 median | 0.1.11 median | 0.1.11 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 447 | 447 | 0.167 to 0.210 | 0.144 to 0.192 | 0.164 to 0.249 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.215 to 0.254 | 0.225 to 0.265 | 0.329 to 0.368 | 0.33 to 0.34 |
| `examples/vorgaenge`, page and module | 101 | 9,957 | 9,957 | 0.332 to 0.337 | 0.334 to 0.372 | 0.385 to 0.536 | 0.49 to 0.53 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.382 to 0.428 | 0.392 to 0.395 | 0.467 to 0.651 | 1.30 to 1.34 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.375 to 0.413 | 0.386 to 0.420 | 0.571 to 0.640 | 1.66 to 1.70 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.454 to 0.461 | 0.465 to 0.531 | 0.506 to 0.745 | 1.88 to 1.89 |
| `system.rs` | 101 | 39,745 to 39,863 | 39,745 to 39,940 | 0.509 to 0.539 | 0.503 to 0.540 | 0.573 to 0.604 | 1.24 to 1.31 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.848 to 0.874 | 0.842 to 0.885 | 0.942 to 1.026 | 4.30 to 4.60 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.051 to 1.095 | 1.073 to 1.161 | 1.241 to 1.302 | 5.39 to 5.54 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.326 to 3.349 | 3.406 to 3.463 | 4.076 to 4.617 | 24.56 to 26.42 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.798 to 9.088 | 9.004 to 9.131 | 10.201 to 10.552 | 76.63 to 84.95 |

- **Nine of the eleven programs answer as fast as in 0.1.10.** Their ranges overlap, and every one
  of them executes the same number of steps as before; `system.rs` starts its `HashMap` from random
  bytes in both versions.
- **`numbers.rs` and `math.rs` lay higher in every run,** with the same steps: 0.465 to 0.531 ms
  against 0.454 to 0.461 ms, and 3.41 to 3.46 ms against 3.33 to 3.35 ms. Side by side, as for
  `fib(27)`, `math.rs` took 3.32 to 3.50 ms with the installed 0.1.10, 3.585 to 3.635 ms with the
  code of 0.1.10 from a packaged crate and 3.578 to 3.619 ms with the code of 0.1.11 built the same
  way. Built from the checkout, 0.1.11 lay 2.2 percent above 0.1.10 in the median of the rounds,
  3.600 against 3.522 ms. `integers.rs` took 9.05 to 9.96 ms with all five programs, and
  `numbers.rs` 0.570 to 0.761 ms, with no order that follows the code.

### The same call through four ways in 0.1.11

The phase `interface`, as in the section of 0.1.2: one server with `--api` and one with
`rusterpret mcp` on a folder of two pages, `examples/calculator.rs` with 8 lines and
`abstractions.rs` with 196 lines, asked through four ways by a client in Python. The phase
measures the new program only. The numbers of 0.1.10 are those of its section.

An unchanged page:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.289 to 0.349 | 0.357 to 0.373 | 0.695 to 0.884 |
| HTTP API: run | `/small` | 8 | 2000 | 0.319 to 0.380 | 0.347 to 0.398 | 0.561 to 0.626 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.343 to 0.404 | 0.420 to 0.446 | 0.581 to 0.640 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.088 to 0.110 | 0.102 to 0.180 | 0.142 to 0.251 |
| Browser: GET | `/large` | 196 | 2000 | 0.555 to 0.628 | 0.589 to 0.722 | 1.083 to 1.226 |
| HTTP API: run | `/large` | 196 | 2000 | 0.587 to 0.699 | 0.612 to 0.731 | 1.164 to 1.209 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.615 to 0.616 | 0.642 to 0.647 | 1.217 to 1.283 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.274 to 0.299 | 0.552 to 0.590 | 0.649 to 0.685 |

The first request after a change:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: save and GET | `/small` | 8 | 200 | 7.041 to 7.089 | 7.558 to 7.928 | 10.224 to 13.347 |
| HTTP API: write and run | `/small` | 8 | 200 | 7.235 to 7.515 | 7.908 to 8.445 | 10.995 to 30.355 |
| MCP over HTTP: write and run | `/small` | 8 | 200 | 7.414 to 7.491 | 7.867 to 8.527 | 11.268 to 26.066 |
| MCP over standard input: write and run | `/small` | 8 | 200 | 6.770 to 6.845 | 7.733 to 10.141 | 14.822 to 71.092 |
| Browser: save and GET | `/large` | 196 | 200 | 36.902 to 37.650 | 47.308 to 47.772 | 55.716 to 62.164 |
| HTTP API: write and run | `/large` | 196 | 200 | 37.378 to 37.854 | 45.135 to 50.819 | 51.743 to 59.869 |
| MCP over HTTP: write and run | `/large` | 196 | 200 | 37.665 to 37.893 | 48.092 to 50.864 | 53.788 to 151.778 |
| MCP over standard input: write and run | `/large` | 196 | 200 | 36.501 to 37.010 | 42.773 to 44.259 | 48.228 to 63.559 |

- **Every way takes as long as in the section of 0.1.10,** on all sixteen lines the ranges of the
  medians overlap. The first of the three runs lay higher for the large page through the browser
  and the HTTP API, 0.628 and 0.699 ms against 0.552 to 0.555 and 0.584 to 0.588 ms; the two other
  runs took 0.555 to 0.556 and 0.587 to 0.588 ms.

### The first start and the size in 0.1.11

| Measurement | 0.1.10 | 0.1.11 |
| --- | ---: | ---: |
| First start with an empty cache folder until the address is printed, three starts each, in turn | 14.40 to 14.56 s | 14.34 to 14.70 s |
| Prepared standard library in the cache folder | 104,683,038 bytes | 104,683,038 bytes |
| Release binary | 1,442,272 bytes as installed | 1,487,232 bytes |
| `cargo build --release` from a clean target directory | 7.21 s in the section of 0.1.10 | 7.75 s |
| File of the translated library functions in the cache folder | 792,072 bytes | 792,072 bytes |
| Resident memory of the server before 2,000 further preparations | 33.8 to 35.7 MiB | 33.8 to 35.8 MiB |
| Resident memory of the server after them | 33.8 to 35.7 MiB | 33.8 to 35.8 MiB |

The first starts of the two versions overlap. The prepared library is the same. The binary is 3.1
percent larger, 44,960 bytes more than 0.1.10 as installed. 0.1.11 adds the walk, the rules of
each system for a trailing slash and three calls. Over the 2,000 preparations of the benchmark the
server did not grow in either version.

### Memory with 24 pages in 0.1.11

The phase `pages`, as in the section of 0.1.4, one run per version, at 23:54.

| After | 0.1.10, server | 0.1.11, server | 0.1.10, analysis process | 0.1.11, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 26.5 MiB | 27.0 MiB |
| 24 pages, first preparation of each | 75.9 MiB | 75.9 MiB | 123.1 MiB | 124.8 MiB |
| the first edit of every page | 82.0 MiB | 82.0 MiB | 129.2 MiB | 131.2 MiB |
| the second edit of every page | 82.3 MiB | 82.3 MiB | 130.7 MiB | 134.6 MiB |

- **The server takes as much memory as in 0.1.10,** and the analysis process lies 0.5 to 3.9 MiB
  above, with one run each; its code did not change, and in 0.1.10 it lay 0.2 to 4.3 MiB below
  0.1.9 in the same way.

## 0.1.10

Measured on 2026-12-03 between 20:33 and 21:05 on the Linux machine described under 0.0.3, with
the same toolchain and after the same start of the machine as the measurements of 0.1.1 to 0.1.9.
What changed on the way of a request: a function of the library whose `#[track_caller]` exists only
for Miri no longer gets the place of its caller, the analysis reads the line of such an attribute
from the source of the toolchain, a write to standard error is checked against the two notes of
the panic hook, and a folder is listed through `/.vol` where `/proc` is missing. A first
measurement of the candidate `38ea394` at 15:47 showed every request of a prepared page slower than
in 0.1.9; its cause was found and corrected, and no number of that measurement is quoted as one of
0.1.10 (see "A prepared page that read the library at every request" in the
[changelog](CHANGELOG.md)). A second measurement, of
`664db9f` at 19:44, ran partly on a busy machine and is not quoted either.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, running since the restart of 2026-11-28 at 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 1,442,416 bytes |
| Compared with | `rusterpret` 0.1.9 as installed from crates.io, 1,422,912 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | quiet. Before every run `measure.py` waited for a load average of the last minute below 0.9, and printed the wait: 19 waits, each of which reached the threshold, the longest after 175 s. Other processes used 0.04 to 0.08 processors during every run of the benchmark. The phase `install` does not count them. Another project of the machine held back its heavy work for the window |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Everything in this section was measured with `measure.py` of the repository, with the phases
`benchmarks`, `pause`, `starts`, `interface`, `pages` and `install`, on the commit `58ec278`, whose
code is the published code, except the comparisons side by side, which say how they were measured.
Every table gives the lowest and the highest value of three runs, in milliseconds unless a column
says otherwise, except the table of the one-time setup, with one value per run, the table of the
phase `pause`, with 15 starts per line, the one with 24 pages, with one run per version, and the
comparisons side by side. The prepared libraries were dropped from the page cache before every run
of the benchmark. The phases `written`, `long` and `endurance` were not run for 0.1.10: the
analysis processes did not change in a way that keeps memory, and the numbers of `endurance` of
0.1.8 stand for them.

### A fresh installation on Linux in 0.1.10

The phase `install`, three runs, as described under 0.1.7, from the checkout at `58ec278`. Every
answer was checked for its status, its version, how it was prepared and its body, and every answer
is a line of a raw file.

| Step | Run 1 | Run 2 | Run 3 |
| --- | ---: | ---: | ---: |
| rustup, downloaded and set up | 0.7 s | 0.7 s | 0.9 s |
| The toolchain, downloaded and installed | 19.8 s | 20.1 s | 19.3 s |
| Size of the toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 7.3 s | 7.3 s | 7.5 s |
| Size of the installed command | 1,446,824 bytes | 1,446,752 bytes | 1,446,672 bytes |
| First start with an empty cache folder, until the address is printed | 14.41 s | 14.52 s | 14.48 s |
| Of it the preparation of the standard library | 14.41 s | 14.51 s | 14.47 s |
| Size of the cache folder afterwards | 105,752,416 bytes | 105,752,225 bytes | 105,752,999 bytes |
| First request after the first start, `/calculator` | 112.12 ms | 117.88 ms | 113.58 ms |

| Measurement | Samples per run | `/calculator` median | `/calculator` p95 | `/vorgaenge` median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| First request after a start of the server | 15 | 29.63 to 30.33 | 31.03 to 35.49 | 47.82 to 49.06 | 50.38 to 50.73 |
| Unchanged request of the prepared page | 2000 | 0.277 to 0.281 | 0.355 to 0.372 | 0.382 to 0.504 | 0.485 to 0.543 |
| First request after a change, from the end of the save | 200 | 6.381 to 6.510 | 9.541 to 9.943 | 22.358 to 22.874 | 23.610 to 26.861 |
| The save itself | 200 | 0.168 to 0.184 | 518.539 to 580.035 | 0.080 to 0.103 | 0.199 to 0.249 |
| From before the save to the answer | 200 | 6.596 to 6.778 | 526.273 to 591.186 | 22.476 to 23.005 | 23.762 to 30.038 |

| Measurement | Samples per run | Median | p95 |
| --- | ---: | ---: | ---: |
| Start of the server with the prepared library, until the address is printed | 30 | 5 to 6 ms | 8 to 9 ms |
| Resident memory of the server after the run | 1 | 91.2 to 92.2 MiB | |
| Resident memory of its analysis processes after the run | 1 | 151.8 to 159.9 MiB | |

What the numbers say, against the section of 0.1.9, measured earlier the same day:

- **The one-time setup takes 42 to 43 seconds on this machine,** against 42 to 45 seconds for
  0.1.9: 0.7 to 0.9 s for rustup, 19.3 to 20.1 s for the toolchain of 1.5 GB, which depends on the
  network, 7.3 to 7.5 s for the build, and 14.4 to 14.5 s for the standard library at the first
  start.
- **The first request after the first start takes 112 to 118 ms,** against 106 to 114 ms. After a
  later start of the server it takes 29.6 to 30.3 ms for the small page and 47.8 to 49.1 ms for the
  page with a module, against 30.0 to 30.4 ms and 47.3 to 48.4 ms.
- **An unchanged request takes 0.28 ms** for the small page, as in 0.1.9, and 0.38 to 0.50 ms for
  the page with a module, against 0.50 to 0.51 ms, with the client in Python.
- **The first request after a change takes 6.4 to 6.5 ms** for the small page and 22.4 to 22.9 ms
  for the page with a module, counted from the end of the save, against 6.2 to 6.4 ms and 22.2 to
  22.4 ms. The save itself took 0.08 to 0.18 ms in the median, and its p95 for the small page lay at
  519 to 580 ms, on the hard disk of this machine.

### Requests in 0.1.10

| Measurement | Samples per run | 0.1.9 median | 0.1.9 p95 | 0.1.10 median | 0.1.10 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.960 to 7.213 | 7.852 to 10.219 | 6.800 to 7.063 | 9.275 to 11.147 |
| First request of a fresh process (includes the first preparation) | 20 | 35.529 to 37.348 | 52.228 to 53.038 | 35.333 to 36.837 | 49.262 to 52.554 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.142 to 0.209 | 0.172 to 0.259 | 0.162 to 0.193 | 0.217 to 0.233 |
| Request after an edit, 7-line program | 300 | 6.437 to 6.446 | 7.921 to 9.300 | 6.357 to 6.569 | 7.310 to 9.037 |
| Request after an edit, 59-line program | 300 | 8.065 to 8.241 | 9.232 to 11.698 | 8.035 to 8.326 | 9.562 to 10.991 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.257 to 10.353 | 13.813 to 15.121 | 10.293 to 10.367 | 11.446 to 13.330 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 36.374 to 36.770 | 43.304 to 45.542 | 36.543 to 37.051 | 44.031 to 44.913 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 25.252 to 25.509 | 27.313 to 33.047 | 25.327 to 25.588 | 26.751 to 31.748 |
| Request `fib(27)`, interpreted | 30 | 33.312 to 33.483 | 34.510 to 35.196 | 33.777 to 34.277 | 35.416 to 35.482 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.579 to 0.606 | 0.589 to 0.611 | 0.570 to 0.609 | 0.578 to 0.615 |
| Request stopped by the step limit | 10 | 509.183 to 532.577 | 539.932 to 562.619 | 521.000 to 523.128 | 527.237 to 555.438 |

- **Every request of this table takes as long as in 0.1.9, except `fib(27)`.** The ranges of the
  medians overlap for every other line, for example 6.36 to 6.57 ms against 6.44 to 6.45 ms after
  an edit of the 7-line program, 36.54 to 37.05 ms against 36.37 to 36.77 ms after an edit of the
  196-line program, and 521.0 to 523.1 ms against 509.2 to 532.6 ms at the step limit.
- **`fib(27)` lay higher in every run,** 33.78 to 34.28 ms against 33.31 to 33.48 ms, 1.4 to 2.4
  percent, lowest against lowest and highest against highest. Side by side, with the code of 0.1.9
  built as 0.1.10 and three commits of 0.1.10 built in the same way, `fib(27)` took 31.7 to 32.9 ms
  with the code of 0.1.9, 31.8 to 32.6 ms with `eebaa8f`, which holds every change of 0.1.10 to the
  loop of the interpreter, 32.4 to 33.4 ms with the commit before it, and 32.2 to 32.9 ms with the
  code of the release, which differs from `eebaa8f` only in the translation (`fib-side-by-side.txt`
  in `research/2026-12-03-library-sources`). The difference moves from build to build and not with
  the code, as the open work describes for two builds of one interpreter.

| Measurement | Samples per run | 0.1.9 median | 0.1.9 p95 | 0.1.10 median | 0.1.10 p95 | 0.1.10 highest |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Form that stores a case: lock, new file, `sync_all`, `rename`, `sync_all` of the folder | 300 | 66.938 to 67.314 | 78.388 to 112.121 | 66.851 to 67.054 | 68.163 to 78.895 | 90.052 to 145.831 |
| Form for a case that is stored already: lock and read | 300 | 0.486 to 0.515 | 0.593 to 0.851 | 0.478 to 0.515 | 0.628 to 0.944 | 1.341 to 1.457 |
| List read from the store | 300 | 0.391 to 0.430 | 0.440 to 0.469 | 0.387 to 0.396 | 0.404 to 0.680 | 0.707 to 0.742 |

- **Storing takes as long as in 0.1.9,** in the same window: 66.9 to 67.1 ms against 66.9 to
  67.3 ms for a new case, 0.48 to 0.52 ms against 0.49 to 0.52 ms for a case that is stored
  already, and 0.39 to 0.40 ms against 0.39 to 0.43 ms for the list.

The first request, sent a while after the address was printed, measured by the phase `pause`: 15
starts of the server with `examples/calculator.rs` per line.

| Pause before the first request | 0.1.9 median | 0.1.9 lowest and highest | 0.1.10 median | 0.1.10 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 37.2 | 33.4 to 1133.8 | 35.5 | 34.0 to 50.7 |
| 0.2 seconds | 26.8 | 26.0 to 41.9 | 26.7 | 26.3 to 36.6 |
| 0.5 seconds | 27.0 | 26.0 to 28.2 | 26.9 | 25.8 to 42.6 |
| 1.0 seconds | 27.1 | 26.2 to 43.6 | 26.9 | 25.5 to 39.1 |

- **The first request takes as long as in 0.1.9 or less** after every pause: 35.5 ms against 37.2 ms
  in the median without a pause, and 26.7 to 26.9 ms against 26.8 to 27.1 ms after one.

### Ordinary pages in 0.1.10

The test programs of the project and the acceptance example, each as a prepared page with `x=39`
and as the same function compiled natively into the test process, timed 2,000 times per run after
300 ms of warming. The native times are in microseconds.

| Program | Lines | Steps per request, 0.1.9 | Steps per request, 0.1.10 | 0.1.9 median | 0.1.10 median | 0.1.10 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 447 | 447 | 0.162 to 0.195 | 0.144 to 0.187 | 0.164 to 0.242 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.224 to 0.264 | 0.222 to 0.254 | 0.273 to 0.333 | 0.34 to 0.35 |
| `examples/vorgaenge`, page and module | 101 | 9,957 | 9,957 | 0.333 to 0.353 | 0.331 to 0.346 | 0.546 to 0.556 | 0.50 to 0.53 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.384 to 0.427 | 0.391 to 0.434 | 0.472 to 0.489 | 1.30 to 1.38 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.370 to 0.376 | 0.378 to 0.428 | 0.613 to 0.645 | 1.62 to 1.72 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.465 to 0.487 | 0.474 to 0.513 | 0.544 to 0.566 | 1.79 to 1.94 |
| `system.rs` | 101 | 39,664 to 39,775 | 39,862 to 39,925 | 0.486 to 0.497 | 0.503 to 0.553 | 0.571 to 0.580 | 1.24 to 1.31 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.848 to 0.870 | 0.867 to 0.870 | 1.002 to 1.049 | 4.30 to 4.65 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.054 to 1.104 | 1.066 to 1.098 | 1.217 to 1.255 | 5.19 to 5.59 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.357 to 3.376 | 3.390 to 3.441 | 4.384 to 4.641 | 24.92 to 27.13 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.926 to 8.957 | 8.992 to 9.092 | 10.290 to 10.469 | 82.66 to 87.55 |

- **Seven of the eleven programs answer as fast as in 0.1.9.** Their ranges overlap, and every
  one of them executes the same number of steps as before.
- **`shapes.rs`, `math.rs` and `integers.rs` lay higher in every run,** with the same steps: 0.378
  to 0.428 ms against 0.370 to 0.376 ms, 3.39 to 3.44 ms against 3.36 to 3.38 ms, and 8.99 to 9.09
  ms against 8.93 to 8.96 ms. For `math.rs` and `integers.rs` that is 0.7 to 1.9 percent, counted as
  for `fib(27)`, the same direction as `fib(27)` and within the difference between two builds
  described there; `shapes.rs` lay 0.002 to 0.008 ms higher in two runs and 0.058 ms in one.
- **`system.rs` lay higher in every run,** 0.503 to 0.553 ms against 0.486 to 0.497 ms. Its
  `HashMap` starts from random bytes in both versions, and in every run of 0.1.10 it executed 87 to
  261 steps more than in the runs of 0.1.9.
- **The candidate `38ea394` took 0.18 to 0.69 ms longer** for nine of these programs, and the cause
  is corrected. Side by side, the page `numbers.rs` of 35,693 steps:

| Program | Median of a round, lowest | Median of a round, highest |
| --- | ---: | ---: |
| `99000d0`, the code of 0.1.9 | 0.568 | 0.718 |
| `6ee3bd3`, the correction of the place of a panic | 1.019 | 1.087 |
| `662a14a`, a later candidate | 0.958 | 1.150 |
| `fa1d51d`, the first correction, by the place of a file | 0.555 | 0.736 |
| `9a3a1d5`, the correction by origin | 0.573 | 0.791 |

Each program served the page on a port of its own and was asked 300 times per round in turn, five
to seven rounds, after 20 requests of warming, on a machine on which other projects held a load
average of 11 to 17. `strace` showed the reason: each request of `6ee3bd3` opened 13 sources of
the library with 1,057,755 bytes, and each request of the corrections opened none
(`research/2026-12-03-library-sources`).

### The same call through four ways in 0.1.10

The phase `interface`, as in the section of 0.1.2: one server with `--api` and one with
`rusterpret mcp` on a folder of two pages, `examples/calculator.rs` with 8 lines and
`abstractions.rs` with 196 lines, asked through four ways by a client in Python. The phase
measures the new program only. The numbers of 0.1.9 are those of its section, measured earlier the
same day.

An unchanged page:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.296 to 0.350 | 0.375 to 0.388 | 0.864 to 1.029 |
| HTTP API: run | `/small` | 8 | 2000 | 0.379 to 0.381 | 0.395 to 0.398 | 0.570 to 0.620 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.402 to 0.404 | 0.417 to 0.421 | 0.551 to 0.569 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.088 to 0.104 | 0.111 to 0.181 | 0.170 to 0.252 |
| Browser: GET | `/large` | 196 | 2000 | 0.552 to 0.555 | 0.578 to 0.603 | 1.139 to 1.211 |
| HTTP API: run | `/large` | 196 | 2000 | 0.584 to 0.588 | 0.613 to 0.614 | 1.264 to 1.326 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.613 to 0.616 | 0.635 to 0.644 | 1.164 to 1.383 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.291 to 0.300 | 0.305 to 0.658 | 0.651 to 0.749 |

The first request after a change:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: save and GET | `/small` | 8 | 200 | 7.050 to 7.103 | 8.122 to 8.545 | 10.003 to 37.061 |
| HTTP API: write and run | `/small` | 8 | 200 | 7.474 to 7.529 | 8.094 to 8.615 | 11.118 to 42.154 |
| MCP over HTTP: write and run | `/small` | 8 | 200 | 7.472 to 7.555 | 8.032 to 8.728 | 10.941 to 32.499 |
| MCP over standard input: write and run | `/small` | 8 | 200 | 6.761 to 6.789 | 7.785 to 8.512 | 10.451 to 60.013 |
| Browser: save and GET | `/large` | 196 | 200 | 37.182 to 37.552 | 43.677 to 45.712 | 50.127 to 57.470 |
| HTTP API: write and run | `/large` | 196 | 200 | 37.424 to 37.761 | 43.896 to 50.685 | 53.050 to 298.873 |
| MCP over HTTP: write and run | `/large` | 196 | 200 | 37.461 to 37.904 | 45.366 to 48.624 | 52.483 to 97.615 |
| MCP over standard input: write and run | `/large` | 196 | 200 | 36.989 to 37.061 | 42.944 to 44.471 | 51.136 to 149.608 |

- **An unchanged page takes as long as in the section of 0.1.9 through every way but one.** The
  medians overlap on seven of the eight lines, for example 0.552 to 0.555 ms against 0.555 to
  0.626 ms as a browser asks for the large page. The HTTP API took 0.379 to 0.381 ms for the small
  page against 0.307 to 0.325 ms, the value of the section of 0.1.8 again.
- **After a change, four of the eight lines lie higher,** by 0.2 to 0.6 ms between the middles of
  their ranges: the small page through the browser, 7.05 to 7.10 ms against 6.78 to 6.90 ms, and
  through the HTTP API, and the large page through the HTTP API, 37.42 to 37.76 ms against 36.67 to
  37.32 ms, and through MCP over standard input. The section of 0.1.9 was measured eight
  hours earlier. The benchmark, which runs both versions in turn, finds the first request after an
  edit of the 7-line program and of the 196-line program as fast as in 0.1.9.

### The first start and the size in 0.1.10

| Measurement | 0.1.9 | 0.1.10 |
| --- | ---: | ---: |
| First start with an empty cache folder until the address is printed, three starts each, in turn | 14.13 to 14.83 s | 14.51 to 14.76 s |
| Prepared standard library in the cache folder | 104,683,038 bytes | 104,683,038 bytes |
| Release binary | 1,422,912 bytes as installed | 1,442,416 bytes |
| `cargo build --release` from a clean target directory | 7.34 s in the section of 0.1.9 | 7.21 s |
| File of the translated library functions in the cache folder | 787,551 bytes | 792,072 bytes |
| Resident memory of the server before 2,000 further preparations | 33.9 to 34.0 MiB | 33.8 to 35.7 MiB |
| Resident memory of the server after them | 33.9 to 34.0 MiB | 33.8 to 35.7 MiB |

The first starts of the two versions overlap. The prepared library is the same. The binary is 1.4
percent larger, 19,504 bytes more than 0.1.9 as installed. The file of the translated library
functions is 4,521 bytes larger: it keeps the answer of the check of `track_caller` for every
function of the library it holds. Over the 2,000 preparations of the benchmark the server did not
grow in either version.

### Memory with 24 pages in 0.1.10

The phase `pages`, as in the section of 0.1.4, one run per version, at 21:00.

| After | 0.1.9, server | 0.1.10, server | 0.1.9, analysis process | 0.1.10, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 26.7 MiB | 26.5 MiB |
| 24 pages, first preparation of each | 76.0 MiB | 75.9 MiB | 124.9 MiB | 120.6 MiB |
| the first edit of every page | 82.4 MiB | 82.0 MiB | 132.9 MiB | 130.3 MiB |
| the second edit of every page | 82.7 MiB | 82.3 MiB | 135.0 MiB | 134.1 MiB |

- **The server takes as much memory as in 0.1.9, 0.4 MiB less at most,** and the analysis process
  lies 0.2 to 4.3 MiB below, with one run each.

## 0.1.9

Measured on 2026-12-03 between 12:32 and 13:01 on the Linux machine described under 0.0.3, with
the same toolchain and after the same start of the machine as the measurements of 0.1.1 to 0.1.8.
What changed on the way of a request: the interpreter answers more calls of the C library for
files, the files of a request know which descriptors share a lock and which listings are open, and
a wait for a lock tries again with pauses. The preparation and the analysis processes did not
change. A first measurement of the candidate `703bb68` at noon showed the interpreter slower than
0.1.8; its cause was found and corrected, and no number of that measurement is quoted as one of
0.1.9 (see "An instruction slower by the layout of an error").

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, running since the restart of 2026-11-28 at 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 1,424,224 bytes |
| Compared with | `rusterpret` 0.1.8 as installed from crates.io, 1,366,816 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | quiet. Before every run `measure.py` waited for a load average of the last minute below 0.9, and printed the wait: 19 waits, each of which reached the threshold, the longest after 55 s. Other processes used 0.03 to 0.17 processors during every run that counts them, 0.17 in one run of 0.1.8 and at most 0.05 in every other, so no run was repeated. The phase `install` does not count them. Another project of the machine had agreed to hold back its heavy work for the window |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Everything in this section was measured with `measure.py` of the repository, with the phases
`benchmarks`, `pause`, `starts`, `interface`, `pages` and `install`, on the commit `1e71aea`, whose
code is the published code but for a check that runs only when the program is compiled, except the
comparisons side by side, which say how they were measured. Every table gives the lowest and the
highest value of three runs, in milliseconds unless a column says otherwise, except the table of the
one-time setup, with one value per run, the table of the phase `pause`, with 15 starts per line, the
one with 24 pages, with one run per version, and the comparisons side by side. The prepared
libraries were dropped from the page cache before every run of the benchmark. The phases
`written`, `long` and `endurance` were not run for 0.1.9: the preparation and the analysis
processes did not change, and the numbers of `endurance` of 0.1.8 stand for them. `written` and
`long` were not run for 0.1.8 either.

### A fresh installation on Linux in 0.1.9

The phase `install`, three runs, as described under 0.1.7, from the checkout at `1e71aea`. Every
answer was checked for its status, its version, how it was prepared and its body, and every answer
is a line of a raw file.

| Step | Run 1 | Run 2 | Run 3 |
| --- | ---: | ---: | ---: |
| rustup, downloaded and set up | 0.7 s | 0.7 s | 0.6 s |
| The toolchain, downloaded and installed | 22.3 s | 20.8 s | 19.7 s |
| Size of the toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 7.2 s | 7.3 s | 7.4 s |
| Size of the installed command | 1,428,488 bytes | 1,428,448 bytes | 1,428,496 bytes |
| First start with an empty cache folder, until the address is printed | 14.42 s | 14.54 s | 14.47 s |
| Of it the preparation of the standard library | 14.41 s | 14.54 s | 14.46 s |
| Size of the cache folder afterwards | 105,752,958 bytes | 105,752,708 bytes | 105,752,446 bytes |
| First request after the first start, `/calculator` | 105.98 ms | 114.45 ms | 112.17 ms |

| Measurement | Samples per run | `/calculator` median | `/calculator` p95 | `/vorgaenge` median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| First request after a start of the server | 15 | 30.04 to 30.37 | 31.90 to 36.16 | 47.31 to 48.42 | 48.94 to 51.93 |
| Unchanged request of the prepared page | 2000 | 0.280 to 0.292 | 0.350 to 0.371 | 0.496 to 0.506 | 0.527 to 0.537 |
| First request after a change, from the end of the save | 200 | 6.217 to 6.377 | 9.406 to 10.720 | 22.180 to 22.419 | 23.364 to 23.857 |
| The save itself | 200 | 0.156 to 0.165 | 433.291 to 570.521 | 0.079 to 0.145 | 0.172 to 0.193 |
| From before the save to the answer | 200 | 6.414 to 6.566 | 441.128 to 579.393 | 22.297 to 22.570 | 23.587 to 24.018 |

| Measurement | Samples per run | Median | p95 |
| --- | ---: | ---: | ---: |
| Start of the server with the prepared library, until the address is printed | 30 | 5 ms | 8 to 9 ms |
| Resident memory of the server after the run | 1 | 92.2 to 92.3 MiB | |
| Resident memory of its analysis processes after the run | 1 | 158.2 to 162.5 MiB | |

What the numbers say, against the section of 0.1.8, measured two days before:

- **The one-time setup takes 42 to 45 seconds on this machine,** against 39 to 43 seconds for
  0.1.8: 0.6 to 0.7 s for rustup, 19.7 to 22.3 s for the toolchain of 1.5 GB, which depends on the
  network, 7.2 to 7.4 s for the build, and 14.4 to 14.5 s for the standard library at the first
  start.
- **The first request after the first start takes 106 to 114 ms,** against 109 to 123 ms. After a
  later start of the server it takes 30.0 to 30.4 ms for the small page and 47.3 to 48.4 ms for the
  page with a module, against 29.3 to 30.1 ms and 47.1 to 47.5 ms.
- **An unchanged request takes 0.28 to 0.29 ms** for the small page, as in 0.1.8, and 0.50 to
  0.51 ms for the page with a module, against 0.39 to 0.51 ms, with the client in Python.
- **The first request after a change takes 6.2 to 6.4 ms** for the small page and 22.2 to 22.4 ms
  for the page with a module, counted from the end of the save, against 5.9 to 6.3 ms and 22.2 to
  22.6 ms. The save itself took 0.08 to 0.17 ms in the median, and its p95 for the small page lay at
  433 to 571 ms, on the hard disk of this machine.

### Requests in 0.1.9

| Measurement | Samples per run | 0.1.8 median | 0.1.8 p95 | 0.1.9 median | 0.1.9 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.733 to 6.820 | 7.171 to 9.823 | 6.720 to 7.008 | 7.478 to 10.813 |
| First request of a fresh process (includes the first preparation) | 20 | 34.731 to 35.226 | 45.202 to 51.365 | 34.977 to 35.375 | 37.480 to 52.312 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.144 to 0.199 | 0.177 to 0.224 | 0.168 to 0.193 | 0.217 to 0.232 |
| Request after an edit, 7-line program | 300 | 6.492 to 6.614 | 7.810 to 14.587 | 6.403 to 6.520 | 7.413 to 8.813 |
| Request after an edit, 59-line program | 300 | 8.126 to 8.218 | 9.123 to 10.585 | 8.110 to 8.163 | 10.133 to 11.314 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.288 to 10.417 | 11.717 to 25.147 | 10.116 to 10.334 | 15.307 to 15.434 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 36.450 to 36.778 | 43.663 to 46.761 | 36.222 to 36.738 | 42.871 to 43.634 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 25.140 to 25.334 | 27.044 to 28.458 | 25.154 to 25.351 | 26.744 to 27.524 |
| Request `fib(27)`, interpreted | 30 | 33.276 to 33.848 | 34.539 to 36.025 | 33.329 to 33.600 | 34.284 to 35.168 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.605 to 0.661 | 0.608 to 0.668 | 0.563 to 0.625 | 0.577 to 0.634 |
| Request stopped by the step limit | 10 | 517.379 to 520.444 | 527.925 to 548.396 | 513.697 to 521.112 | 523.942 to 537.269 |

- **Every request of this table takes as long as in 0.1.8.** The ranges of the medians overlap
  for every line, for example 6.40 to 6.52 ms against 6.49 to 6.61 ms after an edit of the 7-line
  program, 33.33 to 33.60 ms against 33.28 to 33.85 ms for `fib(27)`, and 513.7 to 521.1 ms
  against 517.4 to 520.4 ms at the step limit. The benchmark reported 190.1 to 191.8 million steps
  per second for 0.1.9 and 188.6 to 192.0 million for 0.1.8.

| Measurement | Samples per run | 0.1.8 median | 0.1.8 p95 | 0.1.9 median | 0.1.9 p95 | 0.1.9 highest |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Form that stores a case: lock, new file, `sync_all`, `rename`, `sync_all` of the folder | 300 | 78.003 to 78.123 | 78.977 to 88.991 | 77.318 to 78.038 | 78.912 to 79.062 | 100.631 to 133.786 |
| Form for a case that is stored already: lock and read | 300 | 0.472 to 0.509 | 0.667 to 0.907 | 0.476 to 0.501 | 0.863 to 0.902 | 1.122 to 1.317 |
| List read from the store | 300 | 0.388 to 0.408 | 0.406 to 0.450 | 0.391 to 0.408 | 0.417 to 0.482 | 0.720 to 0.767 |

- **Storing takes as long as in 0.1.8,** in the same window. Storing a case took 77 to 78 ms in both
  versions on 2026-12-03, where the section of 0.1.8 had 56 to 67 ms two days before: the time is
  that of `sync_all` on the hard disk of this machine.

The first request, sent a while after the address was printed, measured by the phase `pause`: 15
starts of the server with `examples/calculator.rs` per line.

| Pause before the first request | 0.1.8 median | 0.1.8 lowest and highest | 0.1.9 median | 0.1.9 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 40.9 | 33.9 to 1109.5 | 35.9 | 33.8 to 52.1 |
| 0.2 seconds | 26.6 | 25.3 to 38.1 | 26.6 | 24.9 to 42.3 |
| 0.5 seconds | 27.4 | 26.0 to 42.8 | 27.2 | 25.8 to 41.3 |
| 1.0 seconds | 27.0 | 26.4 to 36.6 | 27.2 | 26.2 to 27.8 |

### Ordinary pages in 0.1.9

The test programs of the project and the acceptance example, each as a prepared page with `x=39`
and as the same function compiled natively into the test process, timed 2,000 times per run after
300 ms of warming. The native times are in microseconds.

| Program | Lines | Steps per request, 0.1.8 | Steps per request, 0.1.9 | 0.1.8 median | 0.1.9 median | 0.1.9 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 447 | 447 | 0.164 to 0.198 | 0.161 to 0.166 | 0.189 to 0.227 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.217 to 0.231 | 0.222 to 0.228 | 0.330 to 0.336 | 0.31 to 0.36 |
| `examples/vorgaenge`, page and module | 101 | 9,957 | 9,957 | 0.312 to 0.343 | 0.317 to 0.358 | 0.365 to 0.539 | 0.49 to 0.51 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.376 to 0.384 | 0.380 to 0.386 | 0.460 to 0.624 | 1.27 to 1.36 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.371 to 0.377 | 0.375 to 0.421 | 0.455 to 0.631 | 1.58 to 1.68 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.454 to 0.462 | 0.462 to 0.472 | 0.511 to 0.663 | 1.78 to 1.90 |
| `system.rs` | 101 | 39,664 to 39,925 | 39,755 to 39,937 | 0.484 to 0.525 | 0.485 to 0.531 | 0.553 to 0.575 | 1.23 to 1.29 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.817 to 0.840 | 0.824 to 0.864 | 0.966 to 1.012 | 4.41 to 4.59 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.036 to 1.051 | 1.062 to 1.105 | 1.178 to 1.234 | 5.37 to 5.66 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.235 to 3.362 | 3.316 to 3.433 | 3.992 to 4.609 | 25.63 to 26.47 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.719 to 9.211 | 8.723 to 9.092 | 10.052 to 10.360 | 74.86 to 86.94 |

- **Ten of the eleven programs answer as fast as in 0.1.8.** Their ranges overlap, and every one
  of them executes the same number of steps as before, except `system.rs`, whose `HashMap` starts
  from random bytes in both versions.
- **`collections.rs` lay higher in every run,** 1.062 to 1.105 ms against 1.036 to 1.051 ms, with
  the same steps. Side by side the two versions took the same time: `research/2026-12-03-fault/page.py`
  served the page with 0.1.8 and 0.1.9 on three ports, 0.1.8 twice, and asked each 300 times per
  round in turn, seven rounds, at a load average of about 1. The medians of the rounds lay at 1.17
  to 1.35 ms and 1.25 to 1.32 ms for the two servers of 0.1.8 and at 1.16 to 1.32 ms for 0.1.9
  (`collections-1.txt` there).

### An instruction slower by the layout of an error

The first measurement, of the candidate `703bb68` at noon, found `fib(27)` at 35.0 to 35.5 ms
against 33.3 to 34.3 ms for 0.1.8, and the step limit at 539 to 545 ms against 508 to 525 ms, in
every run. `research/2026-12-03-fault/fib.py` then served `fib(27)` with six programs side by side
on six ports and asked each 40 times per round in turn, seven rounds, after 20 requests of warming,
at a load average of 0.4 to 1.1 (`fib-1.txt` there). The medians of the rounds, in ms:

| Program | Lowest | Highest |
| --- | ---: | ---: |
| 0.1.8 as installed from crates.io | 31.476 | 32.044 |
| 0.1.8 built with `cargo install --path` from its source | 31.435 | 32.303 |
| `703bb68`, built in the same way | 35.179 | 35.410 |
| `703bb68` with `#[inline(never)]` on the function that answers calls of the system | 35.102 | 35.485 |
| `703bb68` with `Fault::Waited(String)` instead of `Fault::Waited(String, u64)` | 31.438 | 31.840 |
| `1e71aea`, the release build of the checkout | 31.528 | 32.172 |

`Fault` is the error every instruction of the interpreter can return, and every instruction checks
whether it got one. With the variant `Waited(String, u64)` the type kept its size of 32 bytes, but
the compiler kept the kind of the error in a niche of an 8-byte field instead of a tag of 4 bytes of
its own: `research/2026-12-03-fault/layout.rs` shows the `i32` of the variant `Exit` at byte 8 with
two fields and at byte 4 with one (`layout.txt` there). With one field the instruction is as fast
as in 0.1.8. `Fault::LAID_OUT` now holds that layout when the program is compiled.

### The same call through four ways in 0.1.9

The phase `interface`, as in the section of 0.1.2: one server with `--api` and one with
`rusterpret mcp` on a folder of two pages, `examples/calculator.rs` with 8 lines and
`abstractions.rs` with 196 lines, asked through four ways by a client in Python. The phase
measures the new program only. The numbers of 0.1.8 are those of its section, measured two days
before.

An unchanged page:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.281 to 0.389 | 0.387 to 0.418 | 0.856 to 0.896 |
| HTTP API: run | `/small` | 8 | 2000 | 0.307 to 0.325 | 0.334 to 0.438 | 0.514 to 0.539 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.339 to 0.405 | 0.376 to 0.454 | 0.550 to 0.602 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.087 to 0.110 | 0.095 to 0.187 | 0.146 to 0.274 |
| Browser: GET | `/large` | 196 | 2000 | 0.555 to 0.626 | 0.584 to 0.656 | 0.992 to 1.707 |
| HTTP API: run | `/large` | 196 | 2000 | 0.586 to 0.670 | 0.613 to 0.718 | 1.107 to 1.391 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.611 to 0.645 | 0.643 to 0.731 | 1.111 to 2.648 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.285 to 0.296 | 0.296 to 0.485 | 0.383 to 0.571 |

The first request after a change:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: save and GET | `/small` | 8 | 200 | 6.779 to 6.904 | 7.240 to 8.821 | 14.269 to 73.160 |
| HTTP API: write and run | `/small` | 8 | 200 | 7.242 to 7.386 | 7.830 to 8.030 | 10.976 to 56.541 |
| MCP over HTTP: write and run | `/small` | 8 | 200 | 7.187 to 7.499 | 7.582 to 8.356 | 9.359 to 28.877 |
| MCP over standard input: write and run | `/small` | 8 | 200 | 6.725 to 6.761 | 7.705 to 9.628 | 13.150 to 38.608 |
| Browser: save and GET | `/large` | 196 | 200 | 36.832 to 37.496 | 43.643 to 45.363 | 51.184 to 54.019 |
| HTTP API: write and run | `/large` | 196 | 200 | 36.674 to 37.315 | 44.156 to 44.984 | 51.456 to 56.933 |
| MCP over HTTP: write and run | `/large` | 196 | 200 | 37.289 to 37.640 | 45.228 to 49.579 | 51.434 to 52.103 |
| MCP over standard input: write and run | `/large` | 196 | 200 | 36.668 to 36.741 | 42.043 to 43.184 | 45.564 to 55.410 |

- **Every way takes as long as in the section of 0.1.8, or less.** The medians overlap on 14 of
  the 16 lines, for example 0.087 to 0.110 ms against 0.102 to 0.107 ms through MCP over standard
  input for the small page, and 36.83 to 37.50 ms against 36.90 to 37.36 ms as a browser asks for
  the large page after a change. Two lines lie lower: the HTTP API for the small unchanged page,
  0.307 to 0.325 ms against 0.379 to 0.380 ms, and the browser for the small page after a change,
  6.78 to 6.90 ms against 6.98 to 7.02 ms.

### The first start and the size in 0.1.9

| Measurement | 0.1.8 | 0.1.9 |
| --- | ---: | ---: |
| First start with an empty cache folder until the address is printed, three starts each, in turn | 14.10 to 14.60 s | 13.98 to 14.73 s |
| Prepared standard library in the cache folder | 104,683,038 bytes | 104,683,038 bytes |
| Release binary | 1,366,728 bytes in the checkout, 1,366,816 bytes as installed | 1,424,224 bytes |
| `cargo build --release` from a clean target directory | 6.62 to 13.08 s in the section of 0.1.8 | 7.34 s |
| File of the translated library functions in the cache folder | 787,551 bytes | 787,551 bytes |
| Resident memory of the server before 2,000 further preparations | 33.8 to 33.9 MiB | 33.9 to 35.7 MiB |
| Resident memory of the server after them | 33.8 to 33.9 MiB | 33.9 to 35.7 MiB |

The first starts of the two versions overlap, in pairs 0.06 s longer, 0.30 s shorter and 0.13 s
longer. The prepared library is the same. The binary is 4.2 percent larger, 57,496 bytes more than
the build of 0.1.8 in its checkout. The final code adds `Fault::LAID_OUT`, a check that runs when
the program is compiled, and builds to 1,424,248 bytes, 24 more. Over the 2,000 preparations of the
benchmark the server did not grow in either version.

### Memory with 24 pages in 0.1.9

The phase `pages`, as in the section of 0.1.4, one run per version, at 12:55.

| After | 0.1.8, server | 0.1.9, server | 0.1.8, analysis process | 0.1.9, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 26.9 MiB | 26.1 MiB |
| 24 pages, first preparation of each | 76.0 MiB | 76.0 MiB | 112.8 MiB | 123.9 MiB |
| the first edit of every page | 82.4 MiB | 82.4 MiB | 127.5 MiB | 132.6 MiB |
| the second edit of every page | 82.7 MiB | 82.7 MiB | 128.9 MiB | 133.2 MiB |

- **The server takes exactly as much memory as in 0.1.8.** The analysis process, which did not
  change, lies 0.8 MiB below and up to 11.1 MiB above, with one run each; in the section of 0.1.8
  the same program had 116.9, 134.4 and 135.2 MiB at the last three lines.

## 0.1.8

Measured on 2026-12-01 between 23:01 and 23:58 on the Linux machine described under 0.0.3, with
the same toolchain and after the same start of the machine as the measurements of 0.1.1 to 0.1.7.
What changed on the way of a request: the server compares an address with the canonical path of the
file it found and, outside macOS, asks for the name of every part with upper and lower case letters
swapped; a request through a link or in another spelling reads the folders on its way. And the
files of a request know the address and the log of the server, to say when a request waits for a
lock. The interpreter, the preparation and the analysis processes did not change.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, running since the restart of 2026-11-28 at 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 1,366,728 bytes |
| Compared with | `rusterpret` 0.1.7 as installed from crates.io, 1,359,928 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | quiet. Before every run `measure.py` waited for a load average of the last minute below 0.9, and printed the wait: 22 waits, each of which reached the threshold, the longest after 105 s. Other processes used 0.03 to 0.06 processors during every run that counts them, so no run was repeated. The phase `install` does not count them; its runs started at a load average of 0.87 to 0.89. Another project of the machine held back its own work for this window |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Everything in this section was measured with `measure.py` of the repository, with the phases
`benchmarks`, `pause`, `starts`, `interface`, `endurance`, `pages` and `install`, on the commit
`39cb19e`, whose code is the published code, except the comparison under "The spelling of an
address, side by side", which says how it was measured. Every table gives the lowest and the highest
value of three runs, in milliseconds unless a column says otherwise, except the table of the
one-time setup, with one value per run, the table of the phase `pause`, with 15 starts per line,
the one with 24 pages, with one run per version, and the comparisons side by side. The prepared
libraries were dropped from the page cache before every run of the benchmark and of `endurance`.
The phases `written` and `long` were not run for 0.1.8.

### A fresh installation on Linux in 0.1.8

The phase `install`, three runs, as described under 0.1.7, from the checkout at `39cb19e`. Every
answer was checked for its status, its version, how it was prepared and its body, and every answer
is a line of a raw file.

| Step | Run 1 | Run 2 | Run 3 |
| --- | ---: | ---: | ---: |
| rustup, downloaded and set up | 0.6 s | 0.6 s | 0.6 s |
| The toolchain, downloaded and installed | 21.5 s | 17.7 s | 20.2 s |
| Size of the toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 6.8 s | 6.6 s | 6.8 s |
| Size of the installed command | 1,371,008 bytes | 1,370,992 bytes | 1,371,064 bytes |
| First start with an empty cache folder, until the address is printed | 14.36 s | 14.46 s | 14.29 s |
| Of it the preparation of the standard library | 14.35 s | 14.45 s | 14.29 s |
| Size of the cache folder afterwards | 105,749,054 bytes | 105,748,803 bytes | 105,749,222 bytes |
| First request after the first start, `/calculator` | 122.66 ms | 109.12 ms | 111.34 ms |

| Measurement | Samples per run | `/calculator` median | `/calculator` p95 | `/vorgaenge` median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| First request after a start of the server | 15 | 29.30 to 30.12 | 31.44 to 41.79 | 47.05 to 47.54 | 50.78 to 54.33 |
| Unchanged request of the prepared page | 2000 | 0.282 to 0.291 | 0.350 to 0.383 | 0.387 to 0.505 | 0.466 to 0.541 |
| First request after a change, from the end of the save | 200 | 5.903 to 6.338 | 7.136 to 10.132 | 22.206 to 22.633 | 23.379 to 30.779 |
| The save itself | 200 | 0.075 to 0.176 | 0.138 to 488.434 | 0.081 to 0.165 | 0.183 to 201.361 |
| From before the save to the answer | 200 | 6.012 to 6.560 | 7.554 to 499.004 | 22.312 to 22.839 | 23.594 to 224.896 |

| Measurement | Samples per run | Median | p95 |
| --- | ---: | ---: | ---: |
| Start of the server with the prepared library, until the address is printed | 30 | 5 ms | 8 to 9 ms |
| Resident memory of the server after the run | 1 | 92.1 to 92.2 MiB | |
| Resident memory of its analysis processes after the run | 1 | 156.4 to 161.7 MiB | |

What the numbers say:

- **The one-time setup takes 39 to 43 seconds on this machine,** against 41 to 44 seconds for
  0.1.7: 0.6 s for rustup, 18 to 22 s for the toolchain of 1.5 GB, which depends on the network,
  6.6 to 6.8 s for the build, and 14.3 to 14.5 s for the standard library at the first start.
- **The first request after the first start takes 109 to 123 ms,** against 106 to 111 ms for
  0.1.7. After a later start of the server it takes 29.3 to 30.1 ms for the small page and 47.1 to
  47.5 ms for the page with a module, against 29.3 to 29.7 ms and 46.9 to 47.2 ms.
- **An unchanged request takes 0.28 to 0.29 ms** for the small page and 0.39 to 0.51 ms for the
  page with a module, with the client in Python, as in 0.1.7.
- **The first request after a change takes 5.9 to 6.3 ms** for the small page and 22.2 to 22.6 ms
  for the page with a module, counted from the end of the save, with a p95 of at most 10.1 ms and
  30.8 ms, as in 0.1.7. The save itself took 0.08 to 0.18 ms in the median. 131 of the 1,200 saves
  took more than 10 ms, the longest 1,131 ms, on the hard disk of this machine, as in 0.1.7.

### Requests in 0.1.8

| Measurement | Samples per run | 0.1.7 median | 0.1.7 p95 | 0.1.8 median | 0.1.8 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.706 to 6.938 | 7.486 to 10.865 | 6.733 to 6.852 | 8.451 to 11.044 |
| First request of a fresh process (includes the first preparation) | 20 | 34.917 to 35.418 | 48.471 to 51.261 | 34.633 to 35.809 | 50.753 to 55.708 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.144 to 0.209 | 0.189 to 0.247 | 0.149 to 0.199 | 0.191 to 0.241 |
| Request after an edit, 7-line program | 300 | 6.353 to 6.434 | 7.455 to 8.378 | 6.381 to 6.568 | 7.809 to 8.655 |
| Request after an edit, 59-line program | 300 | 8.028 to 8.234 | 8.968 to 11.307 | 8.004 to 8.263 | 8.951 to 10.003 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.066 to 10.480 | 11.876 to 14.833 | 10.124 to 10.283 | 11.685 to 16.026 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 36.286 to 36.561 | 42.338 to 44.365 | 36.212 to 36.876 | 44.562 to 45.465 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 24.836 to 25.427 | 26.618 to 32.474 | 25.135 to 25.191 | 26.426 to 34.182 |
| Request `fib(27)`, interpreted | 30 | 33.840 to 34.278 | 35.483 to 37.331 | 33.279 to 34.172 | 34.670 to 42.667 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.555 to 0.606 | 0.567 to 0.614 | 0.576 to 0.634 | 0.590 to 0.662 |
| Request stopped by the step limit | 10 | 511.731 to 525.237 | 524.219 to 537.549 | 511.148 to 514.921 | 526.856 to 536.564 |

What the numbers say:

- **Every request of this table takes as long as in 0.1.7.** The ranges of the medians overlap
  for every line, for example 6.38 to 6.57 ms against 6.35 to 6.43 ms after an edit of the
  7-line program, 36.21 to 36.88 ms against 36.29 to 36.56 ms for 196 lines, and 0.149 to 0.199 ms
  against 0.144 to 0.209 ms on a reused version. The benchmark reported 187.1 to 190.8 million
  steps per second for 0.1.8 and 186.4 to 191.9 million for 0.1.7.

| Measurement | Samples per run | 0.1.7 median | 0.1.7 p95 | 0.1.8 median | 0.1.8 p95 | 0.1.8 highest |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Form that stores a case: lock, new file, `sync_all`, `rename`, `sync_all` of the folder | 300 | 56.482 to 66.943 | 67.926 to 68.369 | 56.027 to 66.803 | 68.303 to 78.378 | 100.439 to 235.154 |
| Form for a case that is stored already: lock and read | 300 | 0.489 to 0.512 | 0.596 to 0.858 | 0.500 to 0.539 | 0.848 to 0.941 | 1.199 to 1.228 |
| List read from the store | 300 | 0.384 to 0.404 | 0.442 to 0.473 | 0.407 to 0.436 | 0.452 to 0.623 | 0.490 to 0.766 |

- **One line of the store lay higher in every run:** the list read from the store, 0.407 to
  0.436 ms against 0.384 to 0.404 ms. Side by side, the same page answered in the same time in both
  versions (see "The spelling of an address, side by side"). Storing a case and a case that is
  stored already overlap.

The first request, sent a while after the address was printed, measured by the phase `pause`: 15
starts of the server with `examples/calculator.rs` per line.

| Pause before the first request | 0.1.7 median | 0.1.7 lowest and highest | 0.1.8 median | 0.1.8 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 36.4 | 33.4 to 1037.6 | 34.3 | 33.3 to 50.8 |
| 0.2 seconds | 27.1 | 26.0 to 36.7 | 27.0 | 25.2 to 42.8 |
| 0.5 seconds | 27.1 | 25.3 to 28.4 | 27.3 | 26.0 to 42.2 |
| 1.0 seconds | 26.9 | 25.3 to 42.2 | 26.6 | 25.4 to 43.9 |

### Ordinary pages in 0.1.8

The test programs of the project and the acceptance example, each as a prepared page with `x=39`
and as the same function compiled natively into the test process, timed 2,000 times per run after
300 ms of warming. The native times are in microseconds.

| Program | Lines | Steps per request, 0.1.7 | Steps per request, 0.1.8 | 0.1.7 median | 0.1.8 median | 0.1.8 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 447 | 447 | 0.141 to 0.163 | 0.142 to 0.180 | 0.164 to 0.215 | 0.03 to 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.225 to 0.231 | 0.221 to 0.229 | 0.248 to 0.335 | 0.34 to 0.35 |
| `examples/vorgaenge`, page and module | 101 | 9,957 | 9,957 | 0.322 to 0.332 | 0.310 to 0.357 | 0.359 to 0.554 | 0.49 to 0.52 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.375 to 0.387 | 0.366 to 0.387 | 0.446 to 0.628 | 1.29 to 1.38 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.370 to 0.381 | 0.371 to 0.373 | 0.421 to 0.617 | 1.67 to 1.73 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.466 to 0.469 | 0.463 to 0.469 | 0.505 to 0.532 | 1.82 to 1.95 |
| `system.rs` | 101 | 39,743 to 39,915 | 39,775 to 39,848 | 0.499 to 0.505 | 0.490 to 0.530 | 0.531 to 0.565 | 1.27 to 1.31 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.849 to 0.857 | 0.823 to 0.864 | 0.904 to 0.996 | 4.36 to 4.69 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.069 to 1.114 | 1.047 to 1.086 | 1.075 to 1.235 | 5.32 to 5.64 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.405 to 3.455 | 3.309 to 3.335 | 3.695 to 4.621 | 24.90 to 26.75 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.996 to 9.123 | 8.711 to 8.862 | 9.784 to 9.989 | 79.37 to 82.53 |

- **Nine of the eleven programs answer as fast as in 0.1.7.** Their ranges overlap, and every one
  of them executes the same number of steps as before, except `system.rs`, whose `HashMap` starts
  from random bytes in both versions.
- **Two programs are faster in every run,** comparing the bounds of the ranges: `math.rs` by 2.1
  to 4.2 percent and `integers.rs` by 1.5 to 4.5 percent, with the same steps. 0.1.8 changed none
  of the instructions they execute; the open work records that two builds of one interpreter
  differ by a few percent.

### The spelling of an address, side by side

What the check of the spelling costs was measured with a program of its own,
`research/2026-12-01-spelling/cost.py`: 0.1.7 and 0.1.8 served the same folder side by side, on
two ports, and a client in Python asked each address of the table 2,000 times per program, in turn,
each time on a new connection, after 50 requests of warming. The folder holds a page, a file, a link
to the file, a page three folders deep, a page in a folder of 1,000 files, a link to that folder
and the list of the storage example. Two runs, at 23:58, right after the measurement, at a load
average of 1.63 and 1.23 before them. A first run at 18:25 had no list of the storage example and
is not counted. The raw output of all three, one line per request, is kept with the results of the
measurement.

| Address | What it reaches | 0.1.7 median, two runs | 0.1.8 median, two runs | 0.1.7 p95 | 0.1.8 p95 |
| --- | --- | ---: | ---: | ---: | ---: |
| `/` | a page, `index.rs` | 0.230 and 0.251 | 0.226 and 0.253 | 0.282 and 0.290 | 0.279 and 0.286 |
| `/style.css` | a file | 0.205 and 0.230 | 0.205 and 0.232 | 0.251 | 0.250 and 0.254 |
| `/linked.css` | a link to that file | 0.208 and 0.231 | 0.221 and 0.246 | 0.246 and 0.253 | 0.267 and 0.273 |
| `/deep/er/still/page` | a page three folders deep | 0.262 and 0.283 | 0.268 and 0.293 | 0.303 and 0.306 | 0.315 |
| `/big/page` | a page in a folder of 1,000 files | 0.249 and 0.266 | 0.250 and 0.272 | 0.289 and 0.292 | 0.293 and 0.297 |
| `/via/page` | the same page through a link to that folder | 0.256 and 0.273 | 0.583 and 0.595 | 0.298 | 0.625 and 0.637 |
| `/vorgaenge` | the list of the storage example | 0.375 and 0.388 | 0.370 and 0.389 | 0.418 and 0.423 | 0.420 and 0.428 |

- **A page or a file costs at most 0.010 ms more,** and in some runs less: the medians lie
  between 0.005 ms below and 0.010 ms above those of 0.1.7, the most for the page three folders
  deep, for each of whose folders the name in the other spelling is asked for.
- **A file through a link takes 0.013 to 0.014 ms longer,** because the canonical path differs
  from the address and the server reads the folder of the link.
- **A page through a link to a folder of 1,000 files takes 0.32 to 0.33 ms longer,** because that
  folder is read on the way. A page in the same folder addressed without the link costs as before.
- **The list of the storage example takes as long as in 0.1.7,** 0.370 and 0.389 ms against 0.375
  and 0.388 ms. The difference in the benchmark comes from the runs, not from the version.

### The same call through four ways in 0.1.8

The phase `interface`, as in the section of 0.1.2: one server with `--api` and one with
`rusterpret mcp` on a folder of two pages, `examples/calculator.rs` with 8 lines and
`abstractions.rs` with 196 lines, asked through four ways by a client in Python. The phase
measures the new program only. The numbers of 0.1.7 are those of its section, measured at 15:41 the
same day.

An unchanged page:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.280 to 0.348 | 0.351 to 0.379 | 0.758 to 0.850 |
| HTTP API: run | `/small` | 8 | 2000 | 0.379 to 0.380 | 0.395 to 0.396 | 0.588 to 0.688 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.402 to 0.403 | 0.418 to 0.420 | 0.569 to 0.577 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.102 to 0.107 | 0.108 to 0.174 | 0.138 to 0.260 |
| Browser: GET | `/large` | 196 | 2000 | 0.551 to 0.555 | 0.584 to 0.598 | 1.144 to 1.231 |
| HTTP API: run | `/large` | 196 | 2000 | 0.585 to 0.587 | 0.610 to 0.617 | 1.151 to 1.287 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.614 to 0.618 | 0.640 to 0.656 | 1.154 to 1.350 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.288 to 0.298 | 0.306 to 0.541 | 0.339 to 0.662 |

The first request after a change:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: save and GET | `/small` | 8 | 200 | 6.980 to 7.017 | 7.611 to 7.941 | 10.614 to 49.060 |
| HTTP API: write and run | `/small` | 8 | 200 | 7.362 to 7.401 | 7.832 to 8.299 | 11.370 to 33.875 |
| MCP over HTTP: write and run | `/small` | 8 | 200 | 7.399 to 7.432 | 7.849 to 8.111 | 11.156 to 37.705 |
| MCP over standard input: write and run | `/small` | 8 | 200 | 6.606 to 6.760 | 8.352 to 8.938 | 10.282 to 30.944 |
| Browser: save and GET | `/large` | 196 | 200 | 36.896 to 37.355 | 42.847 to 44.418 | 52.761 to 59.341 |
| HTTP API: write and run | `/large` | 196 | 200 | 37.197 to 37.488 | 45.631 to 47.079 | 51.200 to 52.049 |
| MCP over HTTP: write and run | `/large` | 196 | 200 | 37.316 to 37.412 | 48.004 to 50.639 | 54.648 to 56.465 |
| MCP over standard input: write and run | `/large` | 196 | 200 | 36.554 to 36.796 | 42.362 to 43.520 | 53.773 to 54.971 |

- **Through a browser, the HTTP API and MCP over HTTP every call takes as long as in 0.1.7.** The
  medians overlap or lie at most 0.006 ms apart, for example 0.280 to 0.348 ms against 0.278 to
  0.346 ms as a browser asks for the small page, and 36.90 to 37.36 ms against 37.03 to 37.21 ms
  for the first request after a change of the large one.
- **MCP over standard input lay higher for an unchanged page in every run,** 0.102 to 0.107 ms
  against 0.085 to 0.089 ms for the small page and 0.288 to 0.298 ms against 0.265 to 0.286 ms for
  the large one. The first request after a change overlaps. Side by side, 0.1.7 and 0.1.8 took the
  same time: `research/2026-12-01-spelling/stdio.py` started both with `rusterpret mcp` on the same
  two pages and called `run` 2,000 times per program and page, in ten rounds of 200 in turn, twice,
  at 00:40, while another project of the machine built its code, at a load average of 2.6 to 2.9.

| Run | Page | 0.1.7 median | 0.1.8 median | 0.1.7 p95 | 0.1.8 p95 |
| ---: | --- | ---: | ---: | ---: | ---: |
| 1 | `/small` | 0.092 | 0.091 | 0.166 | 0.169 |
| 1 | `/large` | 0.293 | 0.286 | 0.493 | 0.482 |
| 2 | `/small` | 0.100 | 0.102 | 0.107 | 0.109 |
| 2 | `/large` | 0.295 | 0.296 | 0.303 | 0.304 |

The medians of the two programs lie at most 0.007 ms apart, in both directions. The difference in
the phase comes from the hours between the two measurements, not from the version.

### The first start and the size in 0.1.8

| Measurement | 0.1.7 | 0.1.8 |
| --- | ---: | ---: |
| First start with an empty cache folder until the address is printed, three starts each, in turn | 14.37 to 14.60 s | 14.60 to 14.80 s |
| Prepared standard library in the cache folder | 104,683,038 bytes | 104,683,038 bytes |
| Release binary | 1,359,824 bytes in the checkout, 1,359,928 bytes as installed | 1,366,728 bytes |
| `cargo build --release` from a clean target directory | 6.58 s | 13.08 s in the phase `starts`, 6.87 and 6.62 s twice afterwards |
| File of the translated library functions in the cache folder | 787,551 bytes | 787,551 bytes |
| Resident memory of the server before 2,000 further preparations | 33.8 to 35.7 MiB | 33.8 to 35.6 MiB |
| Resident memory of the server after them | 33.8 to 35.7 MiB | 33.8 to 35.6 MiB |

The first start takes 0.0 to 0.4 s longer in every pair, and the prepared library is the same. The
binary is 0.5 percent larger, 6,904 bytes more than the build of 0.1.7 in its checkout. The build
in the phase `starts` took 13.08 s; built twice more at 23:58 from an empty target directory it
took 6.87 and 6.62 s, as for 0.1.7. Why the first one took longer was not looked into. Over the
2,000 preparations of the benchmark the server did not grow in either version. The build time of
0.1.7 is the one measured for its own section.

### Preparations with four clients and on a busy machine in 0.1.8

The ignored test `endurance`, as in the section of 0.1.0, three runs, with the library dropped
from the page cache before each run. "Busy" means that one process per processor, 32 of them, ran
an endless loop during the measurement. The numbers of 0.1.7 are those of its section, measured
the same day between 15:44 and 16:11.

| Measurement | Samples per run | Lowest | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: | ---: |
| First preparation of a fresh analysis process | 20 | 77.668 to 81.435 | 89.670 to 97.306 | 104.053 to 105.512 | 862.546 to 1042.920 |
| Preparation, one client, quiet machine | 300 | 33.882 to 34.646 | 36.384 to 36.460 | 43.052 to 45.210 | 50.354 to 56.867 |
| Preparation, four clients on four pages, quiet machine | 1200 | 30.668 to 31.205 | 36.174 to 36.430 | 42.858 to 45.111 | 53.272 to 54.665 |
| Preparation, one client, every processor busy | 300 | 61.111 to 74.844 | 103.816 to 103.891 | 113.859 to 116.029 | 123.369 to 137.866 |
| Preparation, four clients on four pages, every processor busy | 1200 | 49.704 to 55.574 | 102.715 to 102.915 | 114.684 to 115.151 | 130.272 to 136.015 |

- **Preparations take as long as in 0.1.7, or up to 1.7 percent longer:** 36.4 to 36.5 ms with one
  client on a quiet machine against 36.2 to 36.3 ms, 36.2 to 36.4 ms with four clients against 36.0
  to 36.3 ms, and 103.8 to 103.9 ms with one client on a busy machine against 102.1 to 103.2 ms.
  They were measured eight hours apart, not in turn, and the preparation did not change.
- **A fresh analysis process needs 90 to 97 ms for its first preparation of this program,** against
  94 to 98 ms.

### Memory over 25,005 preparations in 0.1.8

The same three runs of `endurance` read the resident size of each process, and its anonymous
memory from `/proc/<pid>/smaps_rollup`: 5,001 preparations of one page with one client, then
20,004 preparations of four pages with four clients. In MiB:

| Preparations | Clients | Server | Analysis processes | Each analysis process | All processes together | Anonymous memory of all processes |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.7 to 27.8 | 1 | 30.4 | 58.2 | 12.7 |
| 1 | 1 | 31.7 to 31.8 | 1 | 98.6 to 98.8 | 130.3 to 130.5 | 37.4 to 37.6 |
| 1,001 | 1 | 32.3 to 32.4 | 1 | 119.9 to 120.6 | 152.3 to 152.9 | 59.0 to 59.7 |
| 3,001 | 1 | 32.6 to 32.7 | 1 | 115.8 to 121.1 | 148.5 to 153.7 | 55.2 to 60.5 |
| 5,001 | 1 | 32.6 to 32.7 | 1 | 119.7 to 121.2 | 152.3 to 153.8 | 59.1 to 60.5 |
| 4 | 4 | 41.0 to 42.9 | 4 | 98.3 to 98.9 | 435.5 to 437.9 | 137.5 to 139.3 |
| 4,004 | 4 | 44.9 to 45.4 | 4 | 116.8 to 139.1 | 540.0 to 579.3 | 240.5 to 280.3 |
| 12,004 | 4 | 45.1 to 45.4 | 4 | 119.9 to 139.1 | 548.7 to 580.7 | 249.2 to 281.6 |
| 20,004 | 4 | 45.1 to 46.0 | 4 | 120.0 to 139.4 | 555.8 to 572.9 | 256.1 to 273.6 |

- **The memory is the same as in 0.1.7.** The ranges of all processes together overlap on every
  line except the first two, which lie 0.1 to 0.4 MiB lower. From 4,004 preparations on, each of
  the four analysis processes lies between 116.8 and 139.4 MiB, varying from run to run, as in
  0.1.7.

### Memory with 24 pages in 0.1.8

The phase `pages`, as in the section of 0.1.4, one run per version, at 23:51, right after the
measurement `endurance`.

| After | 0.1.7, server | 0.1.8, server | 0.1.7, analysis process | 0.1.8, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 26.4 MiB | 26.2 MiB |
| 24 pages, first preparation of each | 76.0 MiB | 76.0 MiB | 124.1 MiB | 116.9 MiB |
| the first edit of every page | 82.4 MiB | 82.4 MiB | 131.1 MiB | 134.4 MiB |
| the second edit of every page | 82.7 MiB | 82.7 MiB | 131.7 MiB | 135.2 MiB |

- **The server takes exactly as much memory as in 0.1.7.** The analysis process, which did not
  change, lies 7.2 MiB below and 3.5 MiB above; in the section of 0.1.7 the same program had 124.8,
  132.1 and 133.1 MiB.

### 0.1.7 on a Mac

Measured by the agent "Rusterpret Debugger" on 2026-12-01 between 17:07 and 17:57 with
`measure.py`, on the candidate `9396fd0`, whose code is that of 0.1.7: first the phase `install`
from the checkout, then the phases `benchmarks`, `starts` and `pause` against `rusterpret` 0.1.6
built from the tag `v0.1.6`. The Mac was in use, so these numbers are not a comparison with the
Linux machine, and the benchmark has no comparison with 0.1.6 (see below).

| Environment | Value |
| --- | --- |
| Machine | MacBook with Apple M5 Max, 18 logical processors, 64 GiB of memory, on mains power |
| System | macOS 27.0.1 (26A434), `aarch64-apple-darwin`, APFS that does not tell upper from lower case |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5, rustup 1.29.3 |
| Build | `release` profile with cargo defaults, binary of 1,238,528 bytes, built in 5.17 s from a clean target folder |
| Load | shared. In 49 readings, one a minute from 17:09 to 17:57, the load average of the last minute was 2.83 to 7.29. Before every run `measure.py` waited for a load below 0.9, 5 minutes at first and 1 minute after a wait that did not reach it, and measured anyway. During the three runs of the benchmark that were kept, other processes used 1.12, 1.32 and 3.08 processors on average |
| Page cache | macOS cannot drop a file from it without special rights, so the prepared libraries stayed in it |

The phase `install`, three runs, as described for Linux under 0.1.7, with the same two pages. Every
one of the 13,299 answers was checked and had the status 200.

| Step | Run 1 | Run 2 | Run 3 |
| --- | ---: | ---: | ---: |
| rustup, downloaded and set up | 5.1 s | 4.4 s | 5.2 s |
| The toolchain, downloaded and installed | 114.9 s | 110.5 s | 96.6 s |
| Size of the toolchain | 1,120,459,555 bytes | 1,120,459,555 bytes | 1,120,459,555 bytes |
| `cargo install` | 9.0 s | 6.9 s | 9.4 s |
| Size of the installed command | 1,238,528 bytes | 1,238,528 bytes | 1,238,528 bytes |
| First start with an empty cache folder, until the address is printed | 7.69 s | 7.72 s | 8.31 s |
| Of it the preparation of the standard library | 7.46 s | 7.48 s | 8.04 s |
| Size of the cache folder afterwards | 99,568,908 bytes | 99,568,796 bytes | 99,569,070 bytes |
| First request after the first start, `/calculator` | 146.93 ms | 147.42 ms | 152.29 ms |

| Measurement | Samples per run | `/calculator` median | `/calculator` p95 | `/vorgaenge` median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| First request after a start of the server | 15 | 25.24 to 27.38 | 26.24 to 28.29 | 32.34 to 35.97 | 33.09 to 39.56 |
| Unchanged request of the prepared page | 2000 | 0.137 to 0.147 | 0.198 to 0.201 | 0.189 to 0.195 | 0.233 to 0.256 |
| First request after a change, from the end of the save | 200 | 2.393 to 3.321 | 2.614 to 4.176 | 10.631 to 12.167 | 11.371 to 13.023 |
| The save itself | 200 | 0.068 to 0.135 | 0.090 to 0.216 | 0.158 to 0.188 | 0.177 to 0.228 |
| From before the save to the answer | 200 | 2.470 to 3.471 | 2.687 to 4.332 | 10.799 to 12.375 | 11.536 to 13.242 |

| Measurement | Samples per run | Median | p95 |
| --- | ---: | ---: | ---: |
| Start of the server with the prepared library, until the address is printed | 30 | 17 to 19 ms | 18 to 20 ms |
| Resident memory of the server after the run | 1 | 34.0 MiB | |
| Resident memory of its analysis processes after the run | 1 | 93.6 to 95.7 MiB | |

The benchmark of 0.1.7, three runs. Each of the nine runs against 0.1.6 ended at `system.rs`,
because 0.1.6 answers it with 501 on macOS (see the changelog of 0.1.8), so there is no column of
0.1.6. The first line includes the time a wrapper of the debugger needed to choose a free port from
the range its runner may use, with `lsof`, and is not the start of Rusterpret alone.

| Measurement | Samples per run | Median | p95 |
| --- | ---: | ---: | ---: |
| Process start until the port is open, with the choice of the port | 20 | 44.539 to 45.406 | 47.392 to 49.110 |
| First request of a fresh process (includes the first preparation) | 20 | 25.356 to 25.684 | 25.861 to 26.979 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.089 | 0.105 to 0.108 |
| Request after an edit, 7-line program | 300 | 2.280 to 2.310 | 2.585 to 2.686 |
| Request after an edit, 59-line program | 300 | 3.031 to 3.137 | 3.299 to 3.596 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 3.329 to 3.437 | 3.624 to 3.971 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 14.608 to 15.046 | 15.608 to 16.316 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 9.982 to 10.461 | 10.704 to 14.481 |
| Request `fib(27)`, interpreted | 30 | 17.402 to 17.477 | 17.946 to 18.070 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.262 | 0.272 to 0.283 |
| Request stopped by the step limit | 10 | 271.083 to 274.630 | 272.984 to 279.399 |
| Form that stores a case: lock, new file, `sync_all`, `rename`, `sync_all` of the folder | 300 | 8.804 to 8.964 | 9.757 to 9.909 |
| Form for a case that is stored already: lock and read | 300 | 0.329 to 0.373 | 0.801 to 0.888 |
| List read from the store | 300 | 0.204 to 0.243 | 0.269 to 0.280 |

| Program | Lines | Steps per request | Median | p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 485 | 0.089 to 0.091 | 0.101 to 0.103 | 0.00 |
| `waiting.rs` | 49 | 5,018 | 0.107 to 0.113 | 0.120 to 0.123 | 0.12 |
| `examples/vorgaenge`, page and module | 101 | 9,995 | 0.155 to 0.164 | 0.169 to 0.185 | 0.25 to 0.29 |
| `abstractions.rs` | 196 | 25,710 | 0.194 to 0.196 | 0.205 to 0.211 | 0.54 to 0.58 |
| `shapes.rs` | 169 | 26,563 | 0.182 to 0.186 | 0.192 to 0.199 | 0.75 to 0.79 |
| `numbers.rs` | 72 | 35,731 | 0.217 to 0.221 | 0.228 to 0.243 | 0.75 to 0.79 |
| `system.rs` | 101 | 40,003 to 40,163 | 0.282 to 0.290 | 0.304 to 0.307 | 0.54 to 0.58 |
| `details.rs` | 212 | 83,540 | 0.430 to 0.436 | 0.456 to 0.466 | 2.00 |
| `collections.rs` | 127 | 131,076 | 0.527 to 0.531 | 0.557 to 0.565 | 2.33 to 2.46 |
| `math.rs` | 189 | 392,586 | 1.256 to 1.271 | 1.331 to 1.336 | 10.88 to 11.04 |
| `integers.rs` | 214 | 1,148,999 | 3.391 to 3.435 | 3.475 to 3.535 | 28.67 to 30.62 |

The native times on the Mac come in steps of about 0.042 µs, the resolution of the clock there, so
the smallest page reads 0.00.

The first start with an empty cache folder, three times per program in turn: 7.65, 7.72 and 7.94 s
for 0.1.6, 7.47, 7.74 and 8.00 s for 0.1.7, each with 98,683,170 bytes in the cache folder.

What the numbers say:

- **The one-time setup took 120 to 137 seconds:** rustup in 4.4 to 5.2 s, the toolchain of 1.1 GB
  in 97 to 115 s, which depends on the network, `cargo install` in 6.9 to 9.4 s, and the standard
  library in 7.5 to 8.0 s at the first start. The first request after it took 147 to 152 ms.
- **Working with the installed command:** after a start of the server, the first request took
  25.2 to 27.4 ms for the small page and 32.3 to 36.0 ms for the page with a module. An unchanged
  request took 0.14 to 0.15 ms and 0.19 to 0.20 ms with the client in Python, 0.089 ms in the
  benchmark, which is written in Rust. The first request after a change took 2.4 to 3.3 ms and 10.6
  to 12.2 ms from the end of the save, with a p95 of at most 4.2 ms and 13.0 ms.
- **The interpreter ran `fib(27)` in 17.4 to 17.5 ms,** 66 times the native 0.262 ms, at about 366
  million steps per second.
- **Not measured on the Mac:** the phases `endurance`, `pages`, `long` and `interface`, and the
  comparison with an older version.

## 0.1.7

Measured on 2026-12-01 between 15:22 and 16:18 on the Linux machine described under 0.0.3, with
the same toolchain and after the same start of the machine as the measurements of 0.1.1 to
0.1.6. 0.1.7 answers the calls the standard library of macOS makes and measures a fresh
installation (see [`CHANGELOG.md`](CHANGELOG.md)). What changed on the way of a request on Linux:
every request reads the platform it interprets for from a value the process keeps, an error of the
system passes one translation that changes nothing when the target is the host, and `Instant` reads
a clock of the request. The new table "A fresh installation on Linux" measures the way a developer
installs Rusterpret and works with it, from rustup to the first request after a change. Nothing in
this section was measured on a Mac.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, running since the restart of 2026-11-28 at 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 1,359,824 bytes |
| Compared with | `rusterpret` 0.1.6 as installed from crates.io, 1,343,264 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | quiet. `measure.py` starts a run when the load average of the last minute is not above 0.9. Other processes used 0.02 to 0.04 processors during every run that counts them, so no run was repeated. The phase `install` does not count them; its runs started at a load average of 0.85 to 0.90. The measurement stopped once, at 15:37, after the phases `benchmarks` and `pause`, because of an error in `measure.py` (see the changelog). The remaining phases ran from 15:38 on the same program |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Everything in this section was measured with `measure.py` of the repository, with the phases
`benchmarks`, `pause`, `starts`, `interface`, `endurance`, `pages` and `install`, on the code
that is published, except the comparison under "One line looked at again", which says how it was
measured. Every table gives the lowest and the highest value of three runs, in milliseconds unless
a column says otherwise, except the table of the one-time setup, with one value per run, the table
of the phase `pause`, with 15 starts per line, the one with 24 pages, with one run per version, and
the one of the line looked at again, with one value per round. The prepared libraries were dropped
from the page cache before every run of the benchmark and of `endurance`. The phases `written` and
`long` were not run for 0.1.7.

### A fresh installation on Linux

The phase `install`, three runs. Each run starts from an empty home folder: the official installer
of rustup from https://sh.rustup.rs, then the toolchain with the three components the README names,
then `cargo install` of the code that is published, from the checkout, into an empty `CARGO_HOME`
and an empty target folder. The environment of every step and of the server holds no variable of
rustup, cargo, Rust or Rusterpret from the session. Then two pages of the repository are served
from a folder of their own: `examples/calculator.rs`, 8 lines, at `/calculator`, and the page and
module of `examples/vorgaenge`, 101 lines in two files, at `/vorgaenge?status=offen`. Every request
opens a new connection from a client in Python and is timed until the last byte of the answer.
Every answer was checked for its status, its version, how it was prepared and its body, and every
answer is a line of a raw file.

The one-time setup, one value per run:

| Step | Run 1 | Run 2 | Run 3 |
| --- | ---: | ---: | ---: |
| rustup, downloaded and set up | 0.7 s | 0.7 s | 0.7 s |
| The toolchain, downloaded and installed | 22.0 s | 19.2 s | 21.1 s |
| Size of the toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 6.7 s | 6.6 s | 6.6 s |
| Size of the installed command | 1,364,200 bytes | 1,364,168 bytes | 1,364,168 bytes |
| First start with an empty cache folder, until the address is printed | 14.20 s | 14.32 s | 14.47 s |
| Of it the preparation of the standard library | 14.20 s | 14.32 s | 14.46 s |
| Size of the cache folder afterwards | 105,749,227 bytes | 105,748,665 bytes | 105,748,947 bytes |
| First request after the first start, `/calculator` | 109.87 ms | 105.85 ms | 111.20 ms |

The work with the two pages, per run and page: 15 starts of the server with the prepared library,
each followed by one request; then on one server 2,000 unchanged requests and 200 changes, each a
new value: `let x = 8;` with another number, and A-103 in the module turned between open and done.

| Measurement | Samples per run | `/calculator` median | `/calculator` p95 | `/vorgaenge` median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| First request after a start of the server | 15 | 29.30 to 29.71 | 30.82 to 33.00 | 46.89 to 47.16 | 50.37 to 57.58 |
| Unchanged request of the prepared page | 2000 | 0.272 to 0.289 | 0.345 to 0.362 | 0.370 to 0.500 | 0.417 to 0.527 |
| First request after a change, from the end of the save | 200 | 6.028 to 6.168 | 7.782 to 9.289 | 21.994 to 22.728 | 23.220 to 29.330 |
| The save itself | 200 | 0.080 to 0.155 | 62.059 to 275.191 | 0.078 to 0.145 | 0.159 to 79.169 |
| From before the save to the answer | 200 | 6.132 to 6.351 | 69.034 to 283.352 | 22.116 to 22.883 | 23.339 to 102.564 |

| Measurement | Samples per run | Median | p95 |
| --- | ---: | ---: | ---: |
| Start of the server with the prepared library, until the address is printed | 30 | 5 ms | 8 to 9 ms |
| Resident memory of the server after the run | 1 | 92.1 to 92.2 MiB | |
| Resident memory of its analysis processes after the run | 1 | 157.9 to 159.4 MiB | |

What the numbers say:

- **The one-time setup takes 41 to 44 seconds on this machine:** 0.7 s for rustup, 19 to 22 s for
  the toolchain of 1.5 GB, which depends on the network, 6.6 to 6.7 s for the build, and 14.2 to
  14.5 s for the standard library at the first start. Of the first start, all but at most 0.01 s is
  the preparation of the standard library.
- **The first request after the first start takes 106 to 111 ms.** The first analysis process of a
  new cache folder translates the library functions it starts with and writes them into the cache
  folder, and a later one reads them from there. After a later start of the server the first
  request takes 29.3 to 29.7 ms for the small page and 46.9 to 47.2 ms for the page with a module.
- **An unchanged request takes 0.27 to 0.29 ms** for the small page and 0.37 to 0.50 ms for the
  page with a module, with a p95 of at most 0.53 ms. The client in Python adds time: the benchmark,
  which is written in Rust, needs 0.15 to 0.20 ms for a page of 7 lines.
- **The first request after a change takes 6.0 to 6.2 ms** for the small page and 22.0 to 22.7 ms
  for the page with a module, counted from the end of the save, with a p95 of at most 9.3 ms and
  29.3 ms. The save itself took 0.08 to 0.16 ms in the median. 91 of the 1,200 saves took more than
  10 ms, the longest 946 ms. A save is the client writing the file on this hard disk before it asks
  Rusterpret, so these are in the p95 of the last line and not in the time of Rusterpret. Why some
  saves waited that long was not looked into.

### Requests in 0.1.7

| Measurement | Samples per run | 0.1.6 median | 0.1.6 p95 | 0.1.7 median | 0.1.7 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.799 to 7.384 | 7.851 to 9.763 | 6.774 to 6.846 | 8.004 to 10.904 |
| First request of a fresh process (includes the first preparation) | 20 | 34.841 to 36.287 | 49.800 to 51.375 | 34.747 to 35.657 | 42.199 to 53.308 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.142 to 0.160 | 0.174 to 0.205 | 0.161 to 0.204 | 0.188 to 0.270 |
| Request after an edit, 7-line program | 300 | 6.355 to 6.600 | 7.428 to 8.942 | 6.376 to 6.590 | 8.365 to 9.906 |
| Request after an edit, 59-line program | 300 | 8.126 to 8.215 | 9.433 to 11.670 | 8.098 to 8.281 | 8.708 to 11.029 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.272 to 10.469 | 15.160 to 16.180 | 10.260 to 10.402 | 10.791 to 14.834 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 36.592 to 36.628 | 43.626 to 45.963 | 36.146 to 36.656 | 43.079 to 43.867 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 25.320 to 25.401 | 26.859 to 27.142 | 25.343 to 25.588 | 26.935 to 29.456 |
| Request `fib(27)`, interpreted | 30 | 33.460 to 33.858 | 34.892 to 36.451 | 33.704 to 33.898 | 34.388 to 35.778 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.601 to 0.619 | 0.606 to 0.633 | 0.571 to 0.601 | 0.581 to 0.631 |
| Request stopped by the step limit | 10 | 511.384 to 518.749 | 521.450 to 525.299 | 497.066 to 516.023 | 529.805 to 549.955 |
| Form that stores a case (`examples/ablage`) | 300 | 55.997 to 57.613 | 67.824 to 68.331 | 56.031 to 56.123 | 67.723 to 68.240 |
| Form for a case that is stored already | 300 | 0.486 to 0.525 | 0.639 to 0.894 | 0.486 to 0.528 | 0.603 to 0.895 |
| List read from the store | 300 | 0.386 to 0.403 | 0.423 to 0.450 | 0.400 to 0.449 | 0.427 to 0.479 |

What the numbers say:

- **A request after an edit takes as long as in 0.1.6:** 6.38 to 6.59 ms against 6.36 to 6.60 ms
  for the 7-line program, 36.15 to 36.66 ms against 36.59 to 36.63 ms for 196 lines, and 25.34
  to 25.59 ms against 25.32 to 25.40 ms for the page with a module. The ranges overlap.
- **`fib(27)`, the step limit, the start and the store take as long as in 0.1.6.** The ranges
  overlap. The benchmark reported 188.7 to 189.5 million steps per second for 0.1.7 and 188.6 to
  190.8 million for 0.1.6.
- **A request on a reused version lay higher in every run,** 0.161 to 0.204 ms against 0.142 to
  0.160 ms. The same page of 7 lines in the table below, asked later in the same runs, lies at 0.152
  to 0.189 ms against 0.163 to 0.174 ms, and a comparison side by side shows no difference (see
  below).
- **Storing a case took 56.0 to 57.6 ms in the median in both versions,** against 66.4 to 67.1 ms
  for 0.1.6 the day before. Both versions moved alike, so the disk decides this line, not the
  version.

The first request, sent a while after the address was printed, measured by the phase `pause`: 15
starts of the server with `examples/calculator.rs` per line.

| Pause before the first request | 0.1.6 median | 0.1.6 lowest and highest | 0.1.7 median | 0.1.7 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 35.5 | 33.4 to 963.9 | 35.0 | 33.5 to 43.9 |
| 0.2 seconds | 27.2 | 25.6 to 31.5 | 26.8 | 25.5 to 28.3 |
| 0.5 seconds | 27.6 | 26.6 to 42.0 | 27.0 | 25.8 to 40.5 |
| 1.0 seconds | 27.4 | 25.9 to 42.4 | 27.0 | 25.6 to 28.6 |

### Ordinary pages in 0.1.7

The test programs of the project and the acceptance example, each as a prepared page with `x=39`
and as the same function compiled natively into the test process, timed 2,000 times per run after
300 ms of warming. The native times are in microseconds.

| Program | Lines | Steps per request, 0.1.6 | Steps per request, 0.1.7 | 0.1.6 median | 0.1.7 median | 0.1.7 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 447 | 447 | 0.163 to 0.174 | 0.152 to 0.189 | 0.193 to 0.236 | 0.03 to 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.193 to 0.231 | 0.219 to 0.259 | 0.246 to 0.359 | 0.32 to 0.35 |
| `examples/vorgaenge`, page and module | 101 | 9,957 | 9,957 | 0.319 to 0.335 | 0.314 to 0.361 | 0.457 to 0.532 | 0.50 to 0.54 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.415 to 0.428 | 0.376 to 0.414 | 0.430 to 0.492 | 1.27 to 1.29 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.372 to 0.381 | 0.367 to 0.400 | 0.413 to 0.464 | 1.59 to 1.70 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.463 to 0.498 | 0.455 to 0.486 | 0.499 to 0.571 | 1.80 to 1.91 |
| `system.rs` | 101 | 39,834 to 39,915 | 39,755 to 39,862 | 0.491 to 0.529 | 0.508 to 0.532 | 0.556 to 0.587 | 1.24 to 1.34 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.848 to 0.901 | 0.844 to 0.874 | 0.906 to 1.011 | 4.34 to 4.42 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.049 to 1.127 | 1.044 to 1.080 | 1.175 to 1.247 | 5.20 to 5.49 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.456 to 3.512 | 3.320 to 3.380 | 3.786 to 4.560 | 25.29 to 26.09 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.985 to 9.021 | 8.839 to 8.950 | 10.029 to 10.385 | 77.74 to 83.91 |

- **Eight of the eleven programs answer as fast as in 0.1.6.** Their ranges overlap, and every one
  of them executes the same number of steps as before, except `system.rs`, whose `HashMap` starts
  from random bytes in both versions.
- **Three programs are faster in every run,** comparing the bounds of the ranges: `math.rs` by 2.2
  to 5.5 percent, `integers.rs` by 0.4 to 2.0 percent and `abstractions.rs` by 0.2 to 12.1
  percent, with the same steps: 0.1.7 changed none of the instructions they execute. The open work
  records that two builds of one interpreter differ by 1 to 3 percent, and single runs by more. This
  was not looked into further.

### One line looked at again

The request on a reused version was higher in every run of the benchmark. After the measurement,
at 16:24, a small client in Python (`ab_probe.py` in the folder of the session, not in the
repository) started 0.1.6 and 0.1.7 side by side with the same 7-line page and asked them in turn,
four rounds of 5,000 requests per program, each on a new connection. The raw output is kept with
the results.

| Round | 0.1.6 median | 0.1.6 p95 | 0.1.7 median | 0.1.7 p95 |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 0.157 | 0.202 | 0.169 | 0.206 |
| 2 | 0.154 | 0.211 | 0.179 | 0.235 |
| 3 | 0.182 | 0.232 | 0.178 | 0.227 |
| 4 | 0.192 | 0.226 | 0.179 | 0.225 |

0.1.7 was slower in the first two rounds and faster in the last two. No difference shows that is
larger than the difference between two rounds of the same program.

### The same call through four ways

The phase `interface`, as in the section of 0.1.2: one server with `--api` and one with
`rusterpret mcp` on a folder of two pages, `examples/calculator.rs` with 8 lines and
`abstractions.rs` with 196 lines, asked through four ways by a client in Python. The phase
measures the new program only. The numbers of 0.1.6 are those of its section, measured the day
before.

An unchanged page:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.278 to 0.346 | 0.307 to 0.383 | 0.813 to 0.866 |
| HTTP API: run | `/small` | 8 | 2000 | 0.374 to 0.377 | 0.391 | 0.513 to 0.591 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.400 to 0.402 | 0.417 to 0.420 | 0.569 to 0.641 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.085 to 0.089 | 0.095 to 0.107 | 0.134 to 0.166 |
| Browser: GET | `/large` | 196 | 2000 | 0.548 to 0.551 | 0.570 to 0.599 | 0.998 to 1.108 |
| HTTP API: run | `/large` | 196 | 2000 | 0.582 to 0.585 | 0.609 to 0.616 | 1.170 to 1.276 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.612 to 0.614 | 0.643 to 0.649 | 0.993 to 1.324 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.265 to 0.286 | 0.274 to 0.589 | 0.335 to 0.692 |

The first request after a change:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: save and GET | `/small` | 8 | 200 | 6.919 to 7.012 | 7.458 to 7.912 | 10.333 to 33.665 |
| HTTP API: write and run | `/small` | 8 | 200 | 7.370 to 7.377 | 7.797 to 8.296 | 10.993 to 11.216 |
| MCP over HTTP: write and run | `/small` | 8 | 200 | 7.396 to 7.443 | 7.977 to 8.269 | 22.361 to 41.685 |
| MCP over standard input: write and run | `/small` | 8 | 200 | 6.617 to 6.717 | 7.537 to 8.279 | 9.776 to 15.173 |
| Browser: save and GET | `/large` | 196 | 200 | 37.029 to 37.207 | 43.208 to 44.909 | 51.707 to 55.368 |
| HTTP API: write and run | `/large` | 196 | 200 | 37.268 to 37.578 | 44.492 to 50.647 | 51.400 to 53.681 |
| MCP over HTTP: write and run | `/large` | 196 | 200 | 37.418 to 37.460 | 46.951 to 50.271 | 52.153 to 54.541 |
| MCP over standard input: write and run | `/large` | 196 | 200 | 36.614 to 36.906 | 42.760 to 43.468 | 47.968 to 50.301 |

- **Every way takes as long as in 0.1.6.** The medians of the first request after a change overlap
  with those of 0.1.6 or lie at most 0.1 ms apart through every way and for both pages, for example
  6.92 to 7.01 ms against 7.02 to 7.10 ms as a browser asks for the small page, and 37.03 to 37.21
  ms against 36.97 to 37.53 ms for the large one. The medians of an unchanged call overlap or lie
  at most 0.002 ms apart. They were measured a day apart, not in turn.

### The first start and the size in 0.1.7

| Measurement | 0.1.6 | 0.1.7 |
| --- | ---: | ---: |
| First start with an empty cache folder until the address is printed, three starts each, in turn | 14.48 to 14.72 s | 14.57 to 14.74 s |
| Prepared standard library in the cache folder | 104,683,038 bytes | 104,683,038 bytes |
| Release binary | 1,338,992 bytes in the checkout, 1,343,264 bytes as installed | 1,359,824 bytes |
| `cargo build --release` from a clean target directory | 6.46 s | 6.58 s |
| File of the translated library functions in the cache folder | 787,551 bytes | 787,551 bytes |
| Resident memory of the server before 2,000 further preparations | 32.9 to 33.8 MiB | 33.8 to 33.9 MiB |
| Resident memory of the server after them | 32.9 to 33.8 MiB | 33.8 to 33.9 MiB |

The first start takes as long as before, and the prepared library is the same. The binary is 1.6
percent larger, 20,832 bytes. Over the
2,000 preparations of the benchmark the server did not grow in either version. The build time of
0.1.6 is the one measured for its own section.

### Preparations with four clients and on a busy machine

The ignored test `endurance`, as in the section of 0.1.0: it edits a program of 196 lines
(`abstractions.rs`) again and again and asks for it, so every request is a preparation. It ran
three times, with the library dropped from the page cache before each run. "Busy" means that one
process per processor, 32 of them, ran an endless loop during the measurement. The numbers of
0.1.6 are those of its section, measured the day before.

| Measurement | Samples per run | Lowest | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: | ---: |
| First preparation of a fresh analysis process | 20 | 78.037 to 81.070 | 93.647 to 98.362 | 102.719 to 108.819 | 893.007 to 913.645 |
| Preparation, one client, quiet machine | 300 | 32.806 to 34.423 | 36.170 to 36.271 | 42.679 to 43.479 | 50.024 to 51.309 |
| Preparation, four clients on four pages, quiet machine | 1200 | 30.527 to 30.611 | 35.996 to 36.254 | 42.079 to 42.322 | 51.742 to 56.056 |
| Preparation, one client, every processor busy | 300 | 56.016 to 75.208 | 102.132 to 103.190 | 113.818 to 113.947 | 124.071 to 130.847 |
| Preparation, four clients on four pages, every processor busy | 1200 | 52.991 to 67.873 | 102.259 to 103.029 | 114.864 to 116.040 | 128.966 to 136.941 |

- **Preparations take as long as in 0.1.6 or slightly less:** 36.2 to 36.3 ms with one client on
  a quiet machine against 36.4 to 36.6 ms, 36.0 to 36.3 ms with four clients against 36.2 ms, and
  102.1 to 103.2 ms with one client on a busy machine against 103.8 to 104.5 ms. They were measured
  a day apart, not in turn.
- **A fresh analysis process needs 94 to 98 ms for its first preparation of this program,**
  against 88 to 98 ms.

### Memory over 25,005 preparations in 0.1.7

The same three runs of `endurance` read the resident size of each process, and its anonymous
memory from `/proc/<pid>/smaps_rollup`: 5,001 preparations of one page with one client, then
20,004 preparations of four pages with four clients. In MiB:

| Preparations | Clients | Server | Analysis processes | Each analysis process | All processes together | Anonymous memory of all processes |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.9 to 28.0 | 1 | 30.5 | 58.3 to 58.4 | 12.7 |
| 1 | 1 | 31.7 to 31.8 | 1 | 98.8 to 99.0 | 130.6 to 130.7 | 37.5 to 37.6 |
| 1,001 | 1 | 32.4 to 32.5 | 1 | 120.1 to 120.7 | 152.5 to 153.1 | 59.1 to 59.8 |
| 3,001 | 1 | 32.7 to 32.8 | 1 | 120.4 to 120.8 | 153.1 to 153.5 | 59.7 to 60.1 |
| 5,001 | 1 | 32.7 to 32.8 | 1 | 120.3 to 120.8 | 153.1 to 153.5 | 59.6 to 60.1 |
| 4 | 4 | 42.9 to 43.0 | 4 | 97.4 to 99.3 | 436.0 to 438.8 | 139.5 to 139.7 |
| 4,004 | 4 | 45.3 to 45.8 | 4 | 118.2 to 139.0 | 538.8 to 560.9 | 241.2 to 261.1 |
| 12,004 | 4 | 45.3 to 45.9 | 4 | 118.3 to 139.4 | 564.6 to 569.4 | 265.1 to 269.3 |
| 20,004 | 4 | 45.5 to 46.2 | 4 | 116.3 to 139.6 | 551.6 to 572.1 | 253.7 to 271.9 |

- **The server takes as much memory as in 0.1.6:** 32.7 to 32.8 MiB after 5,001 preparations with
  one client, against 32.6 MiB, and 45.3 to 46.2 MiB with four clients, against 45.2 to 46.0 MiB.
- **All processes together with four clients take 533 to 572 MiB, against 536 to 593 MiB,** over
  every reading from 4,004 preparations on, also the ones after 8,004 and 16,004 that the table
  leaves out. A single analysis process took 116 to 140 MiB over the same readings, against 112 to
  140 MiB.

### Memory with 24 pages

The phase `pages`, as in the section of 0.1.4, one run per version, at 16:11, right after the
measurement `endurance`.

| After | 0.1.6, server | 0.1.7, server | 0.1.6, analysis process | 0.1.7, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 26.5 MiB | 26.2 MiB |
| 24 pages, first preparation of each | 76.0 MiB | 76.0 MiB | 125.9 MiB | 124.8 MiB |
| the first edit of every page | 82.4 MiB | 82.4 MiB | 132.3 MiB | 132.1 MiB |
| the second edit of every page | 82.7 MiB | 82.7 MiB | 132.6 MiB | 133.1 MiB |

- **24 pages take as much memory as in 0.1.6:** the server exactly as much, the analysis process
  within 1.1 MiB in both directions.

## 0.1.6

Measured on 2026-11-30 between 19:57 and 21:01 on the Linux machine described under 0.0.3, with
the same toolchain and after the same start of the machine as the measurements of 0.1.1 to
0.1.5. 0.1.6 lets a page store data in files (see [`CHANGELOG.md`](CHANGELOG.md)). What changed
on the way of a request: the interpreter answers the calls of the library for files, every request
gets a table of open files, which is empty until a page opens one, and a request that waited for a
preparation checks the files it was built from. None of the pages of the earlier tables opens a
file. The new table "Storing a case" measures the pages that do.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| Disk of the measured folders | WDC WD30EFRX, a hard disk of 3 TB that turns, with ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, running since the restart of 2026-11-28 at 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 1,338,992 bytes |
| Compared with | `rusterpret` 0.1.5 as installed from crates.io, 1,321,192 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | quiet. `measure.py` starts a run when the load average of the last minute is not above 0.9. Other processes used 0.02 to 0.07 processors during every run, so no run was repeated. Two earlier starts of the measurement were stopped by hand because the code was changed (see the changelog): the one of 19:39 before its first run, the one of 19:43 after five runs of the benchmark. Nothing of them is in this section |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Everything in this section was measured with `measure.py` of the repository, with the phases
`benchmarks`, `pause`, `starts`, `interface`, `endurance` and `pages`, on the code that is
published, except the native column of "Storing a case" and the comparison under "Two lines looked
at again", which say how they were measured. Every table gives the lowest and the highest value of
three runs, in milliseconds unless a column says otherwise, except the table of the phase `pause`,
with 15 starts per line, and the one with 24 pages, with one run per version. The prepared libraries
were dropped from the page cache before every run of the benchmark and of `endurance`. The phases
`written` and `long` were not run for 0.1.6: the state of the page cache is in the section of 0.1.1,
the memory over 100,000 preparations in the section of 0.1.0.

### Requests in 0.1.6

| Measurement | Samples per run | 0.1.5 median | 0.1.5 p95 | 0.1.6 median | 0.1.6 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.788 to 6.929 | 7.527 to 8.521 | 7.244 to 7.394 | 10.119 to 10.764 |
| First request of a fresh process (includes the first preparation) | 20 | 34.870 to 36.194 | 50.800 to 52.333 | 34.694 to 42.349 | 52.793 to 56.168 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.183 to 0.200 | 0.223 to 0.251 | 0.185 to 0.198 | 0.231 to 0.251 |
| Request after an edit, 7-line program | 300 | 6.429 to 6.535 | 9.234 to 9.963 | 6.372 to 6.613 | 7.447 to 8.932 |
| Request after an edit, 59-line program | 300 | 8.038 to 8.232 | 11.190 to 12.150 | 8.034 to 8.221 | 10.916 to 11.388 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.255 to 10.388 | 10.927 to 16.214 | 10.274 to 10.416 | 15.485 to 15.627 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 36.291 to 36.837 | 44.062 to 46.018 | 36.646 to 37.181 | 43.787 to 49.558 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 25.532 to 25.897 | 27.691 to 34.233 | 25.204 to 25.606 | 27.435 to 34.948 |
| Request `fib(27)`, interpreted | 30 | 33.498 to 34.496 | 35.551 to 52.767 | 32.705 to 33.863 | 34.954 to 35.812 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.520 to 0.554 | 0.526 to 0.555 | 0.519 to 0.539 | 0.528 to 0.543 |
| Request stopped by the step limit | 10 | 517.698 to 529.204 | 531.618 to 545.230 | 501.927 to 519.015 | 526.720 to 543.577 |

What the numbers say:

- **A request after an edit takes as long as in 0.1.5:** 6.37 to 6.61 ms against 6.43 to 6.54 ms
  for the 7-line program, 36.65 to 37.18 ms against 36.29 to 36.84 ms for 196 lines, and 25.20
  to 25.61 ms against 25.53 to 25.90 ms for the page with a module. The ranges overlap.
- **`fib(27)` and the step limit take as long as in 0.1.5:** `fib(27)` takes 32.71 to 33.86 ms
  against 33.50 to 34.50 ms, and the step limit is reached after 501.9 to 519.0 ms against 517.7
  to 529.2 ms. The ranges overlap. The benchmark reported 188.8 to 195.5 million steps per second
  for 0.1.6 and 185.3 to 190.8 million for 0.1.5.
- **The process start lies about 0.46 ms higher in the benchmark,** 7.24 to 7.39 ms against 6.79
  to 6.93 ms, in every run. A comparison of the starts alone afterwards shows no difference (see
  below).
- **The first request of a fresh process** has the same lowest median, 34.69 ms against 34.87 ms.
  One run of 0.1.6 had a median of 42.35 ms; its 20 samples spread from 34.6 to 900.5 ms, as the
  first request of a fresh process does in every version.

The first request, sent a while after the address was printed, measured by the phase `pause`: 15
starts of the server with `examples/calculator.rs` per line.

| Pause before the first request | 0.1.5 median | 0.1.5 lowest and highest | 0.1.6 median | 0.1.6 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 35.6 | 34.4 to 898.1 | 34.5 | 33.7 to 52.3 |
| 0.2 seconds | 26.7 | 25.7 to 36.2 | 27.8 | 26.5 to 42.1 |
| 0.5 seconds | 27.3 | 26.4 to 38.5 | 27.5 | 26.2 to 33.8 |
| 1.0 seconds | 27.1 | 25.8 to 27.9 | 27.4 | 26.2 to 43.7 |

### Storing a case

Three new lines of the benchmark, on `examples/ablage` with its two files. Before every sample of
the first line the test removes the stored list, so that every form stores its case again. The
second line sends the same case again, which is found in the list and stores nothing. The third
asks for the list. 0.1.5 cannot store, so the benchmark leaves these lines out for it, and the
native column comes from a program of its own: the same `speicher.rs`, compiled with
`rustc -C opt-level=3` and called 300 times per line in a folder on the same disk, three runs from
21:00 to 21:01, after the measurement. It calls the functions of `speicher.rs` without HTTP and
builds no page.

| Measurement | Samples per run | Lowest | Median | p95 | Highest | Native median |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Form that stores a case: lock, new file, `sync_all`, `rename`, `sync_all` of the folder | 300 | 43.913 to 55.485 | 66.403 to 67.111 | 78.138 to 78.344 | 79.481 to 122.846 | 67.057 to 67.092 |
| Form for a case that is stored already: lock and read | 300 | 0.442 to 0.446 | 0.466 to 0.501 | 0.800 to 0.893 | 1.056 to 1.294 | 0.029 |
| List read from the store | 300 | 0.362 to 0.379 | 0.401 to 0.427 | 0.429 to 0.470 | 0.717 to 0.794 | 0.012 to 0.013 |

What the numbers say:

- **Storing a case takes as long as the disk needs:** 66.4 to 67.1 ms over HTTP, interpreted,
  against 67.1 ms for the same function in native Rust, without HTTP. The two `sync_all` wait for a
  hard disk that turns. On a disk without moving parts the line would be much shorter; that was not
  measured.
- **A form whose case is stored already** takes 0.47 to 0.50 ms, and the list 0.40 to 0.43 ms. A
  request of the smallest prepared page takes 0.19 to 0.20 ms in the table above, so reading the
  store and building the page take about 0.2 to 0.3 ms interpreted. The native program needs 0.01
  to 0.03 ms for the calls of `speicher.rs` alone.

### Ordinary pages in 0.1.6

The test programs of the project and the acceptance example, each as a prepared page with `x=39`
and as the same function compiled natively into the test process, timed 2,000 times per run after
300 ms of warming. The native times are in microseconds.

| Program | Lines | Steps per request, 0.1.5 | Steps per request, 0.1.6 | 0.1.5 median | 0.1.6 median | 0.1.6 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 447 | 447 | 0.141 to 0.167 | 0.157 to 0.172 | 0.188 to 0.238 | 0.03 to 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.248 to 0.263 | 0.209 to 0.256 | 0.273 to 0.347 | 0.33 to 0.34 |
| `examples/vorgaenge`, page and module | 101 | 9,957 | 9,957 | 0.316 to 0.361 | 0.324 to 0.358 | 0.509 to 0.541 | 0.50 to 0.52 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.370 to 0.418 | 0.376 to 0.384 | 0.436 to 0.634 | 1.29 to 1.31 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.363 to 0.395 | 0.369 to 0.372 | 0.406 to 0.625 | 1.54 to 1.57 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.449 to 0.492 | 0.459 to 0.503 | 0.570 to 0.745 | 1.75 to 1.89 |
| `system.rs` | 101 | 39,745 to 39,852 | 39,745 to 39,808 | 0.472 to 0.481 | 0.485 to 0.487 | 0.557 to 0.569 | 1.23 to 1.26 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.792 to 0.841 | 0.830 to 0.834 | 0.981 to 0.994 | 4.51 to 4.66 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.012 to 1.057 | 1.027 to 1.036 | 1.141 to 1.208 | 5.16 to 5.30 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.142 to 3.193 | 3.325 to 3.364 | 4.463 to 4.665 | 24.47 to 25.88 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.546 to 8.611 | 8.704 to 8.847 | 9.803 to 10.253 | 77.48 to 83.74 |

- **Eight of the eleven programs answer as fast as in 0.1.5.** Their ranges overlap, and every one
  of them executes the same number of steps as before.
- **Three programs are slower in every run,** comparing the bounds of the ranges: `math.rs` by 4.1
  to 7.1 percent, 3.325 to 3.364 ms against 3.142 to 3.193 ms, `integers.rs` by 1.1 to 3.5
  percent, 8.704 to 8.847 ms against 8.546 to 8.611 ms, and `system.rs` by 0.8 to 3.2 percent,
  0.485 to 0.487 ms against 0.472 to 0.481 ms. None of them opens a file. `math.rs` and
  `integers.rs` execute the same steps as before. `system.rs` fills a `HashMap` whose hashes start
  from random bytes, so its count differs from request to request in both versions. `math.rs` was
  measured again, see below.

### Two lines looked at again

Four lines of the benchmark were higher in every run: the process start, `math.rs`, `integers.rs`
and `system.rs`. After the measurement two of them, `math.rs`, the largest difference of the three
programs, and the start, were measured once more by a small client in Python (`tools/ab.py` in the
folder of the session, not in the repository), with four servers side by side and asked in turn,
three series right after each other from 20:58 to 21:00, with the load average between 0.4 and 1.0:

- 0.1.5 as installed from crates.io with `cargo install`, which built it on this machine,
- the source of 0.1.5 (`e74bcb5`) built in a checkout with `cargo build --release`,
- 0.1.6 as measured above,
- and a trial of 0.1.6 with the code for files moved out of the function of the interpreter that
  answers the calls of the library, which `math.rs` calls for every mathematical function.

Per series, 2,000 requests of `math.rs` with `x=39` per server and 30 starts per program of
`doubled.rs` as a single file, each until the address is printed.

| Program | Median of `math.rs`, three series | Median of the start, three series |
| --- | ---: | ---: |
| 0.1.5 as installed | 3.149 to 3.210 | 6.340 to 6.478 |
| 0.1.5, the same source built in a checkout | 3.274 to 3.322 | 6.451 to 6.535 |
| 0.1.6 | 3.360 to 3.414 | 6.366 to 6.516 |
| 0.1.6 with the code for files moved out | 3.437 to 3.462 | 6.373 to 6.494 |

- **About half of the difference of `math.rs` comes from building, the other half from the code:**
  the same source of 0.1.5 built in a checkout is 2.6 to 4.0 percent slower than the installed
  program in each series, and 0.1.6 lies 1.5 to 4.3 percent above that build. The two ranges
  overlap. The open work has recorded since 0.1.1 that two builds of one interpreter differ by 1
  to 3 percent; here it is up to 4.0 percent.
- **Moving the code for files out made it slower,** in all three series, so the size of that
  function is not the reason. The trial was not taken over.
- **The start takes as long as in 0.1.5** when the programs are started side by side: 6.37 to
  6.52 ms against 6.34 to 6.48 ms. The 0.46 ms of the benchmark did not show here. The two
  measurements differ: the benchmark creates a folder and writes the source before every start,
  sets the variables its tests set, and starts every program 20 times in a row, each right after
  the previous one was stopped with its analysis process. The difference in the benchmark is not
  explained.

### The same call through four ways

The phase `interface`, as in the section of 0.1.2: one server with `--api` and one with
`rusterpret mcp` on a folder of two pages, `examples/calculator.rs` with 8 lines and
`abstractions.rs` with 196 lines, asked through four ways by a client in Python. The phase
measures the new program only. The numbers of 0.1.5 are those of its section, measured the same
day at 17:21, three hours earlier.

An unchanged page:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.289 to 0.343 | 0.324 to 0.364 | 0.779 to 0.858 |
| HTTP API: run | `/small` | 8 | 2000 | 0.357 to 0.375 | 0.391 to 0.411 | 0.614 to 0.642 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.398 to 0.400 | 0.414 to 0.420 | 0.545 to 0.647 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.085 to 0.102 | 0.101 to 0.196 | 0.119 to 0.251 |
| Browser: GET | `/large` | 196 | 2000 | 0.546 to 0.548 | 0.571 to 0.586 | 1.143 to 1.294 |
| HTTP API: run | `/large` | 196 | 2000 | 0.580 to 0.581 | 0.609 to 0.618 | 1.194 to 1.375 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.608 to 0.610 | 0.633 to 0.639 | 1.107 to 1.341 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.285 to 0.290 | 0.295 to 0.536 | 0.651 to 0.819 |

The first request after a change:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: save and GET | `/small` | 8 | 200 | 7.024 to 7.099 | 7.680 to 7.978 | 10.372 to 10.723 |
| HTTP API: write and run | `/small` | 8 | 200 | 7.403 to 7.438 | 8.170 to 8.792 | 11.203 to 11.805 |
| MCP over HTTP: write and run | `/small` | 8 | 200 | 7.471 to 7.480 | 8.329 to 8.617 | 32.258 to 52.983 |
| MCP over standard input: write and run | `/small` | 8 | 200 | 6.683 to 6.848 | 8.297 to 9.556 | 13.621 to 23.558 |
| Browser: save and GET | `/large` | 196 | 200 | 36.966 to 37.533 | 45.044 to 51.834 | 55.171 to 58.143 |
| HTTP API: write and run | `/large` | 196 | 200 | 37.430 to 37.723 | 44.240 to 51.249 | 53.369 to 57.219 |
| MCP over HTTP: write and run | `/large` | 196 | 200 | 37.556 to 37.960 | 48.657 to 50.882 | 55.975 to 59.147 |
| MCP over standard input: write and run | `/large` | 196 | 200 | 36.609 to 37.120 | 43.746 to 48.803 | 54.784 to 57.396 |

- **The first request after a change takes as long as in 0.1.5 through every way.** The medians
  overlap with those of 0.1.5 through every way and for both pages, for example 7.02 to 7.10 ms
  against 7.04 to 7.14 ms as a browser asks for the small page, and 36.97 to 37.53 ms against 37.29
  to 37.62 ms for the large one.
- **An unchanged call of the small page through the three ways of the interface lies lower than the
  numbers of 0.1.5:** 0.357 to 0.375 ms against 0.381 to 0.395 ms through the HTTP API, 0.398 to
  0.400 ms against 0.403 to 0.414 ms through MCP over HTTP, 0.085 to 0.102 ms against 0.106 to 0.108
  ms through MCP over standard input. They were measured three hours apart, not in turn.

### The first start and the size in 0.1.6

| Measurement | 0.1.5 | 0.1.6 |
| --- | ---: | ---: |
| First start with an empty cache folder until the address is printed, three starts each, in turn | 14.47 to 14.53 s | 14.44 to 14.74 s |
| Prepared standard library in the cache folder | 104,683,038 bytes | 104,683,038 bytes |
| Release binary | 1,321,072 bytes in the checkout, 1,321,192 bytes as installed | 1,338,992 bytes |
| `cargo build --release` from a clean target directory | 6.37 s | 6.46 s |
| File of the translated library functions in the cache folder | 787,551 bytes | 787,551 bytes |
| Resident memory of the server before 2,000 further preparations | 35.6 to 35.7 MiB | 33.8 to 33.9 MiB |
| Resident memory of the server after them | 35.6 to 35.7 MiB | 33.8 to 33.9 MiB |

The first start takes as long as before, and the prepared library is the same. The binary is 1.4
percent larger. Over the 2,000 preparations of the benchmark the server did not grow in either
version. In the benchmark the server of 0.1.6 held 1.7 to 1.9 MiB less than the one of 0.1.5, in
every run; in `endurance` both held the same. That was not looked into. The build time of 0.1.5 is
the one measured for its own section.

### Preparations with four clients and on a busy machine

The ignored test `endurance`, as in the section of 0.1.0: it edits a program of 196 lines
(`abstractions.rs`) again and again and asks for it, so every request is a preparation. It ran
three times, with the library dropped from the page cache before each run. "Busy" means that one
process per processor, 32 of them, ran an endless loop during the measurement. The numbers of
0.1.5 are those of its section, measured the same day from 17:24 to 17:51, three hours earlier.

| Measurement | Samples per run | Lowest | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: | ---: |
| First preparation of a fresh analysis process | 20 | 79.660 to 82.142 | 88.279 to 98.064 | 104.151 to 106.984 | 917.468 to 945.028 |
| Preparation, one client, quiet machine | 300 | 33.951 to 34.413 | 36.399 to 36.627 | 45.470 to 46.942 | 51.248 to 62.753 |
| Preparation, four clients on four pages, quiet machine | 1200 | 30.675 to 30.936 | 36.163 to 36.218 | 43.242 to 43.925 | 52.692 to 55.007 |
| Preparation, one client, every processor busy | 300 | 55.298 to 62.847 | 103.820 to 104.499 | 114.820 to 116.015 | 122.017 to 130.709 |
| Preparation, four clients on four pages, every processor busy | 1200 | 52.688 to 60.481 | 102.656 to 103.409 | 115.111 to 116.840 | 129.839 to 133.812 |

- **Preparations on a quiet machine take as long as in 0.1.5:** 36.4 to 36.6 ms with one client
  against 36.3 to 36.6 ms, and 36.2 ms with four clients against 36.1 to 36.2 ms.
- **On a busy machine one client lies 0.7 to 2.4 ms higher,** 103.8 to 104.5 ms against 102.1 to
  103.1 ms, comparing the bounds of the ranges. With four clients the ranges overlap: 102.7 to
  103.4 ms against 102.2 to 102.9 ms. The two versions were measured three hours apart, with 32
  endless loops on the machine, and this was not looked into further.
- **A fresh analysis process needs 88 to 98 ms for its first preparation of this program,**
  against 84 to 98 ms.

### Memory over 25,005 preparations in 0.1.6

The same three runs of `endurance` read the resident size of each process, and its anonymous
memory from `/proc/<pid>/smaps_rollup`: 5,001 preparations of one page with one client, then
20,004 preparations of four pages with four clients. In MiB:

| Preparations | Clients | Server | Analysis processes | Each analysis process | All processes together | Anonymous memory of all processes |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.8 to 27.9 | 1 | 30.4 to 30.5 | 58.2 to 58.3 | 12.7 |
| 1 | 1 | 31.7 | 1 | 98.8 to 99.1 | 130.5 to 130.8 | 37.5 to 37.7 |
| 1,001 | 1 | 32.3 | 1 | 120.3 to 120.8 | 152.6 to 153.0 | 59.3 to 59.7 |
| 3,001 | 1 | 32.6 | 1 | 120.5 to 120.8 | 153.1 to 153.3 | 59.7 to 60.0 |
| 5,001 | 1 | 32.6 | 1 | 120.5 to 121.0 | 153.1 to 153.5 | 59.7 to 60.2 |
| 4 | 4 | 42.8 to 43.0 | 4 | 98.7 to 99.2 | 438.1 to 438.8 | 139.7 to 140.0 |
| 4,004 | 4 | 45.2 to 45.3 | 4 | 111.8 to 139.0 | 536.3 to 572.9 | 236.5 to 272.9 |
| 12,004 | 4 | 45.3 to 45.4 | 4 | 121.1 to 139.6 | 568.2 to 578.8 | 268.2 to 278.6 |
| 20,004 | 4 | 45.3 to 46.0 | 4 | 121.5 to 139.8 | 568.8 to 587.4 | 268.8 to 287.1 |

- **The server takes as much memory as in 0.1.5:** 32.6 MiB after 5,001 preparations with one
  client, against 32.6 to 32.7 MiB, and 45.2 to 46.0 MiB with four clients, against 45.1 to 45.5
  MiB.
- **All processes together with four clients take 536 to 593 MiB, against 527 to 598 MiB,** over
  every reading from 4,004 preparations on, also the ones after 8,004 and 16,004 that the table
  leaves out. A single analysis process took 112 to 140 MiB over the same readings, against 107 to
  140 MiB.

### Memory with 24 pages

The phase `pages`, as in the section of 0.1.4, one run per version, at 20:47, right after the
measurement `endurance`.

| After | 0.1.5, server | 0.1.6, server | 0.1.5, analysis process | 0.1.6, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 26.5 MiB | 26.5 MiB |
| 24 pages, first preparation of each | 76.0 MiB | 76.0 MiB | 119.7 MiB | 123.1 MiB |
| the first edit of every page | 82.4 MiB | 82.4 MiB | 132.6 MiB | 130.0 MiB |
| the second edit of every page | 82.7 MiB | 82.7 MiB | 133.5 MiB | 130.3 MiB |

- **24 pages take as much memory in the server as in 0.1.5.** The analysis process was 3.4 MiB
  larger after the first preparation of every page and 2.6 to 3.2 MiB smaller after the edits.
  In the run for the section of 0.1.5, 0.1.5 built in the checkout had 124.8 MiB after the first
  preparations, so two runs of 0.1.5 differ by 5 MiB there.

## 0.1.5

Measured on 2026-11-30 between 16:55 and 17:51 on the Linux machine described under 0.0.3, with
the same toolchain and after the same start of the machine as the measurements of 0.1.1 to
0.1.4. 0.1.5 lets a page answer a form (see [`CHANGELOG.md`](CHANGELOG.md)). What changed on the
way of a request that is no form: the server reads the method before it chooses the page, the
analysis process looks for a second entry point `post` when it prepares a page, and the
interpreter is given the entry point to call instead of finding it in the program. None of the
pages measured here has `pub fn post`, so these numbers show what the change costs pages that
were there.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, running since the restart of 2026-11-28 at 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 1,321,072 bytes |
| Compared with | `rusterpret` 0.1.4 as installed from crates.io, 1,291,176 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | quiet, apart from one disturbance. `measure.py` starts a run when the load average of the last minute is not above 0.9, and repeats a run of the benchmark in which other processes used much processor time. At 17:00 a check of another session on the same machine ran for about a minute: the first run of the benchmark of 0.1.5 and the second run of 0.1.4 were repeated, and the kept first run of 0.1.5 had 0.19 processors used by other processes. In all other runs other processes used 0.04 to 0.09 processors |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Everything in this section was measured with `measure.py` of the repository, with the phases
`benchmarks`, `pause`, `starts`, `interface`, `endurance` and `pages`, on the code that is
published, except the direct comparison under the first table, which says how it was measured.
Every table gives the lowest and the highest value of three runs, in milliseconds unless a column
says otherwise, except the table of the phase `pause`, with 15 starts per line, and the one with
24 pages, with one run per version. The prepared libraries were dropped from the page cache before
every run of the benchmark and of `endurance`. The phases `written` and `long` were not run for
0.1.5: the state of the page cache is in the section of 0.1.1, the memory over 100,000
preparations in the section of 0.1.0.

### Requests in 0.1.5

| Measurement | Samples per run | 0.1.4 median | 0.1.4 p95 | 0.1.5 median | 0.1.5 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.627 to 6.718 | 7.619 to 10.982 | 6.663 to 7.174 | 8.848 to 11.072 |
| First request of a fresh process (includes the first preparation) | 20 | 34.822 to 36.073 | 51.711 to 52.613 | 34.977 to 36.702 | 48.356 to 52.414 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.141 to 0.182 | 0.171 to 0.222 | 0.165 to 0.203 | 0.206 to 0.260 |
| Request after an edit, 7-line program | 300 | 6.333 to 6.553 | 7.271 to 9.852 | 6.341 to 6.537 | 7.165 to 9.387 |
| Request after an edit, 59-line program | 300 | 8.009 to 8.216 | 9.142 to 12.083 | 8.072 to 8.253 | 8.861 to 10.970 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.224 to 10.301 | 15.030 to 15.730 | 10.208 to 10.309 | 11.485 to 13.720 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 36.486 to 36.694 | 43.281 to 45.304 | 36.346 to 36.858 | 43.529 to 44.003 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 25.299 to 25.680 | 27.443 to 38.900 | 25.381 to 25.594 | 27.402 to 33.158 |
| Request `fib(27)`, interpreted | 30 | 34.670 to 35.070 | 35.970 to 38.366 | 34.866 to 36.683 | 36.243 to 58.171 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.574 to 0.596 | 0.586 to 0.601 | 0.578 to 0.601 | 0.587 to 0.612 |
| Request stopped by the step limit | 10 | 525.530 to 531.504 | 537.357 to 548.200 | 530.292 to 555.426 | 536.948 to 569.071 |

What the numbers say:

- **A request after an edit takes as long as in 0.1.4:** 6.34 to 6.54 ms against 6.33 to 6.55 ms
  for the 7-line program, 36.35 to 36.86 ms against 36.49 to 36.69 ms for 196 lines, and 25.38 to
  25.59 ms against 25.30 to 25.68 ms for the page with a module.
- **One run of 0.1.5 was slower in every line that only computes.** The second run took 36.68 ms
  for `fib(27)` and 555.4 ms until the step limit, and the benchmark reported 174.2 million steps
  per second, where the two other runs of 0.1.5 reported 183.3 and 182.9 million and those of
  0.1.4 182.0 to 184.3 million. Other processes used 0.04 processors during that run. A direct
  comparison right after the series, with both programs started side by side and asked in turn,
  40 rounds twice, gave the same `fib(27)` for both: medians of 34.51 and 34.52 ms for 0.1.5
  against 34.62 and 34.40 ms for 0.1.4. The interpreter did not change in 0.1.5, apart from the
  entry point it is given. The open work in `CONTRIBUTING.md` has recorded since 0.1.1 that
  single runs of one build differ by more than two builds do.
- **An unchanged request of the 7-line program** takes 0.165 to 0.203 ms against 0.141 to 0.182
  ms. The ranges overlap. In the direct comparison the medians were 0.419 and 0.413 ms against
  0.422 and 0.403 ms, measured from Python with a new connection per request.
- **The first request of a fresh process** takes 34.98 to 36.70 ms against 34.82 to 36.07 ms.

The first request, sent a while after the address was printed, measured by the phase `pause`: 15
starts of the server with `examples/calculator.rs` per line.

| Pause before the first request | 0.1.4 median | 0.1.4 lowest and highest | 0.1.5 median | 0.1.5 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 35.1 | 33.3 to 1053.1 | 34.0 | 33.0 to 49.3 |
| 0.2 seconds | 26.6 | 25.2 to 30.4 | 26.3 | 25.3 to 40.3 |
| 0.5 seconds | 26.6 | 25.2 to 29.4 | 27.4 | 25.2 to 40.8 |
| 1.0 seconds | 26.6 | 25.3 to 42.5 | 26.6 | 25.0 to 41.4 |

### Ordinary pages in 0.1.5

The test programs of the project and the acceptance example, each as a prepared page with `x=39`
and as the same function compiled natively into the test process, timed 2,000 times per run after
300 ms of warming. The native times are in microseconds.

| Program | Lines | Steps per request, 0.1.4 | Steps per request, 0.1.5 | 0.1.4 median | 0.1.5 median | 0.1.5 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 447 | 447 | 0.158 to 0.177 | 0.140 to 0.164 | 0.158 to 0.224 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.228 to 0.248 | 0.210 to 0.255 | 0.265 to 0.335 | 0.32 to 0.34 |
| `examples/vorgaenge`, page and module | 101 | 9,957 | 9,957 | 0.314 to 0.329 | 0.324 to 0.330 | 0.467 to 0.538 | 0.50 to 0.51 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.369 to 0.378 | 0.373 to 0.402 | 0.416 to 0.614 | 1.27 to 1.37 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.366 to 0.368 | 0.346 to 0.373 | 0.423 to 0.609 | 1.62 to 1.64 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.448 to 0.452 | 0.444 to 0.458 | 0.483 to 0.677 | 1.82 to 1.93 |
| `system.rs` | 101 | 39,664 to 39,824 | 39,755 to 39,834 | 0.479 to 0.563 | 0.478 to 0.552 | 0.533 to 0.591 | 1.25 to 1.30 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.795 to 0.826 | 0.817 to 0.845 | 0.920 to 1.013 | 4.45 to 4.62 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.017 to 1.026 | 1.023 to 1.067 | 1.131 to 1.213 | 5.25 to 5.58 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.194 to 3.248 | 3.168 to 3.365 | 3.727 to 4.521 | 26.30 to 26.57 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.628 to 9.224 | 8.402 to 9.015 | 9.644 to 10.387 | 83.25 to 86.48 |

- **The eleven programs answer as fast as in 0.1.4.** Their ranges overlap, and every program
  executes the same number of steps, except `system.rs`, which fills a `HashMap` whose hashes
  start from random bytes, so its count differs from request to request in both versions.

### The same call through four ways

The phase `interface`, as in the section of 0.1.2: one server with `--api` and one with
`rusterpret mcp` on a folder of two pages, `examples/calculator.rs` with 8 lines and
`abstractions.rs` with 196 lines, asked through four ways by a client in Python. The phase
measures the new program only. The numbers of 0.1.4 are those of its section, measured the same
day at 13:06, about four hours earlier.

An unchanged page:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.296 to 0.349 | 0.368 to 0.377 | 0.761 to 0.874 |
| HTTP API: run | `/small` | 8 | 2000 | 0.381 to 0.395 | 0.399 to 0.412 | 0.564 to 0.770 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.403 to 0.414 | 0.420 to 0.433 | 0.552 to 0.793 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.106 to 0.108 | 0.112 to 0.194 | 0.147 to 0.269 |
| Browser: GET | `/large` | 196 | 2000 | 0.548 to 0.552 | 0.575 to 0.606 | 1.143 to 1.232 |
| HTTP API: run | `/large` | 196 | 2000 | 0.580 | 0.609 to 0.613 | 1.214 to 1.309 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.607 to 0.611 | 0.634 to 0.638 | 1.158 to 1.241 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.282 to 0.293 | 0.505 to 0.538 | 0.617 to 0.875 |

The first request after a change:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: save and GET | `/small` | 8 | 200 | 7.043 to 7.141 | 7.816 to 11.679 | 10.368 to 131.280 |
| HTTP API: write and run | `/small` | 8 | 200 | 7.355 to 7.504 | 7.794 to 8.823 | 11.015 to 37.963 |
| MCP over HTTP: write and run | `/small` | 8 | 200 | 7.427 to 7.471 | 7.917 to 8.622 | 10.321 to 23.509 |
| MCP over standard input: write and run | `/small` | 8 | 200 | 6.681 to 6.779 | 7.644 to 10.121 | 10.591 to 72.578 |
| Browser: save and GET | `/large` | 196 | 200 | 37.292 to 37.622 | 42.958 to 47.450 | 53.757 to 62.141 |
| HTTP API: write and run | `/large` | 196 | 200 | 37.425 to 37.795 | 48.193 to 50.585 | 55.525 to 57.381 |
| MCP over HTTP: write and run | `/large` | 196 | 200 | 37.712 to 37.957 | 44.717 to 51.950 | 52.327 to 70.860 |
| MCP over standard input: write and run | `/large` | 196 | 200 | 36.197 to 37.158 | 42.413 to 45.246 | 53.580 to 167.931 |

What the numbers say:

- **A change of the small page takes as long as in 0.1.4** through every way, for example 7.04 to
  7.14 ms against 7.00 to 7.06 ms as a browser asks.
- **A change of the large page lies 0.2 to 0.5 ms higher as a browser asks, through the HTTP API
  and through MCP over HTTP,** comparing the bounds of the ranges: 37.29 to 37.62 ms against 37.09
  to 37.17 ms as a browser asks, and 37.71 to 37.96 ms against 37.38 to 37.59 ms through MCP over
  HTTP. Through MCP over standard input the ranges overlap. The benchmark, which measured both
  versions in turn, shows no difference for the same program, 36.35 to 36.86 ms against 36.49 to
  36.69 ms.
- **An unchanged call of the small page lies 0.002 to 0.017 ms higher through the three ways of
  the interface,** comparing the bounds of the ranges: 0.381 to 0.395 ms against 0.377 to 0.378 ms
  through the HTTP API, 0.403 to 0.414 ms against 0.401 to 0.403 ms through MCP over HTTP, and
  0.106 to 0.108 ms against 0.089 to 0.106 ms through MCP over standard input. As a browser asks,
  the small page takes 0.296 to 0.349 ms against 0.291 to 0.351 ms, and the large page lies within
  0.004 ms of 0.1.4 through every way.

### The first start and the size in 0.1.5

| Measurement | 0.1.4 | 0.1.5 |
| --- | ---: | ---: |
| First start with an empty cache folder until the address is printed, three starts each, in turn | 14.67 to 14.75 s | 14.53 to 14.75 s |
| Prepared standard library in the cache folder | 104,683,038 bytes | 104,683,038 bytes |
| Release binary | 1,291,024 bytes in the checkout, 1,291,176 bytes as installed | 1,321,072 bytes |
| `cargo build --release` from a clean target directory | 6.12 s | 6.37 s |
| File of the translated library functions in the cache folder | 787,551 bytes | 787,551 bytes |
| Resident memory of the server before 2,000 further preparations | 33.8 to 35.6 MiB | 35.7 MiB |
| Resident memory of the server after them | 33.8 to 35.6 MiB | 35.7 MiB |

The first start takes as long as before, and the prepared library is the same. The binary is 2
percent larger. Over the 2,000 preparations of the benchmark the server did not grow in either
version. The build time of 0.1.4 is the one measured for its own section.

### Preparations with four clients and on a busy machine

The ignored test `endurance`, as in the section of 0.1.0: it edits a program of 196 lines
(`abstractions.rs`) again and again and asks for it, so every request is a preparation. It ran
three times, with the library dropped from the page cache before each run. "Busy" means that one
process per processor, 32 of them, ran an endless loop during the measurement. The numbers of
0.1.4 are those of its section, measured the same day at 13:09, about four hours earlier.

| Measurement | Samples per run | Lowest | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: | ---: |
| First preparation of a fresh analysis process | 20 | 78.228 to 79.187 | 84.133 to 97.614 | 99.558 to 106.117 | 877.120 to 903.681 |
| Preparation, one client, quiet machine | 300 | 34.263 to 34.810 | 36.335 to 36.586 | 43.585 to 46.641 | 51.424 to 60.888 |
| Preparation, four clients on four pages, quiet machine | 1200 | 30.489 to 30.987 | 36.125 to 36.202 | 42.672 to 45.058 | 53.816 to 56.697 |
| Preparation, one client, every processor busy | 300 | 61.260 to 77.515 | 102.069 to 103.122 | 113.808 to 116.065 | 127.613 to 132.931 |
| Preparation, four clients on four pages, every processor busy | 1200 | 51.918 to 64.012 | 102.221 to 102.870 | 114.054 to 117.254 | 127.160 to 135.650 |

What the numbers say:

- **Preparations take as long as in 0.1.4:** 36.3 to 36.6 ms with one client against 36.2 ms,
  36.1 to 36.2 ms with four clients, as before, and 102 to 103 ms on a busy machine against 102
  to 104 ms.
- **A fresh analysis process needs 84 to 98 ms for its first preparation of this program,**
  against 85 to 94 ms.

### Memory over 25,005 preparations in 0.1.5

The same three runs of `endurance` read the resident size of each process, and its anonymous
memory from `/proc/<pid>/smaps_rollup`: 5,001 preparations of one page with one client, then
20,004 preparations of four pages with four clients. In MiB:

| Preparations | Clients | Server | Analysis processes | Each analysis process | All processes together | Anonymous memory of all processes |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.9 | 1 | 30.3 to 30.5 | 58.2 to 58.4 | 12.7 |
| 1 | 1 | 31.7 | 1 | 98.7 to 98.9 | 130.4 to 130.7 | 37.5 to 37.8 |
| 1,001 | 1 | 32.3 to 32.4 | 1 | 120.0 to 120.2 | 152.4 to 152.6 | 59.2 to 59.3 |
| 3,001 | 1 | 32.6 to 32.7 | 1 | 120.1 to 120.5 | 152.8 to 153.2 | 59.6 to 59.9 |
| 5,001 | 1 | 32.6 to 32.7 | 1 | 120.1 to 120.5 | 152.8 to 153.2 | 59.5 to 59.9 |
| 4 | 4 | 42.1 to 42.9 | 4 | 98.8 to 99.2 | 438.0 to 438.5 | 139.1 to 139.9 |
| 4,004 | 4 | 45.1 to 45.3 | 4 | 106.7 to 139.2 | 526.9 to 560.7 | 227.1 to 260.9 |
| 12,004 | 4 | 45.1 to 45.5 | 4 | 119.4 to 139.6 | 559.7 to 582.0 | 259.9 to 282.1 |
| 20,004 | 4 | 45.1 to 45.5 | 4 | 124.4 to 139.7 | 564.2 to 592.7 | 264.3 to 292.7 |

What the numbers say:

- **The server takes as much memory as in 0.1.4:** 32.6 to 32.7 MiB after 5,001 preparations
  with one client, against 32.6 MiB, and 45.1 to 45.5 MiB with four clients, against 45.2 to
  45.9 MiB.
- **All processes together with four clients take 527 to 598 MiB, against 517 to 574 MiB,**
  over every reading from 4,004 preparations on, also the ones after 8,004 and 16,004 that the
  table leaves out. The ranges overlap, and 0.1.5 reaches 24 MiB higher. Over the same readings a
  single analysis process took 107 to 140 MiB, against 112 to 140 MiB in 0.1.4: the highest is the same, and in
  0.1.5 more of the four were near it at the same reading. Their code for a page that has no
  form did not change apart from the search for `post`.

### Memory with 24 pages

The phase `pages`, as in the section of 0.1.4, one run per version, at 17:51, right after the
measurement `endurance`.

| After | 0.1.4, server | 0.1.5, server | 0.1.4, analysis process | 0.1.5, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 26.5 MiB | 26.3 MiB |
| 24 pages, first preparation of each | 76.3 MiB | 76.0 MiB | 125.3 MiB | 124.8 MiB |
| the first edit of every page | 82.6 MiB | 82.4 MiB | 132.4 MiB | 132.3 MiB |
| the second edit of every page | 82.9 MiB | 82.7 MiB | 133.1 MiB | 133.3 MiB |

- **24 pages take as much memory as in 0.1.4,** in the server and in the analysis process. The
  server of 0.1.4 took the same as in the run for its own section, to 0.1 MiB.

## 0.1.4

Measured on 2026-11-30 between 12:50 and 13:39 on the Linux machine described under 0.0.3, with
the same toolchain and after the same start of the machine as the measurements of 0.1.1 to
0.1.3. 0.1.4 changes the way of a preparation (see [`CHANGELOG.md`](CHANGELOG.md)): the
analysis process sends the kept library functions of a page to the server once, and afterwards
only the ones it has added, and a page goes to the analysis process that keeps its functions
whenever that one is free. The interpreter finds a function in two lists instead of one.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, running since the restart of 2026-11-28 at 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 1,291,024 bytes |
| Compared with | `rusterpret` 0.1.3 as installed from crates.io, 1,254,872 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | quiet. `measure.py` starts a run when the load average of the last minute is not above 0.9. Other processes used 0.02 to 0.03 processors during the runs |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Everything in this section was measured with `measure.py` of the repository, with the phases
`benchmarks`, `pause`, `starts`, `interface`, `endurance` and `pages`, on the code that is
published, except the comparison of the first request under the first table, which says how it
was measured. Every table gives the lowest and the highest value of three runs, in milliseconds
unless a column says otherwise, except the table of the phase `pause`, with 15 starts per line,
and the one with 24 pages, with one run per version. The prepared libraries were dropped from the page cache before
every run of the benchmark and of `endurance`. The phases `written` and `long` were not run for
0.1.4: the state of the page cache is in the section of 0.1.1, the memory over 100,000
preparations in the section of 0.1.0.

### Requests in 0.1.4

| Measurement | Samples per run | 0.1.3 median | 0.1.3 p95 | 0.1.4 median | 0.1.4 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.597 to 6.706 | 7.174 to 7.535 | 6.583 to 6.926 | 7.812 to 10.042 |
| First request of a fresh process (includes the first preparation) | 20 | 34.405 to 35.239 | 48.870 to 50.916 | 34.813 to 36.151 | 50.482 to 54.412 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.141 to 0.178 | 0.177 to 0.229 | 0.141 to 0.189 | 0.176 to 0.220 |
| Request after an edit, 7-line program | 300 | 10.042 to 10.171 | 11.168 to 11.474 | 6.334 to 6.566 | 7.323 to 9.229 |
| Request after an edit, 59-line program | 300 | 11.601 to 11.997 | 12.385 to 13.218 | 7.985 to 8.222 | 9.234 to 11.304 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.218 to 10.282 | 11.728 to 14.100 | 10.147 to 10.341 | 11.763 to 13.386 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 40.894 to 41.277 | 46.869 to 47.417 | 36.134 to 36.404 | 42.132 to 42.520 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 28.875 to 29.298 | 30.379 to 31.236 | 25.089 to 25.211 | 26.641 to 26.966 |
| Request `fib(27)`, interpreted | 30 | 34.136 to 34.728 | 35.615 to 44.645 | 34.212 to 34.974 | 35.418 to 43.102 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.525 to 0.567 | 0.537 to 0.576 | 0.537 to 0.545 | 0.547 to 0.553 |
| Request stopped by the step limit | 10 | 509.138 to 528.476 | 529.812 to 560.361 | 524.708 to 526.547 | 537.160 to 553.659 |

What the numbers say:

- **A request after an edit takes 3.4 to 5.2 ms less:** 6.33 to 6.57 ms against 10.04 to 10.17
  ms for the 7-line program, 7.99 to 8.22 ms against 11.60 to 12.00 ms for 59 lines, 36.13 to
  36.40 ms against 40.89 to 41.28 ms for 196 lines, and 25.09 to 25.21 ms against 28.88 to 29.30
  ms for the page with a module. For the smallest page that is a third less. The section of
  0.1.3 had measured about 0.004 ms for every kept library function that a preparation carries,
  and 973 of them are 3.9 ms.
- **The answer with a diagnostic takes as long as before,** 10.15 to 10.34 ms against 10.22 to
  10.28 ms. It sends no program.
- **The interpreter is as fast as in 0.1.3.** `fib(27)` takes 34.21 to 34.97 ms against 34.14 to
  34.73 ms, the benchmark reports 182.5 to 186.8 million steps per second against 183.9 to
  187.0 million, and a request that the step limit stops takes 524.7 to 526.5 ms against 509.1
  to 528.5 ms. The ranges overlap.
- **The first request of a fresh process** takes 34.81 to 36.15 ms against 34.41 to 35.24 ms
  in this table. Its first preparation sends every kept function, as before. A direct
  comparison afterwards started each program 100 times in turn, three times, with
  `examples/calculator.rs` and the request sent as soon as the address was printed: the medians
  were 34.19, 34.30 and 34.18 ms for 0.1.4 against 34.30, 34.24 and 34.16 ms for 0.1.3. There is
  no difference.
- **An unchanged request of the 7-line program** takes 0.141 to 0.189 ms against 0.141 to 0.178
  ms.

The first request, sent a while after the address was printed, measured by the phase `pause`: 15
starts of the server with `examples/calculator.rs` per line.

| Pause before the first request | 0.1.3 median | 0.1.3 lowest and highest | 0.1.4 median | 0.1.4 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 34.8 | 33.3 to 833.3 | 35.5 | 34.0 to 52.1 |
| 0.2 seconds | 26.5 | 25.4 to 28.2 | 26.7 | 25.7 to 40.5 |
| 0.5 seconds | 26.9 | 26.0 to 41.8 | 26.8 | 26.1 to 27.7 |
| 1.0 seconds | 27.3 | 26.2 to 43.2 | 26.8 | 26.1 to 28.7 |

### Ordinary pages in 0.1.4

The test programs of the project and the acceptance example, each as a prepared page with `x=39`
and as the same function compiled natively into the test process, timed 2,000 times per run after
300 ms of warming. The native times are in microseconds.

| Program | Lines | Steps per request, 0.1.3 | Steps per request, 0.1.4 | 0.1.3 median | 0.1.4 median | 0.1.4 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 447 | 447 | 0.142 to 0.165 | 0.144 to 0.180 | 0.169 to 0.213 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.208 to 0.229 | 0.213 to 0.261 | 0.257 to 0.319 | 0.32 to 0.34 |
| `examples/vorgaenge`, page and module | 101 | 9,957 | 9,957 | 0.304 to 0.316 | 0.301 to 0.318 | 0.337 to 0.530 | 0.49 to 0.51 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.375 to 0.383 | 0.372 to 0.421 | 0.450 to 0.627 | 1.25 to 1.32 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.361 to 0.369 | 0.368 to 0.411 | 0.454 to 0.601 | 1.56 to 1.66 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.449 to 0.511 | 0.451 to 0.523 | 0.514 to 0.564 | 1.78 to 1.87 |
| `system.rs` | 101 | 39,692 to 39,962 | 39,725 to 40,045 | 0.475 to 0.496 | 0.477 to 0.509 | 0.528 to 0.583 | 1.26 to 1.34 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.813 to 0.822 | 0.798 to 0.849 | 0.905 to 0.982 | 4.53 to 4.69 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.020 to 1.028 | 1.024 to 1.049 | 1.149 to 1.191 | 5.09 to 5.48 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.234 to 3.286 | 3.215 to 3.284 | 4.266 to 4.325 | 24.51 to 26.19 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.580 to 8.692 | 8.476 to 8.990 | 9.849 to 10.158 | 79.23 to 87.20 |

- **All eleven programs answer as fast as in 0.1.3.** Their ranges overlap, and every program
  executes the same number of steps, except `system.rs`, which fills a `HashMap` whose hashes
  start from random bytes, so its count differs from request to request in both versions.

### The same call through four ways

The phase `interface`, as in the section of 0.1.2: one server with `--api` and one with
`rusterpret mcp` on a folder of two pages, `examples/calculator.rs` with 8 lines and
`abstractions.rs` with 196 lines, asked through four ways by a client in Python. The phase
measures the new program only. The numbers of 0.1.3 are those of its section, measured on the
evening before, after the same start of the machine.

An unchanged page:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.291 to 0.351 | 0.364 to 0.394 | 0.730 to 0.928 |
| HTTP API: run | `/small` | 8 | 2000 | 0.377 to 0.378 | 0.393 to 0.395 | 0.531 to 0.576 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.401 to 0.403 | 0.417 to 0.421 | 0.558 to 0.648 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.089 to 0.106 | 0.095 to 0.113 | 0.127 to 0.176 |
| Browser: GET | `/large` | 196 | 2000 | 0.549 to 0.551 | 0.575 to 0.584 | 1.037 to 1.232 |
| HTTP API: run | `/large` | 196 | 2000 | 0.577 to 0.578 | 0.602 to 0.611 | 1.133 to 1.177 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.608 to 0.609 | 0.633 to 0.637 | 1.092 to 1.215 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.279 to 0.292 | 0.291 to 0.538 | 0.455 to 0.656 |

The first request after a change:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: save and GET | `/small` | 8 | 200 | 7.002 to 7.055 | 7.586 to 8.468 | 10.313 to 21.189 |
| HTTP API: write and run | `/small` | 8 | 200 | 7.336 to 7.388 | 7.780 to 8.055 | 10.731 to 11.196 |
| MCP over HTTP: write and run | `/small` | 8 | 200 | 7.431 to 7.478 | 8.257 to 8.829 | 10.562 to 54.539 |
| MCP over standard input: write and run | `/small` | 8 | 200 | 6.668 to 6.693 | 7.252 to 7.869 | 10.572 to 35.866 |
| Browser: save and GET | `/large` | 196 | 200 | 37.091 to 37.168 | 43.678 to 46.200 | 54.388 to 59.272 |
| HTTP API: write and run | `/large` | 196 | 200 | 37.211 to 37.574 | 45.026 to 50.365 | 51.474 to 54.849 |
| MCP over HTTP: write and run | `/large` | 196 | 200 | 37.380 to 37.586 | 48.057 to 49.165 | 51.682 to 58.481 |
| MCP over standard input: write and run | `/large` | 196 | 200 | 36.456 to 37.022 | 42.107 to 44.128 | 48.312 to 57.870 |

What the numbers say:

- **A change takes 3.0 to 5.4 ms less, through every way:** 7.00 to 7.06 ms against 10.33 to
  10.71 ms for the small page as a browser asks, and 37.09 to 37.17 ms against 41.70 to 41.98
  ms for the large one. The least is for the small page through MCP over standard input, 3.0 to
  3.4 ms, the most for the large one through the same way, up to 5.4 ms.
- **An unchanged call takes about as long as in 0.1.3:** 0.377 to 0.378 ms through the HTTP
  API for the small page, as before. For the large page the medians lie 0.002 to 0.005 ms higher
  through three of the four ways, for example 0.577 to 0.578 ms against 0.574 to 0.576 ms
  through the HTTP API, measured on two different days.

### The first start and the size in 0.1.4

| Measurement | 0.1.3 | 0.1.4 |
| --- | ---: | ---: |
| First start with an empty cache folder until the address is printed, three starts each, in turn | 14.51 to 14.63 s | 14.16 to 14.66 s |
| Prepared standard library in the cache folder | 104,683,038 bytes | 104,683,038 bytes |
| Release binary | 1,254,856 bytes in the checkout, 1,254,872 bytes as installed | 1,291,024 bytes |
| `cargo build --release` from a clean target directory | 5.84 s | 6.12 s |
| File of the translated library functions in the cache folder | 787,733 bytes | 787,551 bytes |
| Resident memory of the server before 2,000 further preparations | 36.0 to 38.0 MiB | 33.9 to 35.7 MiB |
| Resident memory of the server after them | 36.0 to 38.0 MiB | 33.9 to 35.7 MiB |

The first start takes as long as before. The binary is 3 percent larger, and the build of 0.1.3
is the one measured for its own section. In the benchmark the server takes 2.1 to 2.4 MiB less,
and over the 2,000 preparations it did not grow in either version.

### Preparations with four clients and on a busy machine

The ignored test `endurance`, as in the section of 0.1.0: it edits a program of 196 lines
(`abstractions.rs`) again and again and asks for it, so every request is a preparation. It ran
three times, with the library dropped from the page cache before each run. "Busy" means that one
process per processor, 32 of them, ran an endless loop during the measurement. The numbers of
0.1.3 are those of its section.

| Measurement | Samples per run | Lowest | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: | ---: |
| First preparation of a fresh analysis process | 20 | 78.198 to 78.687 | 85.496 to 94.477 | 103.671 to 105.657 | 849.806 to 914.037 |
| Preparation, one client, quiet machine | 300 | 32.580 to 34.827 | 36.206 to 36.237 | 42.266 to 43.177 | 50.059 to 50.944 |
| Preparation, four clients on four pages, quiet machine | 1200 | 30.364 to 31.093 | 36.098 to 36.183 | 42.129 to 42.994 | 53.530 to 55.050 |
| Preparation, one client, every processor busy | 300 | 54.379 to 67.119 | 102.102 to 104.030 | 113.748 to 114.840 | 124.003 to 132.979 |
| Preparation, four clients on four pages, every processor busy | 1200 | 53.320 to 54.439 | 102.048 to 102.342 | 114.679 to 115.688 | 131.573 to 137.088 |

What the numbers say:

- **Preparations take 9 to 14 percent less than in 0.1.3:** 36.2 ms with one client against
  40.8 to 41.5 ms, 36.1 to 36.2 ms with four clients against 41.8 to 42.0 ms, and 102 to 104 ms
  on a busy machine against 114 to 116 ms.
- **A fresh analysis process needs 85 to 94 ms for its first preparation of this program,**
  against 87 to 97 ms.
- **The slowest preparation on a busy machine took 137 ms, the slowest of all 0.91 seconds.**
  That one is the first of a run, when the library is not in the page cache and is read from
  the disk.

### Memory over 25,005 preparations in 0.1.4

The same three runs of `endurance` read the resident size of each process, and its anonymous
memory from `/proc/<pid>/smaps_rollup`: 5,001 preparations of one page with one client, then
20,004 preparations of four pages with four clients. In MiB:

| Preparations | Clients | Server | Analysis processes | Each analysis process | All processes together | Anonymous memory of all processes |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.7 to 27.8 | 1 | 30.5 | 58.2 to 58.3 | 12.7 |
| 1 | 1 | 31.6 to 31.7 | 1 | 98.7 to 98.8 | 130.4 to 130.5 | 37.4 to 37.5 |
| 1,001 | 1 | 32.2 to 32.3 | 1 | 120.0 to 120.9 | 152.3 to 153.2 | 59.0 to 59.9 |
| 3,001 | 1 | 32.6 | 1 | 120.1 to 121.0 | 152.7 to 153.6 | 59.3 to 60.2 |
| 5,001 | 1 | 32.6 | 1 | 120.1 to 121.0 | 152.7 to 153.6 | 59.4 to 60.2 |
| 4 | 4 | 42.8 to 42.9 | 4 | 98.4 to 99.0 | 437.7 to 438.7 | 139.1 to 139.9 |
| 4,004 | 4 | 45.2 to 45.3 | 4 | 112.4 to 137.8 | 516.5 to 544.0 | 216.4 to 244.3 |
| 12,004 | 4 | 45.2 to 45.9 | 4 | 112.6 to 135.6 | 535.6 to 554.0 | 235.5 to 253.8 |
| 20,004 | 4 | 45.2 to 45.9 | 4 | 116.0 to 139.2 | 544.9 to 563.4 | 245.1 to 263.1 |

What the numbers say:

- **Before the first request the server and its analysis process take 58 MiB together,** as in
  0.1.3.
- **With one client the server takes 32.6 MiB after 5,001 preparations, against 36.0 MiB,** and
  the analysis process 120 to 121 MiB against 121 to 124 MiB.
- **With four clients the server takes 45 to 46 MiB, against 51 to 57 MiB in 0.1.3,** and all
  processes together 517 to 574 MiB against 616 to 674 MiB. As in the section of 0.1.3, these
  ranges cover every reading from 4,004 preparations on, also the ones after 8,004 and 16,004
  that the table leaves out. The server no longer reads the kept functions of a page again at
  every preparation.

### Memory with 24 pages

The phase `pages`, as in the section of 0.1.0: a folder of 24 pages made from nine of the test
programs, every page asked once and then edited twice, with the anonymous memory of the
analysis process and of the server after every page. One run per version, at 13:38.

| After | 0.1.3, server | 0.1.4, server | 0.1.3, analysis process | 0.1.4, analysis process |
| --- | ---: | ---: | ---: | ---: |
| the first page | 7.1 MiB | 7.1 MiB | 26.8 MiB | 26.8 MiB |
| 24 pages, first preparation of each | 76.2 MiB | 76.3 MiB | 125.7 MiB | 114.7 MiB |
| the first edit of every page | 84.0 MiB | 82.6 MiB | 132.9 MiB | 133.7 MiB |
| the second edit of every page | 85.5 MiB | 82.9 MiB | 133.6 MiB | 134.4 MiB |

- **24 pages take as much memory in the server as before,** about 3 MiB for each. The first
  preparation of every page still sends all kept functions, and the server keeps one copy of
  them for every page, because the analysis process keeps the functions of every page apart.
  The edits afterwards add less: 6.6 MiB over two edits of every page, against 9.3 MiB.
- **Sharing one copy among the pages of an analysis process** would bring the 3 MiB per page
  down. It is in the open work.

## 0.1.3

Measured on 2026-11-29 between 20:04 and 20:59 on the Linux machine described under 0.0.3, with
the same toolchain and after the same start of the machine as the measurements of 0.1.1 and
0.1.2. 0.1.3 corrects the interpreter (see [`CHANGELOG.md`](CHANGELOG.md)). What changed on
the way of a request: before `run` the interpreter calls what the runtime of the library calls
to note the main thread, and after `run` its cleanup, together 439 steps. A function is called
with its frame aligned for its own values, and a call through a pointer compares the number of
its arguments. What changed in the preparation of a page: every direct call is compared with
the function it calls, and 973 translated library functions are kept instead of 924, because
the functions that run around a page are among them.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, running since the restart of 2026-11-28 at 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 1,254,856 bytes |
| Compared with | `rusterpret` 0.1.2 as installed from crates.io, 1,213,952 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | quiet. `measure.py` starts a run when the load average of the last minute is not above 0.9. Other processes used 0.02 to 0.05 processors during the runs |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Everything in this section was measured with `measure.py` of the repository, with the phases
`benchmarks`, `pause`, `starts`, `interface` and `endurance`, on the code that is published,
except the one comparison of kept library functions under the first table, which says how it
was measured, and the first series at the end.
Every table gives the lowest and the highest value of three runs, in milliseconds unless a
column says otherwise. The prepared libraries were dropped from the page cache before every run
of the benchmark and of `endurance`. The phases `written`, `pages` and `long` were not run for
0.1.3: the state of the page cache is in the section of 0.1.1, the memory with 24 pages and
over 100,000 preparations in the section of 0.1.0.

### Requests in 0.1.3

| Measurement | Samples per run | 0.1.2 median | 0.1.2 p95 | 0.1.3 median | 0.1.3 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.599 to 6.740 | 7.265 to 7.744 | 6.589 to 6.656 | 7.124 to 10.048 |
| First request of a fresh process (includes the first preparation) | 20 | 33.520 to 34.345 | 49.916 to 50.994 | 34.589 to 34.883 | 51.127 to 51.900 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.144 to 0.161 | 0.185 to 0.212 | 0.155 to 0.177 | 0.187 to 0.228 |
| Request after an edit, 7-line program | 300 | 9.681 to 9.886 | 10.325 to 17.139 | 9.975 to 10.071 | 10.898 to 11.370 |
| Request after an edit, 59-line program | 300 | 11.317 to 11.620 | 12.517 to 19.381 | 11.708 to 11.991 | 12.633 to 13.255 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.249 to 10.332 | 14.295 to 17.875 | 10.288 to 10.387 | 11.726 to 15.085 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 40.398 to 40.799 | 45.177 to 47.377 | 41.153 to 41.209 | 46.390 to 47.120 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 28.528 to 28.762 | 30.205 to 30.719 | 29.049 to 29.600 | 30.460 to 31.862 |
| Request `fib(27)`, interpreted | 30 | 33.358 to 33.444 | 34.673 to 48.406 | 33.186 to 33.834 | 35.062 to 41.851 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.524 to 0.565 | 0.544 to 0.578 | 0.501 to 0.571 | 0.512 to 0.578 |
| Request stopped by the step limit | 10 | 511.849 to 515.973 | 520.269 to 532.361 | 519.938 to 525.301 | 525.236 to 539.782 |

What the numbers say:

- **The interpreter is as fast as in 0.1.2.** `fib(27)` takes 33.19 to 33.83 ms against 33.36
  to 33.44 ms, and the benchmark reports 188.7 to 192.6 million steps per second for 0.1.3 and
  191.0 to 191.4 million for 0.1.2.
- **A request after an edit takes 0.1 to 1.1 ms longer:** 9.98 to 10.07 ms against 9.68 to
  9.89 ms for the 7-line program, 11.71 to 11.99 ms against 11.32 to 11.62 ms for 59 lines,
  41.15 to 41.21 ms against 40.40 to 40.80 ms for 196 lines, and 29.05 to 29.60 ms against
  28.53 to 28.76 ms for the page with a module. Only the answer with a diagnostic takes as long
  as before, 10.29 to 10.39 ms against 10.25 to 10.33 ms.
- **The cause is the number of kept library functions.** A prepared page carries all of them
  from the analysis process to the server, at every preparation, and 0.1.3 keeps 973 from the
  start where 0.1.2 kept 924: the functions that run around a page are 49 more. The file that
  holds them in the cache folder has 787,733 bytes against 716,455. A direct comparison after
  the series confirmed it: a small client edited the 7-line program as the only page of a
  server 300 times per value, three values in a row, twice per version, with the library files
  read from start to end before. Then the page was once replaced by the 196-line program, which
  makes the analysis process keep 242 more functions, and the 7-line program was edited again.
  In 0.1.2 a preparation took 8.8 to 9.2 ms before and 9.8 to 10.0 ms after, in 0.1.3 8.9 to
  9.5 ms before and 10.1 to 10.6 ms after. That is 0.7 to 1.2 ms for 242 functions in both
  versions, about 0.004 ms for each, and 0.2 ms for the 49 that 0.1.3 adds. That explains what
  the small pages take longer. The program of 196 lines and the page with a module take 0.3 to
  1.1 ms longer, and for what goes beyond 0.2 ms no cause was isolated. Sending the kept
  functions once instead of every time is the first item of the open work now.
- **The first request of a fresh process takes 0.2 to 1.4 ms longer,** 34.59 to 34.88 ms
  against 33.52 to 34.35 ms, for the same reason.
- **A request that the step limit stops takes 520 to 525 ms against 512 to 516 ms.** That is 1
  to 3 percent more for the same 100,000,000 steps, where `fib(27)` shows no difference. The
  cause was not isolated.
- **An unchanged request of the 7-line program** takes 0.155 to 0.177 ms against 0.144 to 0.161
  ms. The ranges overlap. The table of the four ways below measures the same with less spread.

The first request, sent a while after the address was printed, measured by the phase `pause`: 15
starts of the server with `examples/calculator.rs` per line.

| Pause before the first request | 0.1.2 median | 0.1.2 lowest and highest | 0.1.3 median | 0.1.3 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 33.8 | 33.0 to 943.7 | 34.6 | 33.6 to 46.6 |
| 0.2 seconds | 26.2 | 24.4 to 39.6 | 26.0 | 25.3 to 28.5 |
| 0.5 seconds | 26.6 | 25.6 to 40.7 | 27.8 | 26.0 to 43.0 |
| 1.0 seconds | 26.3 | 25.4 to 41.7 | 27.0 | 25.0 to 42.2 |

- **After a pause the first request takes 26.0 to 27.8 ms against 26.2 to 26.6 ms,** between
  0.2 ms less and 1.2 ms more.

### Ordinary pages in 0.1.3

The test programs of the project and the acceptance example, each as a prepared page with `x=39`
and as the same function compiled natively into the test process, timed 2,000 times per run after
300 ms of warming. The native times are in microseconds.

| Program | Lines | Steps per request, 0.1.2 | Steps per request, 0.1.3 | 0.1.2 median | 0.1.3 median | 0.1.3 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 8 | 447 | 0.136 to 0.140 | 0.149 to 0.191 | 0.185 to 0.228 | 0.03 |
| `waiting.rs` | 49 | 4,541 | 4,980 | 0.222 to 0.245 | 0.213 to 0.223 | 0.317 to 0.329 | 0.32 to 0.34 |
| `examples/vorgaenge`, page and module | 101 | 9,518 | 9,957 | 0.308 to 0.322 | 0.303 to 0.322 | 0.354 to 0.458 | 0.50 to 0.52 |
| `abstractions.rs` | 196 | 25,233 | 25,672 | 0.359 to 0.408 | 0.372 to 0.377 | 0.612 to 0.621 | 1.31 to 1.38 |
| `shapes.rs` | 169 | 26,086 | 26,525 | 0.359 to 0.392 | 0.348 to 0.395 | 0.400 to 0.562 | 1.66 to 1.70 |
| `numbers.rs` | 72 | 35,254 | 35,693 | 0.433 to 0.480 | 0.480 to 0.488 | 0.527 to 0.593 | 1.80 to 1.91 |
| `system.rs` | 101 | 39,225 to 39,332 | 39,743 to 39,862 | 0.466 to 0.483 | 0.479 to 0.481 | 0.514 to 0.522 | 1.24 to 1.30 |
| `details.rs` | 212 | 82,898 | 83,337 | 0.787 to 0.800 | 0.782 to 0.842 | 0.868 to 0.986 | 4.28 to 4.55 |
| `collections.rs` | 127 | 130,466 | 130,905 | 0.997 to 1.040 | 1.011 to 1.022 | 1.065 to 1.170 | 5.13 to 5.57 |
| `math.rs` | 189 | 392,109 | 392,548 | 3.243 to 3.263 | 3.241 to 3.255 | 3.440 to 4.281 | 25.80 to 26.07 |
| `integers.rs` | 214 | 1,148,522 | 1,148,961 | 8.464 to 8.515 | 8.463 to 8.587 | 9.511 to 9.966 | 77.69 to 88.63 |

What the numbers say:

- **Every program executes 439 steps more,** the steps of the library before and after `run`.
  For the smallest page that is 447 steps instead of 8.
- **The smallest page takes 0.149 to 0.191 ms against 0.136 to 0.140 ms.** Its three runs gave
  0.149, 0.191 and 0.178 ms. The next table gives the price of the 439 steps with less spread.
- **Ten of the eleven programs answer as fast as in 0.1.2.** Their ranges overlap, or touch as
  those of `numbers.rs` do.

### The same call through four ways

The phase `interface`, as in the section of 0.1.2: one server with `--api` and one with
`rusterpret mcp` on a folder of two pages, `examples/calculator.rs` with 8 lines and
`abstractions.rs` with 196 lines, asked through four ways by a client in Python.

An unchanged page:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.298 to 0.350 | 0.365 to 0.402 | 0.649 to 0.915 |
| HTTP API: run | `/small` | 8 | 2000 | 0.377 to 0.378 | 0.392 to 0.395 | 0.646 to 0.746 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.403 to 0.404 | 0.425 to 0.436 | 0.575 to 0.658 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.090 to 0.109 | 0.096 to 0.228 | 0.133 to 0.274 |
| Browser: GET | `/large` | 196 | 2000 | 0.546 to 0.548 | 0.591 to 0.596 | 0.945 to 1.152 |
| HTTP API: run | `/large` | 196 | 2000 | 0.574 to 0.576 | 0.596 to 0.598 | 1.173 to 1.217 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.603 to 0.606 | 0.628 to 0.634 | 1.066 to 1.457 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.279 to 0.293 | 0.300 to 0.547 | 0.374 to 0.639 |

The first request after a change:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: save and GET | `/small` | 8 | 200 | 10.326 to 10.708 | 11.998 to 12.478 | 14.363 to 20.668 |
| HTTP API: write and run | `/small` | 8 | 200 | 10.659 to 10.783 | 12.026 to 13.408 | 23.635 to 26.055 |
| MCP over HTTP: write and run | `/small` | 8 | 200 | 10.654 to 10.708 | 11.752 to 12.791 | 14.751 to 16.103 |
| MCP over standard input: write and run | `/small` | 8 | 200 | 9.691 to 10.052 | 11.706 to 12.649 | 24.510 to 40.040 |
| Browser: save and GET | `/large` | 196 | 200 | 41.703 to 41.979 | 48.130 to 50.249 | 55.241 to 59.428 |
| HTTP API: write and run | `/large` | 196 | 200 | 41.830 to 42.117 | 53.665 to 54.784 | 58.252 to 65.006 |
| MCP over HTTP: write and run | `/large` | 196 | 200 | 41.776 to 41.931 | 48.416 to 54.497 | 57.762 to 64.813 |
| MCP over standard input: write and run | `/large` | 196 | 200 | 40.736 to 41.818 | 44.452 to 46.685 | 53.456 to 58.950 |

What the numbers say:

- **An unchanged call takes 0.006 to 0.021 ms longer than in 0.1.2, through every way.** Through
  the HTTP API the small page takes 0.377 to 0.378 ms against 0.370 to 0.371 ms and the large
  one 0.574 to 0.576 ms against 0.558 to 0.562 ms. Through MCP over standard input, where no
  connection is opened, the small page takes 0.090 to 0.109 ms against 0.084 to 0.102 ms. That
  is the price of the start and the end of the runtime around every page, 2 percent of a call
  over HTTP and 7 percent of a call over standard input.
- **A change takes up to 0.8 ms longer through seven of the eight ways,** as in the benchmark:
  10.33 to 10.71 ms against 10.19 to 10.25 ms for the small page as a browser asks, and 41.70
  to 41.98 ms against 41.02 to 41.18 ms for the large one. The eighth, the large page through
  MCP over standard input, came out 0.5 to 0.6 ms faster, 40.74 to 41.82 ms against 41.32 to
  42.32 ms.

### The first start and the size in 0.1.3

| Measurement | 0.1.2 | 0.1.3 |
| --- | ---: | ---: |
| First start with an empty cache folder until the address is printed, three starts each, in turn | 14.54 to 14.78 s | 13.70 to 14.55 s |
| Prepared standard library in the cache folder | 104,683,038 bytes | 104,683,038 bytes |
| Release binary | 1,213,016 bytes in the checkout, 1,213,952 bytes as installed | 1,254,856 bytes |
| `cargo build --release` from a clean target directory | 5.59 s | 5.84 s |
| File of the translated library functions in the cache folder | 716,455 bytes | 787,733 bytes |
| Resident memory of the server before 2,000 further preparations | 35.0 to 36.7 MiB | 37.1 to 37.9 MiB |
| Resident memory of the server after them | 35.1 to 36.8 MiB | 36.8 to 37.9 MiB |

The first start takes as long as before, and the prepared library is the same. The binary is
3 percent larger. In the benchmark the server takes 0.4 to 2.9 MiB more before the 2,000
preparations, and over them it did not grow: by 0.00, -0.18 and -0.17 KiB per preparation in
the three runs, against 0.05 to 0.06 KiB in 0.1.2. The build time of 0.1.2 is the one measured
for its own section.

### Preparations with four clients and on a busy machine

The ignored test `endurance`, as in the section of 0.1.0: it edits a program of 196 lines
(`abstractions.rs`) again and again and asks for it, so every request is a preparation. It ran
three times, with the library dropped from the page cache before each run. "Busy" means that one
process per processor, 32 of them, ran an endless loop during the measurement.

| Measurement | Samples per run | Lowest | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: | ---: |
| First preparation of a fresh analysis process | 20 | 77.103 to 79.250 | 86.863 to 97.490 | 102.483 to 103.660 | 900.037 to 904.282 |
| Preparation, one client, quiet machine | 300 | 38.445 to 38.994 | 40.845 to 41.540 | 45.941 to 48.175 | 55.341 to 67.197 |
| Preparation, four clients on four pages, quiet machine | 1200 | 35.337 to 35.758 | 41.818 to 42.002 | 49.718 to 51.504 | 64.212 to 69.248 |
| Preparation, one client, every processor busy | 300 | 67.838 to 78.571 | 114.367 to 116.118 | 136.716 to 141.756 | 146.430 to 157.942 |
| Preparation, four clients on four pages, every processor busy | 1200 | 56.908 to 66.795 | 114.034 to 115.048 | 139.234 to 140.377 | 153.844 to 160.994 |

What the numbers say:

- **Preparations take up to 2 percent longer than in 0.1.2:** 40.8 to 41.5 ms with one client
  against 40.8 to 41.2 ms, 41.8 to 42.0 ms with four clients against 41.3 to 41.6 ms, and 114
  to 116 ms on a busy machine against 112 to 114 ms.
- **A fresh analysis process needs 87 to 97 ms for its first preparation of this program,**
  against 86 to 94 ms.
- **The slowest preparation on a busy machine took 161 ms, the slowest of all 0.90 seconds.**
  That one is the first of a run, when the library is not in the page cache and is read from
  the disk.

### Memory over 25,005 preparations in 0.1.3

The same three runs of `endurance` read the resident size of each process, and its anonymous
memory from `/proc/<pid>/smaps_rollup`: 5,001 preparations of one page with one client, then
20,004 preparations of four pages with four clients. In MiB:

| Preparations | Clients | Server | Analysis processes | Each analysis process | All processes together | Anonymous memory of all processes |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.7 | 1 | 30.4 to 30.5 | 58.1 to 58.2 | 12.7 |
| 1 | 1 | 31.6 to 31.7 | 1 | 98.9 | 130.6 | 37.5 to 37.7 |
| 1,001 | 1 | 35.6 to 35.7 | 1 | 123.2 to 124.1 | 158.8 to 159.7 | 65.5 to 66.4 |
| 3,001 | 1 | 36.0 | 1 | 123.0 to 124.2 | 159.0 to 160.2 | 65.6 to 66.8 |
| 5,001 | 1 | 36.0 | 1 | 120.7 to 124.2 | 156.7 to 160.2 | 63.3 to 66.9 |
| 4 | 4 | 42.2 to 42.3 | 4 | 98.6 to 99.1 | 437.1 to 437.7 | 138.6 to 138.9 |
| 4,004 | 4 | 53.4 to 57.1 | 4 | 132.4 to 155.2 | 621.4 to 647.3 | 321.7 to 347.4 |
| 12,004 | 4 | 52.7 to 54.5 | 4 | 132.4 to 155.9 | 623.1 to 648.8 | 323.4 to 348.8 |
| 20,004 | 4 | 55.0 to 56.4 | 4 | 132.4 to 155.9 | 635.4 to 672.3 | 335.3 to 372.3 |

What the numbers say:

- **Before the first request the server and its analysis process take 58 MiB together,** as in
  0.1.2.
- **With one client the server is 0.7 MiB larger,** 35.6 to 36.0 MiB against 34.9 to 35.3 MiB,
  and the analysis process has 120 to 124 MiB as before.
- **With four clients the server takes 51 to 57 MiB,** against 45 to 56 MiB in 0.1.2, and all
  processes together 616 to 674 MiB against 574 to 653 MiB. Both ranges overlap with those of
  0.1.2 and reach 1 and 22 MiB higher. A prepared page is larger by the 49 functions, and the
  server holds one per page.
- **Not measured for 0.1.3:** the memory over 100,000 preparations and with 24 pages.

### A first series, and what it showed

The benchmark had run once before, between 16:52 and 17:04 of the same day, on the code as it
was then, with the calls of the runtime around a page and without the later corrections. It
showed the two costs of this version early: the lowest of 5,000 unchanged requests took 0.132 to
0.135 ms against 0.127 to 0.128 ms, and a request after an edit of the 7-line program 9.99 to
10.04 ms against 9.76 to 9.78 ms. After it the analysis process was changed to look for the
functions around a page once instead of at every preparation. The series above shows that
this did not remove the second cost, and the comparison under the first table shows where it
lies.

## 0.1.2

Measured on 2026-11-29 between 13:20 and 14:09 on the Linux machine described under 0.0.3, with the
same toolchain and after the same start of the machine as the measurements of 0.1.1. 0.1.2 adds
the interface for programs, an MCP server and an HTTP API (see [`CHANGELOG.md`](CHANGELOG.md)).
The interpreter and the preparation of a page are those of 0.1.1. What changed on the way of a
request: the server keeps the last 2,000 lines of its log, and it reads a request in two steps,
the head and, for the interface, the body.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, running since the restart of 2026-11-28 at 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 1,213,016 bytes |
| Compared with | `rusterpret` 0.1.1 as installed from crates.io, 934,376 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | quiet. `measure.py` starts a run when the load average of the last minute is not above 0.9. Read a moment later, after the libraries had been dropped from the page cache, it was 0.70 to 0.87 at the start of the six runs of the comparison. Other processes used 0.03 to 0.06 processors during these runs and 0.02 to 0.03 processors during the other runs |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Everything in this section was measured with `measure.py` of the repository, with the phases
`benchmarks`, `pause`, `starts`, `interface` and `endurance`, on the code that is published. Every
table gives the lowest and the highest value of three runs, in milliseconds unless a column says
otherwise. The prepared libraries were dropped from the page cache before every run of the
benchmark and of `endurance`. The phases `written` and `pages` were not run for 0.1.2, and `long`
only over 8,000 preparations, for the comparison at the end of this section: the state of the
page cache is in the section of 0.1.1, the memory with 24 pages and over 100,000 preparations in
the section of 0.1.0.

### Requests in 0.1.2

| Measurement | Samples per run | 0.1.1 median | 0.1.1 p95 | 0.1.2 median | 0.1.2 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.490 to 6.603 | 7.353 to 9.541 | 6.507 to 6.652 | 7.443 to 10.816 |
| First request of a fresh process (includes the first preparation) | 20 | 33.544 to 34.130 | 46.563 to 50.830 | 33.736 to 34.411 | 35.335 to 51.355 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.131 to 0.154 | 0.161 to 0.198 | 0.139 to 0.180 | 0.169 to 0.234 |
| Request after an edit, 7-line program | 300 | 9.787 to 9.882 | 10.659 to 19.618 | 9.433 to 9.911 | 10.816 to 11.837 |
| Request after an edit, 59-line program | 300 | 11.501 to 11.593 | 12.008 to 27.747 | 11.367 to 11.563 | 12.208 to 13.136 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.186 to 10.434 | 12.557 to 16.141 | 10.294 to 10.324 | 11.467 to 13.922 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 40.689 to 40.914 | 46.995 to 47.408 | 40.195 to 41.050 | 46.889 to 48.271 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 28.471 to 28.652 | 30.074 to 30.931 | 28.762 to 29.184 | 30.336 to 30.854 |
| Request `fib(27)`, interpreted | 30 | 32.907 to 33.402 | 34.541 to 38.281 | 33.726 to 33.853 | 34.700 to 43.618 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.554 to 0.601 | 0.564 to 0.617 | 0.574 to 0.597 | 0.582 to 0.603 |
| Request stopped by the step limit | 10 | 504.249 to 519.016 | 520.237 to 536.349 | 500.970 to 513.433 | 520.437 to 533.186 |

What the numbers say:

- **A request takes as long as in 0.1.1.** The first request of a fresh process takes 33.7 to
  34.4 ms against 33.5 to 34.1 ms, a request after an edit 9.4 to 9.9 ms for the 7-line program
  against 9.8 to 9.9 ms and 40.2 to 41.1 ms for the 196-line program against 40.7 to 40.9 ms. A
  request that the step limit stops takes 501 to 513 ms against 504 to 519 ms. All these ranges
  overlap.
- **Two rows lie above the range of 0.1.1.** The page with a module took 28.76 to 29.18 ms against
  28.47 to 28.65 ms, which is 0.4 to 2.5 percent more, and `fib(27)` 33.73 to 33.85 ms against
  32.91 to 33.40 ms, which is 1 to 3 percent more. The interpreter is the same source, and the
  cause was not isolated. The program
  is 30 percent larger, and two builds of one source have differed by as much (see the section
  of 0.1.1). In the first series of this version, described at the end of this section,
  `fib(27)` had taken 33.3 to 33.8 ms against 33.1 to 33.5 ms.

The first request, sent a while after the address was printed, measured by the phase `pause`: 15
starts of the server with `examples/calculator.rs` per line.

| Pause before the first request | 0.1.1 median | 0.1.1 lowest and highest | 0.1.2 median | 0.1.2 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 33.4 | 32.3 to 877.8 | 33.2 | 31.8 to 49.5 |
| 0.2 seconds | 25.5 | 24.6 to 39.9 | 25.2 | 24.8 to 41.7 |
| 0.5 seconds | 25.5 | 24.8 to 28.0 | 26.0 | 24.2 to 39.2 |
| 1.0 seconds | 26.0 | 24.9 to 26.8 | 25.8 | 24.8 to 27.4 |

- **After a pause the first request takes as long as in 0.1.1,** 25.2 to 26.0 ms against 25.5 to
  26.0 ms.

### Ordinary pages in 0.1.2

The test programs of the project and the acceptance example, each as a prepared page with `x=39`
and as the same function compiled natively into the test process, timed 2,000 times per run after
300 ms of warming. The native times are in microseconds.

| Program | Lines | Steps per request, 0.1.1 | Steps per request, 0.1.2 | 0.1.1 median | 0.1.2 median | 0.1.2 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 8 | 8 | 0.129 to 0.176 | 0.146 to 0.162 | 0.189 to 0.215 | 0.03 |
| `waiting.rs` | 49 | 4,541 | 4,541 | 0.197 to 0.201 | 0.209 to 0.250 | 0.239 to 0.310 | 0.32 to 0.35 |
| `examples/vorgaenge`, page and module | 101 | 9,518 | 9,518 | 0.288 to 0.324 | 0.313 to 0.315 | 0.488 to 0.515 | 0.48 to 0.53 |
| `abstractions.rs` | 196 | 25,233 | 25,233 | 0.361 to 0.398 | 0.364 to 0.401 | 0.441 to 0.612 | 1.30 to 1.35 |
| `shapes.rs` | 169 | 26,086 | 26,086 | 0.342 to 0.383 | 0.357 to 0.384 | 0.436 to 0.597 | 1.61 to 1.68 |
| `numbers.rs` | 72 | 35,254 | 35,254 | 0.419 to 0.473 | 0.428 to 0.447 | 0.481 to 0.730 | 1.83 to 1.89 |
| `system.rs` | 101 | 39,225 to 39,488 | 39,338 to 39,488 | 0.452 to 0.500 | 0.464 to 0.508 | 0.537 to 0.542 | 1.28 to 1.34 |
| `details.rs` | 212 | 82,898 | 82,898 | 0.762 to 0.812 | 0.772 to 0.822 | 0.901 to 0.943 | 4.40 to 4.66 |
| `collections.rs` | 127 | 130,466 | 130,466 | 0.992 to 1.021 | 0.994 to 1.038 | 1.082 to 1.129 | 5.22 to 5.45 |
| `math.rs` | 189 | 392,109 | 392,109 | 3.119 to 3.141 | 3.168 to 3.317 | 3.971 to 4.345 | 24.29 to 25.00 |
| `integers.rs` | 214 | 1,148,522 | 1,148,522 | 8.396 to 8.831 | 8.402 to 8.758 | 9.503 to 9.885 | 77.20 to 85.13 |

What the numbers say:

- **Every program executes the same steps as in 0.1.1.** `system.rs` fills a `HashMap`, whose
  hashes start from random bytes, so its count differs from request to request in both versions.
- **Nine of the eleven programs answer as fast as in 0.1.1.** Their ranges overlap.
- **Two lie above:** `waiting.rs` with 0.209 to 0.250 ms against 0.197 to 0.201 ms, and `math.rs`
  with 3.17 to 3.32 ms against 3.12 to 3.14 ms. In the first series of this version four other
  programs had lain above by up to 0.065 ms and these two had not, so differences of this size
  are not a property of the version. The way of a request did get longer, by keeping every line
  of the log and by reading a request in two steps, but not by an amount these runs can show.

### The same call through four ways

The phase `interface` starts one server with `--api` and one with `rusterpret mcp` on a folder of
two pages, `examples/calculator.rs` with 8 lines and `abstractions.rs` with 196 lines, and asks
for each page through four ways: as a browser does, through the HTTP API, through MCP over HTTP
and through MCP over standard input. The client is Python with `http.client`. Over HTTP it opens
a new connection for each request, because Rusterpret closes the connection after every answer.
Over standard input it writes one line and reads one. The times of the API and of MCP include
writing and reading the JSON in the client.

An unchanged page:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.289 to 0.343 | 0.357 to 0.379 | 0.671 to 0.803 |
| HTTP API: run | `/small` | 8 | 2000 | 0.370 to 0.371 | 0.385 to 0.387 | 0.558 to 0.617 |
| MCP over HTTP: run | `/small` | 8 | 2000 | 0.397 to 0.398 | 0.417 to 0.425 | 0.569 to 0.749 |
| MCP over standard input: run | `/small` | 8 | 2000 | 0.084 to 0.102 | 0.091 to 0.197 | 0.124 to 0.273 |
| Browser: GET | `/large` | 196 | 2000 | 0.535 | 0.558 to 0.569 | 0.962 to 1.131 |
| HTTP API: run | `/large` | 196 | 2000 | 0.558 to 0.562 | 0.583 to 0.587 | 1.075 to 1.157 |
| MCP over HTTP: run | `/large` | 196 | 2000 | 0.590 to 0.592 | 0.620 to 0.623 | 1.126 to 1.304 |
| MCP over standard input: run | `/large` | 196 | 2000 | 0.258 to 0.284 | 0.294 to 0.518 | 0.344 to 0.626 |

The first request after a change. By hand that is "save the file, then ask". Through the
interface it is two calls, `write` and `run`, and the time is that of both:

| Way | Page | Lines | Calls per run | Median | p95 | Highest |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: save and GET | `/small` | 8 | 200 | 10.192 to 10.245 | 11.966 to 12.975 | 14.444 to 38.070 |
| HTTP API: write and run | `/small` | 8 | 200 | 10.476 to 10.527 | 11.823 to 11.972 | 14.096 to 29.398 |
| MCP over HTTP: write and run | `/small` | 8 | 200 | 10.446 to 10.665 | 11.491 to 13.163 | 14.253 to 157.888 |
| MCP over standard input: write and run | `/small` | 8 | 200 | 9.320 to 9.489 | 11.538 to 11.967 | 13.064 to 50.224 |
| Browser: save and GET | `/large` | 196 | 200 | 41.021 to 41.177 | 46.993 to 47.501 | 56.339 to 59.198 |
| HTTP API: write and run | `/large` | 196 | 200 | 41.251 to 41.780 | 47.261 to 49.043 | 56.042 to 58.826 |
| MCP over HTTP: write and run | `/large` | 196 | 200 | 41.282 to 41.826 | 48.879 to 52.078 | 55.709 to 62.469 |
| MCP over standard input: write and run | `/large` | 196 | 200 | 41.323 to 42.323 | 45.237 to 46.222 | 55.628 to 63.575 |

What the numbers say:

- **Through the HTTP API a call takes 0.02 to 0.08 ms longer than a browser's request, through MCP
  over HTTP 0.05 to 0.11 ms longer.** The answer is wrapped in JSON, and for MCP twice, as
  structured content and as text.
- **MCP over standard input is the fastest way:** 0.08 to 0.10 ms for the small page and 0.26 to
  0.28 ms for the large one, because no connection is opened.
- **A change costs about the same through every way.** For the large page all four ways take
  41.0 to 42.3 ms. For the small page the three ways over HTTP take 10.2 to 10.7 ms and standard
  input 9.3 to 9.5 ms, which is 0.7 to 1.3 ms less. The preparation is what takes the time, and
  it is the same preparation.
- **These times include the client, which is Python here.** The client of the benchmark, written
  in Rust, needs 0.14 to 0.18 ms for a request to a small prepared page (first table), where
  this one needs 0.29 to 0.34 ms.

### The first start and the size in 0.1.2

| Measurement | 0.1.1 | 0.1.2 |
| --- | ---: | ---: |
| First start with an empty cache folder until the address is printed, three starts each, in turn | 13.96 to 14.81 s | 14.13 to 14.63 s |
| Prepared standard library in the cache folder | 104,683,038 bytes | 104,683,038 bytes |
| Release binary | 934,160 bytes in the checkout, 934,376 bytes as installed | 1,213,016 bytes |
| `cargo build --release` from a clean target directory | 3.91 s | 5.59 s |
| Resident memory of the server before 2,000 further preparations | 34.3 to 34.5 MiB | 35.1 to 36.7 MiB |
| Resident memory of the server after them | 34.4 to 34.6 MiB | 35.2 to 36.8 MiB |

The first start takes as long as before. The binary is 30 percent larger and takes 1.7 seconds
longer to build: the interface is about 2,800 lines of the program, with the descriptions and the
schemas of the operations as text. In the benchmark the server takes 0.6 to 2.4 MiB more. Over
the 2,000 preparations it grew by 0.05 to 0.06 KiB per preparation in both versions. The build
time of 0.1.1 is the one measured for its own section.

### Preparations with four clients and on a busy machine

The ignored test `endurance`, as in the section of 0.1.0: it edits a program of 196 lines
(`abstractions.rs`) again and again and asks for it, so every request is a preparation. It ran
three times, between 13:39 and 14:09, with the library dropped from the page cache before each
run. "Busy" means that one process per processor, 32 of them, ran an endless loop during the
measurement.

| Measurement | Samples per run | Lowest | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: | ---: |
| First preparation of a fresh analysis process | 20 | 76.802 to 78.192 | 85.659 to 93.947 | 99.675 to 104.302 | 882.123 to 904.586 |
| Preparation, one client, quiet machine | 300 | 38.533 to 39.358 | 40.820 to 41.156 | 46.663 to 47.932 | 58.672 to 63.471 |
| Preparation, four clients on four pages, quiet machine | 1200 | 34.539 to 35.541 | 41.341 to 41.625 | 50.103 to 51.128 | 61.651 to 67.826 |
| Preparation, one client, every processor busy | 300 | 70.262 to 79.358 | 112.617 to 114.330 | 134.920 to 138.472 | 142.276 to 147.643 |
| Preparation, four clients on four pages, every processor busy | 1200 | 60.421 to 64.624 | 112.392 to 113.780 | 136.225 to 138.349 | 152.062 to 155.881 |

What the numbers say:

- **Preparations take as long as in 0.1.1:** 40.8 to 41.2 ms with one client against 40.8 to 41.6
  ms, 41.3 to 41.6 ms with four clients against 41.6 to 41.8 ms, and 112 to 114 ms on a busy
  machine against 113 to 116 ms.
- **A fresh analysis process needs 86 to 94 ms for its first preparation of this program,** as in
  0.1.1.
- **The slowest preparation on a busy machine took 156 ms, the slowest of all 0.90 seconds.** That
  one is the first of a run, when the library is not in the page cache and is read from the
  disk. The limit of an analysis, 30 seconds, is 33 times that.

### Memory over 25,005 preparations in 0.1.2

The same three runs of `endurance` read the resident size of each process, and its anonymous
memory from `/proc/<pid>/smaps_rollup`: 5,001 preparations of one page with one client, then
20,004 preparations of four pages with four clients. In MiB:

| Preparations | Clients | Server | Analysis processes | Each analysis process | All processes together | Anonymous memory of all processes |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.7 to 27.8 | 1 | 30.0 to 30.1 | 57.7 to 57.9 | 12.4 |
| 1 | 1 | 31.3 to 31.4 | 1 | 98.3 to 98.4 | 129.7 | 36.8 to 36.9 |
| 1,001 | 1 | 34.9 to 35.0 | 1 | 123.0 to 123.2 | 158.0 to 158.2 | 64.8 to 65.0 |
| 3,001 | 1 | 35.3 | 1 | 123.1 to 123.3 | 158.5 to 158.6 | 65.2 to 65.4 |
| 5,001 | 1 | 35.3 | 1 | 123.2 to 123.8 | 158.5 to 159.0 | 65.3 to 65.8 |
| 4 | 4 | 40.3 to 41.1 | 4 | 98.0 to 98.5 | 433.0 to 434.8 | 135.2 to 136.2 |
| 4,004 | 4 | 44.8 to 55.1 | 4 | 131.1 to 153.0 | 573.9 to 630.2 | 274.5 to 331.1 |
| 12,004 | 4 | 48.9 to 52.6 | 4 | 131.7 to 153.3 | 619.5 to 641.5 | 319.6 to 342.1 |
| 20,004 | 4 | 48.0 to 54.3 | 4 | 132.9 to 153.4 | 637.8 to 652.5 | 337.8 to 353.1 |

What the numbers say:

- **The memory is that of 0.1.1.** Before the first request the server and its analysis process
  take 58 MiB together. With four clients all processes together took 574 to 653 MiB, against
  592 to 644 MiB in 0.1.1, and the server 45 to 56 MiB against 46 to 54 MiB. These are the
  lowest and the highest of the five readings of each run, of which the table shows three.
- **With one client the server is 0.4 to 0.8 MiB larger in `endurance`:** 34.9 to 35.3 MiB against
  34.5 MiB. The ring of the log, which holds 512 KiB at most, is a part of that.
- **The analysis process stayed at one size in these runs,** 123.0 to 123.8 MiB at every reading
  with one client, where the runs of 0.1.1 had shown about 122 or about 140 MiB. 0.1.2 changes
  nothing in what an analysis process keeps, so this says more about the runs than about the
  version.
- **Not measured for 0.1.2:** the memory over 100,000 preparations and with 24 pages.

### A first series, and what it found

The same phases had run once before, between 11:52 and 12:48 of the same day, on the code as it
was then. The memory of the server with four clients did not fit 0.1.1:

| Measurement | 0.1.1 | 0.1.2, first series | 0.1.2 as published |
| --- | ---: | ---: | ---: |
| Server with four clients, readings of `endurance` from 4,004 preparations on, MiB | 46.1 to 53.9 | 75.2 to 79.6 | 44.8 to 56.0 |
| Server after 4,000 and 8,000 preparations with four clients, a short run of the phase `long`, MiB | 48.6 to 53.5 | 81.1 | 48.9 to 51.5 |
| The same with the kept lines of the log switched off, MiB | | 47.0 | |

The server of that first form kept every line of its log as an allocation of its own, made in the
thread of the request. With them switched off the server took 47.0 MiB, which is what 0.1.1
takes in `endurance`, so they were the cause. The log was moved into a ring that is laid out once
(see [`CHANGELOG.md`](CHANGELOG.md)), and every phase was measured again. Every number of this
section that is not called one of the first series is from the second.

## 0.1.1

Measured on 2026-11-29 between 06:57 and 07:54 on the Linux machine described under 0.0.3, with the
same toolchain and after the same start of the machine as the measurements of 0.1.0. 0.1.1 keeps
the library functions of a panic, which an analysis process translated at every start, in the
cache folder (see [`CHANGELOG.md`](CHANGELOG.md)). The interpreter is the one of 0.1.0.

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, running since the restart of 2026-11-28 at 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 934,160 bytes |
| Compared with | `rusterpret` 0.1.0 as installed from crates.io, 902,496 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | quiet. `measure.py` starts a run when the load average of the last minute is not above 0.9. Read a moment later, after the libraries had been dropped from the page cache, it was 0.13 to 0.92 at the start of the six runs of the comparison. Other processes used 0.03 to 0.05 processors during these runs and 0.03 to 0.08 processors during the other runs |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Everything in this section was measured with `measure.py` of the repository, with the phases
`benchmarks`, `pause`, `starts`, `written` and `endurance`, on the code that is published. Every
table gives the lowest and the highest value of three runs, in milliseconds unless a column says
otherwise. The prepared libraries were dropped from the page cache before every run, except where
"written" is said. The phases `pages` and `long` were not run for 0.1.1: what they measure, the
memory with 24 pages and over 100,000 preparations, is in the section of 0.1.0.

### Requests in 0.1.1

| Measurement | Samples per run | 0.1.0 median | 0.1.0 p95 | 0.1.1 median | 0.1.1 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.455 to 6.709 | 6.928 to 8.810 | 6.381 to 6.622 | 7.479 to 9.788 |
| First request of a fresh process (includes the first preparation) | 20 | 114.529 to 115.512 | 129.948 to 135.918 | 33.469 to 33.782 | 47.513 to 50.722 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.143 to 0.170 | 0.181 to 0.215 | 0.132 to 0.154 | 0.168 to 0.199 |
| Request after an edit, 7-line program | 300 | 9.833 to 9.926 | 10.827 to 11.892 | 9.772 to 9.865 | 10.387 to 11.252 |
| Request after an edit, 59-line program | 300 | 11.505 to 11.734 | 12.579 to 13.219 | 11.507 to 11.618 | 12.291 to 15.305 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.223 to 10.459 | 10.954 to 14.203 | 10.215 to 10.305 | 15.347 to 15.651 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 40.803 to 41.783 | 46.902 to 50.051 | 40.798 to 41.252 | 47.137 to 48.004 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 29.801 to 29.963 | 31.607 to 32.523 | 28.690 to 29.092 | 30.421 to 31.277 |
| Request `fib(27)`, interpreted | 30 | 32.979 to 33.423 | 34.077 to 34.785 | 33.349 to 33.490 | 34.596 to 36.365 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.568 to 0.628 | 0.573 to 0.632 | 0.566 to 0.628 | 0.576 to 0.634 |
| Request stopped by the step limit | 10 | 509.149 to 521.256 | 520.632 to 530.378 | 513.234 to 517.875 | 526.030 to 528.806 |

What the numbers say:

- **The first request of a fresh process takes 33.5 to 33.8 ms instead of 114.5 to 115.5 ms.**
  That is the time of 0.0.3 again, which was 34.3 to 35.1 ms in the comparison of 0.1.0. The
  analysis process reads the library functions of a panic from the cache folder instead of
  translating them.
- **A request after an edit takes as long as in 0.1.0.** The ranges overlap for the 7-line
  program, the 59-line program, the type error and the 196-line program. The page with a module
  came out 0.7 to 1.3 ms faster. Nothing in 0.1.1 is known to explain that, and it is not claimed
  as a gain. The 95th percentile of the type error is 15.3 to 15.7 ms against 11.0 to 14.2 ms.
  For 0.1.0 alone that value was 11.0 to 18.2 ms in its own comparison, so this row varies more
  than the two versions differ.
- **`fib(27)` takes as long as in 0.1.0,** 33.3 to 33.5 ms against 33.0 to 33.4 ms, and so does a
  request that the step limit stops.

The first request, sent a while after the address was printed, measured by the phase `pause`: 15
starts of the server with `examples/calculator.rs` per line, both libraries in the state "dropped"
of the section of 0.1.0.

| Pause before the first request | 0.1.0 median | 0.1.0 lowest and highest | 0.1.1 median | 0.1.1 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 115.7 | 108.4 to 961.1 | 34.4 | 32.8 to 58.5 |
| 0.2 seconds | 22.1 | 20.0 to 29.1 | 25.9 | 24.5 to 27.3 |
| 0.5 seconds | 24.4 | 23.4 to 34.0 | 26.0 | 25.4 to 28.0 |
| 1.0 seconds | 24.1 | 21.8 to 35.8 | 26.7 | 25.4 to 29.1 |

- **At once, the first request is 81 ms faster. After a pause it is 1.6 to 3.8 ms slower.** In
  0.1.0 the translation at the start was also the first work of the compiler in the analysis
  process, and a request that came later found the compiler warm. In 0.1.1 the first request is
  the first work of the compiler. Only the first preparation of an analysis process is affected.

### Ordinary pages in 0.1.1

The test programs of the project and the acceptance example, each as a prepared page with `x=39`
and as the same function compiled natively into the test process, timed 2,000 times per run after
300 ms of warming. The native times are in microseconds.

| Program | Lines | Steps per request, 0.1.0 | Steps per request, 0.1.1 | 0.1.0 median | 0.1.1 median | 0.1.1 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 8 | 8 | 0.129 to 0.144 | 0.131 to 0.178 | 0.146 to 0.215 | 0.03 |
| `waiting.rs` | 49 | 4,541 | 4,541 | 0.198 to 0.236 | 0.202 to 0.225 | 0.230 to 0.290 | 0.33 to 0.35 |
| `examples/vorgaenge`, page and module | 101 | 9,518 | 9,518 | 0.299 to 0.308 | 0.304 to 0.344 | 0.369 to 0.485 | 0.51 to 0.54 |
| `abstractions.rs` | 196 | 25,233 | 25,233 | 0.353 to 0.420 | 0.355 to 0.358 | 0.408 to 0.590 | 1.28 to 1.35 |
| `shapes.rs` | 169 | 26,086 | 26,086 | 0.338 to 0.349 | 0.346 to 0.352 | 0.404 to 0.571 | 1.60 to 1.70 |
| `numbers.rs` | 72 | 35,254 | 35,254 | 0.419 to 0.425 | 0.427 to 0.456 | 0.476 to 0.556 | 1.83 to 1.90 |
| `system.rs` | 101 | 39,379 to 39,486 | 39,462 to 39,488 | 0.451 to 0.458 | 0.450 to 0.461 | 0.512 to 0.540 | 1.24 to 1.32 |
| `details.rs` | 212 | 82,898 | 82,898 | 0.769 to 0.802 | 0.775 to 0.795 | 0.912 to 0.946 | 4.31 to 4.54 |
| `collections.rs` | 127 | 130,466 | 130,466 | 0.978 to 0.982 | 0.983 to 0.989 | 1.025 to 1.078 | 4.93 to 5.27 |
| `math.rs` | 189 | 392,109 | 392,109 | 3.100 to 3.170 | 3.181 to 3.466 | 4.109 to 4.555 | 24.40 to 26.72 |
| `integers.rs` | 214 | 1,148,522 | 1,148,522 | 8.348 to 8.431 | 8.508 to 9.162 | 9.842 to 10.406 | 79.42 to 83.74 |

What the numbers say:

- **Every program executes the same steps as in 0.1.0.** `system.rs` fills a `HashMap`, whose
  hashes start from random bytes, so its count differs from request to request in both versions.
- **Nine of the eleven programs answer as fast as in 0.1.0.** Their ranges overlap or are at most
  0.002 ms apart.
- **The two programs that calculate most came out slower.** `integers.rs` took 8.508 to 9.162 ms
  against 8.348 to 8.431 ms, and `math.rs` 3.181 to 3.466 ms against 3.100 to 3.170 ms. In two of
  the three runs each lies 0.3 to 2.7 percent above 0.1.0, in the third run 8.7 to 11.8 percent.
  The interpreter is the same source in both versions. What is compared are two builds of
  `rusterpret`, the installed 0.1.0 and the build of 0.1.1 in the checkout, and builds of the
  same source have differed before: in the comparison of 0.1.0 the build of 0.1.0 in the
  checkout took 8.452 to 8.633 ms for `integers.rs` and 3.200 to 3.235 ms for `math.rs`. The two
  ordinary runs of 0.1.1 took that or less. The third run, which was not the same run for
  `integers.rs` and for `math.rs`, is not explained.

### The first start, the size and a written library

| Measurement | 0.1.0 | 0.1.1 |
| --- | ---: | ---: |
| First start with an empty cache folder until the address is printed, three starts each, in turn | 14.23 to 14.73 s | 14.15 to 14.62 s |
| Prepared standard library in the cache folder | 104,683,038 bytes | 104,683,038 bytes |
| File of the translated library functions in the cache folder | none | 716,455 bytes |
| Release binary | 902,376 bytes in the checkout, 902,496 bytes as installed | 934,160 bytes |
| `cargo build --release` from a clean target directory | 3.89 s | 3.91 s |
| Resident memory of the server before 2,000 further preparations | 34.3 to 35.4 MiB | 34.3 to 35.3 MiB |
| Resident memory of the server after them | 34.4 to 35.5 MiB | 34.4 to 35.4 MiB |

The first start takes as long as before. The binary is 3.5 percent larger, and the cache folder
holds one more file of 0.7 MB, which the first analysis process writes after the address is
printed. Over the 2,000 preparations the server grew by 0.05 to 0.06 KiB per preparation in both
versions. The build time of 0.1.0 is the one measured for its own section, and its memory is the
one of the three runs against the installed 0.1.0 here.

The same benchmark with the library of 0.1.1 written again before every run, which is the state
"written" of the section of 0.1.0, against the state "dropped" of the tables above:

| Measurement | Samples per run | Dropped median | Dropped p95 | Written median | Written p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.381 to 6.622 | 7.479 to 9.788 | 6.404 to 6.472 | 9.443 to 9.975 |
| First request of a fresh process (includes the first preparation) | 20 | 33.469 to 33.782 | 47.513 to 50.722 | 31.763 to 32.523 | 45.922 to 46.644 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.132 to 0.154 | 0.168 to 0.199 | 0.129 to 0.174 | 0.163 to 0.207 |
| Request after an edit, 7-line program | 300 | 9.772 to 9.865 | 10.387 to 11.252 | 8.596 to 9.122 | 10.712 to 11.056 |
| Request after an edit, 59-line program | 300 | 11.507 to 11.618 | 12.291 to 15.305 | 10.602 to 10.885 | 11.336 to 11.806 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.215 to 10.305 | 15.347 to 15.651 | 8.627 to 8.754 | 9.521 to 10.345 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 40.798 to 41.252 | 47.137 to 48.004 | 37.975 to 38.299 | 43.230 to 44.674 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 28.690 to 29.092 | 30.421 to 31.277 | 26.425 to 26.561 | 28.447 to 30.083 |
| Request `fib(27)`, interpreted | 30 | 33.349 to 33.490 | 34.596 to 36.365 | 32.963 to 33.426 | 34.529 to 43.845 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.566 to 0.628 | 0.576 to 0.634 | 0.575 to 0.605 | 0.586 to 0.613 |
| Request stopped by the step limit | 10 | 513.234 to 517.875 | 526.030 to 528.806 | 505.621 to 515.513 | 528.263 to 538.261 |

- **The page cache still decides 0.6 to 3.3 ms of a preparation,** as the section of 0.1.0 found.
  With a library that was just written, a request after an edit takes 8.6 to 9.1 ms for the
  7-line program instead of 9.8 to 9.9 ms, and 38.0 to 38.3 ms for the 196-line program instead
  of 40.8 to 41.3 ms. The tables above show the slower state for both versions.

### Preparations with four clients and on a busy machine

The ignored test `endurance`, as in the section of 0.1.0: it edits a program of 196 lines
(`abstractions.rs`) again and again and asks for it, so every request is a preparation. It ran
three times, between 07:24 and 07:54, with the library dropped from the page cache before each
run. "Busy" means that one process per processor, 32 of them, ran an endless loop during the
measurement.

| Measurement | Samples per run | Lowest | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: | ---: |
| First preparation of a fresh analysis process | 20 | 75.498 to 78.939 | 85.620 to 94.458 | 102.509 to 106.378 | 951.939 to 998.948 |
| Preparation, one client, quiet machine | 300 | 37.831 to 39.077 | 40.772 to 41.558 | 47.095 to 49.318 | 56.903 to 69.641 |
| Preparation, four clients on four pages, quiet machine | 1200 | 35.999 to 36.130 | 41.642 to 41.761 | 49.374 to 51.861 | 66.937 to 72.508 |
| Preparation, one client, every processor busy | 300 | 66.355 to 81.839 | 113.171 to 115.549 | 136.839 to 139.486 | 142.882 to 159.965 |
| Preparation, four clients on four pages, every processor busy | 1200 | 52.444 to 76.778 | 113.504 to 114.451 | 132.790 to 137.693 | 154.865 to 157.531 |

What the numbers say:

- **A fresh analysis process needs 86 to 94 ms for its first preparation of this program, instead
  of 156 to 158 ms.** It no longer translates the library functions of a panic first. Every
  later preparation takes 41 to 42 ms, as in 0.1.0.
- **Four clients do not slow each other down.** Each has an analysis process of its own, and the
  median is 41.6 to 41.8 ms against 40.8 to 41.6 ms with one client.
- **On a busy machine a preparation takes 2.7 to 2.8 times as long,** 113 to 116 ms, and the
  slowest one of the 4,500 took 160 ms.
- **The slowest preparation of all took 1.00 seconds.** It is the first one of a run, when the
  library is not in the page cache and is read from the disk. The limit of an analysis, 30
  seconds, is 30 times that.

### Memory over 25,005 preparations

The same three runs of `endurance` read the resident size of each process, and its anonymous
memory from `/proc/<pid>/smaps_rollup`: 5,001 preparations of one page with one client, then
20,004 preparations of four pages with four clients. In MiB:

| Preparations | Clients | Server | Analysis processes | Each analysis process | All processes together | Anonymous memory of all processes |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.4 to 27.5 | 1 | 29.9 to 30.0 | 57.3 to 57.5 | 12.4 |
| 1 | 1 | 31.1 | 1 | 98.1 to 98.2 | 129.2 to 129.3 | 36.8 |
| 1,001 | 1 | 34.5 | 1 | 122.6 to 142.0 | 157.1 to 176.6 | 64.3 to 83.7 |
| 3,001 | 1 | 34.5 | 1 | 121.7 to 142.0 | 156.2 to 176.5 | 63.5 to 83.7 |
| 5,001 | 1 | 34.5 | 1 | 122.7 to 141.5 | 157.2 to 176.0 | 64.4 to 83.1 |
| 4 | 4 | 40.8 to 40.9 | 4 | 98.0 to 98.4 | 433.5 to 433.6 | 135.9 to 136.1 |
| 4,004 | 4 | 46.1 to 53.0 | 4 | 129.3 to 153.5 | 592.3 to 615.7 | 293.4 to 317.2 |
| 12,004 | 4 | 48.2 to 53.9 | 4 | 129.4 to 153.0 | 611.6 to 637.4 | 312.4 to 338.4 |
| 20,004 | 4 | 48.4 to 52.4 | 4 | 131.4 to 153.5 | 618.4 to 643.9 | 319.9 to 344.7 |

What the numbers say:

- **An analysis process that has not prepared a page yet takes 30 MiB instead of 123 to 124 MiB.**
  It has read the library functions of a panic from a file and has not run the compiler yet. The
  server and this process together take 57 MiB before the first request, instead of 151 to 152
  MiB.
- **One page, edited 5,000 times, costs no memory.** After the first thousand preparations the
  server stays at 34.5 MiB. Its analysis process does not grow either, but it no longer stays at
  one size: at the five readings of each run, of which the table shows three, it had 121.4 to
  142.0 MiB, at about 122 MiB or at about 140 MiB, in one run both. In 0.1.0 it had stayed at
  126.3 to 126.5 MiB. Why it now has two sizes was not looked into.
- **With four clients all processes together took 592 to 644 MiB,** against 587 to 658 MiB in
  0.1.0, and each analysis process 129 to 154 MiB.
- **Not measured for 0.1.1:** the memory over 100,000 preparations and with 24 pages. 0.1.1 does
  not change what the server or an analysis process keeps between preparations.

## 0.1.0

Measured on 2026-11-29 between 00:27 and 02:03 on the Linux machine described under 0.0.3, with the
same toolchain and after the same start of the machine as the measurements of 0.0.3. 0.1.0 unwinds
after a panic, keeps translated library functions between preparations and limits the time of an
analysis (see [`CHANGELOG.md`](CHANGELOG.md)).

| Environment | Value |
| --- | --- |
| Machine | AMD Ryzen 9 3950X, 16 cores, 32 threads, 60 GiB of memory |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, running since the restart of 2026-11-28 at 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | `release` profile with cargo defaults, binary of 902,376 bytes |
| Compared with | `rusterpret` 0.0.3 as installed from crates.io, 758,008 bytes |
| Limits | 100,000,000 steps, 1,000 nested calls, a stack of 4 MiB and a heap of 64 MiB per request |
| Load | quiet. The load average of the last minute was 0.83 to 0.88 at the start of the six runs of the comparison and 1.05 to 1.23 at their end, which is the benchmark itself. Other processes used 0.03 to 0.04 processors during the runs |
| Processor clock | governor `schedutil` with `acpi-cpufreq`: the processor lowers its clock when it has nothing to do |

Every table gives the lowest and the highest value of three runs, in milliseconds unless a column
says otherwise.

### How 0.1.0 was compared

The same benchmark, the one of the checkout of 0.1.0, ran in turn against the installed 0.0.3 and
against the new build: 0.0.3, 0.1.0, 0.0.3, 0.1.0, 0.0.3, 0.1.0. With `RUSTERPRET_BINARY=<program>`
the tests start that program instead of the one cargo built. A script started each run, and it did
three things the earlier measurements did not do:

- It waited until the load average of the last minute was below 0.9.
- It dropped the prepared standard libraries of both versions from the page cache before every run,
  for the reason the next section gives.
- It added up the processor time of every process on the machine that did not belong to the run,
  and divided it by the duration of the run. In the six runs of
  the comparison other processes used 0.03 to 0.04 processors.

### The page cache changes every preparation

The analysis process maps the prepared standard library for every preparation. How long a
preparation takes depends on how the files of the library came into the page cache of the system.
Three states were measured with the same benchmark, three runs per version and state, 15 runs in
all. 0.0.3 was not measured in the third state.

- **Dropped:** the library is dropped from the page cache before the run (`posix_fadvise` with
  `POSIX_FADV_DONTNEED`), so the analysis processes are the first to touch it, page by page.
- **Written:** the folder of the library is deleted and the server started once before the run, so
  the library was written a few seconds before and never dropped.
- **Dropped and read:** the library is dropped and then read once, every file from start to end,
  before the run.

"Dropped" are the six runs of the comparison, between 00:27 and 00:42. "Written" was measured
between 00:42 and 00:49 for 0.1.0 and between 01:26 and 01:34 for 0.0.3, "dropped and read" between
01:34 and 01:41. The first starts, the first request after a pause and the measurement `endurance`
ran in between, the two scripts for the memory afterwards. No two measurements ran at the same
time.

The medians:

| Measurement | 0.0.3, dropped | 0.0.3, written | 0.1.0, dropped | 0.1.0, written | 0.1.0, dropped and read |
| --- | ---: | ---: | ---: | ---: | ---: |
| First request of a fresh process | 34.345 to 35.123 | 31.823 to 32.057 | 112.112 to 116.265 | 106.361 to 107.288 | 107.240 to 109.969 |
| Request on a reused version, 7-line program, `x=7` | 0.151 to 0.160 | 0.141 to 0.171 | 0.152 to 0.165 | 0.139 to 0.152 | 0.131 to 0.180 |
| Request after an edit, 7-line program | 19.050 to 19.446 | 16.686 to 16.842 | 9.760 to 9.955 | 9.123 to 9.255 | 8.935 to 9.399 |
| Request after an edit, 59-line program | 20.713 to 21.106 | 18.317 to 18.573 | 11.534 to 11.820 | 10.800 to 11.021 | 10.726 to 11.107 |
| Request after an edit, type error | 10.234 to 10.311 | 8.424 to 8.598 | 10.222 to 10.521 | 8.567 to 8.689 | 8.705 to 9.109 |
| Request after an edit, 196-line program | 56.634 to 56.786 | 53.418 to 53.534 | 40.838 to 41.671 | 37.972 to 38.359 | 38.160 to 39.260 |
| Request after an edit of a module, page and module of 101 lines | 33.656 to 33.832 | 30.669 to 31.028 | 29.555 to 30.086 | 26.539 to 27.250 | 27.019 to 27.348 |
| Request `fib(27)`, interpreted | 33.653 to 34.076 | 33.288 to 34.284 | 32.672 to 33.978 | 33.192 to 33.874 | 33.460 to 33.512 |

What the numbers say:

- **A preparation is 0.5 to 3.7 ms slower when the analysis processes were the first to touch the
  library.** In 0.1.0 that is 0.5 to 0.8 ms for the 7-line page and 2.5 to 3.7 ms for the program
  of 196 lines, in 0.0.3 2.2 to 2.8 ms and 3.1 to 3.4 ms. The first request of a fresh process is
  5 to 10 ms slower in 0.1.0. A request that prepares nothing does not change.
- **Reading the library once gives the time back.** The state "dropped and read" is as fast as
  "written". So it is not the writing that helps but that the files came into the page cache as a
  whole. Why pages that were first touched through the mapping stay slower was not looked for.
- **The tables of 0.1.0 below show the slowest state,** for both versions, so that the two are
  compared in the same state.
- **In the fastest state the result is the same:** 9.1 to 9.3 ms instead of 16.7 to 16.8 ms for the
  7-line page, 38.0 to 38.4 ms instead of 53.4 to 53.5 ms for the program of 196 lines, and 26.5 to
  27.3 ms instead of 30.7 to 31.0 ms for the page with a module.
- **The numbers in the section of 0.0.3 lie between the two states.** It gives 18.0 to 18.3 ms for
  the 7-line page, and tonight the same version took 16.7 to 16.8 ms and 19.1 to 19.4 ms. Its
  library had been written 70 minutes before the machine was restarted and was read back after
  the restart, in the course of an hour of tests. The earlier check below found another library
  with the same history in the slow state, at 19.1 to 19.2 ms. So after a restart of the machine
  a library is somewhere between the two states, depending on how its files are read first. It
  is neither better than "written" nor worse than "dropped".
- **Rusterpret does not read the library itself yet.** Doing that when the server starts would
  put every installation into the fast state. It is in the open work.

**An earlier check of the same effect.** The session that hardened the base met this effect first,
on the evening of 2026-11-28, before the two branches were put together. Its build was 0.0.3 with
the limit of an analysis and nothing else that touches a preparation, and it came out two
milliseconds ahead of 0.0.3. A small client checked why, with 200 edits of the 7-line page in a
block and the programs in turn. The table gives the lowest and the highest median of the blocks,
in milliseconds.

| Program and state of its library | Blocks | Median |
| --- | ---: | ---: |
| 0.0.3 as installed from crates.io, library read back after the restart | 3 | 19.07 to 19.22 |
| 0.0.3 built in the checkout, the same library | 3 | 19.02 to 19.28 |
| The hardening branch, library written minutes before | 3 | 16.87 to 17.36 |
| The hardening branch with the exchange in the request thread instead of a thread of its own | 3 | 16.84 to 17.16 |
| 0.0.3 with a fresh copy of the library of the branch | 2 | 16.78 to 16.86 |
| The hardening branch with a fresh copy of the library of 0.0.3 | 2 | 16.91 to 16.99 |
| The hardening branch after its library was dropped from the page cache | 2 | 19.20 to 19.51 |

Neither build was the cause: in the same state of the library both are equally fast. And the
thread that waits for an analysis, which the limit needs, costs nothing that this check can see.

In each of the six runs with a freshly written library, one single request after an edit took 326
to 467 ms, in one of the two measurements that run last. In the nine runs with a library that was
dropped, the slowest request after an edit took 135 ms, in a run of 0.0.3. The cause was not
looked for.

### Requests in 0.1.0

| Measurement | Samples per run | 0.0.3 median | 0.0.3 p95 | 0.1.0 median | 0.1.0 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Process start until the port is open | 20 | 6.373 to 6.915 | 8.896 to 9.536 | 6.033 to 6.191 | 6.758 to 7.456 |
| First request of a fresh process (includes the first preparation) | 20 | 34.345 to 35.123 | 48.223 to 51.887 | 112.112 to 116.265 | 124.707 to 132.380 |
| Request on a reused version, 7-line program, `x=7` | 5000 | 0.151 to 0.160 | 0.191 to 0.209 | 0.152 to 0.165 | 0.180 to 0.204 |
| Request after an edit, 7-line program | 300 | 19.050 to 19.446 | 20.402 to 21.199 | 9.760 to 9.955 | 10.521 to 11.061 |
| Request after an edit, 59-line program | 300 | 20.713 to 21.106 | 21.882 to 22.813 | 11.534 to 11.820 | 12.646 to 13.742 |
| Request after an edit, type error (answer is the diagnostic) | 300 | 10.234 to 10.311 | 10.911 to 14.772 | 10.222 to 10.521 | 10.977 to 18.156 |
| Request after an edit, 196-line program (`abstractions.rs`) | 300 | 56.634 to 56.786 | 61.743 to 62.459 | 40.838 to 41.671 | 46.684 to 50.298 |
| Request after an edit of a module, page and module of 101 lines (`examples/vorgaenge`) | 300 | 33.656 to 33.832 | 38.195 to 39.180 | 29.555 to 30.086 | 31.222 to 36.703 |
| Request `fib(27)`, interpreted | 30 | 33.653 to 34.076 | 34.855 to 35.668 | 32.672 to 33.978 | 34.963 to 35.855 |
| `fib(27)` in native Rust, same file, inside the test process, after 300 ms of warming | 300 | 0.610 to 0.638 | 0.627 to 0.645 | 0.614 to 0.647 | 0.622 to 0.651 |
| Request stopped by the step limit | 10 | 517.535 to 536.338 | 531.864 to 565.359 | 505.310 to 519.387 | 519.959 to 555.912 |

The slowest single request after an edit took 23 to 26 ms for the 7-line program, 24 to 55 ms for
the 59-line program, 43 ms for the page with its module and 58 to 63 ms for the 196-line program.
The first of the 20 fresh processes of every run started with the library dropped from the page
cache, and its first request took 0.83 to 0.92 seconds in both versions. The medians and the 95th
percentiles of that row do not contain it.

What the numbers say:

- **The first request after an edit of a small page takes half as long.** 9.8 to 10.0 ms instead of
  19.1 to 19.4 ms for the 7-line page, and 11.5 to 11.8 ms instead of 20.7 to 21.1 ms for 59 lines.
  The library functions these pages reach are no longer translated again.
- **The first target of the roadmap is met for small pages and missed for larger ones.** The target
  is a 95th percentile of at most 15 ms for the edit of a small program in one file. It is 10.5 to
  11.1 ms for 7 lines and 12.6 to 13.7 ms for 59 lines. For the program of 196 lines it is 46.7 to
  50.3 ms and for the page with a module 31.2 to 36.7 ms.
- **A larger page gains less.** The 196-line program takes 40.8 to 41.7 ms instead of 56.6 to
  56.8 ms, 26 to 28 percent less, and the page with a module 11 to 13 percent less. What remains
  is the compiler's own analysis of the page and the translation of the functions that carry a
  type of the page, which cannot be kept across an edit. The changelog says that 0.0.3 spent 24 ms
  of such a preparation on library functions. The request became 15 to 16 ms faster, not 24:
  finding the kept functions and handing them to the program costs a part of what is saved. That
  part was not measured on its own.
- **The first request of a fresh process takes 77 to 82 ms longer.** With unwinding every page
  needs about 900 library functions for a panic, and an analysis process translates them once,
  when it starts. The benchmark sends its request at the moment the port is open, so that request
  waits. The table below shows that a request which comes 0.2 seconds later does not wait, and is
  then answered sooner than in 0.0.3. Every further analysis process, of which there are at most
  four, pays the same once.
- **Interpreting did not change.** `fib(27)` takes 32.7 to 34.0 ms against 33.7 to 34.1 ms, which is
  187.9 to 195.5 million steps per second against 187.4 to 189.7, and 50 to 55 times the native
  function against 53 to 55 times. The ranges overlap. Unwinding added no kind of instruction.
  The section of 0.0.3 gives 57 to 66 times for the same 0.0.3. There the native function took
  0.54 to 0.60 ms and the interpreted one 34.1 to 35.9 ms, here 0.61 to 0.64 ms and 33.7 to
  34.1 ms. The factor moves with both.
- **A prepared page, a type error and the start of the process take as long as before.**

The first request, sent a while after the address was printed. Each line is 15 starts of the
server with `examples/calculator.rs`, measured between 00:52 and 00:54. The library of 0.1.0 was
in the state "written" and the one of 0.0.3 in the state "dropped", so the two versions are not
in the same state here. The table is there for the difference between the lines of one version:

| Pause before the first request | 0.0.3 median | 0.0.3 lowest and highest | 0.1.0 median | 0.1.0 lowest and highest |
| --- | ---: | ---: | ---: | ---: |
| none | 34.6 | 33.2 to 789.4 | 107.5 | 103.7 to 110.7 |
| 0.2 seconds | 30.7 | 29.3 to 32.6 | 21.6 | 19.8 to 23.4 |
| 0.5 seconds | 30.7 | 28.5 to 31.1 | 22.5 | 20.1 to 31.6 |
| 1.0 seconds | 30.3 | 29.3 to 32.3 | 23.1 | 20.6 to 35.4 |

### Ordinary pages in 0.1.0

The test programs of the project and the acceptance example, each as a prepared page with `x=39`
and as the same function compiled natively into the test process, timed 2,000 times per run after
300 ms of warming. The native times are in microseconds.

| Program | Lines | Steps per request, 0.0.3 | Steps per request, 0.1.0 | 0.0.3 median | 0.1.0 median | 0.1.0 p95 | Native median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, the smallest page | 7 | 8 | 8 | 0.127 to 0.174 | 0.131 to 0.156 | 0.145 to 0.196 | 0.03 |
| `waiting.rs` | 49 | 4,456 | 4,541 | 0.192 to 0.206 | 0.211 to 0.215 | 0.230 to 0.304 | 0.32 to 0.35 |
| `examples/vorgaenge`, page and module | 101 | 9,354 | 9,518 | 0.291 to 0.330 | 0.285 to 0.312 | 0.310 to 0.468 | 0.49 to 0.53 |
| `abstractions.rs` | 196 | 24,777 | 25,233 | 0.347 to 0.353 | 0.353 to 0.356 | 0.392 to 0.584 | 1.27 to 1.33 |
| `shapes.rs` | 169 | 25,689 | 26,086 | 0.338 to 0.339 | 0.342 to 0.353 | 0.542 to 0.570 | 1.64 to 1.72 |
| `numbers.rs` | 72 | 34,769 | 35,254 | 0.422 to 0.432 | 0.425 to 0.441 | 0.467 to 0.495 | 1.82 to 1.93 |
| `system.rs` | 101 | 38,685 to 38,691 | 39,225 to 39,413 | 0.449 to 0.500 | 0.458 to 0.485 | 0.519 to 0.540 | 1.26 to 1.31 |
| `details.rs` | 212 | 81,428 | 82,898 | 0.775 to 0.791 | 0.785 to 0.800 | 0.913 to 0.952 | 4.27 to 4.56 |
| `collections.rs` | 127 | 128,270 | 130,466 | 0.999 to 1.038 | 0.980 to 1.030 | 1.022 to 1.152 | 5.07 to 5.25 |
| `math.rs` | 189 | 387,589 | 392,109 | 3.170 to 3.236 | 3.200 to 3.235 | 4.091 to 4.375 | 23.94 to 25.52 |
| `integers.rs` | 214 | 1,128,705 | 1,148,522 | 8.534 to 8.668 | 8.452 to 8.633 | 9.606 to 9.875 | 81.23 to 85.45 |

What the numbers say:

- **A prepared page answers as fast as in 0.0.3.** For every program the two ranges overlap or lie
  within 0.01 ms of each other.
- **Every program but the smallest executes 1.2 to 1.9 percent more steps.** A call that has
  something to clean up when a panic passes is followed by one more step, the jump past its
  landing place. The step limit counts it. `fib(27)` and the smallest page have no such call and
  execute 6,356,207 and 8 steps as before.
- **Against native Rust nothing changed.** With the smallest page of the same run taken away,
  eight of the programs are 99 to 263 times slower than their native functions. 0.0.3 was 96 to
  267 times slower in the same runs. For the two smallest programs the difference of two requests
  is 0.06 to 0.18 ms and too small to measure well.

### The first start and the size

| Measurement | 0.0.3 | 0.1.0 |
| --- | ---: | ---: |
| First start with an empty cache folder until the address is printed, three starts each, in turn | 14.30 to 14.47 s | 14.26 to 14.48 s |
| Prepared standard library in the cache folder | 101,631,104 bytes, 98 MB as `du` counts them | 104,683,038 bytes, 100 MB as `du` counts them |
| Release binary | 757,920 bytes in the checkout, 758,008 bytes as installed | 902,376 bytes |
| `cargo build --release` from a clean target directory | 3.41 s | 3.89 s |
| `cargo test` with the standard library already prepared | 38 tests, about 26 s | 45 tests, about 26 s |
| Resident memory of the server before 2,000 further preparations | 30.8 to 31.0 MiB | 34.3 to 36.2 MiB |
| Resident memory of the server after them | 28.8 to 28.9 MiB | 34.4 to 36.3 MiB |

The first start takes as long as before, although the library now contains the crate `test`. The
binary is 19 percent larger. The resident memory of the server is 3 to 8 MiB higher. A prepared
program is larger than before, because it carries the library functions of a panic, about 900 of
them. How much of the difference that explains was not measured. Over the 2,000 preparations the
server grew by 0.05 KiB per preparation in each of the three runs, which is 0.1 MiB in all. The
build time and the test time of 0.0.3 are the ones measured for its own section.

### Preparations with four clients and on a busy machine

```console
$ cargo test --release --test acceptance endurance -- --ignored --nocapture
```

The ignored test `endurance` edits a program of 196 lines (`abstractions.rs`) again and again and
asks for it, so every request is a preparation. It ran three times, between 00:54 and 01:25, with
the library dropped from the page cache before each run. "Busy" means that one process per
processor, 32 of them, ran an endless loop during the measurement.

| Measurement | Samples per run | Lowest | Median | p95 | Highest |
| --- | ---: | ---: | ---: | ---: | ---: |
| First preparation of a fresh analysis process | 20 | 149.653 to 151.417 | 155.689 to 158.294 | 167.526 to 175.560 | 984.345 to 1041.829 |
| Preparation, one client, quiet machine | 300 | 38.540 to 39.454 | 41.735 to 41.832 | 48.052 to 48.460 | 61.470 to 63.125 |
| Preparation, four clients on four pages, quiet machine | 1200 | 35.846 to 36.514 | 42.156 to 42.624 | 50.879 to 52.665 | 62.538 to 70.219 |
| Preparation, one client, every processor busy | 300 | 63.875 to 86.790 | 113.953 to 114.878 | 138.090 to 139.015 | 151.893 to 157.964 |
| Preparation, four clients on four pages, every processor busy | 1200 | 57.642 to 69.433 | 114.128 to 115.124 | 136.979 to 138.857 | 153.679 to 158.295 |

What the numbers say:

- **Four clients do not slow each other down.** Each has an analysis process of its own, and the
  median is 42.2 to 42.6 ms against 41.7 to 41.8 ms with one client.
- **On a busy machine a preparation takes 2.7 to 2.8 times as long,** 114 to 115 ms, and the
  slowest one of the 4,500 took 158 ms.
- **The slowest preparation of all took 1.04 seconds.** It is the first one of each run, when the
  library is not in the page cache and is read from the disk.
- **This is what the limit of an analysis is measured against.** The default of 30 seconds is more
  than 28 times the slowest preparation of this measurement and more than 180 times the slowest
  one on a busy machine.
- **A fresh analysis process needs 156 to 158 ms for its first preparation of this program,**
  against 42 ms for every later one. It first translates the library functions of a panic and
  then, for the first time, the ones the program reaches.

### Memory over many preparations

The roadmap asked for the memory of the server and of all analysis processes over many edits. Three
measurements answer it. All of them read the resident size of each process, and its anonymous
memory from `/proc/<pid>/smaps_rollup`, which is the memory a process does not share with files or
with other processes.

**The measurement `endurance`,** three runs: 5,001 preparations of one page with one client, then
20,004 preparations of four pages with four clients. In MiB:

| Preparations | Clients | Server | Analysis processes | Each analysis process | All processes together | Anonymous memory of all processes |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.5 to 27.6 | 1 | 122.9 to 124.1 | 150.5 to 151.6 | 26.9 to 27.2 |
| 1 | 1 | 31.1 | 1 | 117.2 to 117.4 | 148.2 to 148.5 | 55.4 to 55.8 |
| 1,001 | 1 | 34.5 | 1 | 126.3 to 126.4 | 160.8 to 160.9 | 67.8 to 67.9 |
| 3,001 | 1 | 34.5 | 1 | 126.4 to 126.5 | 160.9 to 161.0 | 67.9 to 68.0 |
| 5,001 | 1 | 34.5 | 1 | 126.5 | 161.0 | 67.9 to 68.0 |
| 4 | 4 | 40.8 to 40.9 | 4 | 106.1 to 117.4 | 477.0 to 487.9 | 178.2 to 189.5 |
| 4,004 | 4 | 46.2 to 49.5 | 4 | 120.3 to 156.9 | 586.7 to 618.3 | 286.9 to 318.8 |
| 12,004 | 4 | 49.2 to 50.5 | 4 | 132.4 to 157.1 | 617.3 to 641.3 | 317.4 to 341.8 |
| 20,004 | 4 | 45.3 to 52.7 | 4 | 131.5 to 157.1 | 613.2 to 658.3 | 313.2 to 358.3 |

**A longer run,** because the third run of `endurance` rose from block to block (587, 611, 630, 644
and 658 MiB) and 20,004 preparations could not show where that ends. A script did the same edits
with four clients on four pages for 100,000 preparations, in 1,010 seconds, and read the memory
after every 4,000. 0.0.3 ran the same for 20,000 preparations. In MiB:

| Preparations | 0.0.3, all processes together | 0.1.0, server | 0.1.0, each analysis process | 0.1.0, all processes together | 0.1.0, anonymous memory |
| ---: | ---: | ---: | --- | ---: | ---: |
| 4,000 | 526.7 | 50.1 | 132.3 to 151.7 | 612.6 | 312.7 |
| 20,000 | 610.3 | 52.6 | 132.6 to 152.0 | 637.7 | 337.8 |
| 40,000 | not run | 53.9 | 135.9 to 152.8 | 645.2 | 345.1 |
| 60,000 | not run | 52.4 | 132.6 to 153.5 | 623.1 | 323.1 |
| 80,000 | not run | 50.1 | 149.9 to 153.6 | 658.1 | 358.0 |
| 100,000 | not run | 51.6 | 144.4 to 151.9 | 644.4 | 344.3 |
| Lowest and highest of all 25 readings | | 47.5 to 53.9 | 132.3 to 153.7 | 612.6 to 660.1 | 312.7 to 360.0 |

**Many pages,** because an analysis process keeps translated library functions for each of the
sixteen pages it prepared last, and the server keeps the prepared program of every page. A script
served a folder of 24 pages, built from nine of the test programs, asked for every page once and
then edited and asked for every page two more times, all with one client and so with one analysis
process. Anonymous memory in MiB:

| Pages prepared | 0.0.3, analysis process | 0.0.3, server | 0.1.0, analysis process | 0.1.0, server |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 20.8 | 5.4 | 45.1 | 6.9 |
| 4 | 35.4 | 8.8 | 62.3 | 15.2 |
| 8 | 40.5 | 13.9 | 74.3 | 26.1 |
| 16 | 71.4 | 24.2 | 99.3 | 49.2 |
| 24 | 74.6 | 33.6 | 108.0 | 71.3 |
| 24, after every page was edited once | 74.6 | 37.7 | 127.9 | 78.5 |
| 24, after every page was edited twice | 70.9 | 38.0 | 130.4 | 79.3 |

What the numbers say:

- **One page, edited 5,000 times, costs no memory.** After the first thousand preparations the
  server stays at 34.5 MiB and the analysis process at 126.3 to 126.5 MiB.
- **With four clients the memory moves inside a band and does not leave it.** Over 100,000
  preparations all processes together had between 613 and 660 MiB, and the last reading, 644 MiB,
  is lower than the one after 36,000. Each analysis process moves between 132 and 154 MiB, in the
  three runs of `endurance` up to 157 MiB. The rise in the third run of `endurance` was the way
  into that band.
- **Most of that memory is the compiler's, not Rusterpret's.** 0.0.3, which keeps nothing between
  preparations, had 527 to 610 MiB in the same run and was still rising after 20,000 preparations.
  0.1.0 needs 27 to 86 MiB more.
- **An analysis process of 0.1.0 holds about 25 to 60 MiB more of its own than one of 0.0.3,**
  depending on the number of pages: 45 MiB against 21 MiB with one page, 130 MiB against 71 MiB
  with 24 pages that were all edited twice. With 24 pages it reached 128 MiB after every page was
  edited once and 130 MiB after the second time, so it levels off: it keeps the library functions
  of sixteen pages at most.
- **The server needs 2.8 MiB for every prepared page, against 1.2 MiB in 0.0.3.** With 24 pages
  that is 71 MiB instead of 34 MiB. A prepared program now carries the library functions of a
  panic, about 900 of them, and every page has a program of its own. A site of a hundred pages
  that were all opened would need about 280 MiB in the server. That was calculated, not measured.
- **Not measured:** more than four clients, more than 24 pages, and a run of several hours.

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
