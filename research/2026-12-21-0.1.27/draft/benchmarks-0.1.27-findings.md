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
