# Contributing to Rusterpret

Everything you need to try Rusterpret from source, to test it and to change it. This document also
holds the test plan, the rules of the code, the decisions taken so far, the release procedure, the
roadmap and the open work. It is the one working document of the project. Nothing is kept outside the
repository.

The story behind each decision and every mistake made so far is in [`CHANGELOG.md`](CHANGELOG.md).

## Set up a checkout

You need [rustup](https://rustup.rs). Everything else is pinned by the repository.

```console
$ git clone https://github.com/LEVOGNE/rusterpret
$ cd rusterpret
$ rustup toolchain install
$ cargo run --release -- serve ./examples/calculator.rs
```

`rustup toolchain install` reads `rust-toolchain.toml` and installs `nightly-2026-11-14` with
`rustc-dev`, `llvm-tools`, `rust-src`, `rustfmt` and `clippy` (1.0 to 1.5 GB). Your default toolchain
is not changed. The first start prepares the standard library for interpretation, once, in about 15
seconds, into `~/.cache/rusterpret` (or the folder named in `RUSTERPRET_CACHE`).

Open http://127.0.0.1:8787/ and edit `examples/calculator.rs` while the server runs.

## Run the tests

```console
$ cargo test
```

238 tests and two ignored measurements, about 95 seconds on the Linux machine. Most of them start the
real server as a separate process on a free port and talk to it over real HTTP or over its standard
input. One checks the documentation and the installer. The servers of the tests
keep their prepared standard library in `target/tmp/cache`, so the first run after `cargo clean`
takes 15 seconds longer.

Run them without `--release`. In the release profile the natively compiled references have no
overflow checks, and the comparisons fail wherever a test program overflows. Only the two
measurements, `benchmark` and `endurance`, run with `--release`.

How the results are checked: the example and the programs in `tests/programs/` are compiled natively
into the test program (as `#[path]` modules) and interpreted by Rusterpret from the same text. Both must
give the same result. Where native Rust panics with an overflow, Rusterpret must answer with an overflow
error. Expected values are never calculated by hand.

`files.rs` works with files relative to its working folder, so it is compiled into a program of
its own as well and run in a folder of its own, next to the page in the folder of the server.

Six programs, `printing.rs`, `process.rs`, `allocator.rs`, `exit.rs`, `places.rs` and `boundary.rs`,
are about what a process does as a whole: what it prints until it ends, which thread it is, which
allocator it has, how it ends, which place a panic inside the library names, and how a panic that
leaves a function of the C ABI ends it. A module
inside the test program cannot show that, so `Process` in `tests/acceptance.rs` compiles such a
file with `rustc` to a program of its own, with a `main` that calls `run`, starts it for every
case with its output in one file, and compares the exit code and that file with the status,
the answer and the output of the page.

The files in `tests/review/` are compared in the same way, with a `main` that writes what `run`
returns into a file. `Review::DIFFERENT` in `tests/acceptance.rs` lists the files in which
some of the 19 inputs do not agree, with the number of inputs: what the interpreter does not
support, its limits, and the differences the changelog of 0.1.3 lists as staying. The test
fails when a number changes, also when it gets smaller, so a correction has to be entered
there. A new page goes into `tests/review/pages/`, the smallest program for a difference that
was found into a folder next to it.

Before you open a pull request:

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
```

## Layout

| Path | Content |
| --- | --- |
| `src/main.rs` | the whole program: interpreter, translation from MIR, compiler front end, analysis processes, cache, folders and files, HTTP, the interface for programs (JSON, the operations, the HTTP API, MCP), the playground with its sessions, command line |
| `src/playground/` | the page of the playground: `index.html`, `styles.css`, `app.js`, the icon and the manifest. They are compiled into the program, so they are part of the published crate |
| `tests/acceptance.rs` | all tests and the benchmark (ignored test `benchmark`) |
| `tests/programs/*.rs` | test programs, compiled natively and interpreted, most of them into the test program, seven as programs of their own. `arithmetic.rs` and `calls.rs` are the catalogues of arithmetic and of calls, `forms.rs` holds further forms of calls, `errors.rs` the 54 ways a page fails or ends |
| `tests/review/` | the 170 Rust files a reviewer wrote for 0.1.3 (`pages/`), with the smallest program for each difference that was found (`found/`, `found2/`), and pages added later, 172 files in all, run natively and interpreted |
| `tests/suite/numbers-arithmetic/` | the 70 Rust files of `tests/ui/numbers-arithmetic` of the compiler at the pinned commit, unchanged, run natively and interpreted |
| `tests/crates/` | the sources the tests of dependencies use, as a directory source of cargo, so that they need no network: `strsim` 0.11.1 as published on crates.io, unchanged (MIT, its `LICENSE` beside it), and seventeen packages of the tests: `rusterpret-test-scribe` with a build script, the procedural macro `rusterpret-test-maker` and `rusterpret-test-user`, which calls it, each of which leaves a file when its code runs natively, `rusterpret-test-broken`, whose code does not compile, `rusterpret-test-optional`, whose feature `scribe` brings in `rusterpret-test-scribe`, `rusterpret-test-counter` with a counting `#[global_allocator]`, `rusterpret-test-shipped`, whose file a local library includes by its path, `rusterpret-test-starter`, which puts a function into `.init_array`, `rusterpret-test-assembled` and `rusterpret-test-naked`, which do the same with `global_asm!` and a naked function, `rusterpret-test-getpid`, which defines `getpid` under `#[no_mangle]`, `rusterpret-test-napper`, which sleeps and waits for a channel with a limit of time, `rusterpret-test-linked`, which names the six native libraries of `libc` on Linux, `rusterpret-test-faulty`, whose functions panic inside the crate, `rusterpret-test-places`, which gives out every place and every variable a crate can read at compile time and holds a static of 2 MiB, `rusterpret-test-carried`, which includes a file by the path of its manifest, and `probe-gen`, the generic functions and the trait of the delta review of 2026-12-05. Every folder holds a package of its own, so none of it is in the published crate (`cargo package --list`) |
| `tests/lab/` | the thirteen pages of the delta review of 2026-12-05, the template of their local library and the native program that calls all of them (`driver.rs`, not `main.rs`, so that cargo does not take the folder for a test of its own); the acceptance tests read them with `include_str!` |
| `tests/reference/check.mjs` | drives the MCP server with the official TypeScript client over both transports. Run by the area `mcp-client` where that client is installed |
| `tests/playground/page.mjs` | runs the script of the playground's page in Node against a stand-in for the document, which counts the entries of the history of the tab, and against a real playground it starts itself. Run by the area `playground-page` where Node is installed |
| `fuzz/` | the fuzz targets for the HTTP parser, for the JSON reader, for whole messages to the interface and for the values of parameters, with their seed corpora, a package of its own, in the repository but not in the published crate |
| `guest/` | the first process of the virtual machine of a session of the playground (`src/main.rs`: it mounts `/proc` and two tmpfs, listens on one vsock port and gives the connection to `rusterpret mcp` as its standard input and output) and `image.py`, which builds the read-only image of the runtime. A package of its own, in the repository but not in the published crate. Nothing of it has run in a virtual machine |
| `examples/calculator.rs` | the example from the README |
| `examples/site/` | the example site from the README: a Rust start page, a number page, a static page, icon and manifest |
| `examples/vorgaenge/` | the acceptance example: a page and a module with three records and a filter function, served and also compiled natively by the tests |
| `examples/formular/` | the form example from the README: `vorgang.rs` with `run` and `post`, served and also compiled natively by the tests |
| `examples/ablage/` | the storage example from the README: `vorgaenge.rs` lists cases and takes the form, `speicher.rs` keeps the done cases in `.daten/erledigt.txt` with a lock, a new file, `sync_all` and `rename`. Served and also compiled natively by the tests |
| `examples/playground/` | the example a session of the playground starts with: one page, `index.rs`, that lists three cases, marks one as done with a form and keeps the done cases in `daten/erledigt.txt`. It links only relatively, because a preview lies below a prefix |
| `research/` | records of experiments and of reviews, in the repository but not in the published crate. `research/2026-11-29-review/` holds the tool with which a reviewer compared pages with native programs for 0.1.3, and the result of a run. `research/2026-12-01-spelling/` holds the programs that measured what the check of the spelling of an address costs in 0.1.8 and what reading a folder costs, and their results. `research/2026-12-03-fault/` and `research/2026-12-03-library-sources/` hold the comparisons side by side that found the causes of two slower candidates, of 0.1.9 and of 0.1.10. `research/2026-12-03-border/` holds the swap of a folder for a link run against the code of 0.1.10 and against a build without bound paths, and the calls with a trailing slash run natively on Linux and on macOS. `research/2026-12-04-interface/` holds the swaps of the operations of the interface and of the reads of the server run against the code of 0.1.11, against 0.1.12 and against a build without bound paths, and the script that holds a delivery while a page makes a link. `research/2026-12-04-request-reads/` holds the calls of the system per request of 0.1.11 and 0.1.12, counted with `strace`, the comparisons side by side of the measurement of 0.1.12 and its report |
| `server.json` | the entry of Rusterpret for the official MCP Registry: name, the crate on crates.io with its version, and the arguments that start the MCP server |
| `claude-plugin/` | the plugin for Claude Code and Anthropic's directory: its manifest, the MCP server it starts, a skill and its README. `icon.png` is a copy of `docs/logo.png` and, like it, not in the published crate |
| `.claude-plugin/marketplace.json` | makes the repository a marketplace for Claude Code that offers the plugin in `claude-plugin/` |
| `research/2026-12-04-playground/` | what a visitor in a browser found on the first model of the playground: the evidence of the debugger from a Mac, unchanged, a summary in `probe.txt`, the output of the page test with the script as it was, and `border.txt`: what the plan of the border of a session rests on, the tool and the guest kernel with their versions and checksums, and what is unchecked |
| `research/2026-12-04-first-crate/` | the first external crate: the debugger's project in `project/`, which the acceptance uses unchanged, its evidence from a Mac in `mac/`, the probe before any code in `probe.txt`, in `linux/` the recorded run of `cargo metadata` and `cargo check` with and without the network, with the script that made it, and in `review/` the new tests of the review of `ca998c4` run against its program, the races against programs with parts of the protection left out, and what cargo answers to `cargo-features` in each spelling |
| `research/2026-12-05-0.1.16/` | the raw output of the measurement of 0.1.16 against 0.1.15 as installed in `measurement/`, with the four further runs of the phase `interface` and the run of the phase `crates` alone in folders named by their start, the last run of `interface` with the save and the request apart and the logs of the server, and the comparison side by side with its script; in `probes/` the probes of what cargo gives a crate and a page does not get, as a diff of `tests/acceptance.rs` against `a97e2db`, and their output with the program of 0.1.16 and with 0.1.15 as installed, and in `probes/global-allocator/` the crate with a global allocator in a directory source, the two projects and the script that runs them; in `readme/` the output of the commands of the table "What was actually run" and the scripts that were changed for 0.1.16 |
| `research/2026-12-05-0.1.17/` | the raw output of the measurement of 0.1.17 against 0.1.16 as installed in `measurement/`: the pass of `measure.py`, the phases `interface` and `crates` with both programs in turn in `side-by-side-22-50/`, with the script `side.py` that runs a phase of `measure.py` for several programs in turn, the phase `crates` beside a build without the call `cargo config get env` in `crates-without-env/` and with three programs in `crates-three-04-21/`, and the two further passes of the phase `install` in folders named by their start; in `registry/` the check of `server.json` against the schema and with the publisher of the MCP Registry, and the mutations of the entry and of the split of `--name=value`; in `readme/` the scripts that ran the commands of the table "What was actually run" and their output; in `full/` the reports of the two runs of `testctl.py full`: the first on the candidate `9e20259`, which failed in the area `foreign-target`, with what was corrected, the one on `30823ad`, which passed, and the one on `b5f6c3d` of 2026-12-15, after `main` was merged, which passed; in `publication/` the installation as a user after the publication, with its scripts and raw output |
| `research/2026-12-17-0.1.21/` | the checks behind 0.1.21: `log-readers.txt` and `newer-state-window.txt` with the runs of the two tests that no longer depend on timing; in `matrix/` the script that lays 37 projects of several crates beside `cargo run`, its run with the installed 0.1.20 and the script that wrote the tests `tangle_*` from it; `mutations.txt` with the 15 mutations and the script that makes them; in `measurement/` the raw output of the measurement against 0.1.20 as installed, with `five.py`, which measures a project of five local libraries with two programs in turn; in `readme/` the scripts that ran the commands of the table "What was actually run" and their output; in `full/` the reports of `testctl.py full`; in `mac-0b3970f/` the extract of the run on a Mac before the publication and in `mac-v0.1.21/` the one of the check of the published version there; in `publication/` the installation as a user after the publication, with its scripts and raw output |
| `research/2026-12-19-0.1.23/` | the checks behind 0.1.23: `errors.py`, which asks pages that fail with two programs in turn; `mutations.txt` with the 25 mutations and `mutate.py`, which makes them; `place.sh` and `place.txt`, the path of a crate in the answers of 0.1.15 to 0.1.22 as installed; in `regression/` the pass of the measurement that found 2.6 ms more for every preparation, and its cause; in `measurement/` the raw output of the measurement against 0.1.22 as installed, on `873a999`, with `tables.py` and `section.py`, which wrote the tables and the section of the benchmarks from it, and `pinned.sh`, which was written and not run; in `readme/` the scripts that ran the commands of the table "What was actually run" and their output; in `full/` the reports of `testctl.py full`; in `mac-a07c2e6/`, `mac-4fb184c/`, `mac-a916e90/` and `mac-0fd5a12/` extracts of the four runs on a Mac before the publication, in `mac-published/` an extract of the check of the published version there; `measurement/errors-quiet.tsv` is `errors.py` again on a quiet machine after the publication; in `publication/` the notes of the release and the installation as a user after the publication |
| `research/2026-12-20-0.1.24/` | the checks behind 0.1.24: in `inventory/` the project of 60 cases that ask for a place or a variable in every way found, with a crate in the cargo home and a local library, `inventory.py`, which runs it natively, without the interface and behind it, and in `out/` its run with 0.1.23 as installed and with the candidate `15ce4ac`, with `report.txt`; `mutations.txt` with the 25 mutations and `mutate.py`, which makes them; `recompiled.sh` and `recompiled.txt`, a crate that asks for `HOME` compiled again at every start behind the interface, and the first start after a change of the mode; `text.sh` and `text.txt`, the text of a diagnostic behind the interface with 0.1.16, 0.1.20 and 0.1.23 as installed; `cascade.sh` with `cascade.txt` and `cascade-0.1.23.txt`, a crate of 1,311 lines above one that asks for `HOME`, at eight starts per mode; `registry.txt`, a crate of the real registry folder of the cargo home; `deep-run.txt`, the deep comparison before `full`; in `measurement/` the raw output of the measurement against 0.1.23 as installed, on `d25421b`, with `tables.py` and `section.py`, which wrote the tables and the section of the benchmarks from it, and the texts of that section in six languages; in `readme/` the scripts that ran the commands of the table "What was actually run" and their output; in `full/` the report of `testctl.py full`; in `mac-50f6ad9/` an extract of the run on a Mac before the publication; in `publication/` the notes of the release and the installation as a user after the publication |
| `research/2026-12-20-0.1.24-review/` | the independent review of the candidate `50f6ad9` of 0.1.24 by another thread: its report, its cases with their output, and its eleven mutations |
| `research/2026-12-20-0.1.25/` | the checks behind 0.1.25: in `probes/` the scripts that ask what the compiler reads by itself behind the interface, with an absolute path, from the folder above, beside the places of a project and through links, and their output with 0.1.16, 0.1.20, 0.1.24 and the candidate; `inventory.txt`, the 60 cases of 0.1.24 run again; `mutations.txt`; in `red/` the log of the run of `quick` that failed under load; in `mac/` the reports of the agent of the check on two candidates |
| `research/2026-12-20-0.1.25-review/` | the independent review of the candidates `7ae7a8c` and `60769f1` of 0.1.25 by another thread: its report, the scripts of its probes (the matrix of forms, spellings and states, the oracle of its finding, the border that stays open, the empty folder of the analysis, the playground, standard input), their output, and its mutations; in the three packed files the paths of the machine are replaced by `<tmp>` |
| `research/2026-12-20-0.1.26/` | the checks behind 0.1.26: `inventory.txt`, the 60 cases of 0.1.24 run again; `mutations.txt`; in `probes/` the script that serves a project with crates of a directory source behind the interface; `cold-start.txt` |
| `research/2026-12-20-0.1.26-review/` | the independent review of the candidates `881fac0` and `5d5ea17` of 0.1.26 by another thread: its report, the scripts of its probes (what a crate reads, the programs that are started, what a page takes in, the text of a run, compiling again, the crate beside cargo), their output in `out/`, and its mutations; the paths of the machine are replaced by `<tmp>` and `<home>` |
| `research/2026-12-21-0.1.27/` | the checks behind 0.1.27, speed and memory: in `first/` the two points of the measurement of 0.1.26 measured in turn against 0.1.25; in `arms/` the two arms that were not taken (one canonical path, no marks in the loader of a crate); in `allocator/` the laboratory with jemalloc; in `phases/` the shares of the phases of one preparation; in `memory/` the memory of the analysis process over 3,000 preparations and the settings of the allocator of glibc; in `early/` the answer before the teardown of the compiler, the laboratory arm, its marks, and the measurement with pauses; in `seed/` the seed held once per analysis process and the names reserved for Rusterpret under `[env]`: the notes, the mutations (`mutate-seed.py`), the measurement against `6480c9c` in `time/`, the six runs of the server log after a value of 315 ms in `out/`, and the memory of the analysis process in `worker.txt` |
| `research/2026-12-21-0.1.27-review/` | the independent review of the candidates of 0.1.27 by another thread, `8301d98` with its delta `6480c9c`, and in `round2/` `6992aa6` with its delta `3da49fa`: its notes, the scripts of its probes (the eleven cases and more against 0.1.26, a hanging teardown, signals, a storm of requests, a variable the page sets), their output in `runs/`, and its mutations in `mutations/`; the paths of the machine are replaced by `<tmp>` |
| `research/2026-12-23-cargo-keys/` | the keys of the configuration of cargo held against the overrides of Rusterpret before 0.1.36, by a helper of the developing thread: `REPORT.md` with the calls, the gaps and the keys without danger, the native probes (`run.sh`, `mkcase.sh`, `cases/`), their results in `out/`, and the runs through the real server in `e2e/`; the paths of the machine are replaced by `$WORK`, `$DEV` and `$HOME`, the traces and binaries are left out |
| `research/2026-12-23-api-writes/` | whether a program behind `serve --api` can write, make, move or link a file that cargo reads, by the operations of the interface, MCP and a page with `std::fs`, against `fb7f45cb` and `b2aaf675`, by a helper of the developing thread: `BERICHT.md` (German) with the table of targets and ways, the probes (`probe.py`, `smoke.py`, `matrix.py`, `follow.py`) and their output in `out/`; it found that a link or a second name the operator lays to a configuration in the served folder made it writable, which 0.1.36 refuses behind the interface; the paths of the machine are replaced by `$WORK`, `$DEV` and `$HOME` |
| `research/2026-12-23-unicode/` | where the table `Dot::SKIPPED` comes from: `ranges.py`, which makes it from `UnicodeData.txt` and `DerivedCoreProperties.txt` of Unicode 18.0.0, and `SOURCE.md` with the address and the SHA-256 of both files |
| `research/2026-12-23-0.1.36-review/` | the independent review of the candidate of 0.1.36, `c5eb895a` with its delta `dc01154d`, by another thread: its notes, the scripts of its probes (the flags beside `cargo run`, links to the configuration, names of folders that try to inject a setting, spellings of `.cargo`, the answers without `Cargo.toml` against 0.1.35), their output in `runs/` and its mutations; the paths of the machine are replaced by `<tmp>` |
| `research/2026-12-23-0.1.36/` | the check of 0.1.36 on a Mac by the agent "Rusterpret Debugger": `mac-dc01154d/` with its report (German), the twelve cases of a name in another form beside `cargo run`, the inventory of the suite and the files of the tests left out; one file over 1 MiB is named in `LEFT-OUT.txt` |
| `research/2026-12-24-snapshot/` | the work before the snapshot of the configuration of cargo in 0.1.37: `NOTES.md` with the two native probes, `probe.py` and its output `probe.txt` (the unit graph, the metadata and the lockfile alive and with the snapshot, a folder above, the cargo home, the rank of the environment), and the record of a remnant that two prunes at once removed twice, with its cause and correction; `pwd-and-the-analysis.md`, how the measurement found `PWD` of the folder cargo runs in reaching the page, with the numbers before and after, and `variables.py`, `variables-compared.py` with their output `variables-0.1.36-and-now.txt`: every variable at the calls of the compiler in 0.1.36 beside 0.1.37 |
| `research/2026-12-24-0.1.37-review/` | the independent review of the first part of 0.1.37 (`016756a4` to `92df72f8`) by another thread: its notes with the findings F12 to F15, the scripts of its probes (spellings of the configuration beside `cargo run`, a trace of the files cargo opens, a killed server with a token, links and `PWD`, the overflow checks), its mutations and their results; `delta-d0011709/` the second round on the delta (T1 to T3, F16); `delta-3760904c/` the third round |
| `research/2026-12-24-0.1.37/` | the checks of 0.1.37 on a Mac by the agent "Rusterpret Debugger": `mac-92df72f8/` the first part, with the native output of the overflow test in eight settings on aarch64-apple-darwin; `mac-d0011709/` the delta of the review (F12, F14, includes of the cargo home); `mac-158478e5/` after the new cut of the gates (F13, the variables, the suite); `mac-3760904c/` the delta of the second round (T2, T3, F16); `measurement/` the measurement of the release, on a machine that was not quiet; `measurement-full/` the full measurement of that evening, with the pressure on the disk read every 30 s (`pressure.tsv`), without the logs of the servers of the phase `interface`; `publication/` the installation as a user after the publication, with its scripts and raw output; `mac-published/` the check of the published version on a Mac; `full-red/` a run of `full` on `349e6b4d` under the disk load of the daily check, red by three tests of time and by one fault of a test under the foreign target, and one on `1e8f9848` on a quiet disk, red by one test whose request met the limit of 30 s for the analysis because the preparation, under the load of the run itself, took longer than that to reach the gate where the test holds it, and `quick-0a40365b-failures.txt`, the same test in `quick` on the final state under a loaded disk; each with its report (German), the inventory of the suite and the files of the tests left out; files over 1 MiB are named in `LEFT-OUT.txt` |
| `research/2027-01-01-0.1.49/` | the checks behind 0.1.49: `c36/` the runs A to D of the suite with a growing cache of the tests and the times per test, the mutations of the helper, of the secret test, of the removal of what a killed server left, of the step `clear` and of the check for links, and the probe that killed a server while the folder `-paths` stood; `c37/` the times from the start to the end of an analysis process with the old and the new program |
| `research/2026-12-30-0.1.48/` | the checks behind 0.1.48: `time/` the design and the runs of the waits for a time, `leftovers/` the left folders of a prune, `c27/` the prune that added up every folder (the sample of the live process, the calls counted before and after, the mutations), `c29/` and `c30/` the two tests that were forced and the register of the folders a test lays out, `m19/` five arms of the same bytes with one path longer each, their folders crossed, and every single value, `c31/` the inputs for which each listed page of the review differs and the runs of the changed test, `darwin-wait/` the mutations of the wait with a time on macOS, `c33/` the five calls on a Mac that show two tests red alone in an empty tree, `c34/` the two red runs of the whole suite, the runs of that test alone and under load, the run that held the gate for 8.8 s, the cause forced and the repaired test against a mutation, `c35/` the red part of `quick` on `4aea8e22`, the runs of its test alone and under load, with limits of 15 s and 30 s, and its mutations before and after, `c37/` the red run of `quick` on `5bfd6226`, the runs of its test alone and under load, the probe, the cause forced under 700 loops and how the probe is read, and the mutation of the pipe, `fuzz-message/` the fuzz target of the messages that only read its corpus in `full`, twice alone, and each file of its corpus alone, `dozing/` the race of two cases of the sleeping threads forced natively before and after, and seven mutations of the machine, `runs/` what `testctl.py` printed for the runs of `quick` and `full` on `cedfc5b5`, `4aea8e22` and `c9d384ac` and for the `full` on the tree of `55a6d448`, the two tests of the measurement by hand and the log of the red suite on `0ee08869`, `measurement/` the rounds of the installed programs, the rounds of the request after an edit in two runs and crossed, and both runs of every phase of `measure.py` with their controls, and `mac-85eef5c1/` the run of the whole block on a Mac on `85eef5c1` with the four repaired tests in it, `mac-a3d7b138/` his run of the test of the review in both forms and of the tests of `cache prune` on `a3d7b138`, `mac-4ce6cf09/` the run of the debugger on a Mac on `4ce6cf09` after the changes to the wait on macOS and to `cache prune`, with the waits asked directly and four prunes at once, and `mac-56ff4b5f/` the run of the debugger on a Mac on `56ff4b5f`, unchanged: in `time/` his report, the raw output of the acceptance tests and of his probes with their pages, in `wait/` `park_timeout` and `recv_timeout` beside the native programs. The reports are in German. |
| `research/2026-12-26-0.1.43/` | `mac-claims/`, `mac-narrowing/` and `mac-narrowing-2/`: the sentences about macOS that had no run behind them, run on a Mac on the published 0.1.42, with the two answers that differ from the native program (a chain of more than 32 symbolic links, `fs::copy` and extended attributes) narrowed down; `linux-links/` the same page beside the native program on Linux, where they are the same; `mac-0e962208/` to `mac-084df2e4/` the four runs of the candidate on a Mac; `one-function/` eleven builds with one function without meaning (M16); `rounds/` the installed programs in turn; `folding/` the count of the characters that fold to the beginning of a name; `mac-v0.1.43/` the published version on a Mac, with the copy from one volume to another; `publication/` the installation as a user runs it; `measurement-full/` the full measurement of the installed programs, added the night after the publication |
| `research/2026-12-26-0.1.42/` | `macos-claims.md`: every sentence about macOS in the README and in the changelog from 0.1.20 on, with the run that stands behind it or the task that would show it; `measurement/` the first full measurement of two installed programs, with the rounds in turn that showed the interpreter slower by 1 to 2.5 percent per version; `mac-6e00004e/` and `mac-7c9f64ba/` the candidate on a Mac, `mac-v0.1.42/` the published version there; `publication/` the installation as a user runs it |
| `research/2026-12-26-0.1.41/` | the checks behind 0.1.41: `loader-variable/` the library that writes down where it was loaded, the versions it was run with, and the table of the variables that make a process load code; `retrospective.md` the 140 passages of the benchmarks that name a gain or a loss, each with its size; `analysis-memory/` the price of the limit of memory per start; `measurement-under-pressure/` the measurement of the installed programs while the disk was loaded; `measurement-full/` the full measurement on a quiet machine, added the same evening; `publication/` the installation as a user after the publication, with the probe of the correction of security on the installed commands |
| `research/2026-12-25-0.1.40/` | the checks behind 0.1.40: `interpreter-speed/` the rounds that showed the loss of 0.1.39 build against build and its cause, with `ab.py` and `ab2.py`, which ask several builds in turn; `measure-count/` what `measure.py` counted as other processes before and after; `measurement-against-0.1.38-build/` and `measurement-against-0.1.39-build/` every phase of `measure.py`, build against build; `installation.txt` the time of an installation before and after, with `installation.sh`; `publication/` the installation as a user after the publication and the rounds with the installed programs that corrected the claim about 0.1.39 |
| `research/2026-12-25-0.1.39/` | the checks of 0.1.39 on a Mac by the agent "Rusterpret Debugger": `mac-927262e5/` the first candidate with the exporter rustc takes; `mac-published/` the published 0.1.39 on the Mac, with the tests of the last delta; `measurement/` the measurement of 0.1.39 against 0.1.38 as installed, in `older-0.1.38-build/` the phases `crates` and `instances` on the build of 0.1.38, and in `repeated/` the phase `benchmarks` once more; `publication/` the installation as a user after the publication, with its scripts and raw output; each check on the Mac with its report (German), the inventory of the suite and the files of the tests left out; files over 1 MiB are named in `LEFT-OUT.txt` |
| `research/2026-12-25-exporter-choice/` | why the choice between two exporters of a shared instance changed between starts, with the proof; what cargo gives natively (`probe/`, `probe.py`, `probe.txt`, `wrap.sh`); stage two as built, the four questions of the coordinator, and `mutations.py` with its results (`NOTES.md`) |
| `research/2026-12-25-snapshot-test/` | why the test of the removed snapshot got no answer in three runs (C25), and what the program reads in a large cache folder (`startcache.py`, C27) |
| `research/2026-12-24-0.1.38/` | the checks of 0.1.38 on a Mac by the agent "Rusterpret Debugger": `mac-f8709618/` the first candidate, four tests red that expected the refusal of another target; `mac-767f14c5/` after F17, F18 and B1; `mac-da3e229c/` after F19 to F21; `mac-e72b0a2a/` after F22, the isolating tests of F19 and F20 and the random comparison with 100 cases; `mac-f2887287/` after the analysis process of a killed server and the installer; `full-red/` the run of `full` on `e5876431`, stopped at the placeholders of the changelog, and the one on `1fc0e676`, red under the foreign target by an expectation of the mixed test and at the old budget; `measurement/` the measurement of the release on the quiet machine, with the pressure on the disk read every 30 s; `measurement-full/` every phase of `measure.py` on the afternoon of 2026-12-25, in `repeated/` the phases `interface` and `playground` once more; `publication/` the installation as a user after the publication, with its scripts and raw output; `mac-published/` the check of the published version on a Mac; `suite-runs/` the eight runs of the whole suite for C25, six with the warm and two with an empty cache folder of the tests, each the list of its tests; each with its report (German), the inventory of the suite and the files of the tests left out; files over 1 MiB are named in `LEFT-OUT.txt` |
| `research/2026-12-24-overflow-per-instance/` | the native probe before the overflow checks per instance of 0.1.37: a page and a local library in eight settings (`project/`, `run.sh`, `native.txt`, `table.md`), 120 sums and products of the standard library (`std/`), the rule rustc follows and the plan (`NOTES.md`) |
| `research/2026-12-17-0.1.22/` | the checks behind 0.1.22: in `matrix/` the script that lays projects with a workspace beside `cargo run`, its runs with the installed 0.1.21 and with one refusal switched off, and the script that wrote the tests `workspace_*` from it; `mutations.txt` with the mutations and the script that makes them; `members.py`, which measures a workspace of five members and one of 205 beside the same libraries as path dependencies, and its output; in `measurement/` the raw output of the measurement against 0.1.21 as installed; in `mac-8886800/` the extract of the run on a Mac before the publication and in `mac-v0.1.22/` the one of the check of the published version there; `heavy.py` and `heavy.txt`, a path dependency with a manifest of 18 MB whose feature changes, with 0.1.18 to 0.1.21 as installed and with the corrected code |
| `research/2026-12-17-0.1.20/` | the checks behind 0.1.20: `mutations.txt` with the 17 mutations and their tests; `cargo-source.txt` with what was read in the source of cargo for the lists of variables; `environment-0.1.19.txt` and `cargo-limit-installed-0.1.19.txt` with runs of the installed 0.1.19; the three runs on cargo's `.rustc_info.json` (`rustc-info-*.txt`); in `full/` the reports of `testctl.py full`: on `41f3794` and on `cf2e7b1`, which failed, and on `4ba1b91` and on `d66810a`, which passed; `cold-start-limit-under-load.txt` with the rounds of the test of the limit under load, `log-read-before-it-arrived.txt` and `newer-state-under-foreign-load.txt` with the output of the two tests that failed once in `quick`; in `measurement/` the raw output of the measurement against 0.1.19 as installed, on `c094e85`, with its report and the two passes of both programs in turn; in `readme/` the scripts that ran the commands of the table "What was actually run" on `d66810a` and their output; in `mac-0.1.19/`, `mac-66ee3a1/`, `mac-a379021/` and `mac-0.1.20/` extracts of the runs of the agent "Rusterpret Debugger" on a Mac, without the files that name a home folder; in `publication/` the installation as a user after the publication, with its scripts and raw output |
| `research/2026-12-16-0.1.18/` | the raw output of the measurement of 0.1.18 against 0.1.17 as installed in `measurement/`: the pass of `measure.py` on the commit `4f539ea` with its report, the phase `crates` with both programs in turn at 19:00 in `crates-quiet-19-00/` and with three programs under the build of another agent in `crates-three-19-05/`, and the copy of `side.py` with the threshold of the load at 2.0; in `readme/` the scripts that ran the commands of the table "What was actually run" on `058c277` and their output |
| `research/2026-12-16-0.1.18-delta/` | the delta of that review on the corrections `bd42a22`, `fbe5b2c` and `ce9734a`: the probes of the guard and of files that are no regular files, with their output, and the mutations |
| `research/2026-12-15-0.1.18-review/` | the independent review of the candidate `b1662c5` of 0.1.18 by another thread: the output of its probes, its 11 mutations with the script that makes them, and the log of each |
| `research/2026-12-15-0.1.18/` | the checks behind 0.1.18: in `linux/` the probes of the debugger on the candidate of 0.1.17 with their output, and the script that serves a library behind a link outside under `strace`; in `mac-A/` and `mac-B/` extracts of the debugger's archives of the runs of `1e15ff8` and of the published 0.1.17 on a Mac, without the files that name a home folder; `probe.txt` says what each holds |
| `research/2026-12-05-browser/` | the probe of the interpreter as WebAssembly in the browser, a package of its own, in the repository but not in the published crate: `build.rs` takes the interpreter out of `src/main.rs` by the names of its types, `src/lib.rs` holds what stands around it and the one exported function, `src/main.rs` is the native tool `probe` with the model server, `page/` the page of the model, `pages/scroll.rs` its Rust page with its module `pages/curve.rs`, `cases/` the pages of the comparisons, `vm.mjs` and `page.mjs` run the module and the script of the page in Node, `mir.rs` asks the prepared library for the MIR of `libm`, `probe.py` builds, starts, stops and compares, `results/` holds what the runs wrote and `probe.txt` the report. Nothing of it ran in a browser |
| `research/2026-12-05-local-library/` | the local library as a path dependency: `project/`, the project of the acceptance with the page `index.rs` and the library `mylib/`, `probe.py` with the probe before any code (the two ways, the findings A and B) and the steps that measure the server: `served` and `large` from a change to the answer, `vendored` and `started` with a large crate from crates.io, and `memory`; `results/` with what each step wrote, among it the mutations of every guard, and `probe.txt` the report of the probe |
| `build.rs` | sets the rpath to the compiler libraries of the pinned toolchain |
| `install.sh` | the one-line installer |
| `testctl.py` | test control: decides what has to run and records what ran |
| `measure.py` | measurements for `BENCHMARKS.md`: runs the benchmark in turn against an older program, sets the state of the page cache, counts what other processes use, reads the memory over many preparations, times the same call through the browser's way, the HTTP API and MCP, times the sessions of a playground and reads their memory, and times the preparation of the dependencies of a project and its requests |
| `docs/<language>/` | README, changelog and benchmarks in German, Spanish, French, Turkish and Arabic |
| `docs/logo.png` | the logo, 512 × 512 pixels, shown at the top of every README, in the repository but not in the published crate |
| `docs/demo.gif` | a recording of the playground of 0.1.16, 1200 × 400 pixels, 15 s: `index.rs` is written with `let total: i32 = "42";`, saved, the preview shows `error[E0308]`, line 2 becomes `6 * 7`, saved, the preview shows "Total: 42". Shown below the languages of every README, in the repository but not in the published crate |

## Rules of the code

- **One file per concern.** The program is one file, the tests are one file. Structure comes from
  types (`Machine`, `Lowering`, `Scope`, `Frontend`, `Workers`, `Workshop`, `Site`, `MediaType`,
  `Request`, `Response`, `Json`, `Control`, `Access`, `Mcp`, `Server`, `Border`, `Line`, `Session`,
  `Playground`, `Library`, `Cli`), not from files. No utility modules, no helper folders. The page
  of the playground is three files of its own kind in `src/playground/`, one each for markup,
  style and script, and its script consists of classes only.
- **Everything belongs to a type.** No free functions except `main` and the test functions the test
  framework requires.
- **No comments in the code.** Names and structure carry the meaning.
- **No dependencies from crates.io.** HTTP is written by hand on `std::net`, and so are JSON and
  MCP. The fuzz targets in `fuzz/` are a package of their own and have one, `libfuzzer-sys`. It is
  not part of the program. The first process of a playground's guest in `guest/` is a package of
  its own as well and has two, `vsock` and `nix`, each pinned to one version: the standard library
  has neither a vsock socket nor `mount`. Its own code carries `#![forbid(unsafe_code)]`.
- **One set of operations, three ways in.** What a program can ask of Rusterpret is one entry in
  `Control::OPERATIONS` with its input schema and its output schema. The HTTP API, MCP over
  standard input and MCP over HTTP all call `Control::call`, so they cannot drift apart. A page is
  run through `Server::reply`, the same function a browser's request takes.
- **One `unsafe` block and no other.** `src/main.rs` declares `getrlimit` and `setrlimit` in one
  `unsafe extern "C"` block as safe functions that take references, so there is no unsafe call
  (decision of the coordinator of 2026-12-29, for P33 and H9). The crate denies `unsafe_code` and
  the block alone allows it, so the compiler refuses a second block without an allowance;
  `testctl.py` compares the block with the allowed text in every run, and
  `the_program_holds_one_unsafe_block_the_two_calls_for_the_limit_of_open_files` reads the
  source. The numbers were read from the header files: on Linux `RLIMIT_NOFILE` is 7
  (`/usr/include/x86_64-linux-gnu/bits/resource.h:61`) and `rlim_t` 64 bits without a sign
  (`bits/types.h:157`); in the SDK 27.3 of macOS `RLIMIT_NOFILE` is 8 (`sys/resource.h:457`),
  `rlim_t` is `__uint64_t` (`sys/resource.h:89`) and `OPEN_MAX` is 10240
  (`sys/syslimits.h:100`; `research/2026-12-29-0.1.46/setrlimit/mac/`). Any other `unsafe` needs
  Miri tests first.
- **The interpreter is the only thing that runs user code.** The server never starts `cargo run`,
  `cargo build`, a generated native program or Miri for it. Cargo prepares libraries with their MIR
  (`cargo check`, no machine code): once at the first start for the standard library, and for the
  dependencies of a project with `cargo config get`, `cargo metadata`, `cargo check --unit-graph`
  and `cargo check`, offline, when the server starts and after a change of `Cargo.toml`,
  `Cargo.lock` or a configuration file of cargo, never for a change of a page. What would run
  natively while `cargo check` runs, a build script or a procedural macro, is refused before it (see
  [Decisions so far](#decisions-so-far)). Changed on 2026-12-04 for the first external crate: until
  then cargo ran only once, for the standard library.
- **Library code is interpreted, not copied.** What the standard library does comes from its own
  MIR. An operation is provided by the interpreter only where no MIR can exist (a foreign function,
  an intrinsic, the operating system). Each such operation is listed in the changelog with its reason
  and with the test that compares it with native Rust.
- **The compiler never runs inside the server process.** The analysis runs in a process of its own
  (`rusterpret --worker`), which the server starts, keeps and replaces when it fails. What crosses
  the boundary is declared with `wire!` next to the type. `--worker` is a call of the server and
  not of a person: since 0.1.49 its second argument is the process number of the server, and with
  a number that is not its parent (0, 1, a foreign one) the process ends at once with 0 and
  without a word.
- **The representation of a value is the compiler's.** Sizes, offsets, tags and niches are asked from
  `layout_of`. The interpreter decides no layout, and it never reads a size from a name.
- **Valid Rust outside the supported part is reported, never guessed.** In the code of the page a
  construct that cannot be translated is a finding with line and column when the file is prepared. In
  library code it becomes an instruction that ends the request with 501 and names what was reached,
  because library functions contain paths a page never takes. Every path of the translation that
  produces nothing goes through `Scope::unsupported`.
- **Compiler interfaces are read, not remembered.** Rusterpret uses `rustc_private`. Before writing
  against an interface, read the compiler source at exactly the pinned commit
  (`https://raw.githubusercontent.com/rust-lang/rust/<commit>/compiler/...`). A new nightly is a task of
  its own and invalidates all earlier test results.
- **Errors never end the server silently.** Catch, answer clearly, keep serving.
- **Measurements only from the release profile**, several runs, with the load of the machine noted, and
  only in `BENCHMARKS.md`. Two versions are compared only when both were measured after the same start
  of the machine. Native code is timed after it has run for a while, because the processor lowers
  its clock when it is idle. A measurement that justifies an optimisation uses ordinary pages, not
  only the smallest one. Two versions are also compared only with their prepared libraries in
  the same state of the page cache: every version has a folder of its own, and a preparation
  takes 0.6 to 0.9 ms longer with a library that was dropped from the page cache than with one
  that was read from start to end. For 0.1.3 a comparison by hand with the two folders in
  different states showed no difference where the benchmark, which drops both, showed 0.3 ms.

## Languages

The public documents are maintained in six languages: English, German, Spanish, French, Turkish and
Arabic. English is in the repository root, the others in `docs/de`, `docs/es`, `docs/fr`, `docs/tr`
and `docs/ar`. This applies to `README.md`, `CHANGELOG.md` and `BENCHMARKS.md`.

A change to one of these documents is made in all six languages in the same commit. The test
`documents_and_installer_stay_in_step` enforces the mechanical part: identical code blocks, the same
headings by level and count, the same number of table rows. It cannot judge the wording. If you cannot
write one of the languages, say so in the pull request.

This document, the code and the program's messages are English only.

## Test plan

Tests are selected by `testctl.py` from a recorded state, not by reading the whole project again.

```console
$ uv run --no-project testctl.py quick
$ uv run --no-project testctl.py quick --force
$ uv run --no-project testctl.py nightly
$ uv run --no-project testctl.py full
$ uv run --no-project testctl.py nightly --scheduled
```

The script is plain Python without dependencies. `uv run` is how it is run on the development machine.
`--scheduled` is what a timer or CI passes, see [Not run](#not-run).

### What is there

| Item | State |
| --- | --- |
| Crates | one: `rusterpret` (binary), no dependencies from crates.io. Two packages apart from it: the fuzz targets (`fuzz/`) and the first process of a playground's guest (`guest/`) |
| Features | none |
| Platforms | `x86_64-unknown-linux-gnu` (since 0.0.2). `aarch64-apple-darwin`: since 0.1.7 its standard library is interpreted on Linux in the area `foreign-target`, which runs the code of the library for macOS but not on macOS. On a Mac, candidates and versions are checked by hand with the steps under [Checking a Mac by hand](#checking-a-mac-by-hand): 0.1.7 to 0.1.11, and the code of 0.1.12 before its publication, by the agent "Rusterpret Debugger" on a MacBook with Apple M5 Max. Nothing else is checked |
| Toolchain | `nightly-2026-11-14` with `rustc-dev`, `llvm-tools`, `rust-src`, `rustfmt`, `clippy` |
| Tests | `tests/acceptance.rs`, 170 tests, the ignored benchmark and the ignored measurement `endurance` |
| Fuzzing | four targets. `request`: the request line, the choice of the delivered file and the head of the answer. `json`: the JSON reader and writer, base64 and percent-encoding. `message`: whole MCP messages and whole requests to the HTTP interface against a site in the temporary folder, with every operation that needs no analysis process carried out. `inputs`: the value of a parameter, read from a query and compared with how `str::parse` reads it |
| Reference client | `tests/reference/check.mjs` with the official TypeScript SDK for MCP, 32 checks over each of the two transports. The SDK is not part of the repository, so the area runs only where `RUSTERPRET_REFERENCE` names a folder with it |
| Page of the playground | `tests/playground/page.mjs`, 40 checks in two playgrounds: the start, a save, a diagnostic, the tab key, a reset that is cancelled and one that is confirmed, a save after the session ended when idle, and after each the address the frame shows and the number of entries in the history of the tab; then, in a playground with a lifetime of 3 seconds, a save after the session reached it. After both ends the notice has to be the one text that names no reason. Node is not part of the repository, so the area runs only where it is installed. The Linux machine has no browser: what a browser does with the page is seen only in a visit, so far by the debugger on a Mac |
| `unsafe` | one block, the declarations of `getrlimit` and `setrlimit` as safe functions; no unsafe call |
| Own synchronisation | the cache of prepared pages and the pool of analysis processes: `Mutex`, `Condvar` and `Arc` from the standard library, and for the limit of a preparation a scoped thread with a channel. A wait for a file lock tries again after a pause of 1 to 16 ms until its limit. No atomics, no lock-free code |
| Persistence | since 0.1.6 a page keeps files below the served folder with `std::fs`, in its own format. The server keeps no data of pages itself. The cache folder holds what the program prepared for itself: the standard library, and since 0.1.1 the translated library functions an analysis process starts with, which are read back at every start |

### Critical areas

| Area | Why it is critical | Checked by | Maximum age |
| --- | --- | --- | --- |
| Connection to the compiler front end | internal compiler interfaces, called many times in one process | `acceptance` (edit, diagnostic, recovery) | 7 days |
| Analysis processes, their kept library functions and the cache of prepared pages | several requests, several processes, failures of the compiler, state that outlives a preparation | `acceptance` (analysis stopped at the gate, shared preparation, order of results, abort, kill, panic, an analysis that never ends, more pages than analysis processes, kept library functions across edits and pages, the file of translated functions in the cache folder written, read, damaged and changed by one byte) and the measurement `endurance` | 7 days |
| Translation of MIR and interpreter | wrong results would be silent errors | `acceptance` and `random-deep` (comparison with native Rust, results and panic messages: the test programs, the catalogue of 25,456 edge cases of arithmetic, the catalogue of 22,400 calls, the compiler's own 70 files for arithmetic, and the 172 files of the review) | 7 days |
| Operations the interpreter provides itself (allocation, intrinsics, mathematical functions, the start of unwinding, operating system) | they stand in for code that has no MIR | `acceptance` (programs compared with native Rust: `math.rs` compares every mathematical function for `f64` and `f32` bit for bit, `integers.rs` the operations on every integer type, `unwinding.rs` caught panics and destructors, `clock.rs`, `instant.rs` and a test the clock) and `foreign-target` (the same programs with the standard library of macOS, which reaches the calls of macOS) | 7 days |
| Tracking of source files | a stale page would show old code | `acceptance` (shared module, missing module file, included file) | 7 days |
| HTTP parser (written by hand) | processes input from outside | `acceptance` (edge cases), `random-deep` (random requests with new seeds), `fuzz-request` (coverage-guided) and `fuzz-inputs` (the values of parameters against `str::parse`) | 7 days |
| Limits (steps, depth, memory) | protect the server from user code | `acceptance` | 7 days |
| Files of pages (`Files`) | a page writes to the disk of the user: a path must not leave the served folder, must not reach a hidden file while the interface is on, and a wrong answer of a call would be a silent error | `acceptance` (35 cases of `files.rs` compared with native Rust twice, among them listing, the times of a file, a change of the working folder, 36 calls with a trailing slash, copying, canonical paths, permissions, links, `remove_dir_all`, an entry read after its folder was renamed or replaced, `read_dir` on links and `remove_dir_all` while the page holds listings open, `remove_dir_all` with a folder swapped for a link at the gate before and after it is opened, 24 calls with a folder on their path swapped for a link at the gate between the check and the use of every path, with and without the interface, a page that goes up out of a folder moved out of the served folder, links a page makes and moves while the interface is on, a link a page makes while a read checked before is held, links with `..` in the target, which a page may not make, in eight spellings, also as hard links of links, also while another page renames their name, hard links onto names that exist, a link of a page through a link of the developer that a move turns outward, paths through `..`, absolute paths, links and links to missing files, links and copies that would lead out, a named pipe, hidden files and hidden entries of a listing while the interface is on, a working folder beyond 512 bytes, two requests at the same lock, seen in the log of the server, a wait that reaches `--lock-limit`, a lock the page holds itself, a restart, a failed write) and `foreign-target` (the same with the calls of macOS, the flags and error numbers of macOS translated) | 7 days |
| Delivery of folders | decides which files leave the machine | `acceptance` (18 addresses that must answer 404, an address only in the spelling of its file, a program before a file without an extension, links, encodings, a file and the source of a page with a folder swapped for a link between the check and the read, and a link a page makes while such a read is held) and `fuzz-request` (a fixed list of what may be chosen, redirects that stay on the server, no control character in the head) | 7 days |
| JSON reader (written by hand) | processes input from outside | `acceptance` (escapes, surrogates, numbers, depth, duplicate names, a message that is too large), `fuzz-json` (what is read is written and read again to the same value, no line feed in a written value) and `fuzz-message` | 7 days |
| Interface for programs (`Access`, `Snapshot`, `Control`) | it writes and deletes files, a web page in the user's browser must not reach it, and source written through it must not read the user's files | `acceptance` (closed without `--api`, token, `Host`, `Origin`, method and media type; paths that leave the folder, hidden names, links that lead out, the single served file; 15 operations over the three ways with a folder swapped for a link between the check and the use of every path; files and variables a page asks for at compile time, also with a folder swapped between the check and the read; every result against the output schema its tool announces; the same call over the API, MCP over HTTP and MCP over standard input; the warnings and diagnostics as data, compared with `rustc --error-format=json`, with their version over a change, a reuse and a shared preparation, at most 1,000 of 10,000, places outside named by a placeholder also inside a message, at most 4,096 bytes of JSON per message and 128 KiB of JSON per preparation, each answer below 1 MiB through all three ways also for `"`, `\`, control characters and text beyond ASCII, and the text of 0.1.15 unchanged up to 128 KiB of JSON; no file written by the compiler for a long type; the rule of the entry point in the instructions, the prompt `new-page` and the descriptions of `describe` and `run`), `mcp-client` and `fuzz-message` (no file outside the site and no hidden file is changed, every answer is one line of valid JSON with a result or an error, no control character in the head of an answer) | 7 days |
| Playground (`Playground`, `Session`, `Line`, `Border`, `Desk`, the page in `src/playground/`) | it starts a process for every visitor, takes source from outside, and has to keep the application apart from what the page of a visitor sends to the browser | `acceptance` (a session keeps what its page stored over a changed page and a second visitor starts fresh, compared with the same file run natively; the diagnostic and the correction; a reset; the end when idle, with the folder and the process gone; the limit of sessions; the application and the previews apart: 404 at the other port, the sandbox policy on seven kinds of answers, a token that is no key and a key that is no token, a foreign host, a foreign origin and a cross-site request refused; one address; the same five steps through the HTTP API, MCP over HTTP and MCP over standard input; a session behind the second border with a stand-in for the virtual machine: the plan it is started from, the connection over its socket, the end with the machine and the folder gone, and a machine that never answers, ended at the limit of a call; the longest lifetime; eleven attacks from the page of a visitor on a session without a border: a file outside and the source of a neighbour at compile time and at run time, a module outside, a link that leads out, the environment at compile time and at run time, an outgoing connection, a loop and memory without an end, and after them the neighbour and the file outside unchanged) and `playground-page` | 7 days |

### Areas

All areas depend on the same state: a hash over `src/`, `tests/`, `examples/`, `docs/`, `fuzz/`, `guest/`, `build.rs`,
`install.sh`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, the three public documents,
`rustc -vV` and `cargo -V`. With a single crate nothing finer is distinguished, on purpose.

| Area | Command | Profiles | Kind |
| --- | --- | --- | --- |
| `format` | `cargo fmt --check` | quick, nightly, full | deterministic |
| `lint` | `cargo clippy --all-targets -- -D warnings` | quick, nightly, full | deterministic |
| `fuzz-format` | `cargo fmt --check` in `fuzz/` | quick, nightly, full | deterministic |
| `fuzz-lint` | `cargo clippy -- -D warnings` in `fuzz/` with `--cfg fuzzing`, which is the only run that sees the type `Fuzz` | quick, nightly, full | deterministic |
| `acceptance` | `cargo test` | quick, nightly, full | deterministic (fixed seed) |
| `guest-format` | `cargo fmt --check` in `guest/` | quick, nightly, full | deterministic |
| `guest-lint` | `cargo clippy --release -- -D warnings` in `guest/`, which needs its two crates from crates.io once | quick, nightly, full | deterministic |
| `mcp-client` | `node check.mjs <program> <cache folder>` with `tests/reference/check.mjs`, in the folder `RUSTERPRET_REFERENCE` names. Skipped with that reason when the variable is not set or the folder does not hold `@modelcontextprotocol/sdk` | quick, nightly, full | deterministic |
| `playground-page` | `node tests/playground/page.mjs <program> <cache folder>`. Skipped with that reason when Node is not installed | quick, nightly, full | deterministic |
| `foreign-target` | `cargo test --test acceptance` with `RUSTERPRET_TARGET=aarch64-apple-darwin`: the server prepares the standard library of macOS on Apple Silicon and analyses every page for that target, so the code paths of macOS run in the interpreter on Linux. Two tests are left out with their reasons: one compares vector code of x86_64, and one compares the arguments of a local library with `cargo check -v` for the target, for which the toolchain of the host has no standard library. A test that names a section of the loader or a native library runs its counterpart for macOS there | nightly, full | deterministic |
| `random-deep` | `cargo test --test acceptance -- like_native_rust random_requests` with `RUSTERPRET_SEED=<new>` and `RUSTERPRET_ROUNDS=20000` | nightly, full | varying, cumulative |
| `fuzz-request` | the fuzz target `request` for 180 seconds, with the corpus of the earlier runs and the seeds in `fuzz/seeds/request` | nightly, full | varying, cumulative |
| `fuzz-json` | the fuzz target `json` for 180 seconds, with the corpus of the earlier runs and the seeds in `fuzz/seeds/json` | nightly, full | varying, cumulative |
| `fuzz-message` | the fuzz target `message` for 180 seconds, with the corpus of the earlier runs and the seeds in `fuzz/seeds/message` | nightly, full | varying, cumulative |
| `fuzz-inputs` | the fuzz target `inputs` for 180 seconds, with the corpus of the earlier runs and the seeds in `fuzz/seeds/inputs` | nightly, full | varying, cumulative |
| `cold-start` | `cargo test --test acceptance cold_start -- --ignored --test-threads 1 --nocapture`: with an empty cache folder of its own the standard library is prepared 29 times, with every setting of a configuration of cargo above the cache that is overruled, refused or that cargo fails at; about 9 minutes on the Linux machine | nightly, full | deterministic |
| `measure-tests` | `cargo test --release --test acceptance -- --ignored --exact benchmark endurance --test-threads 1`: the two tests `measure.py` starts, once each, one after the other; only their end is read, and no number they print is used, because nothing waits for a quiet machine here. They are in no other area, and on 2026-12-31 a guard in the helpers of the tests had broken both without a run showing it; `endurance` loads every processor for some minutes; about 12 minutes on the Linux machine | full | deterministic |
| `package` | `cargo package --allow-dirty --target-dir target/verify` | nightly, full | deterministic |

### Profiles

| Profile | When | What | Budget |
| --- | --- | --- | --- |
| `quick` | after every finished change | `format`, `lint`, `fuzz-format`, `fuzz-lint`, `guest-format`, `guest-lint`, `acceptance`, `playground-page` where Node is installed, and `mcp-client` where the reference client is installed. Unchanged, valid results are reused | from the measurement, 5 to 15 minutes |
| `quick --force` | before merging and before a release | the same areas, nothing reused | from the measurement, 5 to 15 minutes |
| `quick --only <parts of names>` | while a change is being made | the areas of `quick`, but of `acceptance` only the tests whose name holds one of the parts, separated by commas. The report calls it `partial` with the number of tests run and left out, the area stays due, and it is never a proof for a candidate or a release | as `quick` |
| `nightly` | at night | on an isolated copy: only what is due (changed, failed, older than the maximum age), and always `random-deep` with a new seed and the four fuzz areas | 90 minutes |
| `full` | weekly and before every release | on an isolated copy: everything, nothing reused | 115 minutes (since 0.1.48, which added the two tests of the measurement, 13 to 15 minutes, 772.6 s by hand, 916.0 s in `full` on `4aea8e22` and 797.7 s on `55a6d448`: on `cedfc5b5` the run had used 5,285 s under a load of 27 when that area began, and it was cut off at 5,400 s with the package not begun; 90 since 0.1.38, which added the random comparison of overflow checks per instance, about 18 minutes; 60 before) |

`nightly` and `full` do not run in the working tree. `testctl.py` takes a snapshot of the working
tree, tracked and untracked files, through an index of its own, so neither the files nor the real
index are touched. It checks the snapshot out as a git worktree in `.teststatus/deep` and runs there.
An edit made during a long run does not reach it. If the working tree is clean, the result belongs to
the commit. If it is not, the report says so and the result belongs to no commit. `quick` runs in the
working tree, where the change is.

**The suite has 900 s of its own in `quick`** (coordinator, 2027-01-02; before that, since
2026-12-23, the budget of `quick` was twice the time `acceptance` took in its last passed run that
began at a load of 4 or less, at least 300 s and at most 900 s). The budget is a bound against runs
that hang and for what a run may use; it says nothing about the program, and every limit inside a
test stays as it is. The old rule failed twice on `776de4f0`, and both runs stay in the account as
incomplete, with no test red in either:

- 2027-01-01, 23:34:33 to 23:44:10, started under the start condition in a working tree whose
  status had no calm time of the suite, so the budget was the fixed 300 s without a word:
  `acceptance` cut off after 269 s, `playground-page` and `mcp-client` not run.
- 2027-01-02, 01:55:48 to 02:11:38, started under the start condition in the tree whose status
  carried 298.0 s, so the budget was 596 s: the steps before the suite took about 110 s of it
  (about 30 s in the green run before; one of them was built anew after the change of the tree),
  and `acceptance` was cut off after 486.4 s with 565 of 611 tests done, all passed; the load went
  from 16.47 to 27 to 40 in the run and the pressure of the disk to 31.78 percent over 60 s.

The 298.0 s were measured on an older and smaller suite; the green run on `4db50f87` took 487.44 s
for 597 tests at a load of 21 to 45. So in `quick` the area `acceptance` now runs with 900 s
whatever the status of the tree says, its time is not taken from the 300 s of the other areas, and
`playground-page` and `mcp-client` no longer fall to a budget the suite used up. The other profiles
are unchanged. The first lines of a report, with the budget and the load at the start, are written
before the run, not at its end. `the_suite_has_900_s_of_its_own_in_quick_whatever_the_tree_measured`
holds it; with the bound of the suite taken from twice the calm time again it is red. The calm time of the
suite (`calm_duration_seconds` in the status) steers no budget any more: it is still written by a
passed run that began at a load of 4 or less without a disk under pressure, and it only feeds the
sentence of the report that the suite is too long for `quick`, beyond 900 s on the quiet machine;
no test holds the rule of when it is written any longer. **`quick` does not
keep its aim of 1 to 5 minutes:** the last runs took about 16 minutes. That stays open under C36,
and so does the cause that brings the suite to the bound under a steady foreign load: in its own
run it presses the disk to 30 to 42 percent.

**Scheduled runs start at a load below 30** (coordinator, 2027-01-02). The routines that start
`nightly` and `full` waited for a load below 12 over 5 minutes, which a machine with a steady
foreign load of 25 to 30 never reached: the last `nightly` that ran through was on 2026-12-30 on
`a566e9a2`, and in the three nights after it none started. They now start below 30, the bound of
the start condition, look again every 10 minutes until 04:30, write the load at the start and at
the end into their report, and call a red test of time at a load above 30 "red under load".

**`full` waits for a quiet disk** (coordinator, 2026-12-24). The load of the processors does not
show a disk under pressure: on 2026-12-24 a run of `full` began at a load of 1.12 while the daily
check of the system (`aide`) held the disk, with 77 to 94 percent of the last 10 s in
`/proc/pressure/io` (`some avg10`), and three tests of time were red; the same tests passed the day
before at 0.08 and at 22 percent falling. So `full` does not start above 25 percent and says why,
every report names the pressure at its start next to the load, and a run under that pressure is no
measure for the budget of `quick`. The same holds for a measurement by hand: `measure.py` waits for
the load, and the pressure is read before it starts.

**New tests of a version run once under the foreign target before `full`.** Twice a test that sets
a table of targets passed on the host and was red only in the area `foreign-target` of `full`, where
Rusterpret rightly refuses such a table for another machine (before 0.1.36 and in 0.1.37). Before
`full`, the tests a version adds run once with `RUSTERPRET_TARGET=aarch64-apple-darwin`. `quick` does
this in the area `foreign-new` (coordinator, 2026-12-24): it takes the tests whose name is new or
whose text differs from the last tag (`git describe --tags`), found by name and body in
`tests/acceptance.rs`, never by a time of a file, and runs them under that target. It is an early
warning and is reported as a part: it is never a proof for `foreign-target`, which `full` runs.
It has 300 s of its own beside the budget of `quick` (coordinator, 2026-12-29): after a change of
a helper of the tests it takes about 365 tests and 193 s, and it was cut off at what the budget had
left three times in a row; an area that is cut off proves nothing.
Since 0.1.49 that limit follows the measured time (coordinator, 2027-01-01): the time per test of
the last passed run of the area, times the tests chosen, times 2, at least 300 and at most 600 s,
and 0.7 s per test until a run has passed. The recorded state keeps the time and the count of the
last passed run under `early`, and the report names the limit beside the time.

**The cache folder of the tests is pruned before a run** (coordinator, 2026-12-25). The tests of a
tree share `target/tmp/cache`, and it kept the libraries and the folders of projects of every version
that ever ran there: twelve versions and 6,359 folders of projects in the tree of `nightly`, where a
search through it took 92 s on a disk that had not read it lately and held a test past its limit
(C25). Under its lock, before the first area and outside the budget, `testctl.py` builds the program
and calls its own `rusterpret cache prune --all` on that folder alone; the line `cache-prune` of the
report names what it removed. A prune that fails or cannot be built is a warning in that line and
never a red run. A run with `--only` leaves the cache as it is.

**What ended tests left is moved aside at the start of a run, and an own step removes it**
(coordinator, 2026-12-30 and 2027-01-01). A test makes `target/tmp/rusterpret-<pid>-<name>`, and
only a folder that a running server of the tests owns is removed when that server ends; 36 places
make a folder of their own (native programs to compare with, twins, schemas), which nobody removed:
33,283 folders from four days lay in one tree, about 250 from every run, and removing them took
about a second each on the disk under pressure. From 0.1.48 to the first day of 2027 `testctl.py`
removed them after a green run, for at most 300 s; one such end left 834 folders after 301.8 s
of removing. Since then nothing is removed in a run. At its start, under the
lock and outside the budget, a run without `--only` renames into `target/tmp/aside/<start>` every
folder of that name whose process no longer lives and, in every cache folder of the tests, the
folder `crates`; the prepared library stays. A link in the place of a folder is moved as a link.
The crates stay when a folder of a living process is there or when a process runs a program from
`target/` of this tree (read in `/proc`; where there is no `/proc`, only the first holds), so a
run of `cargo test` by hand is not to be started beside the start of the test control on such a
platform. The line `aside` of the report counts what was moved, names the batch and says how many
batches lie aside, with a size estimated at the 1.8 GB one whole run left on 2027-01-01. The
state keeps whether the last run of a tree was green, and it says no from the start of a run on,
so a run that was cut off does not count as green; the batch with the folders of a run that was
not green is the one the removal keeps, until a later one takes its place. `uv run --no-project
testctl.py clear` removes the other batches, in the working tree and in the isolated copy, under
the lock and with no limit of time: it presses the disk and does not run beside a measurement or a
run that counts as proof. Inside a batch a link is removed and never followed, and a folder
without rights is made writable first, again without following a link: the folder a link points to
keeps its rights. Above three batches a run says that the step is due, a run with `--scheduled`
calls it after its end, and no run starts with less than 20 GB free on the disk
(`the_test_control_moves_what_ended_tests_left_aside_at_the_start_and_keeps_the_batch_of_a_red_run`,
`the_step_clear_of_the_test_control_removes_what_lies_aside_and_follows_no_link`, five wrong
variants red in `research/2027-01-01-0.1.49/c36/aside-mutations.txt`; the nine of the removal
after a green run are in `research/2026-12-30-0.1.48/leftovers/mutations.txt`).

A run with `--scheduled` presses the disk after its end, through `clear`. A run that counts as
proof waits for the start condition, also right after such a run: a load below 30 over 5 minutes
and a pressure of the disk below 5 percent over 60 s, read and written in the command that starts
the run, on a clean tree. The start condition sees only the load of others before the start. The
suite makes a load of its own while it runs, and nothing in the condition bounds that.

**A random comparison guards the overflow checks per instance** (coordinator, 2026-12-24). The area
`random-instances` of `nightly` and `full` runs the ignored test
`deep_random_overflow_checks_per_instance_answer_as_cargo_run_or_are_refused` with a new seed and 500
cases: random projects of a page, local libraries and a registry crate, random profiles and flags,
two or three states in one running server. Every state answers as `cargo run` or is refused with a
known reason; a third state fails the run, keeps its project under `target/tmp/deep38-thirds/` and
becomes a fixed case (`research/2026-12-24-overflow-per-instance/random/`).

A run that does not start because the disk is under pressure ends with exit code 2 and the line
`nothing started: the disk is under pressure …`; a schedule reports it as a case of its own and not
as a failure.

**An area runs in a process group of its own, and `testctl.py` ends that group and no other**
(coordinator, 2026-12-23). When an area reaches its limit or `testctl.py` is ended by a signal, the
group gets `SIGTERM` and after 5 s `SIGKILL`, and the area is reported with what is left if the
group is not empty then. The group is the one `testctl.py` made for the area, known by its number
and never by a name: other agents run programs of the same name on this machine. Before
0.1.37 an area that was stopped at the budget left its test program running, which went on
through the whole suite as an orphan and loaded the machine for the next run
(`the_test_control_ends_the_processes_of_an_area_it_stops_and_no_others`; with a `Group` that
sends no signal the test does not end).

The benchmark and the measurement of memory belong to no profile. They run separately on a quiet
machine and their results go to `BENCHMARKS.md`:

```console
$ cargo test --release --test acceptance benchmark -- --ignored --nocapture
$ cargo test --release --test acceptance endurance -- --ignored --nocapture
```

With `RUSTERPRET_BINARY=<program>` the tests start that program instead of the one cargo built. This
is how two versions are compared: the same benchmark runs in turn against an installed older version
and against the new one.

Before two builds are compared, their prepared standard libraries must be in the same state of the
page cache. A library whose files were written or read as a whole is mapped faster than one whose
pages the analysis processes were the first to touch, and that alone is worth 0.5 to 3.7 ms in
every preparation (see `BENCHMARKS.md`, 0.1.0). The comparison of 0.1.0 dropped both libraries from
the page cache before every run, with `posix_fadvise` and `POSIX_FADV_DONTNEED` on every file of
`target/tmp/cache`, which needs no special rights. The script also added up the processor time of
all other processes during a run, so that a run on a machine in use is recognised.

`measure.py` does all of this. It is plain Python without dependencies, like `testctl.py`:

```console
$ cargo install rusterpret@0.1.0 --root <folder of the older version>
$ uv run --no-project measure.py <results> <folder of the older version>/bin/rusterpret <port> benchmarks written older_written reread starts pause endurance pages long interface playground
$ uv run --no-project measure.py <results> <folder of the older version>/bin/rusterpret <port> report
```

The results folder is outside the checkout, and since 0.1.17 `measure.py` stops when it is not.
Before every run a phase waits for a load average below
0.9, or below the value of `--load`: up to 5 minutes, and up to 1 minute after a wait that did not
reach it, and then measures anyway. It prints a line before the wait, with the threshold, the load
and the longest wait, and one after it, with how long it waited and whether the threshold was
reached. Every wait is a line of `waits.tsv`, and `report` shows them in a table. On a machine
shared with other measurements, `RUSTERPRET_MEASURE_MARKS` names a folder of marks: `measure.py`
lays `rusterpret-<process>.json` there with `pid`, `start`, `ende` (the start and `--hours`, 4 by
default) and `was`, deletes it when it ends, and waits in the same way while another mark names a
process that still runs; the log names those marks. Every phase writes
what it did to `log.txt` there and keeps its raw output next to it. A run during which other
processes used more than 0.25 processors is repeated up to twice, and the least disturbed run is
kept. Before its first phase and before every server it starts, `measure.py` checks that the port is
free, waiting up to 2 seconds for a server it stopped to release it, and a server that ends before
it prints its address is reported with its exit code and the last lines of its standard output and
standard error.

**A round of changes measured under a steady foreign load** (coordinator, 2026-12-31, from the
second measurement of 0.1.47): where the machine does not get quiet, two programs are compared only
with all four of these from the first run on. The load is steady and is written down with the
pressure of the disk. A control runs beside the comparison: the same bytes twice, as the older
program as installed and a copy of its file, and a row counts only where the two lie closer
together than the difference it claims. Every program is copied to a path of the same length, and
all arms ask one folder of the page. The order of the arms is drawn for every round. The first
attempt of 0.1.47 without the last two put the same bytes 3 to 8 percent apart
(`BENCHMARKS.md`, 0.1.47). One control is one draw: on 2026-12-31 two arms of the same bytes with paths of the
same length in a drawn order lay 4 percent apart through 30 rounds, and not in the next run (M19).
A difference below what the control shows is not reported, and a difference that a release
document names is measured in two runs with folders made anew.

**The window for a measurement on the Linux machine is the evening, 19:00 to 01:00** (coordinator,
2026-12-23). It holds only when the daily check of the system has ended: while `aide` still runs
at 19:00, the measurement waits and is not called quiet. The system's daily check of its files (`aide`, the timer `dailyaidecheck`) begins
between 03:34 and 04:50 and loads the disk until it ends; by the times of its log it ended at 04:20
on 2026-12-19, 05:27 on the 20th, 08:19 on the 21st, 10:13 on the 22nd, and on the 23rd it still
ran at 13:40. Its load does not show in the processors other processes use, only in the load
average and in `/proc/pressure/io`, so a measurement beside it is marked as one and its p95 are not
compared (0.1.35, 0.1.36). The routine of the team runs at 01:30 and the deep run of AIRust at
06:00; the mark in `RUSTERPRET_MEASURE_MARKS` keeps the runs of AIRust from starting. Before a
measurement: `systemctl list-timers dailyaidecheck.timer`, no process `aide`, and
`/proc/pressure/io` near zero. A full measurement that could not run before a tag is made up in
the first such window and written as an addendum.

| Phase | What it does | Time on the Linux machine |
| --- | --- | --- |
| `benchmarks` | the benchmark three times against the older program and three times against the new one, in turn, with the libraries dropped from the page cache before every run | 15 minutes |
| `written` | the benchmark three times against the new program, its library written again before every run | 7 minutes |
| `older_written` | the same for the older program | 8 minutes |
| `reread` | the benchmark three times against the new program, its library dropped and then read from start to end before every run | 7 minutes |
| `starts` | the first start with an empty cache folder, three times per program in turn, and a release build from a clean target directory | 4 minutes |
| `pause` | the first request after a pause of 0, 0.2, 0.5 and 1 seconds, 15 starts per line and program | 1 minute |
| `endurance` | the measurement `endurance` three times. It keeps every processor busy for a part of each run | 30 minutes |
| `pages` | a folder of 24 pages, asked once and edited twice, with the anonymous memory of the analysis process and of the server after every page, for both programs | 1 minute |
| `long` | 100,000 preparations with four clients on four pages for the new program and 20,000 for the older one, with the memory of the process tree after every 4,000 | 22 minutes |
| `interface` | three runs, each with one page of 8 lines and one of 196 lines, asked for 2,000 times and changed 200 times through four ways: as a browser does, through the HTTP API, through MCP over HTTP and through MCP over standard input. Since 0.1.16 it times the save (the file written by the client without a sync, or the call `write`, which syncs nothing either) and the request after it apart, keeps the log of both servers with the lines `prepared ... in N ms`, and notes the pressure on the disk from `/proc/pressure/io` during every run | 6 minutes |
| `playground` | three runs. Each starts a playground for 15 sessions without a border, with its previews at the next port, starts the 15 sessions one after another and asks each for its first preview, reads the resident memory of the two processes of every session and of the playground, asks one session 2,000 times and saves its page 200 times, each save a new label of the button, and resets every session. Then it serves the same page with `serve` and asks and saves it as often, as the measure the playground is compared with. Every answer is checked for the label it has to show and for whether this request prepared it. This phase needs the port after the given one as well | 4 minutes |
| `install` | a fresh installation, three times. Every step is timed on its own: the official installer of rustup into an empty home (with `--rustup present` the rustup of the machine is used and not timed), the toolchain that `rust-toolchain.toml` names into an empty `RUSTUP_HOME`, `cargo install` of the checkout into an empty `CARGO_HOME` and an empty target folder (with `--published <version>` that version from crates.io, and the examples and the toolchain file from its tag), the first start with an empty cache folder, of which the preparation of the standard library is the time from the line that announces it to the line that announces the server, and the first request after it. Then, for `examples/calculator.rs` and for the page and module of `examples/vorgaenge`: 15 starts with the prepared library, each followed by one request, 2,000 unchanged requests, and 200 changes, each a new value, timed from before the save and from after it. The environment of every step and of the server is cleaned of `RUSTUP_`, `CARGO_`, `RUSTERPRET_` and `RUST` variables. Every answer is checked for its status, its version, how it was prepared and its body, and kept as a line of `install-<run>-raw.tsv`. A wrong answer ends the phase with an error. This phase alone builds nothing and needs no older program | 5 minutes |
| `report` | reads the results folder and prints, for every row, the lowest and the highest value of the runs. The tables of `BENCHMARKS.md` are these lines |

`--runs`, `--pages`, `--blocks`, `--older-blocks`, `--starts`, `--calls` and `--changes` set smaller numbers for a trial. The numbers of
0.1.0 were measured before `measure.py` existed, with the scripts it was put together from: the
phases are the same, the code that starts and reads them is new. Since 0.1.1 the numbers are
measured with `measure.py` itself.

### Changes that need more than `quick`

| Change | Run at once |
| --- | --- |
| HTTP parser, delivery of folders or the head of an answer (`Request`, `Site`, `Response`), the values of parameters (`Shape`) | `quick`, then `nightly` for `random-deep`, `fuzz-request` and `fuzz-inputs` |
| JSON reader, the operations, access to the interface or MCP (`Json`, `Control`, `Access`, `Mcp`) | `quick` with `RUSTERPRET_REFERENCE` set, then `nightly` for `fuzz-json` and `fuzz-message` |
| The playground or its page (`Playground`, `Session`, `Line`, `Border`, `src/playground/`) | `quick` where Node is installed, so that `playground-page` runs, then a visit in a real browser, which the Linux machine does not have: the debugger makes it on a Mac |
| Translation or interpreter (`Lowering`, `Machine`) | `quick`, then `nightly` for `random-deep`, which runs every case of the catalogues of arithmetic and of calls, every file of the compiler's suite and every file of `tests/review/` |
| Analysis processes, their limit or the cache (`Worker`, `Workers`, `Workshop`) | `quick`, then the measurement `endurance` |
| The start of the server, the cache folder, or what a test shares with other tests (`Cli`, `Library`, the helpers of `tests/acceptance.rs`) | `quick`, then the tests once with an empty cache folder, as a first start meets it: `target/tmp/cache` removed, then `cargo test`. `full` does this only in a copy that is new |
| The preparation of the standard library (`Library::cargo`, `Library::configured`, `Library::build`, `Larder`) | `quick`, then `cold-start` before the push: `quick` runs with a warm cache and does not prepare the library. On 2026-12-16 a commit that refused every preparation passed `quick` and was pushed |
| `rust-toolchain.toml` or `Cargo.lock` | all earlier results are invalid (the hash changes): `full` |
| New `unsafe`, atomics or `UnsafeCell` | would be new in the project, apart from the one allowed block of `getrlimit` and `setrlimit`. `testctl.py` finds them in `src/`, also a change of that block, and reports every run as incomplete until core cases run under Miri or a Loom model exists |

### Recorded state

`.teststatus/status.json`, written atomically, not in git. For each area: last attempt, last success,
checked state (hash), commit (only if the working tree is clean), command, configuration, tool
versions, duration, result, log file, next due date, whether it ran on the isolated copy, and for
`random-deep` the seeds and the cumulative rounds, for the fuzz areas the cumulative inputs and
seconds. Besides the areas: for Miri and Loom the moment of the last check and since when a check
is due, and for `nightly` and `full` the last run a schedule started. Logs are in
`.teststatus/logs/`, the corpus and the finds of the fuzzer in `.teststatus/fuzz/`. A lock file
prevents two runs at once.

If the state is missing or damaged, all areas of the profile run.

### Report

Every run lists separately: `executed`, `reused` (explicitly taken over), `skipped` (with the reason),
`schedule` (the state of the schedule of `nightly` and `full`) and `incomplete` (failed, aborted, out
of budget, or a check that is due and does not exist). An incomplete area stays due and the run ends
with an error code.

`random-deep` and the four fuzz areas report "nothing found in budget". That means nothing was found
within the budget. It does not mean the code is correct.

### Not run

| Tool | State | Reason |
| --- | --- | --- |
| Miri | not applicable, checked in every run | `testctl.py` searches `src/` for `unsafe`. The only one is the allowed block that declares `getrlimit` and `setrlimit`, two calls of the system Miri does not run, so Miri has nothing to check. The whole program needs `librustc_driver`, sockets and child processes, which Miri does not run, so any other `unsafe` needs core cases that run on their own. The Miri component is not installed on the Linux machine |
| cargo-fuzz | not needed | the fuzz target is built with cargo and the coverage flags of the compiler, see [Fuzzing](#fuzzing) |
| Loom | not applicable, checked in every run | `testctl.py` searches `src/` for atomics and `UnsafeCell`. The coordination uses only `Mutex`, `Condvar` and a channel. It is tested with real requests and an analysis stopped at the gate, not with a model |
| Other platforms | checked by hand only | one Linux machine runs the tests. macOS is checked by hand on a Mac of the owner, see [Checking a Mac by hand](#checking-a-mac-by-hand). Three tests run on Linux only and are ignored on a Mac with their reason: the one of assembly, naked functions and fixed symbol names, whose cases write the sections of ELF, and the two of a session behind a machine, which names its socket through `/proc/self/fd`. Since 0.1.23 fifteen more are ignored outside Linux, each with its reason in the attribute: they try the border of the served folder or of a session on purpose with a path, a link or a pipe outside it (`a_link_to_a_library_outside_is_refused_before_cargo_reads_its_manifest`, `paths_in_a_configuration_of_cargo_is_refused_before_cargo_reads_the_place_it_names`, `a_page_reads_nothing_outside_the_served_folder_while_the_interface_is_on`, `a_library_named_for_another_target_passes_the_checks_of_one_that_is_built`, `a_page_of_a_visitor_reaches_nothing_outside_its_session`, `a_path_dependency_outside_the_served_folder_is_refused_before_cargo_checks_anything`, `while_the_interface_is_on_a_refusal_names_no_package_of_a_path_outside_the_served_folder`, `while_the_interface_is_on_a_message_of_cargo_quoting_a_file_outside_reaches_neither_the_answer_nor_the_log`, `a_library_target_of_the_page_s_package_outside_its_folder_is_refused_and_nothing_is_written`, `a_path_of_a_target_in_the_manifest_writes_nothing_outside_the_copy`), route the run of the compiler or of cargo on purpose (`cargo_check_with_the_linker_rusterpret_gives_cargo_runs_no_build_script`, `a_codegen_backend_or_rustflags_that_a_configuration_of_cargo_unlocks_are_refused`, `a_dependency_from_git_named_by_an_escaped_key_reaches_no_network`), or swap a manifest while cargo waits (`a_manifest_written_by_the_interface_while_cargo_waits_to_check_is_not_what_cargo_checks`, `a_manifest_written_by_a_running_page_while_cargo_waits_to_check_is_not_what_cargo_checks`). Since 0.1.25 two more are ignored outside Linux for the first of these reasons (`behind_the_interface_the_compiler_reads_no_file_itself_that_the_loader_did_not_give_it`, `behind_the_interface_a_local_library_shows_no_line_of_a_file_the_loader_did_not_give_it`), and since 0.1.26 a third (`behind_the_interface_a_crate_is_compiled_from_the_files_of_its_folder_alone`). The machine of the check on a Mac does not allow these, so they have never run there; nothing in them is known to depend on Linux, and `cargo test -- --ignored` runs them on a machine that allows it. Three more of the list of the checking agent are tests of the cold start, which every run ignores unless it asks for them (`cold_start_ends_a_cargo_that_hangs_at_its_limit_and_the_next_request_prepares_again`, `cold_start_takes_no_package_of_the_standard_library_from_a_folder_a_configuration_names`, `cold_start_with_the_cache_below_the_served_folder_runs_no_program_of_a_configuration_a_page_left_there`). Windows is open |

A schedule is active for `nightly` since 2026-12-24: the routine "Rusterpret: nightly-Tests" of the
coordinating agent starts `testctl.py nightly --scheduled` on `main` from Monday to Saturday at
01:30. Its first run, on 2026-12-23, was red, by a guard test of the repository; its second, on
2026-12-24 from 01:30 to 02:31 on `26836989`, ended green with nothing taken over and nothing
incomplete, and reported `schedule nightly active`. For `full` the routine "Rusterpret: full
wöchentlich" ran for the first time on Sunday, 2026-12-27, from 01:30 to 02:41 on `6fea62d4`, green,
with nothing taken over and nothing incomplete. There is no CI, and macOS has no automatic run.
Every run reports the state of the schedule: `not set up`, `active` or `stale`. Only a run that was
started with `--scheduled` counts for it, and a schedule is active after the first such run, not
when it is written down. Since 0.1.44 an automatic run of `full` counts for the schedule of
`nightly` as well, and the report says so: `full` has every area of `nightly`, and on a Sunday it
runs in its place, so the night after it `nightly` was reported `stale` without cause. A night in
which no automatic run started stays `stale`, whatever the reason was; the test
`a_weekly_run_of_full_keeps_the_schedule_of_nightly_and_a_missed_night_stays_stale` holds both and
that no area of `nightly` is missing from `full`. The tests change no project files.

### Checking a Mac by hand

macOS is checked by hand with these steps: by the owner on a Mac of the owner with Apple Silicon,
and since 2026-12-01 by the agent "Rusterpret Debugger", which works on a MacBook of the owner with
Apple M5 Max in a clone of its own. Nothing is developed on a Mac. Until a check reports a result,
the documents say that macOS is not checked, and a step counts only with its output. The steps assume the Command Line Tools of Xcode (`xcode-select -p`
prints a folder), `git`, `python3` and a free port 8787. Nothing below writes to `~/.cargo` or
`~/.rustup`, except the third step, which installs the pinned toolchain there as
`rustup toolchain install` always does. Any other command of rustup run inside the checkout, even
`rustup toolchain list`, installs it there as well, as the check of 0.1.8 showed.

1. **A fresh installation, measured.** `measure.py` sets up rustup, the toolchain and the
   published version in an empty home inside the results folder, starts it, and checks and times
   every answer (the phase `install` above). The second argument is not used by this phase.

   ```console
   $ git clone https://github.com/LEVOGNE/rusterpret ~/rusterpret-check
   $ cd ~/rusterpret-check
   $ git checkout v0.1.12
   $ python3 measure.py ~/rusterpret-results - 8787 install --published 0.1.12
   ```

   Expected: three runs without an error, and `~/rusterpret-results/install.txt` with three rows in
   the first and the last table and six in the table of the requests, one for each of the two
   example pages in every run. Each run downloads rustup and the toolchain again and removes them afterwards.
   On the Linux machine a run took about one and a half minutes, on the MacBook with Apple M5 Max
   2 minutes and 6 to 22 seconds. Before every run the script prints a line with the threshold of the load
   average (0.9, or the value of `--load`), the load and the longest wait, 5 minutes before the
   first run and 1 minute after a wait that did not reach the threshold, and then a line with how
   long it waited and whether the threshold was reached. Then it measures anyway. A Mac in use is
   often above 0.9. The waits are in `waits.tsv`, and the report shows them.

2. **The installer as a user runs it**, in an empty home, and the first page of the README:

   ```console
   $ mkdir -p /tmp/rusterpret-home
   $ curl -fsSL https://raw.githubusercontent.com/LEVOGNE/rusterpret/v0.1.12/install.sh -o /tmp/install.sh
   $ env -i HOME=/tmp/rusterpret-home PATH=/usr/bin:/bin:/usr/sbin:/sbin SHELL=/bin/zsh sh /tmp/install.sh
   $ cd /tmp/rusterpret-home
   $ echo 'pub fn run() -> i32 { 6 * 7 }' > hello.rs
   $ env HOME=/tmp/rusterpret-home .cargo/bin/rusterpret serve hello.rs
   ```

   Expected: the installer ends with `Rusterpret 0.1.12 is installed.`, the server prints the
   preparation of the standard library once, then `rusterpret 0.1.12 serving hello.rs` and
   `http://127.0.0.1:8787/`. The browser shows `42`. After `6 * 7` is changed to `6 * 8` and the file
   is saved, a reload shows `48`, without a restart.

3. **The tests**, from the checkout of the first step:

   ```console
   $ cd ~/rusterpret-check
   $ rustup toolchain install
   $ cargo test 2>&1 | tee ~/rusterpret-results/tests.txt
   ```

   Expected: every test passes. Every failure is a finding. The suite expects a machine that is not
   taken by other work: many tests start a server with the limit of 30 s the product has by default
   and do not test that limit, and when a preparation takes longer they are red with the 503 of
   the limit. At the tag of 0.1.48 `cargo test` in a fresh clone failed twice on the Linux machine,
   with 1 and 2 of 587 tests, when the load over five minutes stood at 45 and 53 at the end of the
   run, and passed in 582.4 s when it was started at a load of 16.72 and a pressure of the disk of
   4.86 percent (`research/2026-12-30-0.1.48/publication/`, C29). Up to 0.1.7 two tests failed on a
   Mac: one read `/proc/locks`, which macOS does not have, and one found that `/UP` was answered by
   the page `UP.RS`, because the file system of the Mac does not tell upper from lower case. With
   0.1.8 all 80 passed, with the code of 0.1.9 all 84, with 0.1.10 all 88, and with 0.1.11 86 of
   90, with the four tests that swap a folder while a call runs left out by the agent that checks
   the Mac. Seven tests change a folder while a call or a read runs: those whose names contain
   `swapped` or `climbs`, and
   `a_link_a_page_makes_while_the_interface_is_on_leads_no_checked_read_out_of_the_served_folder`.
   They work only in their own folders below `target/tmp` and print their events, the state of the
   folders and the answer in every run, with `cargo test -- --nocapture`.

   Since 0.1.23 a test that does not run a part of itself on a platform writes a line with its
   name, its kind and the reason into the file `RUSTERPRET_TEST_SKIPS` names, or into
   `target/tmp/skipped-<process>.txt`, a file of its own for every run: run
   `cargo test --locked -- --show-output`, and report the file with the output. A test that
   passes prints nothing otherwise, so without the file such a part is passed over in silence.
   `testctl.py` gives every area a file of its own and reports its lines as skipped, by kind and
   in all.

   The tests that compare with native Rust hold in the debug profile only, which is the command
   above: with `--release` the native side of a test is built without overflow checks, and the page,
   which always checks, differs from it. On a Mac on `c394852e` (2026-12-31, by a mistaken order of
   the coordinator) `cargo test --locked --release` ended with 524 passed and 10 failed, all ten
   green in the debug profile: `arithmetic_catalogue_answers_like_native_rust`,
   `constructs_beyond_the_promised_scope_answer_like_native_rust`,
   `details_of_the_language_answer_like_native_rust`,
   `edit_is_live_and_the_prepared_version_is_reused`, `ordinary_rust_answers_like_native_rust`,
   `panics_are_caught_and_destructors_run_like_native_rust`,
   `parameter_program_answers_like_native_rust`,
   `plain_pairs_of_number_and_flag_answer_like_native_rust` and
   `supported_scope_answers_like_native_rust` at an overflow the native side did not check, and
   `mathematical_functions_answer_like_native_rust` at x=-51, which is row P49
   (`research/2026-12-30-0.1.47/mac-c394852e/rohausgaben/release-fehler.md`).

   Since 0.1.28 the tests that need more than ordinary pages, HTTP and MCP carry their kinds, and
   `RUSTERPRET_TEST_SKIP` switches kinds off, separated by commas, instead of a list of test names
   by hand: `allocator-symbols`, `case-folding`, `compiler-redirect`, `copy-staging` (since 0.1.43),
   `device-files`, `duration`, `fifo`, `foreign-target`, `fs-hard-links`, `fs-links`, `fs-permissions`, `fs-race`,
   `guest-network`, `isolation-probe`, `limit-memory`, `limit-time`, `native-hooks`,
   `platform-elf`, `platform-linux` (since 0.1.46), `platform-proc` and `process-control` (`guest-network` and `device-files` since
   0.1.29). Only the tests read it, never the program. A test of a kind switched off
   writes its line as above; a kind that is not in the list stops the test that reads it, and
   `testctl.py` starts nothing. The test
   `the_kinds_of_tests_switched_off_are_read_by_the_tests_alone_and_counted_by_kind` holds the
   program, the tests and `testctl.py` to this. The kinds come from the table the agent of the Mac
   made of the 90 tests left out in 0.1.27 (`research/2026-12-21-0.1.28/mac-switches/`).

   Since 0.1.46 that test also reads the tests themselves: a test that returns behind
   `cfg!(target_…)` or `Foreign::apple()` without `Ground::skipped` before the return fails it.
   It reads a condition on one line with the return on the next; a part left out in another shape
   is still found by reading only. Not checked on macOS in 0.1.46:
   `a_link_laid_where_the_note_belongs_while_cargo_waits_is_neither_written_nor_read`, which the
   agent of the Mac does not run because it swaps a link under a running cargo.

4. **The storage example** of the README, with two terminals, in a copy of `examples/ablage`:

   ```console
   $ cp -R ~/rusterpret-check/examples/ablage /tmp/ablage
   $ env HOME=/tmp/rusterpret-home /tmp/rusterpret-home/.cargo/bin/rusterpret serve /tmp/ablage
   $ curl -i -d id=A-101 http://127.0.0.1:8787/vorgaenge
   $ curl -i -d id=A-101 http://127.0.0.1:8787/vorgaenge
   $ cat /tmp/ablage/.daten/erledigt.txt
   $ curl http://127.0.0.1:8787/vorgaenge
   $ chmod 555 /tmp/ablage/.daten
   $ curl -i -d id=A-102 http://127.0.0.1:8787/vorgaenge
   $ chmod 755 /tmp/ablage/.daten
   ```

   The second line runs in its own terminal. Before `curl http://127.0.0.1:8787/vorgaenge`, stop
   the server with Ctrl-C and start it again with the same line. Expected: both `POST`s answer
   `303` with `Location: /vorgaenge?erledigt=A-101`, the file holds the line `A-101` once, and after
   the new start the list still shows A-101 as done. With the folder at `555` the third `POST`
   answers `500` with `Permission denied (os error 13)` in the body, and the file is unchanged.

5. **The benchmark against 0.1.11**, on a quiet Mac, after the server of the fourth step has been
   stopped, because it holds the port 8787:

   ```console
   $ cargo install rusterpret@0.1.11 --root ~/rusterpret-0.1.11
   $ python3 measure.py ~/rusterpret-results ~/rusterpret-0.1.11/bin/rusterpret 8787 benchmarks starts pause
   $ python3 measure.py ~/rusterpret-results ~/rusterpret-0.1.11/bin/rusterpret 8787 report > ~/rusterpret-results/report.txt
   ```

   Expected: no error. macOS cannot drop a file from the page cache without special rights, so the
   log says that the libraries stay in the page cache, and the comparison is made without that.
   0.1.6 cannot be the older program on a Mac: it answers every page that creates a `HashMap` with
   `RandomState` with 501, because it does not answer `CCRandomGenerateBytes`, and the benchmark
   has such a page.

6. **The threads and the thread-local values of 0.1.47**, from a checkout of that version. On a
   Mac no thread starts: the nine functions of the thread library and `futex` are rows on Linux
   only, and the start of a thread is answered with 501 as before. What changed on a Mac is the
   way to every thread-local value, which now goes through a cell of the image. So the block
   checks that the refusal is the old one, that pages with thread-local values answer as natively,
   and that they execute as many steps as with the version before:

   ```console
   $ cd ~/rusterpret-check
   $ cargo test --bin rusterpret the_rows_of_threads_are_rows_on_linux_only 2>&1 | tee ~/rusterpret-results/threads-rows.txt
   $ cargo test --test acceptance threads_give_what_native_rust 2>&1 | tee ~/rusterpret-results/threads-refused.txt
   $ cargo test --test acceptance thread_locals_answer_like_native_rust 2>&1 | tee ~/rusterpret-results/threads-locals.txt
   $ cargo test --test acceptance a_page_prints_what_the_native_program_prints 2>&1 | tee ~/rusterpret-results/threads-printing.txt
   $ cargo install rusterpret@0.1.46 --root ~/rusterpret-0.1.46
   $ cargo build --release
   $ python3 research/2026-12-29-0.1.46/threads/cells/steps.py ~/rusterpret-0.1.46/bin/rusterpret 8787 ~/rusterpret-results/steps-before | tee ~/rusterpret-results/steps-before.txt
   $ python3 research/2026-12-29-0.1.46/threads/cells/steps.py target/release/rusterpret 8787 ~/rusterpret-results/steps-after | tee ~/rusterpret-results/steps-after.txt
   ```

   Expected: every test passes; the second one passes because each of its 100 requests is
   answered with 501 and `X-Rusterpret-Error: unsupported`. The two files of steps name the same
   number for each of the three pages and the same answer, apart from their last line, the end of
   the log of the server. The numbers themselves need not be those of Linux (219,346, 16,337 and
   7,968 there). Run on `fa37151d` on 2026-12-30 by the agent "Rusterpret Debugger" on a MacBook
   with Apple M5 Max (macOS 27.3): the four tests passed, each of the 100 requests was answered
   with 501, and the published 0.1.46 and the release build of `fa37151d` named the same numbers
   and answers, 219,384, 16,828 and 8,765
   (`research/2026-12-29-0.1.46/threads/cells/mac-fa37151d/`). The run holds for that commit; a
   change of `src/` before the tag is run again there.

To report: the folder `~/rusterpret-results` as it is, and the output of `sw_vers`, `uname -m` and
`sysctl -n machdep.cpu.brand_string`. What passed goes into the changelog of the next version with
the Mac named, what failed becomes a finding with its output.

### Protection against a stale program

On 2026-11-28 tests ran against a stale program. After `cargo package` in the shared target directory,
cargo reported the program as `Fresh` although the source had changed. Since then:

- `cargo package` and `cargo publish` always run with `--target-dir target/verify`.
- Every test checks, before it starts the server, that the program is not older than `src/main.rs`.
- When in doubt: `cargo clean`.

### Stopping an analysis in a test

Tests that need an analysis to be in progress do not wait for a fixed time. When the environment
variable `RUSTERPRET_GATE` holds an address, every analysis connects to it after type checking,
sends `analysis <file>` and waits for one line: `go` continues, `abort` aborts the analysis process
inside the compiler callback, `panic` panics there. Since 0.1.9 every folder a page opens connects
to it in the same way, sends `folder <path>` and waits for `go`, and while `remove_dir_all` runs,
every removal sends `unlink <path>` or `rmdir <path>`, so a test can change a folder at that moment.
Since 0.1.11 every path a page gives to a call sends `checked <path>` once the walk has reached it
and before it is used, and since 0.1.12 so does every path of an operation of the interface and,
while the interface is on, every file the compiler reads. With `RUSTERPRET_GATE_READS` set as well,
the server sends `read <path>` before it reads a file it delivers or the source of a page. Not
without it, because the source of a page is read at every request and the tests that hold an
analysis would meet it. Since 0.1.15, with `RUSTERPRET_GATE_STARTS` set as well, a start with the
interface on sends `start <path>` between the two looks of its check of the cache folder, with the
first part of the path that does not exist, so a test can make the folder at that moment. Not
without it, because a test that holds an analysis would meet it on an empty cache. The analysis
processes of a server with the interface on start with an empty environment and keep only these two
variables and `RUSTERPRET_TARGET`. `Gate` in `tests/acceptance.rs` is the other end. The server log
is the second signal: a request that joins a running preparation logs
`<file> waits for the preparation of version <n>`, and the tests read that line instead of sleeping.
Without the variable the gate does nothing.

### A server ends with its test

A test that is killed cannot stop the server it started, and a leftover server keeps a port and
its analysis processes. So `Live` in `tests/acceptance.rs` starts every server with
`RUSTERPRET_TETHER` set and keeps the server's standard input open. The server reads that input
in a thread of its own and ends when it closes, which the system does when the test process is
gone. The analysis processes end with the server, because their input closes in the same way. The
processes that keep the machine busy in the measurement `endurance` look for their parent in each
round and end without it.

### Memory nobody wrote

A request gets memory that is zero where the program has not written. A value that is read
without having been written is then often right by accident: in 0.1.2 a parameter that the
caller never filled read zero on a fresh stack, and the wrong answer showed only after an
earlier call had left something else there. So `Live` starts every server with
`RUSTERPRET_MARK` set, and the server then fills the stack and the heap with `0xA5` instead of
zero. The benchmark and the measurement `endurance` run without it, because they are started
with `--ignored`, and `Live::plain` starts a server without it for the one test that compares
both. Without the variable nothing changes.

### Fuzzing

The HTTP parser is in the one source file of a program, not in a library. So the fuzz target
`fuzz/fuzz_targets/request.rs` includes `src/main.rs` as a module and calls `Fuzz::request`, a type
that exists only under `cfg(fuzzing)`. It is built with cargo and the coverage flags of the
compiler. `cargo-fuzz` is not needed. `testctl.py nightly` runs it. By hand:

```console
$ cd fuzz
$ RUSTFLAGS="--cfg fuzzing -Cpasses=sancov-module -Cllvm-args=-sanitizer-coverage-level=4 -Cllvm-args=-sanitizer-coverage-inline-8bit-counters -Cllvm-args=-sanitizer-coverage-pc-table -Cllvm-args=-sanitizer-coverage-trace-compares -Cdebug-assertions" cargo run --release --target x86_64-unknown-linux-gnu --target-dir ../target/fuzz --bin request -- ../.teststatus/fuzz/request/corpus seeds/request -max_total_time=180 -max_len=512
```

`--target` keeps the flags away from the build script. For each input `Fuzz::request` parses the
request line, resolves the address against a site it creates in the temporary folder, and builds
the answer. `testctl.py` gives every fuzz run a temporary folder of its own below
`.teststatus/fuzz/` and removes it afterwards. A run by hand leaves its site in the temporary
folder of the system. The site has pages, files, hidden files, a file outside the folder and links that lead
out. A fixed list says which files and programs may be chosen. That list is the oracle, so the
check does not repeat the logic it checks. A find is written to
`.teststatus/fuzz/request/artifacts`. It becomes a seed in `fuzz/seeds/request` and a case in
`tests/acceptance.rs` that fails before the correction.

The targets `json` and `message` are built and run in the same way, with their names in the place
of `request`. `Fuzz::json` reads the input as JSON and checks that what it writes is read back to
the same value. `Fuzz::message` gives the input to the MCP server as one message, and to the HTTP
interface as one request when it has a head. It works on a server without analysis processes and
on a site of its own, which it lays out again after every input that changed a file. After every
input it checks that the files outside the site and the hidden files in it are what they were.

### Found errors stay as tests

Every error that was found stays as a test. If `random-deep` fails, the seed is in the log and in the
recorded state. It becomes a fixed case in `tests/acceptance.rs`. A find of the fuzzer becomes a seed
and a fixed case as well.

## Decisions so far

- The name is Rusterpret, the crate and the command are `rusterpret`.
- The toolchain is pinned to `nightly-2026-11-14` with `rustc-dev` and `llvm-tools`.
- The compiler runs in analysis processes, at most four, never in the server. A failure of the
  compiler process is answered with 503 and is not kept, so the next request tries again.
- A preparation has a time limit: 30 seconds, or `--analysis-limit <seconds>` from 1 to 3600. It
  covers the wait for a free analysis process and the analysis itself. After it the analysis
  process is killed and replaced, every waiting request gets a 503 of the kind `compiler`, and the
  result is not kept. The default is more than 28 times the slowest preparation measured (1.04
  seconds, the first one of a fresh analysis process with the library not in the page cache), more
  than 180 times the slowest one with every processor busy (158 ms for a 196-line program) and
  below the 60 seconds after which common tools give up. The budget of a running page is something
  else: it is counted in steps, calls and memory.
- The port is opened before the standard library is prepared, so a port in use is reported at
  once and not after the 15 seconds of the first start.
- A request line with a control character, with another version than `HTTP/1.0` and `HTTP/1.1` or
  with an empty method is answered with 400. Every header value loses its control characters in
  `Response::header`, whatever its origin. A redirect starts with one slash.
- The prepared standard library contains the crate `test`. The compiler's own test files use its
  `black_box`, and without it six of the files for arithmetic could not be analysed.
- The compiler's test files in `tests/suite/` are taken over unchanged, with the commit they come
  from in the layout table. They keep their licence, MIT or Apache 2.0, which is this project's.
- Failures have four kinds, named in `X-Rusterpret-Error`: `diagnostic` (500), `unsupported` (501),
  `runtime` (500) and `compiler` (503).
- The address is the bare `/`. The value lives in the file (`pub fn run() -> i32`). A parameter
  `run(x: i32)` takes its value from `?x=`. `/run` is a second name for `/`.
- A folder is a website. Every `.rs` file is a page addressed without `.rs`, `index` answers for a
  folder, a program wins over an `.html` file of the same name at the address without the extension,
  and every other file is delivered as it is, also that `.html` file under its own name. `.rs`
  sources, names starting with a dot and anything outside the folder are never delivered.
- A page that returns text answers with HTML, a page that returns `i32` with plain text.
- `examples/calculator.rs` is the example of the README. The example of the very first version, which
  took `x` from the address, is `tests/programs/doubled.rs`.
- Installation is one command. `install.sh` installs rustup itself when it is missing (official
  installer, `-y --default-toolchain none`, so only the pinned toolchain is downloaded, and rustup then
  makes it the default) and on macOS checks for the Command Line Tools first, before anything is
  downloaded.
- The README hints at where the idea comes from and names no other language.
- Public documents in six languages, working documents in English.
- The logo is `docs/logo.png`. Every README shows it at the top with a relative path, which GitHub
  resolves in the repository and crates.io rewrites to the repository. crates.io has no logo of its
  own for a crate, so the README is the only place for it there. Because the picture is loaded from
  the repository, it is left out of the published crate, which stays as small as before.
- The changelog records content, decisions and lessons thoroughly. The benchmarks record every
  measurement of every version.
- Licence `MIT OR Apache-2.0`, copyright "The Rusterpret Authors".
- The first published version is `rusterpret` 0.0.1, in the repository `LEVOGNE/rusterpret`, whose
  history starts with that version.
- 0.0.2 is a version for correctness and reliability. It runs the same part of the language as 0.0.1.
  The work on the language itself comes after it, as the next version.
- 0.0.3 replaces the interpreter. Memory is bytes, layouts are the compiler's, functions are
  translated per instance, and the standard library is interpreted from its own MIR, prepared once
  per installation into the cache folder.
- `run` takes its parameters from the address by name. Integers, `bool` and `&str` are accepted.
- A panic unwinds as in native Rust. The library's own handler and hook run, the interpreter
  carries the unwinding out over the cleanup blocks of the MIR, and a panic that nothing catches
  ends the request with the library's own message after its destructors have run. There is no
  backtrace.
- An analysis process keeps the translated library functions of the sixteen pages it prepared
  last, one stock per page, and starts every stock from a small page it prepares at its start. A
  stock holds only functions whose instance names no type of the page.
- Since 0.1.1 the stock every analysis process starts with is kept in the cache folder, next to
  the prepared library, in a file whose name holds a hash of the program and whose end holds a
  hash of its content. A file that does not fit is ignored and replaced, and the three newest
  files are kept. This is the first data the program writes and reads back, so the file is
  written under another name and renamed, and a test damages it.
- The text a page prints goes to the log of the server, not into the answer.
- Programs reach Rusterpret through one set of operations and three ways in: the HTTP API below
  `/.rusterpret/api`, MCP over HTTP at `/.rusterpret/mcp`, and MCP over standard input and output
  (`rusterpret mcp`). An address that starts with `/.rusterpret/` was never a page, because names
  that start with a dot are not delivered.
- The interface over HTTP is off until `--api` is given. It needs a token (`RUSTERPRET_TOKEN`, or
  16 bytes from `/dev/urandom` printed at the start), a `Host` of `127.0.0.1` or `localhost` with
  the server's port, and no foreign `Origin`. The body of a request is read only after these
  checks. That keeps out a web page in the user's browser, which can send requests
  to the local machine. MCP over standard input needs none of this: only the process that started
  Rusterpret holds its input.
- The interface touches files inside the served folder only: no path that leaves it, no name that
  starts with a dot, no link that leads out. `move` replaces nothing and `remove` takes one file
  or one empty folder, so no single call destroys more than one file.
- While the interface is on, the analysis reads only what the operation `read` returns: files
  inside the served folder whose names do not start with a dot, or the one served file (and the
  sources of the standard library). `Site::holds` is the one check for both. The analysis
  processes start with an empty environment.
  Rust source can include files and read the environment when it is compiled, and a program that
  writes pages must not get the user's files and variables that way. Without the interface a
  page is compiled as before. When the interpreter learns to read files or the environment at run
  time, the same border has to hold there.
- The log is kept in a ring that is laid out once at the start: 2,000 lines and 512 KiB of text
  at most. Its first form allocated every line in the thread of the request, and these small
  lasting allocations held 21 to 34 MiB of the memory of the request threads (see the changelog
  of 0.1.2). What lives long is not allocated piece by piece on the way of a request.
- The server gives up the prepared program of a page when its file is gone. It looks when a file
  is removed or moved through the interface and when a page is prepared for the first time. So
  the memory follows the pages that exist, not the pages that ever existed.
- `pages` does not enter a folder that is a link. Links in a circle cannot make the list endless,
  and a file is listed under one name.
- Of a link, `remove` deletes the link and never what it leads to, and `move` moves no links,
  because where a relative link leads depends on where it lies.
- A page that asked for a file it may not read is prepared again by every request, so that the
  refusal ends when the file can be read. The diagnostic names the files that were not read.
- An array of messages carries 16 at most, and only messages of the revisions that have arrays.
- The hints of a tool say what a call can lead to, not only what the operation itself does.
  `run`, `get` and `evaluate` run a page, and a page can write, move and delete files in the
  served folder. From 0.1.2 to 0.1.13 MCP marked them `readOnlyHint` true, derived from the
  operation alone, and in the probe of 2026-12-04 Codex ran `get` without an approval and refused
  `write` because it needed one. Now they carry `readOnlyHint` false and `destructiveHint` true, `Operation::runs`
  says it in the code, and `GET /.rusterpret/api` lists it as `runs_pages`. Whether an operation
  takes `GET` in the HTTP API still depends on what it does itself (`changes_files`). Every tool
  says `openWorldHint` false, because a page reaches no other computer: a socket and the lookup of
  a name end the request with 501, which a test shows over MCP.
- While the interface is on (`--api`, or `rusterpret mcp` with `--port`), every request from the
  network, for a page and for a file too, has to name `127.0.0.1` or `localhost` with the port of
  the server in its header `Host`, or a name given with `--host`, which is compared with the whole
  header as the playground compares it. Otherwise it gets 403 with the name it asked for. Until
  0.1.13 only the interface and forms checked the name, and a `GET` for any file without a dot was
  answered under any name. A server that an assistant or a plugin starts with a port serves a folder
  nobody chose to publish, and a web page whose own name was made to lead to `127.0.0.1` sends its
  own name. No browser was run against it. `rusterpret serve` without the interface answers every
  name as before, because there a developer serves their own site, also through a tunnel or a
  proxy with another name. The interface itself answers `127.0.0.1` and `localhost` only, also
  with `--host`. The operations reach pages through `Server::reply` and not through the network,
  so the check does not touch them.
- The entry for the MCP Registry is `server.json` in the root, with the name
  `io.github.LEVOGNE/rusterpret`. It names the crate on crates.io and its version, and a test keeps
  the name, both versions, the package, the repository and the licence in step with `Cargo.toml`,
  and the line `mcp-name: io.github.LEVOGNE/rusterpret` in all six READMEs. The registry finds that
  line in the README crates.io renders, and only when no letter, digit, `.`, `_`, `/` or `-`
  follows the name (`internal/validators/registries/mcpname.go` of the registry at commit
  `0a04a16`), so it stands as code on a line of its own. Since 0.1.17 the entry gives the program
  three arguments, as the owner set them on 2026-12-05: the fixed word `mcp`, the folder as a
  positional argument with the default `.`, the folder the client starts the server in, and the
  port as the named argument `--port` with the value `0`. The schema describes a named argument as
  "A command-line `--flag={value}`"; VS Code passes name and value as two arguments
  (`processArguments` in `src/vs/platform/mcp/common/mcpManagementService.ts` at commit `b974cae`),
  and the documentation of the registry writes "runs with `--port 8080`"
  (`docs/modelcontextprotocol-io/package-types.mdx` at commit `0a04a16`); the coordinating thread
  read both on 2026-12-06. A client may send either form, so `Cli::parted` splits every argument
  that begins with `--` and holds a `=` at the first `=` into name and value, before `serve`,
  `mcp` and `playground` read the arguments. The call of the analysis process is recognised
  before that and is unchanged. An option without a value stays an error in that form:
  `--api=true` ends with the usage. A value that itself begins with `--` and holds a `=` cannot
  be given any more; no option takes such a value. Until 0.1.16 the port was two positional
  arguments, because `rusterpret` did not take `--port=8787`. The file was checked against the
  schema it names (2025-12-11, SHA-256 `3fba0959…`) with `jsonschema` 4.25.1: no error.
  `mcp-publisher validate` of the registry, v1.8.21, which sends the file to the registry, answered
  that it is valid; it does not look at the line `mcp-name:`, which the README of the published
  0.1.12 does not have (`research/2026-12-04-clients/registry-validate.txt`; both checks again on
  2026-12-06 with the arguments of 0.1.17, `research/2026-12-05-0.1.17/registry/validate.txt`). The
  test checks the form of the three arguments and that the package names no `runtimeHint`, and it
  starts the real program twice with the command line built from the entry: with the absolute
  folder in place of the hint and `--port` and `0` as two arguments, and with the default `.` in
  the folder of the site and `--port=0` as one argument.
- The login at the MCP Registry is the device code of GitHub, which the owner confirms himself;
  the `GITHUB_TOKEN` of the vault is never given to `mcp-publisher`. The coordinating thread read
  in the source of `mcp-publisher` v1.8.21 (`cmd/publisher/auth/github-at.go`) that a token from
  `--token` or `MCP_GITHUB_TOKEN` goes in plain text to `<registry>/v0/auth/github-at`, that the
  device code holds for 900 s and that the program asks for the rights `read:org read:user`. The
  token of the vault may write to the repository and does not belong at another service.
- From 2026-12-05 to 2026-12-15 a version waited for the owner's approval: with the order to enter
  Rusterpret in the MCP Registry he wrote that `cargo publish` comes only after his explicit word,
  because it cannot be undone, and 0.1.17 waited for it. On 2026-12-15 he wrote that no version
  waits for his approval any more. Since then the decision of 2026-11-28 holds again without an
  exception: a version is published as soon as the release procedure is complete.
- The plugin for Claude Code lives in `claude-plugin/`, and `.claude-plugin/marketplace.json` in
  the root makes the repository a marketplace, so that `claude plugin marketplace add
  LEVOGNE/rusterpret` installs it. Anthropic's directory reads a plugin from a folder of a GitHub
  repository, and it takes a local server only inside a plugin, not as a desktop extension (pages
  of Anthropic read on 2026-12-04). The plugin starts `rusterpret mcp` over
  `${CLAUDE_PROJECT_DIR}` with `--port 0` and asks the user nothing, because Cowork does not ask
  for a value and leaves out a server whose option has no default. It carries no program: it
  expects `rusterpret` on the `PATH`. The test keeps its name, version, repository and licence in
  step with `Cargo.toml`, checks that its README has the 40 words the directory needs, and starts
  the server with its arguments.
- The files of the registry and the plugin are in the published crate, because the tests in the
  crate read them. `claude-plugin/icon.png` is not, like `docs/logo.png`.
- Code that takes input from a program is read by a second reviewer who attacks the built program,
  before it is published. For 0.1.2 that found a hidden file that could be read through
  `include_str!`, in a border the author had just written and tested.
- A page that fails is a result, not a failed call: `run` returns the status a browser gets. Only
  what the interface itself refuses is an error, with one of the kinds `invalid` (400),
  `unauthorized` (401), `denied` (403), `missing` (404) and `failed` (500).
- The MCP server speaks two generations of the protocol. A request whose `_meta` names the
  revision `2026-07-28` is answered without a handshake, with `resultType` and caching hints.
  Every other request is answered as the revisions with `initialize` expect, the newest of them
  `2025-11-25`. A tool result that failed carries no `structuredContent`, because the tool's
  output schema describes the successful result and a client checks against it.
- A JSON number is kept as the text it was written with and is never converted to a float, so a
  value of a page's parameter arrives as the caller wrote it.
- The step limit is 100,000,000. With library code a page needs more steps for the same work.
- The library's checks for unsafe preconditions are off. Undefined behaviour is not diagnosed.
- Every request starts with fresh memory. A `static` has its initial value at the start of every
  request, so nothing a page stores survives the request. A native server would keep it.
- A request is treated as a process of its own, and `run` as its `main`. Before `run` the
  interpreter calls what `std::rt::init` calls to note the main thread, `thread::current_id` and
  `thread::main_thread::set`. After `run` has returned, and after a panic has left it, the
  interpreter calls `std::rt::cleanup`, which flushes standard output, and then runs the
  destructors of the thread-local values, the last registered first, as the C library does at the
  end of the main thread. A panic that leaves `run` is handled as the runtime handles one that
  leaves `main`: `__rust_panic_cleanup` turns the payload back into its box,
  `panic_count::decrease` is called, and the box is dropped, all before the cleanup. After an
  abort, and when the interpreter stops a page itself, nothing of that runs. These functions
  are private to the standard library. `Lowering::runtime` finds them by their path, and a page
  is not prepared when one is missing, so a new toolchain that moves them is noticed by every
  test. `Program::around` holds their six indices.
- A value of size zero takes no place in a call, neither in the list of the caller nor among the
  parameters of the called function. The interpreter had passed arguments by position and
  counted such values, and a closure used as a function pointer got every argument shifted by
  one place (see the changelog of 0.1.3). A value without a size, the receiver of
  `Box<dyn FnOnce>`, is passed as a pointer with its metadata. Whoever adds a way to call a
  function builds the list of arguments with `Scope::flatten`.
- The number of arguments of a call is compared with the number of parameters of the called
  function: for a direct call when the page is prepared (`Function::mismatched`), for a call
  through a pointer when it happens. A difference is an `internal interpreter error` and never
  runs. The exceptions are in `Function::takes`: a foreign function with a variable number of
  arguments, and a function that only reports that it is not supported.
- A conversion of pointers (`Scope::unsize`) follows the code generation of the compiler,
  `unsized_info` and `unsize_ptr` in `rustc_codegen_ssa/src/base.rs`: it looks through pattern
  types, and for a conversion between trait objects it asks `supertrait_vtable_slot` whether the
  pointer to the table has to be loaded from the old table.
- The six functions that run around a page are looked up once per analysis process and kept
  in the stock of translated library functions (`Stock::runtime`), because the lookup reads the
  lists of several modules of the library.
- The place of a call, for `#[track_caller]`, is the `fn_span` of the call, as in
  `codegen_call_terminator` of the compiler, and a call through a table of methods passes it
  too when the method asks for it. `run` gets the place of its own definition.
- The body of a constructor of another crate is taken from `mir_for_ctfe`, which is where
  `instance_mir` of the compiler looks for it. `is_mir_available` says no for them.
- Vector operations (`simd_*`) are carried out lane by lane, as ordinary instructions written
  out when the function is translated (`Scope::vector`). There is no vector type in the
  machine. A lane has 8 bytes at most and a vector 64 lanes. What is not in `Scope::vector` is
  answered with 501. They are there because the library uses them for searches in text on
  x86-64, not as a feature of their own.
- A page with `#[global_allocator]` is prepared with an empty stock of its own, and
  `__rust_alloc` and its siblings lead to the functions the compiler generated in the page
  (`Lowering::allocator`). The kept library functions call the allocator of the interpreter
  and cannot be used for such a page.
- A function whose locals are aligned to more than 16 bytes gets its frame at an address
  aligned for them (`Function::align`, up to 4096 bytes, which is where the memory of a
  request begins). The address of a value is something a program can see.
- The standard library is prepared without `--remap-path-prefix`. A panic inside the library
  then names the file in the folder of the toolchain, which a developer can open. A native
  program names `/rustc/<commit>/` for the library code that was compiled with the library and
  the folder of the toolchain for what is compiled with the program, and which of the two a
  generic function is depends on the profile of the build. Rewriting the paths was tried for
  0.1.3 and taken back: it only turns the difference around.
- `__cxa_thread_atexit_impl` is a call to the C library that the interpreter takes itself, like
  `write` and `clock_gettime`: it keeps the destructor and its argument for the end of the
  request. `__dso_handle`, the address the library passes along, is the address of its own slot.
- The allocator of the C library (`malloc`, `calloc`, `realloc`, `free`, `posix_memalign`) and
  the keys of the thread library (`pthread_key_create`, `pthread_setspecific`,
  `pthread_getspecific`) are taken by the interpreter too, because the standard library reaches
  them from `std::thread::current()` and from `std::alloc::System`. A block of the C allocator
  lies on the heap of the request, behind 16 bytes that hold its size and the distance to the
  start of the allocation, since `free` is not told the size. A key holds one value, and its
  destructor is never run, as at the end of the main thread of a native program. Every such
  call is a row of `Host::SYSTEM`, and a test compares it with a native program.
- Since 0.1.5 a page answers a form with `pub fn post`, and a function may return a struct with
  the fields `status: u16`, `location: Option<String>` and `body: String`. The method is the choice
  of the function, not a parameter: a page that reads it from a parameter would have to know a
  name the server reserves, and every page would take a `POST` it was not written for. A struct
  of the page instead of a type of Rusterpret keeps a page a file of ordinary Rust that compiles
  and is tested natively. The server reads the layout of the struct and of `Option` from the
  compiler and refuses what it cannot read that way.
- A form is taken only from the server's own address, by the same check the interface for
  programs uses: `Host`, `Origin` and `Sec-Fetch-Site`. Its body is limited to 64 KiB and to
  `application/x-www-form-urlencoded`, and both limits are checked before the body is read.
- What a browser can send to a page, the interface for programs can send too: `run` and `evaluate`
  take `form`. Such a form is not checked a second time for its origin, because the interface has
  checked the request already, and keeps every other limit. The interface does not follow a redirect: a tool returns what one
  request returned.
- Since 0.1.4 a page that ends the process with `std::process::exit` is answered with 500 and
  `the program ended the process with exit code N`. A page answers with what `run` returns, and
  a page that ends the process returns nothing. Before that the library flushes the output, and
  the destructors of thread-local values run, as the C library runs them at `exit`.
- Where a call to the system asks about the process, the process is the server: `getpid`
  answers the number of the server, as the number of the thread in a panic message already did,
  and `isatty` answers no for every descriptor, because what a page prints goes to the log. The
  text of an error of the system comes from the C library of the server, through its standard
  library, and is not written into the interpreter. Foreign functions are found by the name they
  are linked under first and by the name of the item after it.
- Kept library functions travel once per page and analysis process. The server tells the
  analysis process with every job how many it holds for the page, and the analysis process sends
  from there only when its own count is the same, otherwise everything. A count can only be the
  same for the same functions, because the kept functions of a page only grow until the analysis
  process forgets the page or starts over, and both set its count to zero. A page goes to the
  analysis process that holds its functions when that one is free.
- Since 2026-11-28 the owner's roadmap sets the direction (see [Roadmap to 1.0.0](#roadmap-to-100)).
  Version numbers stay patch numbers. On 2026-11-30 the owner replaced its series with a new plan.
- Since 2026-11-30 a minor series is completely hardened before the next one begins: all patches it
  needs are done and its checks have passed. This holds already for the step from 0.1.x to 0.2.x.
  A new minor number still needs the owner's approval.
- Since 0.1.9 a page lists folders, copies files, asks for canonical paths and its working folder,
  sets permissions and makes and reads links, through the calls of the C library that the standard
  library makes and the interpreter answers. The working folder of a page is the served folder. A
  link that leads out ends the request with 501 when it is read or made, and while the interface is
  on, a listing that reaches a hidden name ends with 501 as the file itself would: leaving the
  entry out would be a result that native Rust does not give.
- `Fault`, the error every instruction of the interpreter can return, keeps at most one field per
  variant. In the first candidates of 0.1.9 a variant with two fields, `Waited(String, u64)`, left
  the size at 32 bytes but changed where the compiler keeps the kind of the error, and every
  instruction took longer: `fib(27)` 34.9 to 35.3 ms instead of 31.4 to 32.0 ms, built the same way.
  `Fault::LAID_OUT` holds the layout when the program is compiled: 32 bytes, and the `i32` of
  `Exit` at byte 4, right after a tag of its own (`offset_of!` on a variant, the feature
  `offset_of_enum` of the pinned toolchain, no `unsafe`). A change that moves the tag breaks the
  build, and whoever changes `Fault` then measures `fib(27)` against the previous version before
  the assertion is changed.
- Since 0.1.9 a wait for a file lock counts no steps and has a limit in time, `--lock-limit`, 30
  seconds by default. At the limit the request ends with 500 and `X-Rusterpret-Error: runtime`, as
  at the step limit, and the log says so. A lock that the page holds itself through another
  descriptor would wait forever in a single thread and is answered with 501 at once.
- Since 0.1.9 a call relative to an open folder is bound to that folder, because native Rust holds
  a descriptor there and a stored path gives another file after a rename. Since 0.1.11 every path
  is: `Walk` starts at a descriptor of the served folder, of the working folder or of the open
  folder a call names, opens every folder on the way relative to the one before with `O_NOFOLLOW`
  (`O_PATH` on Linux, `O_EXEC` on macOS), reads every link itself through a path bound to its open
  folder, recognises the served folder by its device and inode when `..` would leave it, checks a
  walk that went up from its end to the served folder, and gives the system only the last name,
  relative to the open folder that holds it, through `std::fs::Dir` of the pinned toolchain (the
  features `dirfd` and `set_permissions_nofollow`, no `unsafe`). The name never carries a trailing
  slash; the walk applies the rules of the host for it, macOS following a link before the slash and
  Linux not. Where `std::fs::Dir` has no call, the path `/proc/self/fd/<n>/<name>` or
  `/.vol/<device>/<inode>/<name>` names the open folder, and where neither exists the call ends with
  501 rather than use a path the system resolves again. The check of the border and the use are one
  walk: a folder swapped for a link in between cannot lead a call out, and a test swaps one at every
  path of 24 calls.
- The standard library is prepared with `--cfg miri` (since 0.0.3), and in a few places that leads
  it on another way than native Rust. Every branch with `cfg(miri)` that the prepared library takes
  is to be read and judged by what a page can see. Checked in 0.1.9: `std/src/sys/fs` has one, the
  portable `remove_dir_all`, which opens and removes by path where native Rust works relative to
  open folders and does not follow a folder that is swapped for a link (CVE-2022-21658). The
  interpreter binds it to open folders: while `std::sys::fs::common::remove_dir_all_recursive`
  runs, every listing remembers that call and its level, the first level goes by its path as
  natively, and a folder of a deeper level is opened relative to the listing of the level above in
  the same call without following a link, a link or
  file in its place is removed through the open parent with an empty listing, as the native function
  does, and `unlink` and `rmdir` of an entry go through the open folder of its level. A listing the
  page held open before never stands in, and where none of the call fits, the answer is 501. The
  root of a new call takes the mark of that call from every listing still open, so a listing left
  from an earlier call at the same place of the stack cannot stand in either. In the code of the
  pinned library nothing on the way of `remove_dir_all` calls a `Drop` of the page, so it cannot be
  entered again while it runs. That is read in the code and was not run. A folder is listed through
  `/proc/self/fd/<n>` where that exists, since 0.1.10 through `/.vol/<device>/<inode>` where it
  does not, as on macOS, and only then by its path, and `ReadDir::dir` shows that the listing reads the open
  folder. `std/src/sys/pal/unix` does not install the handler for a stack overflow,
  which a page does not see because the interpreter ends it at its own limit of the stack, and
  marks `abort_internal` with `#[track_caller]`, which no message shows. 0.1.10 read the rest, see
  the next item.
- Since 0.1.10 every branch with `cfg(miri)` that the prepared library compiles for Linux on x86_64
  and for macOS on Apple Silicon is read, in every crate of the preparation, and every difference a
  page can see is corrected or listed under "Not supported yet" with a case that compares it with
  native Rust. A branch counts as reached only when a run shows it: a build that takes the call of
  the branch out of the table of the interpreter, so that a page reaching it ends with 501 there,
  run with a cache folder of its own, or a result only the branch gives. A branch that the code
  names and no run reaches counts as read. The interpreter treats a function of the library whose
  `#[track_caller]` comes from `cfg_attr(miri, track_caller)` as native Rust does, without the place
  of its caller: it takes the place of the attribute from the compiler (`TrackCaller(span)`), reads
  that line of the source of the prepared library, and keeps the answer per function with the
  translated functions of the analysis process. Where the source cannot be read, the attribute
  counts. The analysis reads that line itself, with the file and the line the compiler names, and
  not through the file loader of the page: what the loader reads is a file the page depends on,
  checked before every request, and a prepared page that checked the sources of the library was
  0.18 to 0.69 ms slower in a candidate of 0.1.10. A file is left out of that list by its origin,
  never by where it lies. With `RUSTERPRET_GATE` the server announces every file outside
  the served folder that it checks before it reuses a page, and a test requires none. The changelog of 0.1.10 has the table with every
  place; in short:

  | Branch | A page sees it | Read, ran | Decision |
  | --- | --- | --- | --- |
  | `#[track_caller]` on 148 functions (`core`, `alloc`, `std`) | the place of a panic of an atomic operation with an invalid ordering and of `offset_from` for a type of size zero | read, ran (`places.rs`) | corrected in 0.1.10 |
  | `std_detect` reports no feature detected at run time | `is_x86_feature_detected!` on x86_64, and on Apple Silicon a feature later chips add to the M1 | read, ran (`pages/d08-library-for-miri.rs`, on a Mac only for a feature the target implies) | documented: answering them needs the vector operations of those features first |
  | `mem::uninitialized` does not fill with `0x01` | only through undefined behaviour | read, ran (`pages/d08-library-for-miri.rs`) | documented |
  | backtrace through Miri | `Backtrace::force_capture()` is `Unsupported` | read, ran | documented since 0.1.3 |
  | `hashbrown` without SSE2 or NEON | on x86_64 the order of a `HashMap` with a fixed hasher and its memory; NEON has the width of the generic group | read, ran on Linux and on a Mac (three pages of the review) | documented since 0.1.3, expected per processor since 0.1.10 (`Review::WIDER_GROUPS`) |
  | `sys::fs` portable `remove_dir_all` | a swapped folder | read, ran | bound to open folders in 0.1.9 |
  | `sys::thread::unix` without the quota of a cgroup | no: from 0.1.48 `available_parallelism` answers 1 on Linux, below every quota, and prepared for Miri the library opens no file of a cgroup | read, ran (`a_page_counts_the_processors_of_a_native_program_bound_to_one`) | answers 1 from 0.1.48 on Linux, 501 on macOS |
  | `spin_loop`, `align_offset`, `align_to`, `fill`, the yield of `mpsc` | no | read, ran | nothing to change |
  | the note about `MIRIFLAGS` of the default hook | no, since the interpreter leaves out only what the hook writes; until 0.1.10 the server also cut lines of the page that began like a note | read, ran (`printing.rs`) | corrected in 0.1.10 |
  | `panic_unwind` for Miri | not taken on Unix | read, ran | `miri_start_unwind` removed from the table |
  | `ub_checks`, `va_copy`, the stack overflow handler, the working folder of a backtrace, `test`, `memchr`, `libm`, tests and Windows | no, or not reachable from a page | read | nothing to change |
- From 0.1.9 to 0.1.11, while the interface for programs was on, a page could not make or move a
  symbolic link (501), because a link of a page could lead a path that was checked out of the folder
  before it was used. Since 0.1.12 every place that checks a path uses it through open folders: the
  calls of a page and the operations of the interface through `Walk`, the delivery of a file and the
  source of a page through `Files::bound`, which opens the canonical path one folder at a time with
  `O_NOFOLLOW`, and, while the interface is on, the compiler through `Walk` from `/`. So a page makes
  and moves links as natively again. A link is still walked when it is made, and at every use.
  A new reader of a path in the server takes one of these two ways; a check by path followed by a
  use of the same path is a mistake (see the changelog of 0.1.12). Read by their names, on purpose:
  the sources of the standard library (outside the served folder, out of the reach of a page), the
  sources a page was prepared from when they are compared to see whether it has to be prepared
  again (`Sources::unchanged`, nothing of them is shown), the folders `pages` lists (every name is
  checked against the served folder before it is shown), and the served folder itself, which every
  request and every operation opens by its canonical path.
- **Since 0.1.16 a link a page makes holds no `..` in its target** (the review's case S3 of
  2026-12-05, decided by the developer on 2026-12-05 and confirmed by the coordinator the same day).
  `Files::make_link` walks the target as before, so a target that leads out is refused as before,
  and then refuses a target with a component `..`, in every spelling the system reads the same
  (`x/../y`, `./..`, `..` at the end, several slashes), with 501. A relative target without `..`
  leads down from the folder of the link, and an absolute one names a place from the root, so
  neither leads out of the served folder after any move of the link or of a folder above it, by a
  page or by `move`, and no folder has to be searched before a move. Of the two ways the open item
  named, the refusal of the move of a link by a page was not taken: with this rule it protects
  nothing more, and it would break what works natively, a link replaced at once by `rename`. The
  coordinator's first proposal, to refuse also the move of a folder that holds a link with `..`
  when the link would then lead out, needs a search of the whole folder before every move and still
  races a second request that makes a link in it between the search and the move. Closed by the
  rule as well: a target with `..` through a folder that does not exist yet (`x/../..`), which led
  out as soon as the page made that folder, without any move; in 0.1.15 the test
  `a_link_a_page_makes_while_the_interface_is_on_leads_no_checked_read_out_of_the_served_folder`
  made such a link. What stays: a link the developer or another program lays may hold `..`, and a
  link of a page may pass through such a link. Where a move turns that one outward, the wall at
  every access refuses it
  (`a_link_that_leads_outside_after_it_or_its_folder_was_moved_is_refused_at_every_access`, which
  since 0.1.16 lays its links as the developer, and
  `a_link_a_page_makes_holds_no_parent_so_that_no_move_turns_it_outward`). A page that makes such a
  link natively gets 501 here; `files.rs` gets its upward link of case 27 from the test as a link of
  the developer and uses absolute targets in case 28, so the comparison with native Rust stays whole.
  A hard link a page makes of a link copies the link with its target, so it gets the same check: the
  review of the first candidate made a hard link of the developer's `a/up → ../c` at the top of the
  folder, where it led out at once (finding B1). `Files::aimed` is the one check, which `make_link`
  calls before it makes a link and `Files::unclimbed` for the entry `hard_link` makes. `hard_link`
  refuses a name that exists with `EEXIST` first, as natively. When the source is a link (by
  `lstat`), its target is read and checked with `Files::aimed` before anything is made, so a link
  with `..` leaves no entry at all; the follow-up review had changed the mode of the folder in a loop
  while a page made hard links, so that the name with the dot was made and could not be removed,
  and found 92 to 108 such names with `..` left behind (finding G). Then it links the source under a
  name of its own in the same folder, `.rusterpret-link-` and 16 random hexadecimal digits, which neither a
  page nor the interface reaches while the interface is on, checks that entry, whose target cannot
  change once it exists, so a source swapped after the first check is caught, links the checked
  entry under the name the page asked for, and removes its own name in every case. When the removal
  fails, a line of the log names the rest by its path in the served folder with the error of the
  system, and the page gets the answer of its link. The first correction linked under the final name and checked afterwards,
  and the follow-up review had a second page rename the entry in that moment, so that one of 1,000
  attempts left a link with `..` (finding F2); the test of that race fails with the first correction
  in three of three runs. `linkat` on a descriptor of the source would close it as well, but
  `std::fs::hard_link` passes no flags, `AT_EMPTY_PATH` needs `CAP_DAC_READ_SEARCH` (linkat(2)) and
  `std::fs::Dir` has no `hard_link`, so that needs `unsafe`. Without the interface a page can reach
  the name with the dot and race it, and the wall at the access stays the protection there.
- **Since 0.1.16 the warnings and the diagnostics of the compiler reach the interface as data.**
  The analysis process gives the compiler an emitter of its own (`Notary`). It hands every
  diagnostic unchanged to the `AnnotateSnippetEmitter` of before, so the text of a diagnostic and of
  a warning is the text of 0.1.15 byte for byte
  (`the_text_of_a_diagnostic_and_of_a_warning_stays_the_text_of_0_1_15`), and it records every error
  and warning that has a place, a code or a lint: level, code, message, the first primary span with
  line and column counted from 1 as `rustc --error-format=json` counts them, and the notes and the
  help as text without lines of source. All limits count the size the data have in JSON, with the
  encoder that writes the answer (`Json::escape`, counted by `Tally`, and `Notice::json`, from which
  the server writes the entries): every message and note is cut at 4,096 bytes of JSON, at a
  character, with the number of bytes left out at its end, and the entries of one preparation hold
  at most 128 KiB of JSON and at most 1,000 entries; what does not fit is counted in `omitted`
  (finding B4 of the review: the first candidate limited the number only, and 1,000 warnings with a
  note of 100,000 characters gave 100 MB in one answer and up to 805 MB of memory). The text of the
  diagnostics is cut at 128 KiB of JSON in the analysis process as well (`Diagnostics::LIMIT`), with
  a last line that says how many bytes were left out. MCP writes a result twice, once escaped again
  inside a text, which at most doubles it, so an answer with a text and entries stays below
  3 × 256 KiB; the follow-up review found that the first correction counted bytes of the text and let
  quotation marks and control characters through to 3.8 MB (finding F1). The limit of 1 MiB for a
  body still counts bytes as they are, as since 0.1.2. The summaries (`aborting due to`, `warnings emitted`) and
  the failure notes have neither a place nor a code and are not recorded. The name of a lint is
  private to `rustc_errors` (`IsLint`); the notary takes it from the compiler's own `JsonEmitter`,
  fed with a copy that holds only the level and the lint (read from the source of `5f4effd57`). The
  lints run inside the query `analysis` (`rustc_interface/src/passes.rs`), before `after_analysis`
  hands the program to the interpreter, so this needs no second run of the compiler. The data travel
  with the verdict and belong to the prepared state and its `version`: a request that reuses or
  shares a preparation gets the same data without a second analysis, and `evaluate`, which has no
  prepared state, gives them without a version. At most 1,000 per preparation, then `truncated`. A
  file inside the served folder is named relative to it, a file outside with a placeholder:
  `<toolchain>` for the sources of the standard library, `<cache>`, `<copy>` and `<cargo-home>` as in
  the messages of cargo since 0.1.15, and `<outside>` for any other, such as the source of a
  dependency of the tests, which comes from a folder of the repository. Two findings of the work
  stay as they are: the compiler of Rusterpret names types with their full paths
  (`std::string::String`) where `rustc` shortens them, because Rusterpret's callbacks do not set
  `trimmed_def_paths` as the callbacks of the `rustc` driver do (the test compares with
  `rustc -Z trim-diagnostic-paths=no`), and the order of diagnostics of different functions can
  change from one run of the compiler to the next, natively as well (one of six runs of `rustc`
  differed), so the test compares them as sets, and the order within one function by line. For an
  error inside a macro of another crate the data take the primary span as the compiler gives it,
  inside the macro, as `rustc --error-format=json` does, while the text emitter moves it to the
  place of the call (`fix_multispans_in_extern_macros_and_render_macro_backtrace`).
- **Since 0.1.16 the analysis writes no file.** For a type too long for a line the compiler wrote the
  whole type into `rusterpret_source.long-type-<hash>.txt` in the working folder of the analysis
  process (`TyCtxt::short_string`, `rustc_middle/src/ty/error.rs`, through `temp_path_for_diagnostic`),
  which is the served folder when the server starts there, also with the interface; 0.1.15 did so
  (finding B3). The analysis runs with `-Zwrite-long-types-to-disk=no`, so the diagnostic holds the
  whole type and no file is written. The analysis process starts with `RUSTC_ICE=0`: the hook that
  writes the report of a panic of the compiler is installed only by `rustc_driver::main`, which
  Rusterpret does not call, but the report of delayed bugs takes its path in `compiler_entrypoint`
  (`ice_path_with_config`, `rustc_driver_impl/src/lib.rs`), which Rusterpret calls, and that path is
  the working folder unless `RUSTC_ICE=0`. Read in the source, not provoked.
- **Since 0.1.16 the rule of the entry point reaches an agent before its first page**, as decided
  on 2026-12-04. The text of `Lowering::ENTRY` is one macro, `entry_rule!`, and the instructions of
  MCP, the prompt `new-page`, the descriptions of `describe` and `run` and `Frontend::SCOPE` are
  composed with it by `concat!`, so they cannot drift from the message of a 501. It says "integer
  types up to 64 bits", which is what `Lowering::shape` takes (`Lowering::WIDEST`); the first
  candidate said "integer types", and the review found `u128` and `i128` refused (finding B2). `&str`
  and `Option<&str>` are taken without `mut` only, because the rule says `&str` and no test shows
  that a change of the argument works as natively. A test walks every edge of the rule. Like `wire!`, the macro is no function:
  it holds a text that `concat!` needs as a literal, as `diagnostics_schema!` holds the schema of the
  diagnostics that the output schemas of `describe` and of `run`, `get` and `evaluate` share. A test
  takes the rule from the message of a 501 and finds it in all of them through the HTTP API, MCP
  over HTTP and MCP over standard input. The skill of the plugin does not repeat it.
- The answers of the operations of the interface to the edge cases of a path are those of 0.1.11,
  where its check by path gave them: a path that passes a link that leads nowhere is refused with
  403, a file in the place of a folder is a missing file (404) for `read`, `move` and `remove`, and
  `move` looks at its source, then at its target, then whether the source exists. The table in
  `Operations::REFUSALS` in the tests holds them.
- An address that names a file without an extension is answered by a program of the same name when
  there is one (0.1.12), as one that names an `.html` file next to a program: the address belongs to
  the page, and a file the page writes must not take it away.
- A page stores data with the standard library, not with a store of Rusterpret's own (0.1.6). A
  store of its own would keep a page from compiling natively, and every page of the tests is
  compared with the same file built by `rustc`. The interpreter answers the calls `std::fs` makes
  to the C library, with a table of open files for every request. A page reaches only the files
  below the served folder, and while the interface for programs is on, only those the interface
  reaches. A path out of these ends the request with 501: an error value there would be a result
  native Rust does not give.
- Since 2026-11-29 a new minor number needs the owner's explicit approval. The developer had given
  0.1.0 after the proof of the arithmetic series without asking, as the rule of 2026-11-28 allowed.
  The owner called the jump from 0.0.3 wrong: he had expected 0.0.4. A published number cannot be
  taken back, so 0.1.0 stays. From 0.1.1 on every release takes the next patch number, without a
  gap, whatever it contains. A proof that a series has passed is recorded in the table "State of
  the series" and changes no number by itself.
- After every successful 0.0.x the version is published on GitHub and crates.io. Until 0.0.2 the owner
  approved every version. On the evening of 2026-11-28 the owner lifted that: the developer commits,
  tags, pushes and publishes without asking, as soon as the release procedure below is complete, and
  never before. A version on crates.io cannot be replaced, so no step of the procedure is skipped.
- Every version brings measurements of its own: only numbers that were measured, with the machine, its
  load, the number of runs, the median and the 95th percentile, also when they are worse than before.
  Nothing is claimed that no test or recorded run shows.
- The playground (`rusterpret playground`, begun on 2026-12-04, see
  [Playground of 2026-12-04](#playground-of-2026-12-04-a-session-behind-a-link-before-the-other-open-orders))
  is a further command of the one program. What is decided so far:
  - **A session is a process of its own that speaks MCP over standard input:** `rusterpret mcp`
    over a folder of its own, started by the playground, which calls its operations with
    `tools/call`. The other choice was a server with a port and a token for every session. Standard
    input needs no port and no token, the session ends when the playground does, because its input
    closes, and what crosses the border is one pair of byte streams, which a child process and a
    connection over vsock both are. A session answers one call at a time.
  - **The playground builds every answer itself.** Of a session it takes data: the result of an
    operation. It passes on the status, the body, a media type from the list `MediaType::NAMED`
    and seven headers by name (`Playground::PASSED`), a `Location` only when it is a path on the
    session. A session that was taken over can therefore not send a header or a script to the
    origin of the application.
  - **A visitor is a token in a header.** `POST /.rusterpret/playground/session` opens a session
    and returns its token, `POST /.rusterpret/playground/reset` ends it and opens a fresh one. The
    page keeps the token in the session storage of its tab and sends it as
    `Authorization: Bearer`. There is no cookie, so no request can carry the session without
    knowing it, and a second tab is a second visitor.
  - **The operations of a session are the interface that exists.** With the token,
    `/.rusterpret/api/<operation>` of the playground answers as the HTTP API of a server does,
    with the same arguments, results and kinds of errors, and the page of the playground itself
    uses `read`, `write` and `describe` that way. `/.rusterpret/mcp` speaks MCP over HTTP for the
    session. For that `Mcp` no longer holds a server: it holds a `Desk`, which answers an
    operation and names the served folder, and a server and a session are each one.
  - **A session is idle from the end of its last call,** and a session that is working is not
    idle, so a call that runs longer than the idle time does not end its own session.
  - **The page builds nothing on the history of the tab.** A preview gets a fresh frame for every
    address, because a frame that is given a new address adds an entry to the history, and a
    dialog adds no entry. The page a visitor writes navigates its frame as it likes, so an entry
    of the application could be taken by a step back that was meant for another one (see the
    changelog of the next version and `research/2026-12-04-playground/probe.txt`). The back
    gesture that closes a dialog, which the page had from the files it started from, is gone.
  - **A preview is named by a key of its own,** not by the token:
    `/.rusterpret/preview/<key>/<address of the page>`. The playground asks the session with `get`,
    and with `run` and `form` for a form. Every answer of the door of the previews carries
    `Content-Security-Policy: sandbox allow-forms allow-scripts`, so the browser gives the
    document an origin of its own, whichever address it was loaded from. That holds for an answer
    to a request the server could not read as well (a form of more than 64 KiB, a head that is too
    large, malformed or late), which is made where the connection is read: it goes through
    `Playground::unread`, which knows the door. At one address the door is decided by the path, as
    far as the request line arrived (`Request::aimed`), so a path below the prefix gets the
    sandbox and every other path the policies of the application.
  - **Two origins, or one address.** By default the previews are served on a second port, a
    second origin, and the port of the application answers no preview and the port of the
    previews nothing else. `--one-address` serves both on one port, for a place that gives a port
    one address only, such as a tunnel or a proxy. Then only the sandbox keeps a preview apart from
    the application, and the playground says so when it starts.
  - **A page in a preview links relatively.** The preview lies below a prefix, so `href="/x"`
    leaves it. The playground rewrites a `Location` the page answers with, and nothing in a body.
    A host name for every session would let a page link as it likes. It needs a wildcard name and
    certificate, so it is decided together with the host.
  - **Which requests the application answers.** `Host` has to be `127.0.0.1` or `localhost` with
    the port, or a name given with `--host`. A request that changes something or uses a session
    must also name no foreign `Origin`: none, one of these names, or any origin when the browser
    itself says the request is same-origin (`Sec-Fetch-Site: same-origin`), which is what a
    proxy that rewrites `Host` leaves of the visitor's address. A preview is answered by its key
    alone, because a sandboxed document has no origin to name.
  - **Limits of the playground:** the number of sessions (`--sessions`, 8), the end of a session
    after a time without a request (`--idle`, 600 seconds), after its longest lifetime
    (`--lifetime`, 3,600 seconds, also while it is used) and when a call to it takes longer than
    `--call-limit` (120 seconds, which is more than an analysis and a wait for a lock may take
    together). To end a session the playground kills its process and closes its connection
    itself, so a session that keeps its end open cannot keep a request waiting. One keeper
    thread ends sessions. It sleeps until the earliest deadline it knows and never longer than the
    call limit, because a call that begins while it sleeps sets a deadline no earlier than that
    and wakes nobody. The page that finds its session ended says so and names no reason: it only
    sees 401, and the reason is in the log of the playground. The folders of
    the sessions lie in one folder in the temporary folder, named after the port, which the
    playground empties when it starts.
  - **The only border that has run is `Border::Local`, which is none:** a session is a process of
    the user who started the playground. The playground binds to `127.0.0.1` and has no option
    for another address.
  - **The second border is written and has not run in a virtual machine.** With `--machine`,
    `--kernel` and `--image` (and `--memory`, `--processors`) `Border::Machine` starts one
    Firecracker for every session from a plan it writes (`Hull::plan`): the kernel, the image as
    a read-only root device, the size of the memory, the number of processors, a vsock device
    and no network interface. It reaches the session by connecting to the Unix socket of the
    machine and sending `CONNECT 1024`, as the documents of Firecracker 1.18.0 describe it, and
    tries again every 20 ms for at most 30 seconds, because a machine that starts offers nothing
    to wait on. It names the socket through `/proc/self/fd/<folder>/session.sock`, since the path
    of a session's folder is longer than the address of a socket may be, which makes this border
    one for Linux. A test starts a session behind a stand-in for the machine that was written
    from the same documents. It shows that the plan, the connection and the end fit together,
    and not that Firecracker does what its documents say.
  - **The first process of the guest gives the connection itself to the session,** as its
    standard input and output, and copies nothing. `std::io::copy` between a socket and a pipe
    uses `splice` on Linux, and on the Linux machine (kernel 7.0.0-44) a reader of such a pipe got
    nothing while the copy waited for more from the socket
    (`research/2026-12-04-playground/splice/`).
  - **The image is built by `guest/image.py`** from the program, the libraries `ldd` names for
    it, the sources of the standard library and the prepared library, after the program has run
    once with the staged cache: then the kept library functions of exactly this program are in
    the image, and a session has nothing to write there. On the Linux machine 559 MB of files
    became an image of 167 MB (squashfs, zstd) in 12 seconds.
- **The dependencies of a project are prepared by cargo, offline, and no code of them runs
  natively** (decided on 2026-12-04 for the first external crate, and rebuilt the same evening after
  an independent review of `ca998c4` found that checks of the text of `Cargo.toml` and `Cargo.lock`
  could be got round). A folder with a `Cargo.toml` is a project. Its dependencies are prepared when
  the server starts, after the port is opened and before the first request is answered, as the
  standard library is. After a change of `Cargo.toml`, `Cargo.lock` or a configuration file of
  cargo, the next request waits for the preparation within the limit of an analysis
  (`--analysis-limit`); at the limit it gets a 503 with the reason, and the preparation goes on for
  the next request. The preparation writes a line to the log, `describe` names its state, and its
  time is measured apart from requests. No decision about safety rests on Rusterpret's own reading
  of TOML; what counts is what cargo itself reports, and what cargo cannot report is forced from
  outside. Sources: cargo `ede6cefea9731cb595942338824c2f9a610b8189`, the cargo of the pinned
  toolchain, and its compiler `5f4effd57`.
  - **One copy of the bytes.** Rusterpret reads `Cargo.toml` and `Cargo.lock` once, and `cargo
    metadata` and `cargo check` read a private copy of exactly those bytes in the cache folder,
    beside one empty file at the fixed path `src/lib.rs`, so that a package without `[lib]` still
    has a target; cargo needs no other file of the package for `metadata` and for checking its
    dependencies. No path that cargo or the manifest names is written into the copy, and every path
    written there is checked to be made of plain names (`Scratch::lay`): `d5ff16a` laid stand-ins at
    the paths of the targets that `cargo metadata` named, and since cargo keeps a leading `..` in
    such a path (`crates/cargo-util/src/paths.rs:86-116`, `src/workspace/parser/targets.rs:232`), a
    manifest written through the interface made it empty or create any file the user may write. The
    mark of the result is taken from the same bytes. `cargo metadata` of the served folder runs
    before, for its refusals with names only. At most one cargo runs for a project: a newer state
    stops the process group of an older run, whose result is discarded. Before, the check of the
    graph read other bytes than `cargo check`, and a manifest written in between by the interface or
    by a page was built unchecked.
  - **No network.** Every call of cargo runs with `--frozen`. A source that is missing from the
    cargo home is answered with the advice to run `cargo fetch`; Rusterpret downloads nothing. With
    `--locked` alone, `cargo metadata` fetched a source from git and an index of another registry
    before the lockfile was compared (`src/ops/resolve.rs:351-370`).
  - **Unstable features.** Every call starts with `-Zallow-features=`. Cargo then refuses every
    unstable `cargo-features` of a manifest in every spelling, because it compares the parsed name
    (`src/workspace/features.rs:697`), and every `-Z` of the command line (`:1341`), and passes the
    empty list on to rustc (`src/compiler/mod.rs:1291`). It does not reach the table `[unstable]` of
    a configuration or `CARGO_UNSTABLE_*`, which cargo reads as a whole (`src/context/mod.rs:969`).
    So every call sets with `--config` to false: `codegen-backend`, `profile-rustflags`,
    `host-config`, `target-applies-to-host`, `bindeps`, `dual-proc-macros`, `json-target-spec`,
    `panic-immediate-abort`, `public-dependency`, `section-timings`, `hint-min-opt-level`,
    `profile-hint-mostly-unused` and `unstable-options`. While the interface is on, `cargo config
    get unstable` comes first, and an entry that is not true or false, such as `build-std`, is
    refused. Why these: the `codegen-backend` and the `rustflags` of a profile reach rustc in every
    mode, `check` included (`src/compiler/mod.rs:1390`, `:1444`, `:1483`), and rustc loads a backend
    named by a file when the session starts, before anything is emitted
    (`rustc_interface/src/interface.rs:425`, `rustc_interface/src/util.rs:412`); `[host]` and
    `target-applies-to-host` give host units another linker (`src/context/target.rs:84`,
    `src/compiler/mod.rs:2012`); a JSON target specification can name a codegen backend
    (`rustc_target/src/spec/json.rs:187`), so `RUST_TARGET_PATH` points to an empty folder of
    Rusterpret's, and rustc does not search the copy for one.
  - **What is built is what cargo plans.** Before `cargo check`, `cargo check --unit-graph` on the
    same copy lists every unit it would build, and ends before anything is compiled
    (`src/ops/cargo_compile/mod.rs:201-204`). A unit that runs a build script, a procedural macro, a
    unit for the machine itself and a source other than crates.io are refused. `--unit-graph` needs
    `-Zunstable-options`, which `-Zallow-features=unstable-options` admits for that call; no
    cargo-feature has that name (`src/workspace/features.rs:633`). The graph of `cargo metadata`
    gives the same refusals with names, and path dependencies, sources from git or another registry,
    a package replaced by a folder, a workspace of a folder above and other members of the
    workspace.
  - **Two more layers.** `RUSTC_WRAPPER` and `RUSTC_WORKSPACE_WRAPPER` are set empty, which beats a
    wrapper of a configuration (`src/context/mod.rs:1489`,
    `crates/cargo-util/src/process_builder.rs:611`); `cargo metadata` would otherwise run one
    already. The linker of the host is a program that does not exist, so that no build script and no
    procedural macro can be linked even if a check missed one. While the interface is on, cargo gets
    no environment but `PATH`, `HOME` and `TMPDIR`.
  - **Whom it trusts.** Without the interface, Rusterpret prepares the dependencies on the same
    trust as the developer's own `cargo build`: their environment and their configuration. With the
    interface, it guards against what a program or a page can write, which is the files without a
    dot in the served folder. A configuration of the developer can still set `[env]`, `[patch]`,
    `[source]`, `paths`, `include` and `build-dir` for the preparation of the dependencies (`[env]`
    does not reach the analysis of a page, see [Open work](#open-work)), a field of `[unstable]` that is not in the list
    above, and the linker of the host through `[unstable] host-config` while the interface is off;
    that is the developer's own environment.
  - **The cache and the answers.** While the interface is on, the server does not start when its
    cache folder lies inside the served folder or the served folder inside the cache folder, where a
    program could change the copy or a `.rmeta`. The comparison takes the paths with their links
    resolved. One exception, decided by the coordinator on 2026-12-04, because the plugin starts
    `rusterpret mcp` in the folder of the project and Claude Code may be opened in the home folder:
    a cache folder inside the served folder is taken when the first name below the served folder
    starts with a dot, as `~/.cache/rusterpret` when `~` is served. Neither the interface nor a page
    reaches a path with such a name (`Files::admitted`, and `move`), and no folder without a dot
    lies before it that a program could move away and replace. The first name is that of the path
    with its links resolved (`Library::resolved`): a link `.linked` to a visible folder is refused,
    and so is `.cache/../visible`. Where a link on the way leads to nothing yet, or `..` follows a
    folder that does not exist yet, where the cache folder ends cannot be told before it exists, and
    the start is refused before anything is made. The check looks twice at the path: it resolves the
    part that exists and then looks whether the first missing part is really missing, which tells a
    link to nothing. Until `cd608a3` a folder that another server made between the two looks was
    taken for such a link, and that start ended with exit code 2 and advice about links;
    `testctl.py full` met it on 2026-12-04 in a fresh copy, where every test starts on an empty
    cache. Now the check resolves again when the part is there at the second look, at most once per
    part of the path and once more. A path that still changes at the last look ends the start with
    exit code 1 and the advice to start again. No test reaches that sentence, and with servers that
    only start it cannot arise: every look gets at least one part of the path further, and the bound
    lies above the depth of the path. It is there for a folder that is deleted meanwhile. Since
    `5f3eec3` the cache folder that was checked is the one that is used (decided by the coordinator
    on 2026-12-05, after the review's case S1): once the check passes, the start makes the folder,
    resolves its path once and uses only that path (`Library::settled`), for the library, the kept
    functions, the copies, the message of cargo, the placeholders, the analysis processes and the
    sessions of a playground. Always, also without the interface, so that there is one path and not
    two cases. Before, the check decided by where the path led, and the cache was used by the path
    as it was written: with `RUSTERPRET_CACHE` written through a visible folder of the served
    folder, a page moved that folder away, put another in its place, and the interface read the
    message of cargo there. With the interface on, the written path may also lead through no entry
    in the visible part of the served folder, the served folder itself excepted
    (`Library::passage`), because a program could otherwise decide where the next start puts the
    cache; the message names the entry and the folder the path leads to. Until `7d48808` the check
    resolved every written part in one step and did not see the stations between a link and where it
    leads, so a link outside the served folder that led to a link in a visible folder passed (the
    review's cases N1 and N2); now it unfolds every link by hand, an absolute target from the root
    and a relative one from the folder of the link, and looks at every station. After 40 links one
    more ends the start with exit code 2 and a sentence about links that lead to each other. An
    error of the system at a look, such as a file on the way or a folder without permission, is
    reported as that error, with exit code 1. Once the check passes, the start makes the cache
    folder and compares again (both decided by the coordinator on 2026-12-04 at 22:05). No test
    fails without the second comparison, which guards only against a change between the check and
    the making; no part of the path of the cache can be written by the interface or a page. No case
    of the review forces it either. A cache below `work/.cache` and `~/Library/Caches/rusterpret` on
    macOS stay refused, and so does the served folder inside the cache folder. When cargo fails on
    the copy and a folder above it holds a `Cargo.toml`, the answer says that the cache folder lies
    inside a Cargo project, because cargo may take the copy as a member of that workspace. While the
    interface is on, an answer and the log that the operation `log` gives out name the cache folder,
    the copy and the cargo home by `<cache>`, `<copy>` and `<cargo-home>`; the terminal of the
    developer keeps the paths (`Journal::parted`). While the interface is on, the message of cargo
    reaches neither the answer nor the log, which the operation `log` gives out: cargo reads the
    `Cargo.toml` of every path a path dependency or `package.workspace` names before Rusterpret can
    refuse it, and when that file is not valid TOML its message quotes a line of it, which let a
    program read a line of any file named `Cargo.toml` the user may read. The answer and the log
    name the kind of the failure (a lockfile that does not fit, an unstable feature of cargo, a
    source missing offline, a manifest that cannot be read, a workspace around the copy), the advice
    and the file in the cache folder that holds the message (`message-of-cargo.txt`). A refusal
    names no package whose source is a path outside the served folder, also not its build script,
    its procedural macro or the members of a workspace, because the name and the version come from
    that outside file; the source of a package is checked before its targets. The place of a package
    is resolved before it is compared with the served folder (`Graph::read`, since `5f3eec3`), so a
    path dependency through a link that leads outside names nothing either; a place that cannot be
    resolved counts as outside. Since `7d48808`, while the interface is on, a finding about a path
    dependency names no package inside the served folder either, because a folder can be swapped
    between the run of cargo and the comparison (decided by the coordinator on 2026-12-05): inside
    it says "a path dependency: a local library is not supported yet", outside the general sentence.
    Without the interface a dependency inside is named as before. What stays is an oracle, and it is
    named in the README: the kind of the failure tells a program whether a path it chose holds a
    `Cargo.toml` cargo can read, one it cannot read, or none. A page without a `Cargo.toml` was
    never open this way: the compiler sees no file outside the folder while the interface is on
    (`a_page_reads_nothing_outside_the_served_folder_while_the_interface_is_on`).
  - **Which layer holds what, checked by builds with a layer left out**
    (`research/2026-12-04-first-crate/review/layers-*.txt`): without the check of crates.io as the
    source, a dependency from git that the cargo home already holds is served; without the refusals
    of the graph of `cargo metadata`, `cargo check --unit-graph` alone refuses a build script, a
    procedural macro and git with 501 and no native code runs; a `build-std` of a configuration
    never reaches the plan of units, because cargo itself refuses the `cargo-features` of the
    manifest of the standard library under `-Zallow-features=`. So `cargo check --unit-graph` is a
    second layer under the graph of `cargo metadata`, as the linker is under both; no case was found
    that only the plan of units sees.
  - Build scripts and procedural macros come later as a step of their own, named as native
    execution. A session of the playground prepares no dependencies, and a `Cargo.toml` in a session
    is answered as not supported there.
- **Local libraries (0.1.17).** A library of the project that its `Cargo.toml` names with a
  relative `path` below the served folder is compiled by the analysis process itself, not by
  `cargo check` (way 2 of `research/2026-12-05-local-library/probe.txt`, decided by the coordinator
  on 2026-12-05). Cargo plans it: edition, features, profile and dependencies come from
  `cargo check --unit-graph` on the private copy, and a test compares the arguments with those of
  `cargo check -v`. Way 1 would have run the old translation of a changed body (finding A: cargo
  names a path package by its place) and would have missed a file whose time went back (finding
  B).
  - **A new name for every compile.** The `-C metadata` of a local library is a random value of the
    analysis process and a counter, never reused, so a symbol name never stands for two contents.
    The first candidate derived it from the files read the time before, which is a prediction:
    the independent review found a module taken in, out and in again with another body that ran
    in its old form. Whether a library is compiled again is decided by `Sources::unchanged` over
    the files the compiler read and the ones it looked for in vain, as for a page.
  - **Nothing of a local library is kept.** Its functions and statics, and functions of other
    crates instantiated with its types, are translated with the page and not kept in the stock of
    the analysis process or the holdings of the server. The coordinator first asked to drop the
    entries of the previous name; the stock is a list whose entries refer to each other by index,
    so they cannot be dropped from its middle, and not keeping them needs no bookkeeping. A
    changed library therefore costs a translation of what the page uses of it, and the stock does
    not grow with the changes. It is the mechanism that has always kept the code of the page out
    of the stock.
  - **Two layers, each enough alone in the cases of the tests**
    (`research/2026-12-05-local-library/results/mutations-f1.txt`): with nothing kept and the old
    name, every answer is right; with libraries kept and the new name, every answer is right and
    only the count of kept functions fails; with both gone, all five tests fail. The new name is
    the safeguard for the case that the rule of what is kept (`Lowering::pure`, `Lowering::own`)
    overlooks a form: a type of a library deep in the arguments of a foreign function, a closure,
    drop glue, a vtable, a static, `track_caller`. A case found there narrows the rule and becomes
    a test.
  - **Each layer has a test that runs it alone.** The delta review took the rule for type
    arguments back to `is_local` and all tests stayed green, because the new name hid the loss.
    A switch of the tests fixes the name of a local library: it acts only with `RUSTERPRET_GATE`
    and `RUSTERPRET_GATE_FIXED`, the way of the gates, and gives every library the name `fixed`.
    The thirteen pages of the delta review (`tests/lab/`) run against `cargo run` over the states
    of their library, once with a new name at every compile and once with the fixed name: six
    states in `quick`, all eleven in `full`. The matrix
    (`research/2026-12-05-local-library/results/mutations-delta2.txt`): the rule for type
    arguments taken back fails both runs, the run with the new name as well, because a function
    kept by the wrong rule breaks the first preparation of a page with closures; the old way of
    naming alone fails neither run; both together fail both.
  - **The compile of a library a library uses is compared by its number.** `Crafted` keeps for
    each local library a library uses the number of its compile, and a library is taken over only
    when those numbers are the same. Until now this hung on the new name of the file in
    `--extern`, so on the mark alone; with the fixed name a test changes an inner library three
    times under an outer one.
  - **What a compile gives comes with a library taken over.** `Crafted` keeps the text and the
    entries of the messages of the compile, and taking a library over prints the text and adds the
    entries as the compile did. The limits of the diagnostics, 1,000 entries and 128 KiB of JSON,
    hold for the page and its libraries together: each compile counts in a list of its own, and the
    list of the answer takes from it what the sum allows.
  - **A property of the whole program is asked of every crate.** Whether the program has a global
    allocator is answered by `has_global_allocator` of the page's crate and of every crate in
    `tcx.crates(())`, as `inject_allocator_crate` of the pinned compiler asks it
    (`rustc_metadata/src/creader.rs`, from line 1174). There is no other way to the functions of
    an allocator in another crate than walking the definitions of that crate
    (`CStore::num_def_ids_untracked`, which its comment calls the only public way to traverse all
    definitions of a non-local crate, `rustc_metadata/src/rmeta/decoder/cstore_impl.rs` line 678):
    the list of exported symbols, the usual way, is empty for a crate compiled without code
    generation (`exported_non_generic_symbols` returns nothing unless `should_codegen()`,
    `rustc_codegen_ssa/src/back/symbol_export.rs` line 56), and cargo checks every crate with
    `--emit=metadata`. Two allocators, or an `#[alloc_error_handler]` beside the one of the
    standard library (`std/src/alloc.rs` line 441), give the error with the words of the compiler:
    its types of these errors are `pub(crate)` (`rustc_metadata/src/diagnostics.rs`), and the
    compiler raises them only in a session that links, because `inject_allocator_crate` returns
    early when every crate type is `rlib` (line 1210), and a page is compiled as a library.
  - **What the loader runs is refused.** A static with a `link_section` whose content the loader
    of the system runs is answered with 501 when the page is prepared, decided by the coordinator
    on 2026-12-05 because the answer was silently wrong. The compiler is asked for the attribute,
    for the page through its items and for every crate outside the toolchain through its
    definitions, as for the allocator; the crates of the toolchain, those loaded from its library
    folder, are left out, because the standard library puts a function into `.init_array` itself
    (`std/src/env.rs`). The list was tried against `cargo run` of the pinned toolchain, whose linker
    is `rust-lld` (`linker-flavor` `gnu-lld-cc` in its target): `.preinit_array` runs, `.init_array`
    and `.fini_array` run with and without a suffix `.<n>`, and `.ctors`, `.dtors`,
    `.preinit_array.<n>` and `.init_arrayx` do not. The default script of GNU ld on the machine
    would put `.ctors` and `.dtors` into the arrays as well (`ld --verbose`); a project that links
    with it is not the case of the toolchain, and the analysis follows the toolchain. The names for
    macOS, `__mod_init_func` and `__mod_term_func` as the section of a `link_section`, come from the
    coordinator's decision; their source, the Mach-O support of LLVM, is not in the sources of the
    toolchain on this machine, and no Mac has checked them yet.
  - **Assembly and fixed symbol names are refused, their text is not read.** Decided by the
    coordinator on 2026-12-05 after the delta review found a `global_asm!` and a naked function
    that put a function into `.init_array`. A `global_asm!`, a naked function, an `asm!` in any
    function and any function or static with a symbol name of its own (`#[no_mangle]`,
    `#[export_name]`) in a crate outside the toolchain are answered with 501 when the page is
    prepared. All of it is read from the compiler and also visible for other crates: the encoder
    writes the kind of every definition (`encode_def_ids`, `rustc_metadata/src/rmeta/encoder.rs`
    line 1486), so `DefKind::GlobalAsm` comes with it, and `codegen_fn_attrs` for every kind with
    `has_codegen_attrs` (line 1538), which holds `NAKED` and the symbol name; `#[no_mangle]` sets
    that name to the name of the item (`rustc_codegen_ssa/src/codegen_attrs.rs` line 97). The
    place of a definition (`def_span`) is not written for every kind, the delta round crashed on
    the one of a `global_asm!` of a library, so a position is asked only for the page's own
    definitions. Inline assembly is found in the MIR of each function, whether anything calls it
    or not, because the compiler assembles the text of every function it compiles. No list of
    platform symbols decides for the names: it would differ for each platform and C library.
  - **A native library is allowed only when the toolchain names it as well.** A library named with
    `#[link(name = …)]` by the page or a crate outside the toolchain is answered with 501 unless a
    crate of the toolchain names the same library in the same run, read from `native_libraries` of
    the compiler for both (coordinator, 2026-12-05). Natively the loader loads the library and runs
    its initializers; a library the standard library links anyway changes nothing. The toolchain of
    this version names `gcc_s`, `util`, `rt`, `pthread`, `m`, `dl` and `c` on Linux, the six of the
    crate `libc` among them. Allowed is the name with the kind the toolchain uses, no kind or
    `dylib`, on Apple `framework` when the toolchain names the same framework, and without a
    modifier (`NativeLib::has_modifiers`); a static library, `raw-dylib`, `link-arg` and any
    modifier are refused with name and kind, because natively they change what is linked (the
    delta review found `kind = "static"` for `c`, which natively does not link at all).
  - **The check of a crate is kept under its crate hash.** The checks above walk every definition
    of every crate outside the toolchain and ask the MIR of each function; at every preparation
    that cost 30 ms for a page with `pxfm` (`results/check-without-cache.txt`). The analysis
    process keeps the findings of each crate under `crate_hash`, the hash the compiler gives the
    metadata of a crate, so a crate from crates.io is checked once per analysis process and a local
    library at every compile, because each compile changes its hash; entries of crates no longer in
    the program are dropped. The page itself is checked at every preparation. A test holds a
    finding that appears in a library and goes again, and the mutation of a fixed key fails it.
  - **A function of the allocator written by hand.** A page that defines `__rust_alloc` itself under
    `#![feature(rustc_attrs)]` and `#[rustc_std_internal_symbol]` counts as having an allocator for
    the compiler (`inject_allocator_crate` looks for that name with that attribute), and does not
    link natively, because the shim of the allocator defines the same symbol, and `__rust_dealloc`
    alone is a duplicate symbol for the linker. Every function or static with the flag
    `RUSTC_STD_INTERNAL_SYMBOL` in a crate outside the toolchain is therefore answered with 501,
    unless it comes from the expansion of `#[global_allocator]`: that macro makes its four
    functions with exactly this attribute (`rustc_builtin_macros/src/global_allocator.rs` line
    114) and gives them the span of the static with the context of its own expansion
    (`ecx.with_def_site_ctxt(item.span)`, line 49), so the analysis asks the outer expansion of
    the span for an attribute macro named `global_allocator`. The check sits in the same pass over
    the definitions as the symbol names.
  - **The reader of files answers as the compiler's.** Whether a file exists is answered as
    `RealFileLoader::file_exists` answers it, `path.exists()`, which a folder answers with yes, and
    a path that exists but cannot be read is recorded with a mark of its own, so that the folder
    going away prepares the page again. Behind the wall the same question goes through it.
  - **The folders whose sources may be shown stand in the comparison.** A test changes only the
    folder of a directory source, with the same packages and so the same arguments of the library,
    and the library is compiled again only because of that comparison.
  - **Every answer about a file counts.** A file the compiler only asked for and found is one of
    the sources too, so the error `E0761` of a module found twice goes when one of the two files
    goes. The file loader of the pinned compiler (`FileLoader` in `rustc_span/src/source_map.rs`)
    gives three answers about a file, whether it exists, its text and its bytes, and each of the
    three is recorded with the content or the absence it saw. Since the name of a library no
    longer says anything about its content, `Sources::unchanged` alone decides whether a page or a
    library is compiled again.
  - **Two rules the delta review of 2026-12-05 gave.** A verdict, a result and a diagnostic alike,
    carries every file it depends on: the sources of every library compiled up to it and of the
    page as far as read. The first candidate carried only the files of the library that failed, so
    the diagnostic of an outer library stayed when only the inner one was corrected. And a
    compiled library is taken over only when everything that goes into its result is the same:
    its arguments with the files of the libraries it uses, the files it read, the names that lead
    to the 501 for the environment, and the folders from which sources of dependencies may be
    shown. With the wrapper of 0.1.20 the whole recorded environment joins the list. Every input of `Job` is asked
    whether it stands in the comparison or is fixed for the server.
  - **The unused dependency.** cargo passes `--force-warn=unused_crate_dependencies` with
    `--json=unused-externs-silent`, under which the compiler reports nothing for the lint. The
    analysis caps the lint at `allow` in the configuration of the compiler instead, for pages and
    libraries alike, because the text emitter cannot take the JSON setting.
  - **The page is a unit of the plan too.** Its `--cfg`, `--check-cfg`, `-C overflow-checks`,
    `-C debug-assertions` and libraries from crates.io come from the unit of its package in
    `cargo check --unit-graph`, through the same function as a library's; for that the copy for
    cargo holds an empty file at the library target of the page's package, which must lie inside
    its folder. `panic = "abort"` is refused with 501 for both, because no test shows that the
    interpreter ends a panic as natively without unwinding.
  - **What 0.1.17 does not take from cargo yet,** decided on 2026-12-05: `[lints]`, the rustflags
    of a configuration and of the environment, which are silently left out, and the environment
    cargo sets for a package, also the variables of `[env]` of its configuration. A page or library
    that asks for such a variable gets 501 with its name; the names of `[env]` come from
    `cargo config get env`, not from reading the file. While the interface is on they are not
    asked for, and a name of `[env]` is absent as with `rustc` alone: the 501 would be an oracle
    that tells a program which names the configuration of the developer sets, a file it cannot
    read. 0.1.20 takes all three
    from cargo's own calls of the compiler, through Rusterpret as `RUSTC_WRAPPER` for every unit;
    the draft lies on the branch `cargo-calls`.
- **Local crates hardened (0.1.18),** after the checks of the debugger on `1e15ff8` on Linux and
  on a Mac on 2026-12-15. The rule of the acceptance: a supported case gives the result of
  `cargo run`, and a case that is not supported gives 501 with its reason, never a 200 with
  another value.
  - **Flags for the compiler are refused with their name.** 0.1.17 left the rustflags of a
    configuration and of the environment out, so `cfg!(fast)` after
    `rustflags = ["--cfg", "fast"]` answered `false` with 200 where `cargo run` prints `true`.
    Until the wrapper of 0.1.20 takes them from cargo's own calls, a project is refused with 501
    when `build.rustflags` or `target.<triple or cfg>.rustflags` is set in a configuration, or
    `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, `CARGO_BUILD_RUSTFLAGS` or
    `CARGO_TARGET_<TRIPLE>_RUSTFLAGS` in the environment of the server, and when `build.target`
    or `CARGO_BUILD_TARGET` names another target than the one Rusterpret prepares for. A table
    `target.<cfg>` is refused without evaluating its `cfg`, so it may refuse a project whose flags
    would not apply on this machine: loud, not wrong. The settings are read with one call
    `cargo config get`, which gives the whole configuration cargo merged, and the same answer
    gives the names of `[env]` and the table `unstable`, for which 0.1.17 made a call each.
    `profile.rustflags` needs `cargo-features`, which cargo itself refuses under
    `-Zallow-features=`. The refusal also holds while the interface is on, although it tells a
    program that a configuration it cannot read sets flags: a wrong value is the worse answer.
  - **Path dependencies are checked before cargo resolves anything.** The debugger's `strace` of
    0.1.17 showed that for a library reached through a link that leads outside, cargo had opened
    the `Cargo.toml` outside and looked at its `src/lib.rs` before Rusterpret refused: the first
    `cargo metadata` ran on the served folder itself. Now `Crates::traced` runs before it:
    `cargo metadata --no-deps` on a private copy of the manifest names the path dependencies
    without opening them (cargo `ede6cefea`, checked with `strace`), Rusterpret opens the
    manifest of each one itself, below the served folder and following no link (`Files::bound`,
    which also does not wait at a named pipe), lays it into the copy and asks again, until no new
    path appears. A path that leaves the folder, or a link on the way, is refused there, and the
    run under `strace` shows no file below the folder outside opened by any process; what is left
    is one `readlink` of that folder, with which Rusterpret tells a link inside from one that
    leads out. A manifest that names a workspace or a member outside is refused the same way.
    A package that `[patch]` or `[replace]` takes from a path is not among the dependencies
    `cargo metadata --no-deps` names, and cargo names these tables nowhere before it opens what
    they name. So a manifest that names `patch` or `replace` is refused after that first call, and
    a configuration that sets one of them (`cargo config get`) as well; 0.1.17 refused every such
    package from a folder already. This is the one place where Rusterpret looks into a manifest
    itself, against the rule that no decision about safety rests on its own reading of TOML, and
    it is built to err to the side of refusing. A first form looked for the word among all names
    and texts of the file and refused a dependency that is itself called `patch`; the coordinator
    asked for the tables. `Manifest::paths` takes the bytes apart into names, texts with their
    escapes resolved and the signs of the structure, follows the heads of the tables, dotted keys,
    inline tables and arrays, and gives every key with its whole path; values are skipped, not
    read. It runs after cargo has accepted the file as TOML, and a file it cannot follow is
    refused with that reason. Not closed: a `Cargo.toml` in a folder above
    the served one is read by cargo's own search for a workspace. That search is needed: natively
    a workspace above decides the profiles of the project, and the refusal "belongs to the
    workspace of" comes from it, so an empty `[workspace]` in the private copy would hide what
    `cargo run` uses (asked by the coordinator, 2026-12-15).
  - **A guard starts every call of cargo** (finding 1 of the independent review of `b1662c5` and
    its delta, coordinator, 2026-12-16). `paths` of a configuration joins `patch` and `replace`.
    And no process of cargo outlives the server: `/bin/sh` is the leader of a new process group,
    starts cargo in it and waits, in a subshell with the built-in `read`, on a pipe whose writing
    end the server holds; at its end it sends `kill -KILL 0`, to its own group. So the guard is
    there before cargo, no process is killed by a number that could be given out again, and no
    program of the `PATH` of the server runs. `Crates::stop` closes the pipe and calls no `kill`.
    The first form, a guard started after cargo that killed the group of cargo by its number, had
    both windows. The second form read the standard input in a background job, which a shell
    gives `/dev/null`, and killed cargo at once; the pipe is therefore passed on descriptor 3.
    The mutations are in `research/2026-12-15-0.1.18/guard/`.
  - **The server reads only regular files of cargo** (finding 2 of the delta review of `fbe5b2c`,
    coordinator, 2026-12-16; present since 0.1.15). `Crates::inputs` read `Cargo.toml`,
    `Cargo.lock` and the configuration files of cargo with `fs::read` at every request, so a
    named pipe in such a place held the server itself, where no limit acts. One method,
    `Crates::regular`, reads only what `metadata` calls a regular file, and `Crates::odd` runs
    before every call of cargo over the same places and the `Cargo.toml` of every folder above:
    what is neither a file nor a folder is refused with 501, with its path, or without it while
    the interface is on and the place lies outside the served folder. The `Cargo.toml` above and
    `Cargo.lock` stand in the mark by their kind, size and time, read with `metadata` alone. The
    race between the look and the read stays; the guard is for it. Not taken over: to end a
    cargo that waits when `--analysis-limit` runs out. A first preparation of large dependencies
    may take longer than the limit of 30 s, goes on for the next request as decided on
    2026-12-04, and would be started again at every request and never end; a cargo that hangs
    ends with the next state of the project or with the server.
  - **Long runs** (coordinator, 2026-12-16, after a measurement stood unnoticed for 16 hours):
    no run is started detached. A long run is a background command of the turn, whose end is
    reported, and the turn does not end while it runs. A measurement runs from a worktree of its
    own on a fixed commit, in which nothing is edited, because the benchmark builds before each
    run, and its note names that commit. After a break the first
    step is to look for one's own runs and processes.
  - **`[lints]` is refused with its name** (coordinator, 2026-12-15): the same reading, for a key that begins
    with `lints` or with `workspace.lints`, in the manifest of the page's package and of every local library that is compiled,
    because cargo reports the table in no output either. A table `[lints]` in a configuration is
    not read by the pinned cargo: with `dead_code = "deny"` there, `cargo check` gave the warning
    and no error. That was tried, not read from the source, which could not be fetched at the
    pinned commit on that day.
  - **A local library that nothing of the page uses is left alone.** A library only under
    `[dev-dependencies]`, or only under `[build-dependencies]` of a package without a build
    script, does not act on `cargo run`. 0.1.17 answered the first with 500, because the private
    copy did not hold its manifest, and the second with 501. Both now answer as natively: the
    manifest goes into the copy so that cargo can resolve, and the library is neither planned
    nor compiled. With a build script the 501 stays.
  - **A local library is treated like the page for `#![feature]`.** Decided by the coordinator on
    2026-12-15: the analysis process no longer compiles a local library with
    `-Zallow-features=`, so a feature of the pinned nightly works in it as it does natively and
    in a page. Crates from crates.io keep the rule of 0.1.15, because cargo checks them.
  - **A library named by an absolute path** below the served folder runs while the interface is
    off. While it is on it stays refused: the copy of the manifests names the real folder then,
    and cargo would read it apart from the bytes Rusterpret checked.
  - **`pthread` and `dl` on Apple.** Decided by the coordinator on 2026-12-15 after the run on a
    Mac: the system library of macOS carries both, so on an Apple target they are taken as if the
    toolchain named them. `util` stays refused there, a library of its own on a Mac, until a run
    shows a function of it. A call of a function of such a library is what it was, a 501 when it
    is reached.
- **0.1.19 writes `Cargo.lock` as `cargo run` does** (coordinator, 2026-12-16). When the lockfile
  does not fit `Cargo.toml`, or is missing, Rusterpret lets cargo resolve offline in its private
  copy of the manifests and writes the result beside `Cargo.toml`: after every refusal that comes
  before cargo, only when the bytes differ, through a temporary file in the served folder and a
  rename, never while a session of the playground asks, and `describe` names the file under
  `dependencies.written`. The test compares the file byte for byte with the one `cargo run
  --offline` writes in a twin of the project. When the lockfile needs the network the answer
  stays the loud one and no file appears. One protection has no test: when cargo leaves the
  lockfile as it is after the frozen call named it stale, nothing is written and the first
  report stays; that state could not be produced. The rule for the order has two halves
  (coordinator, 2026-12-16, after the review of `266200d`):
  - **Before the file is written** comes every refusal that keeps cargo from reading or writing
    outside the served folder or from starting a program: the sort and the size of the files of
    cargo, flags, `paths`, `include`, a way out of the folder, a workspace in a folder above
    (asked with `cargo metadata --no-deps`), a `Cargo.lock` that is a link (501) or may not be
    written or read (500, as natively).
  - **After it** may come a 501 for what Rusterpret cannot run yet (`[lints]`, a build script, a
    procedural macro). The lockfile stays, because `cargo run` writes it in that project as
    well, and it is not taken back: that would be a second race and a state cargo never makes.
  Rusterpret holds no lock of the package: it compares the file once more before the rename,
  and an editor that saves in between loses its change.
- **`--cargo-limit`** (coordinator, 2026-12-16): a call of cargo ends after 600 s unless the
  option sets another time. The requests that waited are told so, the result is not kept and the
  next request prepares again. `--analysis-limit` still ends only the wait of a request.
- **What stands in the place of a file of cargo** (coordinator, 2026-12-16). `Crates::sorted`
  gives every sort a mark of its own, with the error code: missing, a file, a special file, a
  folder, larger than 16 MiB, not readable, a link that leads nowhere or to itself. Every change
  between two sorts is a new state, so the removal of a folder is followed without a restart.
  The answers follow one rule with two halves:
  - **The project's own cargo.** Where native cargo fails as well (a folder in the place of a
    file, a syntax error, a file that cannot be read), the answer is 500 `diagnostic` with the
    path and cargo's reason, because `cargo run` of the page fails the same way. What cargo takes
    natively and Rusterpret does not support on purpose is 501 with the name and the reason: a
    named pipe or another special file, a file larger than 16 MiB, `include` in a configuration,
    `paths`, `[patch]` and `[replace]`, a directory source with what is no file. A cargo that
    fails for another reason or runs into a limit is 503.
  - **The preparation of the standard library.** Every obstacle in a configuration of cargo
    above the folder of the cache is 501 with the path and the reason, also a folder, a syntax
    error and a file that cannot be read: natively the page is not touched by it, only
    Rusterpret's own preparation cannot run. When the same file meets both ways, a project with
    a `Cargo.toml` answers by the first half.
- **The standard library does not depend on a configuration of cargo** (coordinator,
  2026-12-16, after a finding of the debugger on a Mac). cargo for the standard library runs in
  the folder of the cache and reads, as cargo always does, every `.cargo/config.toml` in a
  folder above it, which with the cache at its usual place is also `~/.cargo/config.toml`. Up
  to 0.1.18 a wrapper and a linker named there ran, a profile named there built another library,
  and a broken configuration ended the server before it listened. Since 0.1.19 that cargo runs
  behind the guard and Rusterpret reads those configurations first. Each key belongs to one of
  three groups:
  - **Overruled,** because a setting of higher rank is given with the call: `build.rustc-wrapper`
    and `build.rustc-workspace-wrapper` (emptied in the environment), `build.rustc`,
    `build.rustflags` and `target.*.rustflags` (`RUSTC` and `RUSTFLAGS` of the environment),
    `build.target` and `build.target-dir` (options of the call), `target.<host>.linker`
    (`CARGO_TARGET_<HOST>_LINKER=cc`), the keys of `profile.release` `opt-level`, `debug`,
    `debug-assertions`, `overflow-checks`, `lto`, `panic`, `incremental`, `codegen-units`,
    `strip` and `rpath` (`CARGO_PROFILE_RELEASE_*`, set to the values a release build has by
    itself), a switch of `[unstable]` that is true or false (set to false), and the source that
    replaces crates.io (a source of the name `rusterpret-std`, given with the call). The
    environment is emptied but for `PATH`, `HOME`, `TMPDIR`, `SDKROOT` and `DEVELOPER_DIR`, which
    the linker of the host needs to be found; the preparation is offline and from the toolchain,
    so no variable of a proxy, of rustup or of cargo is needed.
  - **Without effect on what is built:** `build.jobs`, `build.rustdoc`, `build.rustdocflags`,
    `build.incremental`, `build.dep-info-basedir`, `target.*.runner`,
    `profile.release.split-debuginfo`, profiles other than `release`, and the tables `alias`,
    `term`, `net`, `http`, `registries`, `registry`, `cargo-new`, `credential-alias`, `doc`,
    `future-incompat-report` and `install`, and a table of `source` under another name than
    `rusterpret-std`.
  - **Refused,** because nothing given with the call outranks it: every other key, among them
    `[env]`, `paths`, `[patch]`, `include`, a linker in a table `target.'cfg(..)'`, an override
    of a package or `build-override` in `profile.release`, a switch of `[unstable]` with another
    value than true or false, a table `source.rusterpret-std`, which could lead the source of the
    standard library elsewhere, and a configuration file that is no regular file or larger than
    16 MiB. The preparation is refused with the file or the key and the way out: take the
    setting away or set `RUSTERPRET_CACHE` to a folder with no configuration above it.
  Before anything is built, `cargo check --unit-graph` gives cargo's plan, and a package that
  would come from another place than the sources of the toolchain refuses the preparation; the
  source file of every unit and the two folders are resolved with `canonicalize` first, because
  cargo keeps a `..` of a configuration in the path. The criterion of the preparation
  (coordinator, 2026-12-17, after the review of `f4f4e5c`): it reads no file above the folder of
  the cache with an effect on what is built, and it writes nothing outside that folder. The
  helper project carries `[workspace]`, so the search of cargo for a workspace ends at it; before
  that a `Cargo.toml` above the cache could take it as a member, override the profile of a
  package and get a `Cargo.lock` written beside itself. The test compares the library and the
  list of the files above the cache. It is not shown with a trace of the calls of the system that
  no other file above the cache is read. Two limits stay: the configuration in Rusterpret's own
  cargo home below the cache is not looked at beforehand, and cargo reads the configuration three
  times, for the settings, the plan and the build, so a change between them is not noticed.
  The server listens all the same, every page answers with the reason, and the next request
  prepares again. The playground ends at its start with the reason and an exit code other than
  0: an operator should not open a service without a standard library to visitors. The test of
  the cold start prepares the library with each overruled setting and compares every file of it
  with the library of a run without a configuration. Against 0.1.18 the calls of rustc differ
  in two additions in all 31 units, `-C linker=cc` and `-C codegen-units=16`
  (`research/2026-12-16-0.1.19/units.txt`). A page that answers differently with the library of
  a foreign profile was looked for in 19 cases on 0.1.18 and not found
  (`effect-0.1.18.txt` there).
- **0.1.20: cargo's calls of the compiler go through Rusterpret** (coordinator, 2026-12-05 for
  0.1.18, moved by the owner's plan of 2026-12-15, joined with the code of 0.1.19 on 2026-12-17).
  `Crates::cargo` sets Rusterpret as `RUSTC_WRAPPER` (`Shim`), with the folder of the calls, the
  folder of the copy and the real folders of the project's own packages (`RUSTERPRET_CALLS`,
  `RUSTERPRET_CALLS_COPY`, `RUSTERPRET_CALLS_OWNED`). The rules of the acceptance (coordinator,
  2026-12-17):
  - **Every check before cargo stays before it, unchanged:** `odd`, `included`, `flagged` for
    `paths`, `[patch]`, `[replace]` and `include`, the size, the guard, the limit, and the cold
    start. The cargo that prepares the standard library is not wrapped: its wrappers stay emptied
    and its environment stays emptied.
  - **A refusal of 0.1.18 or 0.1.19 ends only where a test shows the result of `cargo run`.** What
    is not shown stays refused with its name and does not go into 0.1.20.
  - **The wrapper's two lists** (`Setting`). Taken over by the analysis (`TAKEN`, `TAKEN_CODEGEN`,
    `-O`): `--edition`, `--crate-name`, `--crate-type`, `--cfg`, `--check-cfg`, `--allow`, `--warn`,
    `--deny`, `--forbid`, `--force-warn`, `--cap-lints`, `--extern`, `-L`, and `-C` with
    `overflow-checks`, `debug-assertions`, `panic`, `opt-level`. Without effect on the analysis
    (`QUIET`, `QUIET_CODEGEN`, `QUIET_UNSTABLE`, `-g`, `--print`): `--error-format`, `--json`,
    `--color`, `--diagnostic-width`, `--emit`, `--out-dir`, `-o`, `--target`, `-C` with
    `embed-bitcode`, `debuginfo`, `metadata`, `extra-filename`, `incremental`, `linker`,
    `linker-flavor`, `link-arg`, `link-args`, `strip`, `split-debuginfo`, `codegen-units`, `rpath`,
    `lto`, `prefer-dynamic`, and `-Zallow-features=`. Every other setting ends the call before the
    compiler starts. The second list has to hold what cargo passes itself; it is no list of what a
    project may set.
  - **What a project may set is a shorter list** (`Crates::ACCEPTED`, `ACCEPTED_CODEGEN`), checked
    by `Crates::flagged` before cargo starts a compiler: `--cfg`, `--check-cfg`, `--allow`,
    `--warn`, `--deny`, `--forbid`, `--force-warn`, `--cap-lints`, `-C overflow-checks`, `-C
    debug-assertions`, from the four variables of the environment and from `build.rustflags` and
    `target.<triple or cfg>.rustflags`. Every other flag is 501 with the source and the flag. Flags
    that concern native code or programs (`-C linker`, `-C link-arg`, `-Z`, `--emit`, `-C
    codegen-units`, `-C target-cpu`, `-C panic`, `-C opt-level`) stay refused until a test shows
    their effect in the interpreter as natively. `-W` and `--force-warn` are on the list with the
    other lint levels; their own cases in the test of the accepted flags were added on 2026-12-17.
  - **While the interface is on, a flag in the environment of the server is refused,** because cargo
    runs there with `PATH`, `HOME` and `TMPDIR` only: the flag would not be applied, and the page
    would answer 200 with another value.
  - **A flag of the environment reaches no compiler before the refusal.** Before `flagged` only
    `cargo config get` runs, which starts no compiler; `cargo metadata` would start one with the
    flags, to learn about the target. The test
    `flags_in_the_environment_of_the_server_reach_no_compiler_before_they_are_refused` holds that.
  - **A deliberate difference from native:** `RUSTC`, `RUSTC_WRAPPER`, `RUSTC_WORKSPACE_WRAPPER` and
    `RUSTUP_TOOLCHAIN` in the environment of the server are overruled, with and without the
    interface alike: Rusterpret runs its own toolchain and stands as the wrapper itself, where
    `cargo run` would take the compiler or the toolchain they name. The answer is the one of
    `cargo run` without these variables (coordinator, 2026-12-17; the test
    `a_compiler_or_a_toolchain_named_in_the_environment_of_the_server_is_overruled_alike_with_and_without_the_interface`).
  - **Behind the interface every setting of cargo in the environment of the server is refused**
    (coordinator, 2026-12-17, after the independent review): every variable that is set, also to
    nothing, whose name starts with `CARGO_`, but `Crates::HANDED`, and `RUSTFLAGS` and
    `RUSTC_BOOTSTRAP`. The answer, `log` and `describe` give the kind only; the names go to the
    standard error of the server, because a name such as `CARGO_REGISTRIES_<NAME>_TOKEN` tells
    about the operator. A variable cargo sets for the compiler and that the page asks for itself
    is named in its 501. What was read in cargo's source for the lists is in
    `research/2026-12-17-0.1.20/cargo-source.txt`.
  - **Behind the interface the measure is `cargo run` in an empty environment,** not in the one of
    the server (coordinator, 2026-12-17, after point 5 of the delta review). Three cases. (a) A
    variable cargo itself sets for the unit is handed on as natively or, where it is not handed on
    (`CARGO`, the path of the libraries, `CARGO_MAKEFLAGS`), a question for it is 501 with its name:
    cargo sets it always, so the answer tells nothing about the operator. (b) A variable of the
    environment of the server that would steer cargo (`CARGO_*` but `Crates::HANDED`, the flags,
    `RUSTC_BOOTSTRAP`) refuses the project with 501 without a name, whatever the page asks for. (c)
    Every other variable of the environment of the server is absent: `HOME`, an invented name, and
    the names of `Crates::HANDED` that cargo does not set for this unit (`CARGO_FEATURE_*`,
    `CARGO_CFG_*`, `CARGO_BIN_*`, `CARGO_TARGET_DIR`). `option_env!` gives `None` where `cargo run`
    in the environment of the server gives the value. A 501 at the question was decided and taken
    back the same day: it would be an oracle, because a page a program writes could ask
    `option_env!("NAME")` and learn from 501 against `None` which names the operator has set, also
    names of credentials. The names of `Crates::HANDED` are not refused under (b), because cargo
    sets them for a unit and does not read them from its environment as a setting of the build; the
    exceptions are `CARGO_HOME` and `CARGO_TARGET_DIR`, which cargo does read and which Rusterpret
    sets itself for the cargo it starts, `CARGO_HOME` from the one the server found. The test
    `behind_the_interface_a_question_for_a_variable_answers_alike_whether_the_server_has_it_or_not`
    asks two servers, one with the names and one without them and without `HOME`, from a page and
    from a local library, and holds the same bytes, which are those of `cargo run` without the
    variable; without the interface the same names reach the page as natively, but
    `CARGO_TARGET_DIR`, which is 501 there with its name.
  - **cargo's cache of what the compiler tells** (`.rustc_info.json` in the folder of the project
    in the cache folder) is on since 0.1.20: `RUSTC_WORKSPACE_WRAPPER` is emptied only when the
    merged configuration or the environment names such a wrapper. 0.1.15 to 0.1.19 emptied it
    always, which switched the cache off without intent. A cache file falsified by hand, with the fingerprint left as
    it was, is used by cargo: the page answered 200 with 100 where `cargo run` prints 0
    (`research/2026-12-17-0.1.20/rustc-info-falsified.txt`). The file lies in the cache folder beside
    the prepared standard library, and the border is the same: who can write there can change
    answers. The interface and the playground do not reach it: with the cache below the served folder under a
    name with a dot, `read`, `write`, `move` and `remove` of the interface answer "denied" and a
    page that writes the file with `std::fs` ends with 501, and a session of the playground makes
    no such file (`rustc-info-interface.txt`, `rustc-info-playground.txt` there). Without the
    interface a page of a served folder that holds the cache writes there with the rights of the
    developer. The decision (coordinator, 2026-12-17): a border that is documented, no check of
    the file; the cache folder belongs to the user who starts the server and does not belong
    below the served folder.
  - **`[lints]` of a package** is taken from the recorded call; `[lints]` of a workspace stays
    refused with the workspace.
  - **The environment:** the variables cargo gives the unit reach `env!` and `option_env!`; while
    the interface is on only `CARGO_PKG_*`, `CARGO_CRATE_NAME`, `CARGO_MANIFEST_DIR`,
    `CARGO_MANIFEST_PATH` and `CARGO_PRIMARY_PACKAGE` are recorded (`Shim::SPOKEN`). A question for
    a variable of the build itself (`Environment::PLUMBING`) is 501.
  - **`[env]` while the interface is on: no third state** (coordinator, 2026-12-17). From 0.1.17 to
    0.1.19 a name of `[env]` was absent there and the page answered 200 with `None` where `cargo
    run` gives the value, by a decision of 0.1.17, so that no answer told a program which names the
    configuration sets. That was a wrong value without a word. Since 0.1.20 a project is answered
    with 501 as soon as a configuration of cargo that holds for it sets a table `[env]` that is not
    empty, whatever the page asks for, and the message names no name, no value and no path
    (`Crates::ENVIRONMENT`). A program learns one bit, that such a table exists. Without the
    interface `[env]` acts as natively.
- Several threads work on the project. The working folder on the Linux machine is the meeting point:
  it holds `main` and is clean after every release. Each thread develops on a branch of its own in a worktree
  of its own, and only one thread at a time releases. Heavy runs (the benchmark, the endurance
  measurement, `full`) are not started while another one is running. What a thread prepares for a
  version is committed on its branch, also unfinished documents and translations, and a thread that
  takes work over reads the notes of the other one before it writes anything. For 0.1.0 one thread
  kept drafts in six languages in a temporary folder, and the other one wrote them again.
- The repository and the working folder are identical. Since 2026-11-28 the Linux machine holds the
  only working copy, and all work happens on the Linux machine. The repository on GitHub is the
  second copy, so every finished state is pushed. Since 2026-12-01 the agent "Rusterpret Debugger"
  checks candidates on a MacBook of the owner in a clone of its own, from a branch
  `candidate-<version>` on GitHub. Nothing is developed there.
- **0.1.22: workspaces** (coordinator, 2026-12-17). Before anything was built, 41 projects with a
  `[workspace]` were laid beside `cargo run`, with the installed 0.1.21 and with a build in which
  the refusal of members was switched off (`research/2026-12-17-0.1.22/matrix/`): no silent
  difference, members by a pattern answered 500 where `cargo run` runs, and `default-members`
  without the root answered 200 where `cargo run` fails. What was decided:
  - **The refusal of members goes, and nothing else had to be built for members that are named one
    by one.** A member is a package of the plan like a path dependency; the copy for cargo already
    held the manifests the manifests name, and cargo names a member that nobody uses in the lockfile
    and builds nothing of it.
  - **A pattern is resolved here, against the served folder, and not left to cargo in the copy,**
    because the copy holds only what was checked. `Graph::matched` follows `*`, `?` and a set in
    brackets as the crate `glob` does, which cargo uses (18 patterns beside `cargo run`): a name
    that starts with a dot is met, `!` negates a set and `^` does not, a part without a sign must
    exist. `exclude` is applied as `is_excluded` of the pinned cargo does
    (`src/workspace/workspace.rs`): a folder a pattern meets and `exclude` names is neither checked
    nor read; in the copy it is an empty folder. A folder without a manifest is laid as an empty
    folder too, and what is no folder as an empty file, so that cargo's own glob in the copy meets
    what it meets natively and fails where it fails natively. Every member passes `Graph::hidden`,
    `Crates::strayed` and `Crates::taken` before a byte of its manifest is read.
  - **`**` is refused with 501** (coordinator: rather loud than rebuilt wrongly). The behaviour of
    `glob` at links and deep trees was not reproduced. Limits against a pattern over a large tree:
    256 folders met, 4096 entries read; beyond them 501.
  - **What cargo would not run at the root is refused, not served** (coordinator). `default-members`
    without the root package, and a default member with a binary beside it: `cargo run` fails for
    both, so 200 would be an answer where natively nothing runs, the class of `_init` and `main` in
    0.1.17. `Graph::chosen` reads `workspace_default_members` of `cargo metadata`; for the binary of
    a member the question goes to the real folder, because the copy holds no sources.
  - **A refusal for the shape of the workspace writes no lockfile** (the checking agent, on the Mac:
    0.1.21 wrote one and then answered 501). No package at the root, the two forms of
    `default-members` and `**` are found in `Crates::followed`, before `Crates::relocked`.
  - **The manifest of every member is watched by its bytes, the folders by their state**
    (coordinator, 2026-12-17). `Crates::noticing` keeps the folders that were listed for a pattern
    and, for every member, its folder, its `src` and its manifest; `Crates::inputs` hashes the bytes
    of each manifest and kind, length and time of each folder. A first form hashed length and time
    of the manifests of members that are not built as well, which the coordinator questioned: time
    stamps were refused for `Cargo.lock` in 0.1.19. There is a way to a wrong value without a word:
    the lockfile is one for the whole workspace, so a member nobody builds that asks for another
    version of a crate the page uses changes what the page is built with, and a change of the same
    length with the old time would have left the old answer. A test changes such a manifest with the
    same length and the time set back and holds the lockfile of `cargo run`; it was red with the
    first form. The price, with 200 members below a pattern, is in `BENCHMARKS.md`. `src` is in the
    list because a manifest that arrives before its source fails in cargo, and the source that
    follows changes no file that was read. `Crates::followed` asks cargo once for all members: a
    call per member made the start with 200 members 6.9 s where it is 0.6 s. The members a pattern
    meets are bounded by 256 and each manifest by 16 MiB.
  - **`Graph::read` keeps its answer for a manifest without a package at the root, as a second
    wall.** `Crates::followed` refuses it first, before the lockfile; a mutation that takes the
    answer out of `Graph::read` turns no test red. It stays because `Graph::read` has to find the
    package of the page in the plan and must say something when it is not there, and because the
    first refusal depends on what `cargo metadata --no-deps` tells about the copy.
  - **What the independent review and the checking agent found on `2dc276b`, and what was decided**
    (coordinator, 2026-12-19). Each has a test, and each a mutation in
    `research/2026-12-17-0.1.22/mutate.py`.
    - *A manifest of a local library over 16 MiB is refused with 501, unread, for a member and for a
      path dependency alike* (`Crates::taken`). Until then it was read whole and watched only by
      its kind, so a change above the limit was not seen: a feature switched in a manifest of 18 MB
      left the old value standing, natively 100 then 1, here 100 and 100. The reviewer showed the
      same with the published 0.1.21 for a path dependency. 0.1.21 had decided that such a manifest
      is accepted; that decision is withdrawn.
    - *`default-members` that name more than the package at the root are refused with 501.*
      `cargo run` in the folder builds every default member and unites their features with those of
      the page: with a member `u` that turns on a feature of a shared library, natively 100, here
      1, with the resolvers 1, 2 and 3; and a default member that does not compile stops
      `cargo run`, here the page answered. To follow cargo, the calls for the plan and for the
      units would have to drop `-p`, and build scripts and procedural macros of default members
      would have to be refused like those of members the page uses. Open for a later version.
    - *A member is watched only after it passed its checks; one that was refused is watched part by
      part with `lstat`, and a link by the place it names, never through it* (`Noticed`,
      `Crates::unfollowed`). Before, the manifest behind a link was opened and hashed at every
      request although the member had been refused. With a member refused, cargo is no longer asked
      in the real folder whether a workspace above is the reason: with a named pipe behind a link
      as the manifest of a member that call waited for 30 s.
    - *`Graph::fits` goes back to the last star instead of trying every split,* and a part of a
      pattern with more than 255 characters or more than 16 `*` is refused with 501. The first form
      took a time that grows with the power of the number of stars: nine stars against a name of 60
      letters held the preparation for more than 30 s.
    - *The folders a pattern lists are watched by the names in them* (`Crates::named`), not by their
      time alone: a member that arrives while the time of the folder is set back, as `tar` and
      `rsync -t` do, was not seen.
    - *`./` before a path in `members` and `exclude` is taken out, and `x/..` is resolved, as cargo
      does* (`Graph::tidy`). `exclude = ["./m/out"]` did not exclude, and `members = ["./m/*"]` was
      left to cargo's glob in the copy, which holds nothing there. A member named by an absolute
      path is refused before cargo is asked, so that the answer does not depend on what lies
      there; one named by a path that leads up is left to cargo in the copy, which answers alike
      whatever lies outside.
    - *A name in `members` that differs from the name of the folder without a link is refused with
      a reason of its own* (`Graph::RENAMED`). On a file system that does not tell upper and lower
      case apart, as APFS by default, `m/A` reaches the folder `m/a`, cargo takes it, and the
      comparison of the written with the resolved path called it a link. It stays 501, with the
      right reason; to take it, every check would have to work with the real name. On Linux the
      branch cannot be reached, so it is held by the test of the patterns only where the file
      system folds the case, which is the Mac of the checking agent.
    - *Behind the interface no answer to a pattern depends on a name that starts with a dot*
      (coordinator, 2026-12-19: no oracle is left standing, also no small one). The patterns of
      cargo meet such names, as the crate `glob` does by default and as the test of the patterns
      shows, so a pattern told a program whether `.env` is there (`?env`: 200, 500 or 501), and in
      the first form of the corrections also whether a guessed path below such a name exists
      (`[.]hid/secret`), which the reviewer found on `2eb8059`. Two ways do not depend on the
      state of the folder. To hide such names from the patterns, every call of cargo would have to
      work in the copy; `cargo check` for the units and `cargo metadata` for the plan work in the
      served folder, where cargo's own glob meets the names, and a first try ended with a lockfile
      that did not fit. So the second way was taken: while the interface is on, `Graph::matched`
      refuses, before it lists anything, a part of a pattern that is written with a dot at its
      start (`Graph::DOTTED`) and one that begins with `*`, `?` or a set that holds the dot or is
      negated (`Graph::OPEN`). `crates/[a-z]*` and `crates/lib-*` stay; `crates/*` is refused
      behind the interface and runs without it. A test lays eleven forms with six states of a
      name with a dot each and holds that the answer, the state `describe` gives, the lockfile and
      the lines of the log are the same.
    - *A manifest that was taken and is replaced by a link afterwards is not read through the link*
      (`Crates::direct`): the link is a new state by the place it names, and the next preparation
      refuses it. Left: a folder above the manifest that is swapped for a link between two
      requests is followed once, by the hash of the manifest, before the preparation refuses it;
      the bytes reach no answer.
    - *A lockfile is written only where `cargo run` writes the same one, and never before a
      refusal that keeps cargo from a place outside, from a program or from a file that may not be
      read.* A name in another case is such a refusal by its check, so `Crates::taken` finds it
      before the lockfile (on the Mac `2eb8059` wrote the lockfile of cargo first and refused then,
      which the checking agent saw).
  - **The served folder as a member of a workspace above stays 501** (coordinator), in the matrix
    and in a test. Without the interface the reason is the workspace now; with it the reason stays
    the path that leads outside, so that no answer names a folder above.
- **0.1.21: crates that depend on each other** (coordinator, 2026-12-17). Before anything was
  changed, 34 projects of several crates were laid beside `cargo run` with the installed 0.1.20
  (`research/2026-12-17-0.1.21/matrix/`): no silent difference, two projects that answered 500
  where `cargo run` runs, and a lockfile that kept what `cargo run` takes out. What was decided:
  - **The copy of the project that cargo works on holds the manifest of every path dependency the
    manifests name,** also of one that is not built for this target, with an empty source in the
    place of its library. `Crates::traced` finds them, as before, with `cargo metadata --no-deps`
    for each manifest and reads each through `Files::bound`, so a library that is not built passes
    the checks of one that is: a way out of the served folder and a manifest that is no regular
    file are 501. Their manifests are watched like those of the libraries that are built. Behind
    the interface a name that starts with a dot is refused for both by one check
    (`Graph::hidden`); the first candidate answered 200 for a library that is not built there,
    which the independent review found. `Crates::traced` asks it for the written path before it
    reads the manifest below such a name, so a named pipe there is answered with the refusal of
    the name and not opened (coordinator, 2026-12-17); `Graph::read` asks it for the resolved
    path of a library that is built. A link with a plain name to a folder with a dot name, and a
    link with a dot name that leads nowhere, answer 501 for both kinds alike. The test
    `a_library_named_for_another_target_passes_the_checks_of_one_that_is_built` lays every form
    twice, built and for another target, and holds that both answer alike: a dot name, a link
    inside and outside, a path outside, a named pipe, a manifest of 17 MiB, an absolute path, a
    workspace table, a named pipe below a dot name and the two links named above. A manifest of a library of 17 MiB is accepted in both; the limit of 16 MiB
    holds for the files of cargo of the project, not for the manifest of a library.
  - **A lockfile is given to cargo in the copy when it names a local package the plan does not
    hold,** and it is written anew only when cargo changes it there (`Crates::spare`,
    `Crates::relocked` with `sure` off). The plan is the one of `cargo metadata --frozen
    --filter-platform`, so a local library for another target is such a package as well, and a
    project with one pays one call of cargo more at every preparation; a crate from a registry for
    another target is not, because cargo refuses a lockfile with a crate from a registry too many,
    or with an edge that is gone, with `--locked` by itself, which is the way of a lockfile that
    does not fit since 0.1.19. A check of every edge of the lockfile was written and taken out
    again: two mutations of it stayed green, also against two tests written for them. The guards
    of the lockfile (a link, a file that may not be written) run before cargo is asked when the
    lockfile is known not to fit, and only after cargo changed it otherwise, so a lockfile that
    fits and may not be written is left alone, as `cargo run` leaves it.
  - **A lockfile cargo wrote in the copy before it failed is taken over,** because `cargo run`
    leaves it behind as well (one package under two names is such a project).
  - **A local library named by an absolute path in one manifest and by a relative path in another
    is refused with 501** (`Graph::TWOFOLD`; lifted in 0.1.36 by `Crates::moved`). The absolute path leads cargo to the served folder
    and the relative one to the copy, and cargo ends with a collision in the lockfile. To run it,
    the manifests in the copy would have to be rewritten, and the copy holds them byte for byte so
    far; that was not done for a form this rare. With the interface on an absolute path stays 501.
  - **The matrix is part of `quick`.** 40 tests `tangle_*` lay each project beside a twin for
    `cargo run`: a first and a second start, two requests, every change without a restart, the
    lockfile byte for byte after the first start and at the end, without and with `--api`. They
    added 23 s to the 90 s of the suite on the quiet machine, measured with the first 37, which is
    under the 60 s the coordinator set for a place in `quick`. Three small crates for them are in
    `tests/crates` (`rusterpret-test-inner` 0.1.0 and 0.2.0, `rusterpret-test-outer`).
- **0.1.23: an error of a page as data** (owner's list of 2026-12-15, coordinator 2026-12-19).
  Before anything was built, thirteen pages that fail were asked through the browser's way and
  the interface: every error was one text in the body, the only data was the header
  `X-Rusterpret-Error` with four values, and `log` gave lines of text. What was decided:
  - **A new member `error`, and nothing that was there changes.** The body, `X-Rusterpret-Error`
    and `diagnostics` keep form and wording; `error` is in the answers of `run`, `get` and
    `evaluate`, in `describe` for a page that was refused, and at the line of the request in
    `log`. All three ways go through `Control::call`, so they cannot differ. The browser's way
    gets one header more, `X-Rusterpret-Error-Kind`.
  - **The kind of a panic is read from the function that raised it, not from its text.** When the
    handler of a panic is reached, the chain of calls still holds the function of the library the
    panic went through (`panic_const_add_overflow`, `panic_bounds_check`, `unwrap_failed` and the
    others in `Trace::WAYS`, read in `library/core/src/panicking.rs`, `option.rs`, `result.rs`,
    `slice/index.rs` and `str/mod.rs` of the pinned toolchain). The names are compared without
    `core::` or `std::`, because the compiler prints a path as the crate of the page sees it. A
    function of the page or of a local library is never taken for one of them, and a way the list
    does not hold is `panic`. One test per kind beside the native program holds the list.
  - **The kinds are an enumeration of what a test produces** (coordinator). An error of the
    interpreter itself (`Fault::Internal`) has no kind, because no test can make one: such an
    answer carries no `error`, and its body says what happened. A client that meets a kind it does
    not know may treat it as `panic`.
  - **The place of a panic is the one of the panic message,** split from the text the handler
    gets (`panicked at <file>:<line>:<column>:` and the message), as `PanicInfo` writes it in the
    pinned toolchain; the test beside the native program compares message, file, line and column
    for 46 panics. For another error the place is where the innermost function of the page or of a
    local library stood.
  - **The chain of calls needs the place of every instruction of the page,** so every function
    of the page and of a local library carries a table from instruction to line and column, made
    from the spans of the MIR as `span_as_caller_location` reads them, and every frame notes the
    call it is in. Functions of the standard library and of other crates carry none: their place
    would cost memory in every page. Measured before the tests were written, against 0.1.22 as
    installed: the server with 24 pages 84.3 MiB beside 82.3, the analysis process the same, the
    requests within the spread of 0.1.22; then the table moved behind one pointer per function.
  - **A panic is kept while it flies, and no longer.** The machine holds the panics that were
    raised and not caught as a stack; a catch takes the top one away. The first form kept the last
    panic for good, so an abort after a caught panic was blamed on the caught one, in the member
    and, since 0.1.0 has unwinding, in the body (reviewer, 2026-12-19). A panic that does not pass
    the handler (`panic_any`, `resume_unwind`) is noted when unwinding starts; its message is what
    `std::panicking::payload_as_str` of the library makes of the payload.
  - **Behind the interface no answer names a place outside** (coordinator, 2026-12-19). The body
    of a runtime error and what a page printed named the whole path of a crate in the cargo home
    since 0.1.15; the new member masked it, which showed the difference. Now both go through
    `Control::hidden` while the interface is on, as the diagnostics do. That also replaces a path
    the page prints itself: behind the interface hiding comes before fidelity. The value a page
    returns is not touched, a program can put a path together anyway.
  - **The functions around a request are an array of the length a kept list has to have.**
    `Program::AROUND` said 6 after `payload_as_str` had become the seventh, no preparation took
    the kept list, and each one looked the functions up in the standard library again: 2.6 ms
    more for every change of a page, found by the measurement of the release
    (`research/2026-12-19-0.1.23/regression/`). `payload_as_str` is required like the other six;
    a standard library without it refuses a page with its name.
  - **Limits as for `diagnostics`:** a message of 4,096 bytes of JSON, a name of 256 bytes, 32
    calls. Of a longer chain the innermost 24 and the outermost 8 stay (coordinator), so that an
    agent sees where it began.
  - **Nothing new leaves the served folder.** A file outside is named by the placeholders of the
    diagnostics; for a page that was refused, `message` is the text of the body and nothing more,
    which the tests of the refusals without a name hold for the new member too.
- **0.1.23: the tests on a Mac without a list by hand** (coordinator, 2026-12-19, after the list
  of the checking agent of 2026-12-17). `Ground` in `tests/acceptance.rs` shows a capability
  before a test uses it: symbolic links, hard links and what a hard link of a link is, named
  pipes, a folder swapped for a link while it is open, the processes a server leaves, a target
  whose standard library is not installed. 24 tests ask it first and print
  `not run on this platform` with what is missing. `Orphan` finds the processes of a server
  through `ps` where there is no `/proc`: the processes below the server by their parents, noted
  while it runs, and those of the process groups they lead, so that one that outlives the server
  is still known; a mark in the environment only adds to them. The first form, which asked `ps`
  for the environment alone, found nothing on the Mac of the check, where `ps` does not show the
  environment of a program of the system such as `/bin/sleep`, and an empty list would have
  passed every check that nothing is left (checking agent and reviewer, 2026-12-19). So a line of
  `ps` that cannot be read ends the test, a server below which no process is found while it runs
  ends the test, every test names the kind of process it has to have met below the server before
  it checks that none is left (`cargo` where one waits, the analysis process where the test is
  about a cargo that must not start), the control process is the program of the tests itself,
  and a test holds that children without a mark are found below their parent and after it. A
  process is known by its number and the time of its start, so one that replaces itself with
  another program stays known. A process that leaves its group within the 25 ms between two
  looks, before it was seen once, is not found. With `RUSTERPRET_TEST_PS`
  set the Linux machine takes that way too. Every part that is not run is written to a file, see
  [Checking a Mac by hand](#checking-a-mac-by-hand), because a test that passes prints nothing. Fifteen tests are ignored outside Linux with their reason (see
  [Not run](#not-run)).
- **0.1.23: a name in another form of a letter stays refused.** Taking the same inode for the same
  folder would be right only if every check of a member worked with the name the folder has: the
  name with a dot, the link, the place outside, the listing of a pattern and the watching all read
  the path as the manifest writes it, while the copy for cargo has to keep the written name. That
  is two names for one member through the code of the border, and no file system of the Linux
  machine takes two forms for one name, so no test here could turn red. It is left for a round
  with the checking agent on a Mac.
- **0.1.24: behind the interface a program holds no place outside the served folder** (reviewer
  and coordinator, 2026-12-19; built on 2026-12-19 and 2026-12-20). Three parts, all of them only
  while the interface is on; without it no byte of an answer changed, which the inventory in
  `research/2026-12-20-0.1.24/` holds against 0.1.23 as installed.
  - **A: the analysis lowers a place with its placeholder.** `Lowering::located` asks
    `Stock::veiled` for the file of a caller location and builds the constant with
    `const_caller_location` when it lies below the toolchain or the cargo home; an absolute file
    nobody knows becomes `<outside>`. The analysis process is told the served folder and the cargo
    home when it starts. The standard library is prepared once for both modes and is not
    remapped, so its places are replaced here.
  - **B: cargo's calls of the compiler for a crate carry `--remap-path-prefix`.** The wrapper
    (`Shim::veil`) maps every spelling of the cargo home to `<cargo-home>` and the folder of a
    crate of a source elsewhere to `<outside>/<name of the folder>`, for every unit that is no
    member. So `file!()`, constants and the places in the metadata of the crate hold the
    placeholder. Cargo does not know of the arguments, so its folder for a project is one per
    mode (`Crates::VEILED` in its name); a first start after a change of the mode compiles the
    crates once more, and both folders stay. dep-info keeps the real paths, so the watching of
    the sources is unchanged.
  - **C: the compiler of a crate runs with an emptied environment.** It gets what
    `Shim::SPOKEN` names, with `CARGO_MANIFEST_DIR` and `CARGO_MANIFEST_PATH` as placeholders, and
    nothing else, not `PATH`, `HOME` or `TMPDIR`, which cargo itself keeps. Read in the source of
    the compiler and tried: it needs none of them to write metadata on Linux. The price is in
    the README: a crate that includes a file by the path of its manifest does not compile there.
  - **The kept library functions are one file per mode** (`seed-<program>` and
    `seed-<program>-<mark of the placeholders>`), the same for every cargo home, and the file
    holds no path. The first form depended on the cargo home; with three files kept, the tests,
    which use many homes at one cache, pushed each other's file out and ran 198 s instead of
    119 s.
  - **The loader of the analysis resolves a placeholder to the folder of a crate cargo shipped,**
    `Snapshot::unveiled`: the compiler asks for the source of a crate by the name B gave it when
    a diagnostic quotes it. Only the exact name of a shipped folder is resolved, the path is
    straightened afterwards, and it passes the same gate as every other path (`shipped` or the
    bound walk in the served folder). The cargo home comes with every job for that.
  - **The text of a diagnostic goes through the replacement of 0.1.23** (`Workshop::analysed`,
    coordinator, 2026-12-20). Since 0.1.16 the data of a diagnostic held placeholders and its
    text the real path of the toolchain, on purpose, to keep the text of 0.1.15; a program could
    read the path with a type error. Now the rule of 0.1.16 holds without the interface only.
  - **Not closed, decided:** the path of the served folder itself, and the confirmation of a
    guessed path (see [Open work](#open-work)).
- **0.1.24 is this alone, 0.1.25 is the crates, speed and memory move to 0.1.26** (coordinator,
  2026-12-20, by the owner's word of 2026-12-15 that no version waits). 0.1.24 closes ways that
  are open in published versions, and that does not wait for a measurement of another subject.
  The independent review of its candidate then found that a crate is compiled by the real
  compiler, which reads any file (see [Open work](#open-work)); closing that is 0.1.25, a version
  for security alone, directly after. What the plan of 2026-12-15 named 0.1.24 becomes 0.1.26,
  and its 0.1.25 becomes 0.1.27.
- **0.1.25 is the parser of the compiler alone, the crates move to 0.1.26** (coordinator,
  2026-12-20). The inventory for the crates, read in the source of the compiler, found a way that
  needs no crate: when the loader refuses a file a page names with `include!` or `#[path]`, the
  parser reads the file itself (`rustc_parse`, `new_parser_from_file`: `read_dir` of the parent
  after "not found", `std::fs::read` after every error, and a line of the file in the diagnostic
  when it is no UTF-8), and it resolves a relative path from the folder its process works in.
  Shown with 0.1.16, 0.1.20 and 0.1.24 as installed. A way a program behind the interface opens
  by itself does not wait behind one that needs a crate written for it, so 0.1.25 closes this
  and is published; the compiler for a crate inside Rusterpret becomes 0.1.26, speed and memory
  0.1.27, stabilisation 0.1.28. How it is closed:
  - **The loader never answers the parser with an error behind the interface**
    (`Snapshot::read_file`). For a file it does not give out it returns a source text,
    `compile_error! { "rusterpret: …" }`, so the parser never reaches its own reading. Outside
    what the interface can read the text is one and the same, whether the file exists, is
    missing, is a folder or is no text. Inside, it names what the system said. `read_binary_file`
    keeps its error: `include_str!` and `include_bytes!` have no second reading in the compiler.
    The price: the diagnostic names the refused file with line 1 and column 1 as its place, and
    not the line of the page; and a file of the served folder that is no UTF-8 is named with the
    byte where it breaks, without the line the compiler would quote.
  - **Behind the interface the analysis process works in an empty folder of the cache**
    (`Frontend::placed`, the folder `apart` beside `locals`). The compiler also asks the file
    system itself whether a module that is used and not declared lies beside the file
    (`rustc_resolve`, `undeclared_module_exists`), by a relative path. From the folder the server
    was started in, that named files of a folder that was not served; from the served folder it
    followed a link of the owner that leads out. From an empty folder it finds nothing. A folder
    that cannot be made, entered or is not empty ends the preparation with 503 and the reason;
    the result is not kept. The price: the hint "use `mod x`" no longer appears behind the
    interface.
  - **The closing line of a refusal names the path as the compiler formed it from the text of
    the page,** not the resolved one (`Snapshot::reached`, `Sources::refuse`).
  - **Behind the interface the place of a diagnostic is formed from its name alone**
    (`Notices::placed`). It was resolved with `canonicalize`, which follows a link and tells
    whether its target exists. Once a refused file became the place of a diagnostic, that showed
    in `diagnostics` and `error.location` (`"l.rs"` or `"<outside>"`), found by the independent
    review on the second candidate; a narrower form, a file inside named through a link to a
    folder outside, was so since 0.1.16, when the data of a diagnostic got places.
  - **Not closed, decided:** a module a page names by the absolute path of a file of the served
    folder (see [Open work](#open-work)); closed in 0.1.26.
- **0.1.26: behind the interface a crate is compiled inside Rusterpret** (coordinator,
  2026-12-20, the plan the review of 0.1.24 asked for). How it is built:
  - **The wrapper starts its own program** (`Shim::run`, `Enclosed`): for a unit that is no
    member and asks nothing, behind the interface, it starts `current_exe` with the emptied
    environment of 0.1.24, the word `--enclosed`, the real folder of the package, the spellings of
    the cargo home, and cargo's arguments. The task comes by the arguments and not by a variable,
    so `option_env!` in the crate finds nothing of it. No variable is added: the file about a
    crash is written by the hook `rustc_driver::main` installs, which this entry does not, so
    `RUSTC_ICE` is not needed, and a first form that set it gave the crate
    `option_env!("RUSTC_ICE")`, found by the independent review. Without the interface the wrapper becomes the real compiler, as
    before.
  - **The loader is `Snapshot`, bound to the folder of the crate** (`own`): the folder is both
    the place of the bound walk and the one shipped folder, so its placeholder resolves; the
    sources of the toolchain stay readable. A refused file gets the replacement text of 0.1.25,
    so the parser reads nothing by itself for a crate either.
  - **The placeholder resolves also behind a prefix** (`Snapshot::unveiled`): the compiler puts
    the folder of the including file before a relative path, and a path that begins with
    `<cargo-home>` is relative.
  - **What the compiler notes for cargo is cleaned in the process** (`Enclosed::after_expansion`,
    which the driver calls before it writes the notes): an entry without a value for a name the
    process is never given goes. Not built: waiting for the compiler and editing the file.
  - **The compiler of a crate stays in the folder cargo starts it in.** It was first moved into
    the empty folder of 0.1.25. cargo names every file of a crate absolutely, the compiler looks
    for nothing from its working folder, and a mutation without the move stayed green; the move
    was taken out.
  - **Text a program writes at run time is not replaced behind the interface** (`Server::run`,
    `Control::told_of`): what it printed, the text of a failure and the message of every error
    that comes from a run (`Mistake::ran`), whatever its class; a first form went by the class
    and still replaced the message of a refused file access, found by the independent review. The text of a diagnostic still is, see [Open work](#open-work).
  - **Behind the interface a path written out absolutely is refused from its form**
    (`Snapshot::fixed`), before the file system is asked: source text unless it lies in the
    sources of the toolchain, which the compiler itself reads so, and an included file unless it
    lies in the served folder. One text for all of them (`Snapshot::ABSOLUTE`), which names the
    relative path and the placeholder as the way. The loader of a crate is exempt, because cargo
    names the files of a crate absolutely.
- **0.1.44: the loops of the release build are not aligned by the manifest, though that would have
  ended the spread on Linux** (coordinator, 2026-12-27, after M16). One function without meaning,
  added anywhere in the source, moved the time of the interpreter by 2 to 3 percent, and eleven such
  builds lay 3.7 percent apart (0.1.43). On Linux the cause is where the machine code of the loops
  comes to lie: with the loops aligned to 64 bytes (`-C llvm-args=-align-loops=64`) the same eleven
  sources lay 0.5 to 0.8 percent apart, with 32 bytes three of them 0.4 to 0.6 percent, with the
  functions alone aligned 0.8 to 1.0 percent, and an attribute on the hot function alone
  (`#[rustc_align(64)]`) changed nothing (`research/2026-12-27-0.1.44/alignment/`). There is no
  attribute for a loop, so the only way to everyone who installs was a flag in a profile of
  `Cargo.toml`, which cargo takes behind `cargo-features = ["profile-rustflags"]`. It was built and
  taken back the same morning, for two reasons, each of which is enough.
  - **A project below a checkout of Rusterpret could no longer be prepared.** For the project of a
    page cargo looks upward for a workspace, finds the manifest of Rusterpret, and Rusterpret allows
    the cargo of a request no unstable feature: every such page answered 500, 246 of 528 tests were
    red, and the examples of the README served from a clone would have been among them
    (`research/2026-12-27-0.1.44/manifest-switch/`). The test
    `the_manifest_of_rusterpret_names_no_unstable_feature_of_cargo` holds the lesson.
  - **On a Mac the flag makes both worse.** On `aarch64-apple-darwin` five of the sources lay 1.0 to
    1.1 ms apart without the flag, 3.1 to 3.3 ms with 32 bytes and 2.7 to 3.0 ms with 64, and the
    median rose by about 15 percent with 32 and by 3 percent with 64
    (`research/2026-12-27-0.1.44/mac-39237d2e/`). A profile cannot be bound to a target, and the
    rule was: everywhere or not at all.
  - **What stays:** the finding, and the threshold of 4 percent with the fixed version 0.1.40. A
    release build is as in 0.1.43. Whether a means in the source exists that holds on both systems
    is open (M16).

## Release procedure

1. All six languages of README, changelog and benchmarks are up to date, and every feature in the
   working tree is described in them.
2. If the interpreter, the preparation or the request path changed, `measure.py` has run its phases
   against the previous version as installed from crates.io, on the final code, and every number
   the documents quote agrees with its report. Both programs of that measurement are installed
   ones: the candidate is packaged (`cargo package --target-dir target/verify`), and the packaged
   crate is installed with `cargo install --locked --path` into a folder outside the checkout, as
   the previous version is installed from crates.io; `measure.py` gets it with `--newer`. Its log
   says for each program its size and the first digits of its hash, and whether the two are built
   alike; a run in which one program is the build of a checkout is not the measurement of a
   release. The reason is 0.1.39 and 0.1.40: up to 0.1.39 the same source was cut into the 16
   units of a release build in another way in every folder, each build landed somewhere within
   about 2.5 percent, and a loss was named that belonged to one build of a checkout and not to the
   program users installed. Since 0.1.40 the build is one unit and the same in every folder but
   for the paths in it. What became slower was looked at once more, on the installed programs,
   for a correction that fits into the same version.
   For a row whose time is the time of the interpreter (fib(27), the request stopped by the step
   limit, the example programs), a difference between two versions counts as a loss or a gain
   only above 4 percent, measured with installed programs in rounds in turn (15 rounds, the
   median of the rounds) and repeated once in reverse order. The rounds also run against one
   fixed version, 0.1.40 as installed, and the same threshold holds for the distance to it; the
   fixed version changes only with a reason in the changelog. Below the threshold a difference
   is named with its numbers and not read as one of the programs: one program started twice lay
   up to 1.4 percent apart, and eleven builds that differ by one function without meaning 3.7
   percent (0.1.43, M16). The rule says what the measurement cannot tell apart, not that
   nothing is there.
   Since 2026-12-30 the span is measured: builds that differ only in the length of a text no request
   prints lay 1.1 to 6.1 percent apart on the source of 0.1.46 and 4.1 to 15.1 percent on the state
   of the threads, on three pages (`BENCHMARKS.md`, "What the length of a text in the program is
   worth"). A distance inside the span of such builds starts no search for a cause and is still
   named with its numbers; the threshold of 4 percent against 0.1.40 stays.
   Nothing the documents say about a platform is written from reading: a sentence about macOS
   comes from a run on a Mac, or it says that it was not run there. A new option, a new way of
   starting a process and a new call of the system run on every platform the README names before
   the tag (0.1.41 said that macOS takes `--analysis-memory`; there the server ended at its start).
3. `version` in `Cargo.toml`, `version` and `toolchain` in `install.sh`, and the install commands in
   the README agree with `rust-toolchain.toml`. The test checks this. The `version` in
   `server.json` moves along, at the top and in the package; the test
   `registry_entry_and_plugin_stay_in_step` enforces it. The number itself is the next
   patch number after the newest version on crates.io, without a gap. A new minor number is used
   only when the owner has approved it in so many words.
4. `examples/calculator.rs` is the example shown in the README.
5. `uv run --no-project testctl.py full` passes. If the interface for programs changed, it ran
   with `RUSTERPRET_REFERENCE` set, so that the area `mcp-client` was executed and not skipped.
   Whether or not the interface changed, an area of the interface that `full` skipped is a reason
   to wait, not to skip: set up what it needs and run it before the tag (coordinator, 2026-12-21,
   after `mcp-client` was skipped in the run of 0.1.27 because the variable was not set).
   The reference client is set up by the thread that releases, in a folder of its own and never in
   one of another thread: `mkdir <own temporary folder>/reference`, in it a `package.json` with
   `{"name":"reference","private":true}` and `pnpm add @modelcontextprotocol/sdk@<version>`, the
   version the area last passed with (1.32.2 for 0.1.27); then `RUSTERPRET_REFERENCE=<that folder>`
   for `full`. `testctl.py` copies `tests/reference/check.mjs` there itself.
6. Nobody else is releasing the same number: `git ls-remote --tags origin` shows no tag for the
   version, crates.io does not list it, and no other thread has announced a release. Since
   2026-11-28 the owner's approval is no longer a step (see the decisions above).
7. Commit, tag `v<version>`, push. Before every commit of the release `git status --short` is read,
   and nothing is added with `git add -A` that was not read there; the test
   `the_repository_holds_no_build_folder_no_names_that_differ_by_case_and_no_large_file` checks
   what `git ls-files` lists (coordinator, 2026-12-22, after build folders were found in the tags
   `v0.1.28` and `v0.1.29`).
   Before the release commit `main` is merged into the working branch, and `git log main --not HEAD`
   is empty there: a release commit is the tree of the branch on top of `main`, so a commit made on
   `main` after the last version that the branch does not have is taken back by it without a word
   (0.1.47: two commits of documents were on `main` only, found by reading that list before the
   commit). The tests and the check of the package run again on the merged state.
8. `cargo publish --target-dir target/verify`.
9. `mcp-publisher publish`, so that the MCP Registry knows the new version, and then the check that
   https://registry.modelcontextprotocol.io/v0/servers?search=io.github.LEVOGNE/rusterpret shows
   it. The line `mcp-name: io.github.LEVOGNE/rusterpret` in the README stays visible and unchanged
   (owner, 2026-12-05).
10. GitHub release for the tag.
11. Run the installation as a user would, outside the checkout, and start the result: the one-line
    installer from the README into an empty directory (`sh -s -- --root <directory>`), and the same
    line for a directory that holds the previous version, which is an update. If `install.sh`
    changed, also run it as on a machine without Rust:
    `env -i HOME=<empty directory> PATH=/usr/bin:/bin:/usr/sbin:/sbin SHELL=<shell> sh install.sh`,
    with `/bin/zsh` on macOS and `/bin/bash` on Linux.
    Record the result in the changelog, in all six languages.

A published version can never be replaced. Steps 1 to 6 exist because of that.

Every step of the procedure is a command of its own, and its exit code is read before the next one
is given. Nothing stands in a chain with `cargo publish`, and no step has its output led through a
pipe that hides its failure (0.1.23: the push of the tag failed behind `tail`, and the crate was
published a minute before the tag). A working branch never has the name of a tag: the branch
`v0.1.23` made that push ambiguous, and `git checkout v0.1.23` ambiguous for a user. Working
branches are named `dev-<version>`.

Two rules of the work on a shared machine, each from a mistake:

- **A turn does not end while a run of its own is in the background.** Whoever waits for the end
  of a run waits inside the turn, with a loop on the number of the process or on the file of the
  result. On 2026-12-19 a thread ended its turn with the words that the end of its `quick` would
  wake it; nothing woke it, and the version stood still for 18 hours. It was the third time. And
  before a turn ends, the state is committed and pushed, also when it is unfinished.
- **A variable in a command that reads or writes recursively is written `${name:?}`,** or the
  path is written out. During 0.1.23 a command `cd $R && grep -rL …` ran with `R` empty: `cd`
  went to the home folder of the owner of the machine, and `grep` read it recursively. It was
  stopped and nothing was changed.

Product code that is written after the verdict of the independent review gets a delta round of the
reviewer before the tag, or at least the coordinator's yes to the diff, which the coordinator has
read. A permission given for one way does not hold for a rebuild after it (coordinator, 2026-12-17:
in 0.1.21 the check of a name with a dot moved before the reading of the manifest after the review
and after the run on the Mac, and nobody but the developer had read those lines at the tag).

## Roadmap to 1.0.0

The owner's roadmap. Its first version of 2026-11-28 was written against commit `3fe8fda`, shortly
before 0.0.2 was published. On 2026-11-30 the owner replaced its series with the plan under
[Series of 2026-11-30](#series-of-2026-11-30). On 2026-12-15 the owner set the versions that come
next, 0.1.17 to 0.1.25, see
[Plan of 2026-12-15](#plan-of-2026-12-15-compatibility-with-the-rust-ecosystem-0117-to-0125). What 1.0.0 is, the classes of crates and the speed
targets stay. The series, the example projects and the speed targets are goals of the development,
not results. A proof counts only after a recorded run.

### What 1.0.0 is

A developer starts Rusterpret once, edits ordinary Rust files and sees the change in the browser. The
same code stays usable natively with cargo. A page can produce HTML, a command-line program its
output, and a library function can be called from an entry point. A module file without an entry
point is evaluated in the context of its crate. For a project from somewhere else Rusterpret reads
the manifest, the edition, the features, the target platform and the lockfile, so that a file means
what it means in its own project.

The Rust of the application runs in Rusterpret's own interpreter. The real compiler front end
provides type checking, borrow checking and MIR. In the normal cycle of editing nothing is linked and
no new program is started for the application. Dependencies, macros, build scripts and native
libraries may need a separate preparation when a project is set up and after a relevant change, and
its cost stays visible.

The scope is the language that is stable on the pinned compiler, the editions it supports and the
standard library on the declared host platforms: first macOS on ARM64 and Linux on x86-64, Windows on
x64 with an acceptance run of its own. "All crates" stays the goal of compatibility. A finite
catalogue proves only concrete versions, features and targets, and open cases stay visible. Foreign
machine code, services of the operating system, processor instructions and hardware need an explicit
connection or a fitting emulation, and the product shows that border.

### Priority of 2026-12-04: an agent drives Rusterpret through the interface

On 2026-12-04 the owner set the first priority of the product: an AI agent drives Rusterpret
directly through the interface for programs, the HTTP API and MCP. The owner called this the main
reason why Rusterpret matters, for designers, for developers and for people who build an
application by telling an agent what they want. The loop it serves is short. A person says what
should change. The agent writes the change, Rusterpret checks it with the Rust compiler and runs
it, and the agent gets the result or the exact diagnostic back. The person sees the page in the
browser and goes on from there.

The interface exists since 0.1.2, with one set of operations and three ways in (see
[Rules of the code](#rules-of-the-code) and [Decisions so far](#decisions-so-far)). The priority
gives it its rank. What the developer takes from it for the plan is the developer's reading, not
the owner's words:

- **A capability counts when an agent can use it.** What a release adds for the developer at the
  browser it adds to the operations in the same release, and the acceptance runs the same steps
  through the HTTP API, MCP over HTTP and MCP over standard input.
- **An answer is written for a program.** A result, a diagnostic and a warning come as data and
  name the prepared state of the page they belong to, so that an agent does not act on a message
  about source it has already replaced.
- **The loop is measured through the interface.** The phase `interface` of `measure.py` times the
  same call and the same change as a browser makes them, through the HTTP API and through both
  ways of MCP, and it stays part of the measurement of a release.
- **The open items of the interface are worked next to the language, not after it** (see
  [Open work](#open-work)).

The order of work the owner set on the same day stays (see
[Order of 2026-12-04](#order-of-2026-12-04-the-mac-tests-then-the-first-external-crate)). The
owner named the priority as a further point, and the developer reads it as the measure of every
step, not as a new order. For the first external crate this means a second acceptance through
the interface: a client writes the changed page with `write`, asks for it with `run` and gets the
second expected value. It runs as a test since 0.1.15
(`the_first_crate_runs_through_the_interface_over_the_api_and_both_ways_of_mcp`).

State on 2026-12-04, read from the code of 0.1.11: the interface has eleven operations (`about`,
`pages`, `describe`, `run`, `get`, `evaluate`, `read`, `write`, `move`, `remove`, `log`). An answer
of `run` carries the status and the headers a browser gets, among them `X-Rusterpret-Version`,
the counter of the prepared content. `describe` returns the same counter as `version`, the kind
of trouble as `state` and the diagnostic as `report`. Missing for the loop: the warnings of a
page the compiler accepted reach no operation, a diagnostic is one text without its places as
data, and no assistant product has driven the server. Since 0.1.16 the warnings and the diagnostics
are data, and the rule of the parameters of a page is said before a first page (see
[Decisions so far](#decisions-so-far)). Later on the same day two did, with a
build of the candidate of 0.1.12 on a Mac (see
[Assistants of 2026-12-04](#assistants-of-2026-12-04-the-section-of-the-readme-the-runs-of-real-clients-the-submissions)).

### Playground of 2026-12-04: a session behind a link, before the other open orders

On 2026-12-04 the owner drew a new block before every other open order: a "Rusterpret
Playground". The order reached the developer through the agent "Rusterpret Debugger". These are
its words as relayed by the debugger, in the original, with the omissions as they arrived:

> Zuerst ein per Link zugänglicher servergestützter „Rusterpret Playground“, echter Compiler und
> Interpreter, links editierbare index.rs, rechts Vorschau/Diagnose. Private kurzlebige
> RAM-Sitzung, vorbereitete schreibgeschützte Runtime, OS-Isolation (z. B. Linux-MicroVM),
> getrennte Vorschau-Origin, begrenzte Ressourcen und ohne ausgehendes Netz, Reset/Leerlauf.
> Vorgangsliste behält Erledigt innerhalb einer Sitzung, Buttonbeschriftung im Code änderbar,
> zweiter Besucher startet frisch. Die lokale Distribution und reine Browserausführung sind
> Alternativen, kein Auftrag für parallele Prototypen. […] README/Client-Läufe und Einreichungen
> bleiben als Aufträge bestehen. […] Produktivfreischaltung und echter Link nur bei tragfähiger
> Isolationsgrenze.

In English: first a "Rusterpret Playground" that a server carries and a link reaches, with the
real compiler and the real interpreter, an editable `index.rs` on the left and the preview and
the diagnostic on the right. A private, short-lived session in memory, a prepared read-only
runtime, isolation by the operating system (for example a Linux microVM), an origin of its own
for the preview, limited resources, no outgoing network, a reset and an end when idle. The list
of cases keeps "Erledigt" within a session, the label of the button can be changed in the code,
and a second visitor starts fresh. The local distribution and a run in the browser alone are
alternatives and no order for prototypes side by side. The runs of the README with clients and
the submissions stay as orders. It is opened for production, with a real link, only behind an
isolation border that holds.

What the developer takes from it for the plan is the developer's reading, not the owner's words:

- **The order of work after 0.1.12:** the playground, then the section of the README for
  assistants with runs of real clients and the submissions, then the first external crate (see
  [Order of 2026-12-04](#order-of-2026-12-04-the-mac-tests-then-the-first-external-crate)). The
  four tests on a Mac stay with the owner's check by hand. The release that carries the
  playground takes the next patch number after 0.1.12, which is given when it is published and
  not before 0.1.12 is. No minor number.
- **One program.** The playground is a further command of the one program, with types of its own
  in `src/main.rs`, so that HTTP, JSON and the operations exist once. A session is a Rusterpret
  server of its own over a folder that lives in memory, and the playground reaches it through the
  interface that exists: `write`, `describe`, `run` and `get`.
- **A border that can be exchanged.** A session runs behind a border. One border is local and
  isolates nothing: it is for development and binds to `127.0.0.1` only. The other is a microVM
  without a network device, reached over vsock, with a read-only image of the runtime (the
  program, the libraries of the toolchain, the prepared standard library) and a working folder
  that exists in memory only.
- **The preview comes from a second origin,** so that what a page sends to the browser cannot act
  as the application that holds the session.
- **Limits per session:** memory, processor time, lifetime, the number of sessions, and a reset.
  The limits of a request (steps, calls, stack, heap) and of an analysis (time) are limits of the
  application. The compiler front end works on foreign source, and its memory has no limit of the
  application (see [Open work](#open-work)), which is why the border has to be one of the
  operating system.
- **Nothing is claimed before it is shown.** Without a proven border the playground binds to
  nothing but `127.0.0.1` and refuses every other address. There is no link, nothing is opened,
  and the README and the changelog say nothing beyond what a test or a recorded run shows. The
  proofs are attacks from a page, run as tests: a file outside the session read at run time and at
  compile time (`include_str!`, `#[path]`, links), the environment, an outgoing connection, a
  bomb of memory and one of processor time in the analysis and in the run, the session of another
  visitor, and the preview reaching for the origin of the application.
- **Hosting is the owner's decision,** after the border is proven. The developer then names what
  a host needs: KVM, two host names for the application and the preview, TLS, and the limits per
  session.
- **A foreign tool is read, not remembered.** What Firecracker or another tool does is taken from
  its documentation of the version that is used, and every foreign file, a program or a kernel
  for the guest, is recorded with its version and its checksum.
- **An agent drives a session too** (see
  [Priority of 2026-12-04](#priority-of-2026-12-04-an-agent-drives-rusterpret-through-the-interface)):
  the acceptance runs the same steps through the HTTP API and both ways of MCP.
- **Who checks.** The Linux machine develops. The agent "Rusterpret Debugger" checks from
  outside, as a visitor and as an attacker, as soon as a step can be reached. The proof of the
  border needs Linux with KVM.

The steps, each one running and checked before the next begins:

1. The smallest model that runs, local and without a border: `index.rs` on the left, the preview
   from the second origin and the compiler's diagnostic on the right, a session in memory for
   every visitor, a reset, and an end when idle. Its acceptance is the list of cases of the
   owner's words. The owner looks at it.
2. Tests for exactly this, and the acceptance through the interface.
3. The border: the image of the runtime, the guest without a network device, the working folder
   in memory, the limits, and the attacks above as tests.
4. The independent check by the debugger, then the release procedure with the documents in six
   languages and measured numbers: the start of a session, the first preview, a save until the
   preview, and the memory of a session.

State on 2026-12-04, checked on the Linux machine: there is no hosting and no public
demonstration. `/dev/kvm` exists and belongs to `root:kvm` with mode `0660`, and the user the
agents run as is not in that group, so no virtual machine can be started there. Neither
Firecracker nor Cloud Hypervisor, QEMU, bubblewrap, Podman or gVisor is installed, the Docker
daemon is not reachable, and unprivileged user namespaces are refused. Landlock and seccomp are in
the kernel. The developer asked the owner for access to `/dev/kvm`. Until it is there, what
needs no start of a virtual machine is prepared, and what stays unchecked is listed.

### Assistants of 2026-12-04: the section of the README, the runs of real clients, the submissions

On 2026-12-04, before the playground was drawn in front of it, the owner ordered a section for
assistants at the top of the README and the entry of Rusterpret in the directories for MCP
servers. The order reached the developer through the agent "Rusterpret Debugger". These are its
words as relayed by the debugger, in the original, with the omission as it is marked:

> Ganz oben in die README den Abschnitt „Use with Codex or Claude Code“ mit beiden Startbefehlen
> und einem echten Durchlauf je Client: Seite anlegen, echten Rust-Typfehler sehen, korrigieren,
> Ergebnis im Browser. Hinzu kommen Aufbereitung und Einreichung in die offizielle MCP Registry
> sowie die passenden lokalen Einreichungswege für OpenAI und Anthropic (Desktop-Plugin bzw.
> Claude Desktop Extension). […] Produktangaben und externe Veröffentlichung sollen zum
> freigegebenen Stand gehören.

In English: at the very top of the README the section "Use with Codex or Claude Code", with the
command that starts each of the two and one real run for each client: create a page, see a real
type error of Rust, correct it, and see the result in the browser. To this come the preparation
and the submission to the official MCP Registry, and the local ways of submission that fit for
OpenAI and for Anthropic, a desktop plugin and a Claude Desktop Extension. What is said about the
product and what is published outside belong to the released state.

What the developer takes from it for the plan is the developer's reading, not the owner's words:

- **Its place in the order** is after the playground and before the first external crate (see
  [Playground of 2026-12-04](#playground-of-2026-12-04-a-session-behind-a-link-before-the-other-open-orders)).
  The release that carries the section takes the patch number that is next when it is published.
- **The section says what ran.** It stands at the top of the README in all six languages, in a
  release. It prints the commands and the prompt that were run, and it names the versions of the
  clients and the machine. It is accepted by a run of exactly these commands and this prompt with
  both clients on the candidate of that release, with a browser that shows the diagnostic and
  then the result.
- **The registry needs a release.** The official MCP Registry takes a package of the type
  `cargo` from crates.io and looks for the line `mcp-name: io.github.LEVOGNE/rusterpret` as
  visible text in the README crates.io shows for the published crate. No version published so
  far has it. The release that carries the section carries this line and a `server.json`, and a
  test keeps the name and the version of `server.json` in step with `Cargo.toml`. The entry is
  published after the crate. A published version of an entry cannot be changed, so the entry
  goes through the same care as a version on crates.io. The login at the registry is the
  owner's, with a device code. The token that pushes to the repository is not sent there.
- **A directory gets what its rules take on the day.** On 2026-12-04 the debugger read that
  Anthropic no longer takes standalone desktop extensions into its directory and that a local
  server is submitted as a plugin bundle, and that OpenAI takes a plugin for the desktop only
  from an approved organisation, with the program inside the package. A program of Rusterpret
  that can be moved does not exist: `build.rs` binds it to the libraries of the toolchain it
  was built with.
- **Nothing is submitted before the release it describes is published.** What was submitted,
  what was accepted and what only the owner can do are recorded apart.

State on 2026-12-04 (`research/2026-12-04-clients/probe.txt`): on the MacBook of the owner the
debugger ran Codex CLI 0.172.0 and Claude Code 2.1.336 against a build of the candidate of the
code of 0.1.12 (3f7f65c). Each client created `index.rs` through the tool `write`, got `E0308`
for line 2 through `get`, corrected the line and got 200, and a browser showed first the
diagnostic with 500 and then `Total: 42`. The clients ran without a person, with the options
for that, and with another prompt than the draft of the section prints; with Codex two earlier
attempts failed, one without the tools and one at the approval of `write`. On the Linux machine
neither client has a login and no browser is installed: Claude Code 2.1.332 started the server,
listed the 11 tools and stopped with "Not logged in". The calls both clients had made on the
Mac, replayed there, got the same answers, with 1,137 steps where macOS counts 1,175. A first
start with an empty cache answered `initialize` after 14.90 s, a single reading. The drafts of
the section, of `server.json` and of two plugins are records of the probe and no part of the
program. Nothing was submitted.

### Browser pages of 2026-12-05: a probe of the interpreter as WebAssembly in the browser

On 2026-12-05 the owner put a text before the developer that explains why scrolling cannot be
done with Rusterpret. The text itself did not reach the thread that runs the probe. As the
developer's coordinating thread relayed it: Rusterpret runs Rust on the server, and scrolling has
to compute 60 to 120 times a second in the browser. The text names three limits: no foreign
crates (`use ruanim` does not work, only `mod ruanim;` with the file next to the page), no state
between requests (statics start again), and no lasting connection. It proposes browser pages for
which a `.rs` file is translated to WebAssembly and sent to the browser, with about 40 lines of
JavaScript glue built in, and path crates.

The owner asked about it, in the original:

> wie wird das hier das ganze gelöst! Also rusterpret sollte gewisse "BROWSER-AKTIVITÄTEN" dem
> Browser übergeben oder nicht?!

In English: how is all of this solved here? So Rusterpret should hand certain "browser
activities" over to the browser, or should it not?

The developer recommended a way and asked whether to probe it. The owner answered, in the
original:

> ja mach das aller beste ergebnis bitte :)

In English: yes, make the very best result, please.

What the developer recommended, and what the owner released with that answer, is the developer's
reading, not the owner's words:

- **What has to react within one picture runs in the browser.** A request to the server per
  picture is no way to scroll.
- **The page is not translated to WebAssembly on every change.** That would put the generation of
  machine code and a linker into the cycle of editing, seconds where the cycle has milliseconds
  today, and the code of the application would no longer run in Rusterpret's own interpreter
  (see [Rules of the code](#rules-of-the-code)).
- **The interpreter goes to the browser instead, once.** The server checks the `.rs` file with
  the real compiler as it does today and translates its MIR into the program of the interpreter.
  Rusterpret delivers its interpreter once as WebAssembly and sends the program to the browser,
  and the browser runs it at every event and for every picture. The state stays in the browser
  between the pictures. The glue between the page and the interpreter comes with Rusterpret.
- **It is a probe and no release.** It lies in `research/2026-12-05-browser/`, leaves
  `src/main.rs` as it is and publishes nothing. It runs next to 0.1.15, whose order stays (see
  [Order of 2026-12-04](#order-of-2026-12-04-the-mac-tests-then-the-first-external-crate)).
  Whether pages that run in the browser enter the roadmap, and at which place, the owner decides
  with the report of the probe. `use ruanim` as a local library belongs to the series 0.3.x (see
  [Series of 2026-11-30](#series-of-2026-11-30)) and is no part of the probe. `ruanim` is a
  project of the owner outside this repository, and the probe writes a small scroll curve of its
  own.

The steps, each with its result before the next begins:

1. The interpreter built for WebAssembly: what `Machine` needs besides itself, and what of that
   is left out in the browser or goes through a narrow interface of the host. A module that takes
   a program in the format of `wire!`, calls a function of it with arguments and returns the
   result, with the memory kept between two calls.
2. Equality: the same Rust file compiled natively, run by the server in the interpreter and run
   by the WebAssembly build of the interpreter, with the same inputs, also where an addition
   overflows and where the program panics. Without this result nothing further is built.
3. Speed: a function that is called for every picture and computes a scroll curve with a target,
   a velocity, damping and snapping to sections, with its state kept between the calls. Time and
   steps per call, in the native interpreter and in the WebAssembly build, against the 8.3 ms a
   picture has at 120 Hz.
4. The smallest model to look at: a server delivers a page, the module, the program and the glue,
   the function computes the position for every picture, and the page shows its own measurement.
   The cycle of editing with it: change the file, save, reload, and a type error shows the
   compiler's diagnostic. The owner looks at it.
5. The report with what the owner has to decide: how a browser page in Rust would look, how the
   module would come into the product, what it means for the rules of the code and for the
   interface for programs, what a program may reach in the browser, and what is open.

State on 2026-12-05, before the probe: nothing of Rusterpret is measured in WebAssembly.
`src/main.rs` is one file with eight `extern crate rustc_*` and does not build for WebAssembly as
it is. Of the pinned toolchain only the target `x86_64-unknown-linux-gnu` is installed, with
`rust-src`. The Linux machine has no browser: there the module runs in Node, and what a browser
shows is for the owner to look at.

State on 2026-12-05, after the probe (`research/2026-12-05-browser/probe.txt`, with the runs in
`results/`, repeated on the code of 0.1.15): the interpreter builds for WebAssembly without a change
of `src/main.rs`, taken out of it by a recipe that lists what had to be cut. The module has 247,676
bytes, no import and one exported function. On the probe's pages (7,348 inputs) and on 12,786 calls
of a scroll page that keeps its state, natively compiled Rust, the server and the module in Node
gave the same answers, the same texts of panics and the same number of steps. Two things were not
equal as they are. The functions of the mathematical library differ in the last bits, in 0 to 17.6
percent of the inputs, because the server calls the library of its system and the module Rust's own
`libm`; with `libm` in both, 660,000 compared results were equal. And the interpreter turns a 64-bit
number of the program into its own `usize` at 30 places, which gave 16 wrong answers on 75 inputs at
the borders until the probe replaced them. The prepared library already holds the MIR of Rust's own
`libm`, and interpreted instead of the host's functions it gave the same bits on the server and in
the module on all 660,000 inputs, at 49 to 632 more steps per call for the common functions. A
picture of the scroll page costs 7.4 to 8.3 µs in Node, 0.09 percent of a picture at 120 Hz, and
about 1,225,000 steps fit into one. The page takes its curve from a module file with `mod curve;`,
and from a saved change of that file alone to the new program at the client it took 21.0 ms in the
median. In the module a page gets the same random keys in every run, because the module has no
import. The model runs on the Linux machine and its script passed 32 checks in Node against a
stand-in for the document. No browser has shown the page, because none is installed there. What the
owner has to decide is section 5 of the report: the shape of a browser page in Rust, how the module
comes into the product, the arithmetic of the mathematical functions, a fixed or a given seed of
random numbers, the rule of one file, and the place in the roadmap.

### Order of 2026-12-05: the first crate on a Mac, then a local library

On 2026-12-05, after 0.1.15 was published, the owner set the next priority, in the original:

> Meine nächste Priorität: Zuerst denselben strsim-Test auf deinem Mac ausführen. Danach würde ich
> die erste lokale Bibliothek als Pfadabhängigkeit umsetzen. Der entscheidende Test wäre dann: Du
> änderst ausschließlich eine Funktion in deiner eigenen Bibliothek, lässt die Seite unangetastet
> und siehst beim Reload das neue Ergebnis. Genau das braucht man im Alltag, sobald eine Anwendung
> aus mehreren eigenen Rust-Paketen besteht.

In English: my next priority: first run the same strsim test on your Mac. After that I would
implement the first local library as a path dependency. The decisive test would then be: you change
only one function in your own library, leave the page untouched, and see the new result on reload.
That is exactly what one needs every day, as soon as an application consists of several Rust
packages of one's own.

What the developer takes from it for the plan is the developer's reading, not the owner's words:

- **First the Mac.** The acceptance of the first external crate runs on a Mac as it ran on Linux:
  the project `research/2026-12-04-first-crate/project/` served by the published 0.1.15 answers
  `1`, and `3` after the edit of the page, without a restart, as `cargo run` of the same project
  does, and the tests of the first crate pass in a checkout of the tag `v0.1.15`. The agent
  "Rusterpret Debugger" has no subscription at the moment, so the owner can run it by hand; the
  debugger runs it when it works again. A failure there comes before the local library.
- **Then a local library as a path dependency.** A project with a page and a library of its own,
  a second package of the project that the page's package names with `path =` inside the served
  folder. The acceptance is the owner's test: only one function of the library changes, the page
  stays byte for byte the same, and the next request of the page gives the new result, the same
  value as `cargo run` of the same project, without a restart. It runs over HTTP and through the
  interface (`write` of the library, then `run`), by the
  [priority of 2026-12-04](#priority-of-2026-12-04-an-agent-drives-rusterpret-through-the-interface),
  and the first request after an edit of the library is measured.
- **The risk that decides it:** the interpreter keeps translated library functions between
  preparations. A function of the local library whose body changed and whose name did not must
  never run in its old form. A test changes the body alone.
- **What stays as in 0.1.15:** a path dependency outside the served folder is refused, a build
  script or a procedural macro is refused also in a local library, and while the interface is on
  cargo reads no file the interface may not reach.
- **The release:** 0.1.16 began before this order and is finished with its scope. The local
  library is developed next to it from now on and takes the patch number that is free when it is
  published. The roadmap places a local library in the series 0.3.x; as with the first external
  crate it comes as a patch, and a minor number is the owner's.

### Plan of 2026-12-15: compatibility with the Rust ecosystem, 0.1.17 to 0.1.25

On 2026-12-15 the owner gave the list of the versions after 0.1.16, with their weight. Its
subject is one: a project that runs with cargo runs here with the same result, or is told why
not. The coordinator passed the list on; the wording of the table is the developer's.

| Version | What it brings | Weight |
| --- | --- | --- |
| 0.1.17 | the known silent differences from native Rust go: the environment variables of cargo, flags for the compiler, the panic profile, a global allocator from a dependency, the cache after a change of a module. Where a setting is not applied yet, the answer is 501 with its name, never 200 with another value | critical |
| 0.1.18 | local crates and path dependencies | very high |
| 0.1.19 | dependency updates by themselves, and the cache | very high |
| 0.1.20 | the configuration of cargo, its environment and flags for the compiler | high |
| 0.1.21 | several crates that depend on each other | |
| 0.1.22 | workspaces | |
| 0.1.23 | structured runtime errors for AI agents | high |
| 0.1.24 | behind the interface a program holds no place outside the served folder (set on 2026-12-19 and 2026-12-20, see the decisions) | |
| 0.1.25 | behind the interface the compiler reads no file itself that the loader did not give it (set on 2026-12-20, see the decisions) | |
| 0.1.26 | behind the interface a crate is compiled inside Rusterpret, with a loader that reaches the folder of the crate and the sources of the toolchain alone (set on 2026-12-20, see the decisions) | |
| 0.1.27 | speed and memory | medium |
| after it | a prepared standard library whose files are named by the placeholder, so that the compiler prints `<toolchain>` itself and no text is replaced behind the interface; the real path is put back where the interface is off (coordinator, 2026-12-20, see [Open work](#open-work)) | |
| 0.1.28 | stabilisation, regressions and the comparison of the platforms, with the switch by kinds of tests a machine does not allow (see [Open work](#open-work)) | high |

What follows from it, decided by the coordinator on 2026-12-15:

- **The local library stays in 0.1.17,** where it was finished and checked before the list
  arrived. 0.1.18 hardens it: what the list calls local crates and path dependencies.
- **The wrapper moves to 0.1.20.** The draft on the branch `cargo-calls` (`2fd6b60`), Rusterpret
  as `RUSTC_WRAPPER` for every unit, was planned as 0.1.18. It is the way to take `[lints]`,
  rustflags and `CARGO_*` from cargo, which is the subject of 0.1.20. Until then a setting that
  is not applied is refused with its name.
- **0.1.19 begins with the lockfile.** When the version of a local library changes, `cargo run`
  writes the new `Cargo.lock` and Rusterpret answers 500 until someone ran cargo. The first case
  of 0.1.19: Rusterpret brings the lockfile up to date as `cargo run` does, without the network
  for local paths, and the same server process answers afterwards.
- **Before its version, a case answers loudly.** Crates that depend on each other beyond what
  0.1.17 runs (0.1.21) and workspaces (0.1.22) are refused with 501 and the reason until then.
- **No version waits for the owner's approval** (owner, 2026-12-15). Each is published when the
  release procedure is complete. A new minor number stays the owner's.

### Plan of 2026-12-21 (coordinator): after the plan of 2026-12-15

With 0.1.28 the plan of 2026-12-15 is done. The coordinator set the two versions after it on
2026-12-21, in the same thread, without asking again; a new minor number stays the owner's, and
the coordinator asks the owner about it.

| Version | What it brings |
| --- | --- |
| 0.1.29 | the point "after it" of the plan of 2026-12-15: a prepared standard library whose files are named by the placeholder, so that behind the interface the compiler prints `<toolchain>` itself and no text of a diagnostic is replaced any more. It closes the guess of the path of the toolchain through `include!` and `#[path]` and the replacement at the time of translation; without the interface the real path comes back, the same bytes as with 0.1.28. A plan with its outline and its question for the measurement (the preparation of the library, the cold start, the key of the cache) goes to the coordinator before anything is built; a reviewer and the Mac as for 0.1.26 |
| (no version) | the cause of the memory the analysis processes hold more since 0.1.27: closed as a finding on 2026-12-22 without a version, see BENCHMARKS and "Left open by 0.1.29" |
| 0.1.30 | from the inventory of 2026-12-22, a silent semantic error first: the place of a `panic_any` inside a crate (W1), and an item in `.ctors` or `.dtors` refused (W2); tests for a link that leads nowhere (P1) and a crate with a named pipe without the interface (H1) |
| 0.1.31 | the guess of the cargo home and of the cache folder through the text of a diagnostic behind the interface (L1), with the time of a right and a wrong guess (P9); `about` in a session of the playground (L5) if it stays small |
| 0.1.32 | the preparation of the standard library: a limit for the wait for the lock (H2) and the preparation in the background (H3) |
| after 0.1.32 | the name of the crate of a page of a project, as cargo forms it, so that `module_path!` and `type_name` answer as natively (part of W5; decided by the coordinator on 2026-12-22): the seed once per project under that name, measured for the first request, the request after a save and memory. A probe showed what hangs on the name: with another name the 973 functions of the seed are still taken, and the first preparation translates 67 instead of 30 functions, because generic instances made in the page carry the crate that makes them in their symbol name, which is the key of the stock. A single file outside a project stays as it is on purpose: natively its crate is named after the file, and no project says otherwise |
| then | the proofs of the inventory that are tests alone (P2, P5, P7, P8, P10 to P13) |

### Version model

- **Patch numbers are the rule.** Every release takes the next patch number, whether it hardens or
  adds a capability. Work that exists is kept.
- **A minor number is given by the owner.** The roadmap as it arrived gave every new capability of
  the language a minor version at once. On 2026-11-28 the owner changed that to: 0.N.0 when the
  series N of the table below has really passed its proof, decided by the developer. That is how
  0.1.0 came about. On 2026-11-29 the owner took the decision back to himself: the developer
  reports that a series has passed its proof and asks, and until the owner answers, the next
  release is the next patch number.
- **A milestone is reached** when the defined use case passes natively and interpreted, the critical
  open deviations are fixed, the risk checks that are due are complete and the comparison measurement
  is recorded. Single errors can still be fixed later in a maintenance patch.
- **The patches after a milestone harden it:** corrections, regression tests, fuzzing, limits on
  resources and measured optimisations that do not change behaviour. A night of tests needs no
  release of its own.
- **Development, local acceptance and publication are separate steps.** Until 0.0.2 the owner
  approved every release. Since 2026-11-28 the developer publishes once the release procedure is
  complete.
- **A series is hardened completely before the next one begins** (owner, 2026-11-30): its patches
  are done and its checks have passed. This holds for the step from 0.1.x to 0.2.x.

### Series of 2026-11-30

The product goal up to 0.9.x: a developer installs Rusterpret on Linux or on Apple Silicon and
starts an ordinary Rust application with a `Cargo.toml`. It uses external crates, processes forms
and JSON and stores data durably. The way of working stays the same in every version: change a
`.rs` file or a local module, save, reload the page; Rusterpret checks the code with the Rust
compiler; the running server delivers the new result or an understandable diagnostic; after the
correction the same address works without a restart. The management of cases is the first
reference application. The engine provides general capabilities. What a case is, when it is done and
how it is shown is decided by the Rust code of the application.

| Series | What it brings | Acceptance |
| --- | --- | --- |
| 0.1.6 | a page stores a change bindingly and reads it later | over the real HTTP server: two clients finish two different cases at the same time, both get their confirmation only after the store succeeded, a repeated `POST` for the same case adds no entry, a complete stop and a restart with the same data, the plain list without a confirmation parameter shows both as done, and a failed write is reported in the answer while the stored state stays readable |
| 0.1.7 to 0.1.x | a second platform and figures to compare | the documented installation from a fresh environment on Linux x86_64 and on the owner's Mac Studio with Apple Silicon, the same example application on both. Measured separately: the first request after the start of the server, the first request of the same page after an edit, repeated requests of the prepared page, with machine, system, toolchain, version, example and number of measurements. The one-time setup of the toolchain or the standard library is reported apart |
| 0.2.x | Rust execution checked systematically | native comparisons where errors can touch several features at once: calls, return values, closures, trait objects, error paths and the observable run of destructors. Every confirmed wrong result gets a small permanent program, and a catalogue of executable examples shows which forms of a feature and which operations of the library were checked. A future woken through a stored waker is a semantic test of its own: `Pending`, the wake, `Ready` with a fixed result, resumed exactly once, natively and interpreted, a missing capability reported apart from a wrong result. Acceptance: the comparisons are reproducible, and a deviation can be tied to a program, an input and a version |
| 0.3.x | Cargo projects and first external crates | an application with `Cargo.toml` and `Cargo.lock`, a local library and a published crate. A fresh installation starts the example from the guide, Rusterpret uses the dependencies resolved in the lockfile, a page calls the local library and the external crate, an edit of the local library appears at the next request of the page concerned, further requests of the same version use the prepared results, and single `.rs` files still run |
| 0.4.x | JSON with `serde` | `serde` and `serde_json` with a type of the application that derives `Serialize` and `Deserialize`, the whole way from the resolution by Cargo through the features and the procedural macros to the interpreted run. Valid JSON is read, processed and answered correctly, invalid input gets an understandable error, and the data are compared with the native variant |
| 0.5.x | parallelism and the control of workers | where a request really waits: at the HTTP entry, for an analysis process, for the preparation of the same page or in the interpreter. The debugger studies PHP-FPM, Node.js and Uvicorn from their official documentation, and every proposed optimisation gets a before-and-after test on the same machine. `pub async fn run` and `pub async fn post` become entry points, with an executor of Rusterpret, and synchronous pages stay usable. Acceptance: the answer time of the prepared page A is measured while page B is prepared after an edit; several requests that arrive at the same moment for the same new source start exactly one preparation; with busy workers the waiting, the limit of resources and the answers are traceable; measurements show the effect on answer times and memory; with exactly one execution worker, A has demonstrably reached `Pending`, then B finishes completely on the same worker including its HTTP answer, and only then the event wakes A and exactly one complete answer is observed |
| 0.6.x | load, failure and restart | a slow request, an analysis process that ends unexpectedly, an orderly stop and a restart with data, under agreed and reproducible load. For every failure it is documented what the client sees, how the next request is handled and which data survive the restart. Confirmed writes are there afterwards |
| 0.7.x | installation, hosting and updates | an administrator installs a given version on a fresh Linux server, runs an application as a service, updates the runtime and goes back to the previous supported version. The same state of the application runs locally on Apple Silicon. A second person can follow the steps, and update and return start the example and read its data correctly |
| 0.8.x | a second application | another developer builds a small application of their choice from the public documentation. Where they need help or see unexpected behaviour is recorded and prioritised by its effect on the way of working, and they try the most important corrected ways again |
| 0.9.0 to 0.9.x | stabilisation for 1.0 | 0.9.0 fixes the supported scope of 1.0: platforms, toolchains, features of the language, tested combinations of crates, public interfaces and known limits. The later 0.9.x versions fix errors, regressions and gaps of the documents. The common acceptance run: a fresh installation and start, a changed file or module and the new result, external crates, forms and JSON, two changes stored at the same time and read after a restart, prepared pages during a running analysis, a failed worker, an orderly stop, an update and a return. The final report names exactly which version passed which check on which platform and what is open before 1.0 |

Rules of this plan:

- **A silent semantic error comes first.** When the interpreter accepts supported Rust and quietly
  gives another result than native Rust, that error goes before the next feature: reduced to a
  small program, run natively and interpreted with the same inputs and comparable settings, the
  expected and the actual result recorded, kept as a regression test, and both ways checked again
  after the correction.
- **Work with the debugger.** The agent "Rusterpret Debugger" agrees every block of work with the
  developer before it begins: the question, the commit, the method, the budget of time or resources
  and the expected result. After every block it reports the version, the platform, what it did, the
  result and what is open, and for an error a call that reproduces it and the expected behaviour.
  The developer decides what goes into Rusterpret.
- **The test fits the question:** browser flows over real HTTP, the semantics of Rust against native
  reference programs, changes of speed with comparable before-and-after measurements. Miri runs
  aimed at fitting parts of the engine, agreed beforehand with the debugger, and the property it
  checked is recorded.

### Order of 2026-12-04: the Mac tests, then the first external crate

On 2026-12-04 the owner set the order of the next work: first the four tests of 0.1.11 that have
not run on a Mac, then the first external crate as the goal of the product. The reason the owner gave: for the
examples the fast reload is well proven by now, and the larger gain lies in running more of the
Rust that developers already write. The owner judged from the published changelog and the
measurements of the project, without a run of 0.1.11 of the owner's own.

Later on the same day the owner drew the playground before every other open order (see
[Playground of 2026-12-04](#playground-of-2026-12-04-a-session-behind-a-link-before-the-other-open-orders)).
The first external crate keeps its acceptance as it is written here and is no longer what follows
0.1.12: the playground comes first, then the section of the README for assistants with the runs
of real clients and the submissions, then the crate.

**The four tests** belong to step 3 under [Checking a Mac by hand](#checking-a-mac-by-hand). The
agent "Rusterpret Debugger" leaves them out of the suite, because it does not reproduce a swap of
a path during a running access to a file:
`remove_dir_all_removes_only_the_link_when_a_folder_is_swapped_for_one_before_it_is_opened`,
`remove_dir_all_works_on_in_the_open_folder_when_it_is_swapped_for_a_link_after_it_was_opened`,
`a_folder_swapped_for_a_link_between_the_check_and_the_use_of_a_path_keeps_the_call_inside` and
`a_page_climbs_no_higher_than_the_served_folder_from_a_folder_moved_out_of_it`. With these four
left out, the agent ran the steps 1 to 4 for the published 0.1.11 on the MacBook on 2026-12-04:
86 tests passed, none failed and 2 were ignored. Step 5, the benchmark, is an open item of its
own. In a checkout of `v0.1.11` the four run with

```console
$ cargo test -- swapped climbs --nocapture 2>&1 | tee ~/rusterpret-results/swaps.txt
```

They are done when a run on a Mac is recorded with this output. The agent evaluates such a record
and does not make the run.

0.1.12 adds three tests of the same kind, which the agent leaves out in the same way:
`an_operation_of_the_interface_stays_inside_when_a_folder_is_swapped_for_a_link_between_its_check_and_its_use`,
`a_file_a_page_and_a_module_are_read_where_they_were_checked_when_a_folder_is_swapped_for_a_link`
and `a_link_a_page_makes_while_the_interface_is_on_leads_no_checked_read_out_of_the_served_folder`.
In a checkout of `v0.1.12` all seven run with

```console
$ cargo test -- swapped climbs a_link_a_page_makes --nocapture 2>&1 | tee ~/rusterpret-results/swaps.txt
```

A try on 2026-12-04 to run them on a macOS runner of GitHub did not start: the token of the
project may not push a workflow. Such a run would also not be the owner's Mac, and the record
would have to name the runner and its version of macOS.

**The first external crate.** The proof the owner asks for: a small project with a `Cargo.toml`, a
`Cargo.lock` and one ordinary library as a dependency. The developer changes their page, reloads
it and gets the result of a call of that library. As an acceptance over the real HTTP server, in
the steps the debugger put it into:

1. The project holds a `Cargo.toml`, a `Cargo.lock` and a page. Its dependency is an ordinary
   library from outside the project, in the version the lockfile names.
2. `rusterpret serve` is started once on the project. A request for the page answers 200 with the
   first expected value, and that value is the result of a call of the library from the page.
3. The page is changed and saved. The next request to the same running server, without a restart,
   answers 200 with the second expected value, which again comes from a call of the library.

What the rules of this document add: the case names the package, its version, the lockfile, the
features, the edition, the target, the toolchain, the entry point and the expected behaviour (see
[What "all crates" means in a test](#what-all-crates-means-in-a-test)). Both expected values come
from the same project run natively with cargo, not from a calculation by hand. The code of the
library runs in the interpreter, from its MIR. No request generates machine code, links or starts
cargo. What cargo does for the dependency is a preparation of its own, and its cost is measured and
reported apart from the two requests.

Where this stands in the plan: it is the beginning of the row 0.3.x of the table above, taken
before the row 0.2.x. The rows themselves are unchanged: the local library, the fresh installation
from the guide, the edit of a local library and the reuse of prepared results stay with 0.3.x. The
releases that carry it take the next patch numbers of 0.1.x (see [Version model](#version-model)),
and a silent semantic error still comes first. The developer reads "ordinary" as a published
library written in Rust without a build script, a procedural macro or foreign code. The library is
`strsim` 0.11.1 (MIT, no dependencies, no feature needed, `#![forbid(unsafe_code)]`), which the
debugger chose in a planning block on 2026-12-04, with `adler2` 2.0.1 as the alternative. The
acceptance uses the debugger's project in `research/2026-12-04-first-crate/project/`, and no other
variant. Its page `index.rs` returns the distance of `strsim::hamming("café", "cafe")` as an `i32`,
natively `1`. The edit replaces it with `index-two.rs`, which changes only the second string,
`strsim::hamming("café", "Kanu")`, natively `3`. Both values were run natively on the Mac and on the
Linux machine on 2026-12-04. The probe and the outputs of the debugger's run are in the same
folder. State on
2026-12-04 in the evening: 0.1.15 runs this acceptance, see its changelog and
[Decisions so far](#decisions-so-far).

### Series of 2026-11-28, replaced on 2026-11-30

| Series | What the user can do afterwards | Proof before the next series |
| --- | --- | --- |
| 0.0.x Harden the base | use the existing single page reliably, also with errors and simultaneous changes | pairs, cache and analysis processes checked again on the current state. A time limit for the analysis and the recovery, tested with an analysis process that is blocked on purpose. The whole process tree measured over repeated edits |
| 0.1.x Arithmetic | evaluate ordinary expressions with division, remainder, negation, bit operations, shifts, conversions, integer and floating-point types | a catalogue of edge values per type, a native reference with the same overflow configuration, division by zero, `MIN / -1`, casts, NaN and signed zero |
| 0.2.x Data and memory | use own structs, enums, patterns, arrays, slices and mutable references | read and write nested fields, partial moves, reborrows, alignment, zero-sized types, cleanup across several calls, the order of destructors compared with the native run |
| 0.3.x Abstractions and library | combine generics, methods, traits, trait objects, closures, iterators, `Option`, `Result` and `?` | an existing Rust function filters a list of typed records and returns a result. Generic instances, dynamic calls and drop paths are covered. The used parts of `core` and `alloc`, the heap and the intrinsics have an explicit contract |
| 0.4.x Several files and live display | edit files with `mod` and `use`. On request a saved change appears in the open browser by itself | three records, a shared filter in a second file, two pages. A save changes both pages. Create, delete and rename a file, make a type error and fix it. File system events and server-sent events carry the new generation without polling. After several saves the last state is shown |
| 0.5.x Cargo projects and pure Rust crates | open existing cargo projects with workspace members, features, `cfg`, a lockfile, local and registry dependencies | an unchanged example project with one pinned pure Rust crate and a transitive dependency runs natively and interpreted. Two feature combinations, a change of features, an offline run after the preparation and an edit of a local dependency are measured. `macro_rules!` is covered |
| 0.6.x Derive, procedural macros and build scripts | use common projects with code generation and derived implementations | `serde` derive and `serde_json` for a round trip, and a build script with a generated source file in `OUT_DIR`. Host build and target build are separate. Relevant changes of files, environment and manifest invalidate the cache, unchanged inputs stay warm |
| 0.7.x Standard library, `unsafe` and native interfaces | use files, time, the environment, memory operations and native libraries on approved hosts | defined behaviour of raw pointers, layout, uninitialised memory, freeing, panic and unwinding, drop. One SQLite call with `rusqlite` against the same local database, natively and over the defined ABI bridge. Native callbacks, errors and the release of resources are accepted separately |
| 0.8.x Concurrency and async | run threads, atomics, synchronisation, futures and an existing async runtime | first a future with a controlled waker, then a Tokio example with a timer, a channel and local input and output. Cancellation, wakeups, shutdown and a reload during a running request. For nondeterministic programs the permitted states and the progress are compared |
| 0.9.x Speed of the interpreter | run programs with loops, calls, text processing and collections with a short wait | processor and allocation profiles for a fixed set of programs. Compact bytecode, fewer dispatches and fewer copies are each measured separately against the existing interpreter. The optimised and the normal execution pass the same semantic tests |
| 0.10.x Broad compatibility | use existing projects across editions and target platforms | an inventory of the stable language, the standard library and the platform functions against the reference version. Open cases such as constant evaluation, unions, intrinsics, SIMD, inline assembly, thread-local storage, ABI and platform calls are worked one by one. Public example projects, fitting tests of Rust itself and a matrix of crates run on two reference hosts |
| 0.11.x Delivery and long use | install in a fresh environment and work on a real project for a whole day | installation and update, cold start, repeated edits, parallel requests, renamed files, recovery from errors. A fixed long run records the memory of interpreter, server and analysis processes, file descriptors, threads and waiting times. Windows only for configurations proven there |
| 1.0.0-rc.N, then 1.0.0 | install a stable, documented interpreter with reproducible proofs of compatibility and speed | the same unchanged project of several crates is installed freshly, tested natively, run interpreted and changed in the browser, and its benchmarks are reproduced. Toolchain, platforms, limits, the origin of the results and the upgrade contract are documented ready for publication |

Further minor series are allowed, for example when the ABI or threading needs a series of its own. An
open part of the promised scope of 1.0 moves the release. During development, small early trials with
a real crate uncover wrong assumptions about the architecture before they are built out.

### What "all crates" means in a test

Every case names the package, its version, the lockfile, the features, the edition, the target, the
toolchain, the entry point and the expected behaviour. Resolving, preparing, running, comparing the
result and reloading are told apart. A successful `cargo check` proves only a part of the way.

| Class | Proposed reference case | Proof of its own |
| --- | --- | --- |
| Pure Rust library | a small pinned library with a transitive dependency | the public API on several inputs and with changing features |
| Macros and code generation | `serde` with derive, `serde_json`, an own `build.rs` fixture | a changed macro and a changed input of the code generation are followed correctly |
| Operating system and native dependency | `rusqlite` with the system library and separately with the bundled SQLite | host preparation, link information, ABI, data and resources for each configuration |
| Async and threads | Tokio with runtime, time and I/O features fixed beforehand | permitted results, termination and a correct shutdown |
| Target-bound crates | one concrete case of an intrinsic, SIMD or assembly per reference platform | the required processor capabilities are recognised and the result is checked against the native run |

Library code written in Rust runs from its MIR as far as that is available. Host functions have named
interfaces. For truly foreign machine code each case chooses an explicit native bridge or a fitting
emulation. On a reload a running request finishes on its own generation of the code, and new requests
consistently get the new one. Background tasks and external resources need a defined lifetime and a
controlled end. Migrating data across processes when types change is a contract of its own.

### Speed targets

These are proposed budgets, not measurements and not guarantees. The browser measures the moment of
rendering separately from the arrival of the HTTP answer.

| Case on a fixed reference host | Measured from, to | First target |
| --- | --- | --- |
| A small prepared page | request until the complete local HTTP answer | p95 ≤ 1 ms |
| Edit of a small one-file program, analysis process warm | first GET after the write until the answer | p95 ≤ 15 ms |
| A small page of several files, browser open, dependencies warm | save until the new generation is rendered visibly | p95 ≤ 100 ms |
| A fixed project of medium size with several crates, edit in a leaf module | save until the visible result with a warm cache | p95 ≤ 250 ms as a goal, reviewed after the first baseline |
| Computing speed of the interpreter | run time of the same function without HTTP, and end to end | for 0.9.x at least twice as fast as the frozen interpreter it started from, as the geometric mean of the processor cases, with the distance to native release Rust reported per case |

The first two cases are measured in [`BENCHMARKS.md`](BENCHMARKS.md) on the Ryzen 9 3950X. 0.0.2 met
both: a p95 of 0.166 to 0.186 ms for a reused 7-line page and of 5.970 to 6.266 ms for the first
request after an edit. 0.0.3 meets the first with 0.169 to 0.192 ms and misses the second: 18.952 to
20.042 ms for the 7-line page and 59.912 to 61.646 ms for a program of 196 lines. 0.1.0 meets the
first with 0.180 to 0.204 ms, and the second for small programs: 10.521 to 11.061 ms for the 7-line
page and 12.646 to 13.742 ms for 59 lines. It misses the second for larger ones: 46.684 to
50.298 ms for a program of 196 lines and 31.222 to 36.703 ms for a page with a module. The time
from a save to the visible page in the browser has no measurement yet.

The benchmarks continue from 0.0.x. Recorded separately: cold installation with downloads, first
preparation without a cache, server start, warm cache, an edit in a leaf module, an edit of a central
dependency and parallel readers. The processor cases are arithmetic, dynamic calls, iterators,
building strings, JSON and allocations. Comparisons use the same host, the identical source, the same
data and the same semantic settings, and the outputs are checked. Published are the median, p95, for
load cases also p99, the spread over at least three runs, the number of samples and the resident
memory of the process tree. A single case must not hide behind a mean. An optimisation needs a
profile, the values before and after and green regression tests. First the reuse of analyses and
targeted invalidation, then the measured hot spots of the interpreter. A JIT is not part of this plan.

### Hardening of a series

The rules stay in the [test plan](#test-plan). Beyond what it holds today the roadmap asks for:

- **Parser, decoder, import or bytecode format changed:** fitting property tests and a short fuzz run
  at once, on own code with a synthetic corpus. An invariant for bytecode: a supported program gives
  the same result before and after serialisation. New finds are minimised and kept.
- **`unsafe`, pointers, memory management or foreign functions changed:** core cases that run on
  their own under Miri before merging, and the host ABI and the system integration natively as well.
  The whole server with the compiler, the network and child processes keeps its native integration
  runs.
- **Synchronisation, atomics or the borders of modules changed:** the concurrent paths natively,
  small models with Loom where they fit, and the existing architecture guards.
- **Deep runs on an isolated, fixed git state** in a worktree. Unsaved changes of the user are
  protected.
- **`full` runs independently on the release candidate.** Its 115 minutes are the limit of the
  profile. Endurance tests of several hours are a planned run of their own on the same candidate, and
  benchmarks run separately on a quiet machine.
- **Toolchain, build dependency or lockfile changed:** with a new pinned compiler also the
  translation of MIR, formatting, ABI, installability and the matrix of crates are checked again.
- **A schedule counts as active** after the first automatic run that is proven.

### State of the series

Against the series of 2026-11-30: 0.1.6 passed its acceptance over the real HTTP server, in the
tests and in an independent check by the debugger (see the changelog of 0.1.6). 0.1.7 measured the
fresh installation on Linux and the three requests the series asks for, and prepared the Mac. On
a MacBook of the owner with Apple M5 Max the agent "Rusterpret Debugger" installed 0.1.7 with the
installer of the README, served the first page and its change, measured three fresh installations
with the same example application as on Linux, and ran the tests: two failed there. 0.1.8 changes
the server and the test for both. On the same MacBook the published 0.1.8 passed on 2026-12-03:
the installer, the first page and its change, and all 80 tests (see the changelog of 0.1.9), the
code of 0.1.9 passed all 84 tests there after its publication (see the changelog of 0.1.10), and the
published 0.1.10 passed the installation, the first page, all 88 tests and the storage example
there (see the changelog of 0.1.11), and the published 0.1.11 the steps 1 to 4 with 86 of its 90
tests, the four that swap a folder left out (see the changelog of 0.1.12). The
owner ran the tests of a candidate of 0.1.7 on a Mac of the owner with Apple Silicon. The
acceptance of 0.1.7 to 0.1.x is not complete: the speed of the same pages on a quiet Mac, against
the previous version, is not measured yet, and whether a check on the MacBook stands for the Mac
Studio the series names is for the owner to decide. The table below records the series of
2026-11-28 and how 0.1.0 came about.

| Series | State | Evidence |
| --- | --- | --- |
| 0.0.x Harden the base | proof passed with 0.1.0 | pairs, cache and analysis processes are tests of every run. The limit of a preparation with analyses held at the gate, the recovery, and the memory of the process tree over 20,004 preparations (`endurance`, `BENCHMARKS.md`) |
| 0.1.x Arithmetic | proof passed, number given with 0.1.0 on 2026-11-29 | the catalogue `tests/programs/arithmetic.rs` with 25,456 cases and no deviation from native Rust, 66 of the compiler's own 70 files for arithmetic with the other four listed and none of them wrong, the mathematical functions bit for bit (`math.rs`), the due checks `random-deep` and `fuzz-request`, and the comparison with native Rust in `BENCHMARKS.md` |
| 0.2.x Data and memory | begun, not proven | structs, enums, patterns, arrays, slices and references run since 0.0.3 and are compared with native Rust by `shapes.rs`, `collections.rs` and `details.rs`. The proof of the table above is missing: partial moves, reborrows, alignment, zero-sized types and the order of destructors as a catalogue, and the compiler's own files |
| 0.3.x Abstractions and library | begun, not proven | generics, traits, trait objects, closures, iterators, `Option`, `Result` and `?` run since 0.0.3 (`abstractions.rs`, the acceptance example). Unwinding works since 0.1.0 (`unwinding.rs`). The contract for the used parts of `core` and `alloc` is missing |
| 0.4.x Several files and live display | begun, not proven | local modules with a shared module and a module file that appears later are tests. A display that updates the open browser by itself does not exist |
| 0.5.x and later | not begun | |

What the number 0.1.0 says: the arithmetic of the stable language on the pinned compiler behaves
like native Rust wherever it was compared, with the same overflow checks, on Linux on x86_64. What
it leaves open: nothing was run on macOS or Windows, `f16`, `f128` and the fast-math intrinsics
are answered with 501, and arithmetic inside threads is not part of it because threads are not.

**State of 0.1.x on 2026-12-22, after 0.1.33,** written for the decision about 0.2.0. Only what a
test, a run or a measurement in the changelog shows is counted here.

What 0.1.17 to 0.1.33 brought, each version checked by an agent that did not write the code and,
since 0.1.23, before its release on a Mac with Apple Silicon:

- **Projects as cargo builds them (0.1.17 to 0.1.22):** local libraries named by `path`, the files
  cargo reads (lockfile, configurations, `[patch]` and `[replace]`), the settings of a page and of
  each library taken from cargo's own calls of the compiler, projects of several crates that
  depend on each other, and workspaces. Matrices of 37 and 41 projects answered as `cargo run`.
- **Errors as data (0.1.23):** kind, place and chain of calls of an error in every answer of the
  interface, and the place native Rust names; a payload thrown inside a crate has its place since
  0.1.30, and a payload where the caller is tracked since 0.1.30 as well.
- **The border behind the interface for programs (0.1.24 to 0.1.26, 0.1.29, 0.1.31):** a program
  reads no path of the machine outside the served folder that it did not write itself; crates are
  compiled from the files of their own folder; no text of an answer is replaced. Every answer
  behind the interface in the tests is read for those paths, 4,973 in one run.
- **Speed and memory (0.1.27):** an analysis process answers before the compiler tears down, and
  a server keeps one seed for all its pages; every change measured in turn against the version
  before it.
- **Stabilisation (0.1.28 to 0.1.33):** a crate compiled again is translated again; special files
  are refused at once; the inventory of what 0.1.x leaves open; `.ctors` and `.dtors` refused;
  the preparation of the standard library waits with a limit and is shared by the requests; and a
  page that is a target of its package has the name cargo gives it.

What the inventory of 2026-12-22 still holds, by kind (the tables above; a row can hold a part
that is closed and a part that stays):

| Kind | Rows | Closed in 0.1.30 to 0.1.33 | Open on purpose | Later series or the owner's | Proposed for 0.1.x |
| --- | ---: | --- | --- | --- | --- |
| Wrong result | 10 | W1, W2, the name of a target in W5 | W3, W4, W7, W10, most of W5 | W6, W8 | W9 |
| Leak behind the interface | 7 | L1, L7 | L2, L3, L4, L6 | L5 (border of the playground) | none |
| Hang | 6 | H2, H3; H1 has its test | H1, H4, H6 | H5 | none |
| Missing proof | 27 | P1, P9 | P11, P13, P14, P18, P19, P21, P22, each in part | P16, P23, P24, P25 | P2 to P8, P10, P12, P15, P17, P20, P26, P27 |
| Convenience | 22 | none | C7, C11, C17, C20, C22, each in part | C10, C15, C16, C18; C3 and C21 are decisions | C1, C2, C4, C5, C6, C8, C9, C12, C13, C14, C19 |
| Gap in measurement | 11 | none | M2, M7, M8, M10 | M9, M11; M3 is the owner's | M1, M4, M5, M6 |

What is missing as proof before a series can be called done, in the words of the roadmap:

- **The speed of the same pages on a quiet Mac against the previous version** (M3): never measured
  with `measure.py`; whether the MacBook stands for the Mac Studio is the owner's decision.
- **The tests that never ran on macOS** (P3, P4), the border of the playground (P16), Windows
  (P24), and no assistant on Linux (P18).
- **No schedule is active** for `full` before its first automatic run on 2026-12-27; `nightly` has
  one since 2026-12-24 (P6).
- **The entry of the MCP Registry** lists 0.1.16 and 0.1.21 only (P26); the step is the
  coordinator's and waits for the owner.
- **The proof of the series 0.2.x itself** (P23): the catalogue of partial moves, reborrows,
  alignment, zero-sized types and the order of destructors, and the compiler's own files.
- **Two differences of speed nobody explained** (M1, M5): the analysis processes hold more memory
  since 0.1.27, and requests that only interpret differ between builds of the same code; three
  comparisons in turn in 0.1.31 and 0.1.32 showed the second following the build, not the code.

### The first work order: harden 0.0.x

Independent finds are spread over as many patches as needed. The roadmap placed this series before
the language. The work on the language was already in progress when it arrived, so the hardening
followed on the same code. All three items are done with 0.1.0.

1. **An analysis that never ends** was not stopped. It asked for a settable time limit: with an
   analysis process that is held at the gate, the waiting request ends reliably, every request that
   waits with it gets the same defined answer, another page that is already prepared stays reachable,
   and after the release or the replacement of the process the next valid request is served. Done:
   the limit, which also covers the wait for a free analysis process, its default from a
   measurement, and two tests with analyses held at the gate.
2. **Memory over many edits.** On a fixed state, the memory of the server and of all analysis
   processes over many preparations: cold start, warm phase, number of preparations, parallelism and
   the trend. Done: the ignored test `endurance` measures 5,001 preparations with one client and
   20,004 with four. Three runs found no growth without bound. The tables are in `BENCHMARKS.md`.
3. **The test plan against the roadmap.** Done: deep runs on an isolated copy, a check in every run
   that Miri and Loom still have nothing to check, coverage-guided fuzzing of the HTTP parser, and
   the state of the schedule reported, and since 2026-12-24 a schedule for `nightly`. Still missing:
   the first automatic run of `full`. It is in the open work.

State on 2026-11-28: when the roadmap arrived, a new interpreter core with new capabilities of the
language was already in progress in the working tree, numbered 0.0.3 in its manifest. It kept that
number: a minor number is given for a milestone that is reached, not for one that is begun. The
version after it is 0.1.0, because with it the series 0.1.x passed its proof.

## Open work

### Plan for five gaps in measurement (2026-12-27)

Asked for by the coordinator: for each gap the question, the phase of `measure.py` that answers it,
and the rule by which the result is read, written down before the run. None of it has run. Each
runs alone on a quiet machine (pressure of input and output below 25 percent in the last 10 s
before and after), and a run that was not quiet is a search and is repeated.

| Gap | The question | With what | How the result is read, decided before |
| --- | --- | --- | --- |
| M5 | Does the request that the step limit stops move by more than the threshold between two starts of one installed program? `fib(27)` is answered by M16 | rounds in turn with `ab.py`, the installed program beside itself, 15 rounds, twice, the second time reversed | at most 4 percent apart in both runs: closed, the threshold holds for this row as well. More in both runs: the row gets a threshold of its own, the measured distance rounded up to a whole percent. More in one run alone: repeated once, then read as the worse |
| M15 | Does the first start in an empty home directory take longer than 16 s when the disk is quiet? | phase `install` with `--rustup fresh`, three times in turn, the pressure read before and after each | all three between 14 and 16 s: closed as a finding of the disk, with the three numbers. One above 20 s on a quiet disk: a fault to look into, and the row stays open with the run as its evidence. Anything between: the three numbers are published as the range and the row is closed |
| M4 | Is the save of 20 ms the disk holding a writer back? | phase `written`, once quiet and once beside a writer that keeps the pressure above 25 percent | median at most 9 ms quiet and at least 15 ms under pressure: closed, the cause is named. 15 ms or more on a quiet disk: open as a fault. Neither: closed as not reproduced, with both medians |
| M6 | Is the first request of a fresh process of about one second a property of the program? | phase `starts` with `--starts 30` | at least 28 of 30 between 0.9 and 1.1 s: a property; the number goes into the benchmarks and the row is closed, what the second consists of is a new row if someone needs it less. Fewer: the distribution is published and the row stays open. The other single requests of the row are closed as not repeatable, as the row already says |
| M1 | How much memory do the analysis processes of four clients on four pages hold at most? | phase `endurance`, two rounds of 55,000 preparations | the higher of the two rounds becomes the stated number of 0.1.x in the benchmarks, with both rounds beside it; no cause is claimed. If the two rounds differ by more than 25 percent, a third decides which is repeated |

### What 0.1.x still leaves open (inventory of 2026-12-22)

A draft for the coordinator, written on the state `104f166` (0.1.29 as published, plus the finding
about the fourth arena) by reading, without a run of cargo, of the server or of a test. Its
sources: every item of this section, the sections "The price, and what stays open", "Not supported
yet", "What the review found" and "Verification" of the changelog from 0.1.17 to 0.1.29, the
"Known limits of 0.1.29" and "What a page can read while the interface is on" of the README, and
the notes about what was not measured or not explained in `BENCHMARKS.md`. The items older than
0.1.17 were taken from the list below and looked up in the later changelogs by their words; they
were not proven again. An item that a later version closed is not listed; the count is at the end.

Each item has one kind:

- **wrong result:** an answer or a datum that differs from the native program or from `cargo run`
  without a word. A refusal with 501 or 500 where cargo runs is loud and counts as convenience.
- **leak behind the interface:** something a program behind `--api` learns about the machine
  outside the served folder.
- **hang:** a request or a start that waits where it should answer, or a resource without a limit.
- **missing proof:** behaviour that is believed and that no test, no run or no platform has shown.
- **convenience:** a loud refusal where cargo runs, a message, a leftover, or a known price in
  time or disk.
- **gap in measurement:** a number that was not taken or a difference that was not explained.

The column "Test" names a test of `tests/acceptance.rs` that holds the open state, found by its
name or by a word of its body; "no test found" means that this search found none. The proposals
are the developer's and decide nothing: "0.1.x" stands for close in 0.1.x, "on purpose" for leave
open on purpose, "later" for a later series.

#### Wrong result

| # | What is open | From | Test | Proposal |
| --- | --- | --- | --- | --- |
| W1 | A payload thrown with `panic_any` inside a crate or the standard library has no place in `error`, and the body says `a panic without a message left the page`; native Rust names the place inside the crate | 0.1.23, "Not supported yet"; "Left open by 0.1.23" | `an_error_in_a_local_library_and_in_a_crate_of_a_registry_names_the_place_cargo_run_names` | **closed in 0.1.30:** the place is the `Location` that `std::panicking::panic_with_hook` is called with, written by the library; the test now expects the place of `cargo run` |
| W2 | `.ctors` and `.dtors` under another linker (GNU ld by `-C link-arg=-fuse-ld=bfd` or `target.<triple>.linker`): natively they run, here they do not, silently | found 2026-12-05; set for 0.1.20, not done there | no test found for another linker; `a_function_the_loader_runs_before_or_after_main_is_refused_…` holds the linker of the toolchain only | **closed in 0.1.30:** always refused with 501, a behaviour changed on purpose; natively `0` with the linker of the toolchain and `1` with GNU ld (`research/2026-12-22-0.1.30/linkers/`); the test expects 501 in a page and a local library |
| W3 | Behind the interface a variable of the environment of the server is absent: `option_env!("HOME")` gives `None` where `cargo run` in that environment gives the value | 0.1.20, "Not supported yet" | `behind_the_interface_a_question_for_a_variable_answers_alike_whether_the_server_has_it_or_not` | on purpose: the measure is `cargo run` in an empty environment, and the answer must not tell which names are set |
| W4 | A `Cargo.lock` that is a hard link to a file outside the served folder is replaced by a new file, where `cargo run` writes through the link | "Left open by 0.1.21" | no test found | on purpose: nothing is written outside the served folder |
| W5 | Values that differ from the native program by the way a page is built: `type_name` and `module_path!` name the crate `rusterpret_source`, a `HashMap` with a fixed hasher is walked in another order on x86_64, a small `HashSet` can have a smaller capacity, `Backtrace::force_capture()` captures nothing, the feature detection reports the features of the target only, the number of the thread in a panic is the one of the server, and the note about `RUST_BACKTRACE` is not printed | README, known limits; changelogs of 0.1.3 and 0.1.10 | the comparisons leave them out (`Process::told`, `Process::heard`) | on purpose for the hash table: the library is prepared with `--cfg miri`, under which `hashbrown` takes its group of 8 bytes instead of the SSE2 group of 16; an arm that prepares `hashbrown` without it gives the native table and makes a page that fills hash tables 42 to 55 percent slower (`research/2026-12-22-0.1.30/hashbrown/`), and neither `capacity()` nor the order of a `HashMap` is promised by Rust. The walk differs from 100 entries on, the capacity for a set of 1 to 7 elements. The name of the crate: **closed in 0.1.33 for a page that is the file of a target of its package,** which has the name cargo gives that target (`a_page_that_is_a_target_of_its_package_has_the_name_cargo_gives_that_target`); open on purpose for a page that is natively a module of the library (`src/foo.rs` behind `mod foo;`), which is `rusterpret_source` where the native program says `my_pack::foo`, because Rusterpret compiles every page as the root of a crate of its own, and for files below `examples`, `tests` and `benches` and in folders deeper below `src/bin` that cargo finds by itself, and for a single file; when two targets share one file, the page has the name of the library, or else of the target the manifest names first, where `cargo run --bin` gives each its own. The rest later: each needs backtraces or vector operations first |
| W6 | Output that still stands in the buffer of standard output is lost when the interpreter stops a page at a limit or at an unsupported call | README, known limits; this section | `what_stands_in_the_buffer_of_standard_output_is_logged_when_the_interpreter_stops_a_page`, `what_a_page_printed_is_logged_when_the_interface_stops_it_at_a_hidden_file` (0.1.42) | **closed in 0.1.41:** after a stop at the limit of steps, of the stack, of the depth or of memory, at something it cannot run or at a refusal of the interface, the interpreter runs the closing of the standard library (`std::rt::cleanup`) on a fresh stack with an allowance of 1,000,000 steps and takes what it writes; the steps reported stay those of the page. In that allowance code of the page can run where the closing reaches it: a global allocator of the page frees the buffer. It is bounded: with an allocator whose `dealloc` never ends, the buffer is in the log, the allowance runs out and the answer is the one of the stop (`the_closing_after_a_stop_is_bounded_where_code_of_the_page_runs_in_it`). **Corrected in 0.1.45:** the sentence of 0.1.41 named the wrong case. A page stopped while it holds the lock, inside a `Display` of its own, loses nothing, because the buffer is borrowed only while bytes are written (the installed 0.1.43 and 0.1.44 log it, `research/2026-12-28-0.1.45/w6/display-installed-versions.txt`); a page stopped while the standard library writes, with the buffer borrowed, lost it, and so did a page stopped while the standard library took the lock, which the closing then cannot take (found by the sweep of depths of the test, depth 991). **Closed in 0.1.45:** after the final stop the interpreter writes the bytes up to the length of the buffer itself, with the places of the fields from the layout the compiler gives, found once with the prepared standard library and kept with it (a first state that found them at every preparation cost 4 to 5 ms per edit of a small page, `research/2026-12-28-0.1.45/edit/`); with the buffer borrowed it writes nothing, with a second line in the message, when the length is above the capacity, when the bytes lie outside the heap of the page or touch a freed block, or when a frame of `flush_buf` stands on the stack (`what_a_page_stopped_inside_a_write_had_written_is_logged_once_and_nothing_else` without `unsafe` in its page, and `a_buffer_of_standard_output_a_page_altered_by_hand_is_not_logged` for the length above the capacity and the freed buffer; six mutations red, `research/2026-12-28-0.1.45/w6/mutations.txt`). It reads the buffer only when the state of the `OnceLock` of standard output, read from the layout as well, is the value `COMPLETE` the compiler evaluates from the standard library; a page that never printed prints nothing and gets no second line (the first of the two tests). On macOS 27.3 arm64 the cases of the first test ran green on `ef90dc9e` through a driver of the reviewer over the interface, with 103 whole, 15 rescued and 2 lost outputs in the depth sweep; the second test, which writes into the buffer by hand, did not run there (`research/2026-12-28-0.1.45/w6/macos-ef90dc9e/`); after the split the first test itself passed there on `4b6e4eab` and, with the stop of case 11 checked, on `c28d97b7` (`w6/macos-4b6e4eab/`, `descriptors/macos-c28d97b7/`) and on `e27d2df0`, the state that keeps the places with the prepared library (`w6/macos-e27d2df0/`); the second test stays not checked on macOS, the reviewer there declines it for its length made invalid on purpose and its pointer to freed memory, and its only proof for macOS is the run on Linux with the standard library of `aarch64-apple-darwin` interpreted. It rescues also when the page kept a guard of `stdout().lock()`, leaked with `mem::forget` or held elsewhere: the page is stopped and nothing of it runs any more. After the rescue it sets the length of the buffer to 0; the closing of the standard library runs only when the buffer is not borrowed, and then finds it empty, so nothing is printed a second time; the test holds that every stop of its sweep of depths without the sentence of `flush_buf` logs the buffered text, and logs it once. The limit of steps cannot be set for a test, so no sweep over each count of steps of a short page was run, and no hook was added for it. What stays: a stop between the copy of bytes into the buffer and the setting of its length is reached by no test, and the source sets the length after the copy; the output of a stopped page stays shorter than natively, where no limit stops it |
| W7 | `move` of the interface can replace a file that appears at the new path between the check and the rename; the file lies inside the served folder | this section | no test found | on purpose until `unsafe` is allowed (`renameat2`, `renamex_np`) |
| W8 | `fs::copy` on macOS copies no extended attributes. Up to 0.1.40 also: `close` of the descriptors 0, 1 and 2 answered "bad file descriptor" where the native program closes the stream | this section | `a_page_that_closes_standard_output_prints_nothing_more_and_ends_as_natively` for the descriptors | **the descriptors closed in 0.1.41:** `close` of 0, 1 or 2 succeeds once and answers "bad file descriptor" the second time; what is written to a closed standard output or error afterwards is answered with that error, which the standard library swallows as natively, and a read from a closed standard input as well. Compared with the native program by hand: `before`, nothing after the close, the flush succeeds; the installed 0.1.40 printed the line after the close. A descriptor opened or copied after such a close, which natively gets the free number 0, 1 or 2 so that what is printed afterwards goes to the file, is refused with 501 (`a_file_opened_after_standard_output_was_closed_is_refused_where_natively_it_takes_its_number`; natively the file held `into the file 4`): giving the number out as natively is not built. The extended attributes on macOS: **shown on a Mac on 2026-12-26 and set for 0.1.43** (coordinator): natively the target gets the extended attributes, the flags and the resource fork of the source, and a target that exists loses attributes of its own; interpreted none of that happens, while bytes, permissions, times and the returned count are the same (`research/2026-12-26-0.1.43/mac-claims/`, `mac-narrowing/`, `mac-narrowing-2/`). On Linux the page and the native program are the same, neither copies an attribute **Closed in 0.1.43:** for a target of Apple both calls are handed to `std::fs::copy` of the process, a new target through a folder of its own and a hard link; `a_copy_of_a_file_is_what_the_native_program_makes_of_it` ran on a Mac on `084df2e4` with 17 copies in both modes as natively |
| W9 | Behind the interface a file of the served folder named `<toolchain>/lib/rustlib/src/rust/library/…` would be quoted by the compiler as a line of the library: the quoted line of a diagnostic differs, never a value. Read in the code, not run; it takes a folder the owner named so | 0.1.29, "What the review found" (moved here from P14 by the check of 2026-12-22) | no test found | **closed in 0.1.34:** run once on 0.1.33, the difference lay elsewhere than read: no line of the served folder is quoted, but a note into the library loses its quote and names `option.rs:613:0` instead of `1013:18` when the served folder holds `<toolchain>/lib/rustlib/src/rust/library/core/src/option.rs`. Behind the interface the session of a page now maps `/<placeholder>` to `<placeholder>`, so the compiler asks for a source of the library or of a crate by `/<toolchain>/…`, which only the real file answers, and a module the page names keeps its own folder (F5). The test `the_compiler_quotes_the_library_and_a_crate_from_their_own_files_beside_a_folder_of_that_name` compares the answer with and without such a folder, also for `<cargo-home>` |
| W10 | Rusterpret holds no lock of the package while it writes `Cargo.lock`: it compares the file once more before the rename, and an editor that saves the lockfile in the same instant can lose its change without a word. Whether `cargo run` loses the same save was not compared | README, known limits; "Decisions so far" (added by the check of 2026-12-22) | no test found | on purpose, after one comparison with cargo: the window is the one between the comparison and the rename |
| W11 | An argument that is not valid UTF-8 was dropped without a word: `rusterpret serve` with a folder named so served the folder it was started in, with and without the interface, a border wider than asked for | found for P8 in 0.1.34; in the code since 0.0.1 | `a_folder_named_in_bytes_that_are_not_utf8_is_refused_and_no_other_folder_is_served` | **closed in 0.1.34:** such an argument ends the start with exit code 2 and names it; the test ends a server that starts anyway after 30 s and is red with 0.1.33 |
| W12 | On macOS a path over more than 32 symbolic links is followed up to 40: `fs::read`, `fs::metadata`, `fs::read_dir`, a file opened for writing and `fs::write` succeed for 33 to 40 links where the native program answers `FilesystemLoop` (errno 62), and `fs::canonicalize` for 34 to 40, where natively it fails after 33. The chain counts for the whole path, also as a part in the middle and as two chains of 16 and 17 | found on a Mac on 2026-12-26 by the check of the sentences about macOS (`research/2026-12-26-0.1.43/mac-claims/`, `mac-narrowing/`, `mac-narrowing-2/`); the changelog of 0.1.10 had said "read, not run" | none yet | **0.1.43** (coordinator, 2026-12-26): the limit per target from the sources, 40 for Linux (`MAXSYMLINKS` in `include/linux/namei.h`), 32 for macOS (`bsd/sys/param.h`, `vfs_lookup.c`) and 33 for its `realpath` (`realpath.c` of its C library). On Linux the page and the native program are the same for 39 to 42 links (`research/2026-12-26-0.1.43/linux-links/`) **Closed in 0.1.43:** `a_path_over_many_links_or_of_many_bytes_ends_where_the_system_of_the_target_ends_it`, run on a Mac on `084df2e4` against the native program |
| W13 | A server that got the process number of a killed server for the same project read the folders that one left in the cache folder: a file of refused flags in a run folder answered 501 "cargo would start the compiler with …", and a `build.rs` in the folder of the copy answered 501 "has a build script", for a project `cargo run` runs; the answer stayed until the cache folder was emptied. Needs a server killed during a call of cargo and the same number again, so it is rare | 0.1.46, found on 2026-12-29 from a test that met a lock of the day before under its number; by the source of the tags the run folder has had that name since 0.1.20 and the copy since 0.1.15, and both answers were run on the state of 0.1.45 only (`research/2026-12-29-0.1.46/setrlimit/quick-40abb4ca-red.txt`) | `a_run_an_ended_server_of_the_same_process_number_left_is_not_read`: a shell lays the folders under its own number and becomes the server, then two more preparations in that server | **closed in 0.1.46:** the server removes the runs of its own number when it takes the place and empties the folder of the copy before it lays it. Two preparations at the same time in one place are read, not run |

#### Leak behind the interface

| # | What is open | From | Test | Proposal |
| --- | --- | --- | --- | --- |
| L1 | A guessed path of the cargo home or of the cache folder is confirmed through the text of a diagnostic, which is replaced for those two: a `compile_error!` or a quoted line with the right path comes back as the placeholder, many guesses in one request | 0.1.24 (review), 0.1.26, "Left open by 0.1.29" | no test found: the test of 0.1.26 that held the open state holds the toolchain as closed since 0.1.29 (`behind_the_interface_a_right_guess_of_a_path_comes_back_as_a_wrong_one_does`) | **closed in 0.1.31:** no text is replaced behind the interface. The compiler names a crate by `<cargo-home>/…` itself, a message of Rusterpret names a path of the cache folder, the cargo home or a copy at the place it is written (`Crates::placed`), an argument of the compiler that is shown is named as a path, and a file outside the served folder that a page named itself is `<outside>` in the data. Tests: `behind_the_interface_a_right_guess_of_a_path_comes_back_as_a_wrong_one_does` for all three places, as a text and as a file, and `behind_the_interface_a_right_guess_in_a_local_library_comes_back_as_a_wrong_one_does` for a local library, a manifest and a flag for the compiler |
| L2 | The path of the served folder is known to a program: `CARGO_MANIFEST_DIR` of the page and of a local library, `current_dir`, `canonicalize`, `path::absolute`, the messages about the project, among them the one about a failed `cargo check`, and `about` | decided in 0.1.24; "Left open by 0.1.24" and "by 0.1.26"; README | `the_working_folder_of_a_page_is_the_served_folder_also_beyond_512_bytes` and `the_folder_of_the_manifest_a_page_and_a_library_ask_for_is_the_served_folder_not_the_copy_for_cargo` hold the value, not the leak | on purpose in 0.1.x; closing it needs a root of its own for the folder in every call of the system and at compile time, which is a later series |
| L3 | The number of the server's process is known, as natively: `std::process::id()` and the text of a panic nobody caught | 0.1.26, "The price, and what stays open" | no test found | on purpose: since 0.1.26 nothing behind the interface is known to read a file by it |
| L4 | The kind of the failure tells whether a path a program chose outside the served folder holds a `Cargo.toml` cargo can read, one it cannot read, or none | README, "What a page can read while the interface is on"; since 0.1.15 | no test found that holds the three kinds as the open state | on purpose, as the README says; no line and no name of such a file reaches an answer |
| L5 | `about` tells a session of the playground the path of its folder on the machine | README, known limits; 0.1.13 | `a_page_of_a_session_of_the_playground_reads_the_path_of_its_folder_as_about_names_it` holds the open state, on Linux | **part of L2:** a page of a session reads the same path through `current_dir`, `canonicalize` and `path::absolute` (run 2026-12-29 on Linux, `research/2026-12-29-0.1.46/l5/`), so a placeholder in `about` would hide nothing, and none was built. It closes with L2, with a root of its own for the folder. From such a page `/proc/self/cwd` and `current_exe` are refused as outside, the arguments of the process are not supported, and `file!()` is `index.rs`. Not run: macOS, a session with a `Cargo.toml` (where `CARGO_MANIFEST_DIR` names the folder, as L2 says), and the message about a failed `cargo check` in a session |
| L6 | The message of cargo about a crate that does not compile is kept on the machine of the server and names the real path of a file the crate asked for; it reaches no answer | "Left open by 0.1.26" | `while_the_interface_is_on_a_message_of_cargo_quoting_a_file_outside_reaches_neither_the_answer_nor_the_log` holds the neighbouring case | on purpose: the operator reads it, no program does |
| L7 | The refusal of a standard library that cannot be prepared named, behind the interface, the real path of the configuration file of cargo above the cache folder that stands in the way, also below the home folder of the server, in GET, `run`, `describe` and MCP. Not in this list until it was found | found 2026-12-22 while 0.1.31 was checked; in the code since 0.1.19, run with 0.1.30 | `behind_the_interface_a_standard_library_that_cannot_be_prepared_is_refused_without_a_place` | **closed in 0.1.31:** behind the interface the answer carries the reason alone. It still tells four reasons and 501 from 503 apart, on purpose |
| L8 | From 0.1.16 to 0.1.40 a variable of the loader of programs under `[env]` of a configuration of cargo in the project (`LD_PRELOAD`) loaded the library it names into the compiler cargo started and into Rusterpret's own processes, and since 0.1.20 into the analysis process of a page, without the interface: foreign native code in the way of a request | review of 0.1.41 (P1); coordinator, 2026-12-26; `research/2026-12-26-0.1.41/loader-variable/` | `a_library_named_for_the_loader_under_env_of_a_project_is_loaded_into_no_process`, `a_variable_of_a_loader_or_a_shell_under_env_of_a_project_is_refused_and_starts_nothing` | **closed in 0.1.41:** such a project is answered with 501 before cargo compiles anything, and the names are never handed to an analysis process. Not run: the versions between those of the list in the changelog; macOS, where the variable is `DYLD_INSERT_LIBRARIES` and the refusal has run only as a name |
| L9 | Without the interface `TMPDIR` under `[env]` of a configuration of cargo reaches the compiler as the place where it writes temporary files: a project can make the compiler write outside the served folder. No code is loaded by it. Behind the interface it cannot be set: every `[env]` is refused there with 501 | review of 0.1.41; coordinator, 2026-12-26 | none | on purpose without the interface, as natively `cargo run` does; named here so that it is not taken for bounded |

#### Hang

| # | What is open | From | Test | Proposal |
| --- | --- | --- | --- | --- |
| H1 | Without the interface a crate that takes in a named pipe waits in cargo until `--cargo-limit` and is answered with 503, as natively; behind the interface it gets 501 at once | 0.1.28, "The price, and what stays open" | no test found for the crate without the interface; `behind_the_interface_a_crate_that_takes_in_a_named_pipe_is_refused_and_one_beside_it_is_not` holds the other side | on purpose, as cargo does; **the test exists since 0.1.30:** `without_the_interface_a_crate_that_takes_in_a_named_pipe_waits_until_the_limit_of_cargo` |
| H2 | A start that waits for the preparation of the standard library by another process waits for the lock without a limit and writes nothing; a cargo that hangs there holds up every later start | this section, read in the code after the runs of the clients of 2026-12-04, not run | no test found | **closed in 0.1.32:** the lock is tried, the output says once that the server waits, and the wait ends at `--cargo-limit` with 503; `a_standard_library_that_another_process_prepares_is_waited_for_with_a_line_and_a_limit` and, in the cold start, two servers on one fresh cache |
| H3 | While the preparation of the standard library fails at `--cargo-limit`, every request tries it again and waits up to that limit, one after the other, where it should wait `--analysis-limit` at most | "Left open by 0.1.19" | `cold_start_ends_a_cargo_that_hangs_at_its_limit_and_the_next_request_prepares_again` holds the limit, not the wait of the others | **closed in 0.1.32:** after a start without the library the requests share one attempt in the background and wait `--analysis-limit` at most; `a_standard_library_prepared_after_a_failed_start_is_one_attempt_that_requests_share` |
| H4 | Sources a configuration leads cargo to that are no directory source (a local registry, a registry of another address) are not looked at; only `--cargo-limit` and the guard end a cargo that hangs there | "Left open by 0.1.19" | `a_dependency_from_another_registry_reaches_no_network` holds the refusal of the dependency, not the hang | on purpose while those sources are refused |
| H5 | An analysis has a limit of time and none of memory; source that makes the compiler build huge types takes what the system gives until the limit, and a program can send such source through the interface | this section; not run anywhere, because it would take the memory of the Linux machine | `a_limit_of_memory_bounds_an_analysis_process_and_the_server_keeps_serving`, `a_limit_of_memory_the_system_refuses_ends_the_start_and_no_server_runs_without_it`, `the_limit_of_memory_of_an_analysis_is_shown_through_the_interface` | **closed in part in 0.1.41, an option that is off by default:** `--analysis-memory <MiB>` starts an analysis process of a page through `/bin/sh` with `ulimit -v`, without `unsafe` and without text of the shell made from a value. Open with it: the default is still no limit; the calls of cargo for the dependencies and the preparation of the standard library are not bounded; macOS does not enforce the limit; a real border is P16. The price on a quiet machine, 2026-12-26: 42.69 ms beside 41.42 ms for the start of a server until its first answer, 20 starts in turn (`research/2026-12-26-0.1.41/analysis-memory/price-quiet.txt`) |
| H6 | A teardown that does not end costs the next page about one second and a new analysis process, and with `--analysis-limit 1` that page can reach the 503 of the limit | 0.1.27, "The price" and "Not supported yet" | `a_teardown_that_does_not_end_costs_the_next_page_about_a_second_and_is_named` | on purpose: no analysis process without a fault reaches it |
| H7 | A server whose prepared library is removed while it runs answered every change of a page with 500 `can't find crate for std` until it was restarted; a page that did not change kept answering | found for C1 in 0.1.35, with 0.1.34 as installed | `cold_start_of_a_library_removed_while_the_server_runs_prepares_it_again_at_the_next_change` | **closed in 0.1.35:** an analysis that ends with a diagnostic or a failure looks for `ready`; when it is gone the analysis processes are replaced, the dependencies prepared again, the library prepared again and the page analysed once more. A request that succeeds reads no file more |
| H8 | `--analysis-memory` bounds the analysis processes of pages alone: the calls of cargo that compile the dependencies of a project with the real compiler, and the preparation of the standard library, have a limit of time and none of memory, with the option as without it | 0.1.41; coordinator, 2026-12-26 | `the_limit_of_memory_bounds_cargo_and_its_compilers_and_a_failure_under_it_says_so`, `a_standard_library_that_is_not_prepared_under_the_limit_of_memory_says_so_and_is_prepared_later` (both on Linux) | **closed in 0.1.46:** the shell that starts cargo sets the limit from an argument, for the nine calls of cargo for a project and the two for the standard library; a failure of cargo under the option ends with the sentence and carries `memory_limit_mib`. Not run: macOS, where nothing is bounded; a compiler that ends by SIGSEGV, which no value showed; `cargo config get` and `cargo metadata` at the limit, which no allowed value (1024 and more) reaches. See P52 |
| H9 | A page that holds every descriptor its process may open leaves the server none for a while: a request that arrives meanwhile is answered with 500 `rusterpret: cannot read <page>: Too many open files (os error 24)` | 0.1.45, coordinator, 2026-12-28; runs under the soft limit 64 with a changed page, a new page, a new analysis process and a project whose local library is compiled again, with 0 to 24 descriptors left free (`research/2026-12-28-0.1.45/descriptors/runs.txt`) | the runs; no test of its own | on purpose until 0.1.46: with two descriptors free a request is answered as usual, also with a new analysis process and a new compilation of the library; as soon as the page ends every page answers with 200 and its newest version, the cache holds only whole files, which two restarts read correctly, and the next analysis runs without a restart. Not forced: the preparation of the standard library and a call of cargo that fetches a crate meanwhile. **Closed in 0.1.46:** the server raises its own soft limit by 64 at the start, and the request that arrives while a page holds all its files is answered with 200 under the soft limits 64, 256, 1,024, 4,096 and 16,384 (`a_page_opens_as_many_files_as_the_native_program_and_the_server_keeps_a_reserve`). Where the hard limit leaves fewer than 64, the start says so and the limit of 0.1.45 stands (`a_hard_limit_of_open_files_that_leaves_no_reserve_is_said_at_the_start`) |

#### Missing proof

| # | What is open | From | Test | Proposal |
| --- | --- | --- | --- | --- |
| P1 | A link that leads nowhere is answered behind the interface with the diagnostic of the compiler (500); no test asks for it, and the mutation that counts a link as a special file stays green | 0.1.28, review; "Left open by 0.1.28" | since 0.1.30 `a_link_that_leads_nowhere_is_the_diagnostic_of_the_compiler_behind_the_interface` | **closed in 0.1.30** for the answer; the mutation stays green, it is equivalent but for a race (`research/2026-12-22-0.1.30/mutations.txt`) |
| P2 | The second layer behind the 501 for a name beginning with `RUSTERPRET_` under `[env]` (M5, O5, O6 of the reviewer) has no test | 0.1.27, "Verification" | the first layer: `a_project_cannot_hand_the_settings_of_rusterpret_to_its_processes` | **decided in 0.1.34:** the second layer stays as a precaution without a test that turns red without it. Two barriers stand before it: the 501, and the copy of the project cargo checks, made before a configuration written while cargo waits could reach it. `a_setting_of_rusterpret_written_under_env_while_cargo_waits_reaches_none_of_its_processes` holds that no process cargo starts reports to the gate then; the mutations O5 and M5 stay green with it |
| P3 | Not checked on macOS: a link out of the served folder behind which a folder named `<toolchain>` lies or not (F6 of 0.1.29), a module file that is a named pipe without the interface (F4 of 0.1.28), and the test of modules that are pipes, sockets or devices as a whole | 0.1.28 and 0.1.29, "Verification"; "Left open by 0.1.28" | on Linux `a_module_that_is_a_named_pipe_a_socket_or_a_device_is_refused_at_once`; left out on the Mac by its kind | 0.1.x: a run on a Mac that allows the kind |
| P4 | Never run on macOS: the border of the served folder, the routing of the compiler and of cargo, the swap of a manifest while cargo waits (21 tests ignored outside Linux, see "Not run"), the tests that swap a folder while a call runs (four of 0.1.11, three of 0.1.12), the four reads of the reviewer of 0.1.24 and the rule for absolute paths | 0.1.11, 0.1.12, 0.1.23 to 0.1.26; "Not run" | the tests exist and are ignored or left out there | 0.1.x: `cargo test -- --ignored` on a Mac whose rules allow them, or the owner's check by hand |
| P5 | The layout of the registry of crates.io in the cargo home was run once by hand (`research/2026-12-20-0.1.24/registry.txt`) and has no test: the tests use directory sources. Sources from git and from another registry are refused and were never checked beyond the refusal | 0.1.24 and 0.1.26, "Verification"; "Left open by 0.1.24" | `a_dependency_from_git_that_the_cargo_home_already_holds_is_refused_by_its_source`, `a_dependency_from_another_registry_reaches_no_network` (the refusals) | **closed in 0.1.34:** `a_crate_in_the_layout_of_the_registry_in_the_cargo_home_answers_and_is_named_by_its_placeholder` lays the index cache, the archive and the unpacked source of crates.io in the cargo home without a network and holds the answer and the place `<cargo-home>/registry/src/index.crates.io-…`; git and other registries later |
| P6 | No schedule is active for `nightly` and `full`, neither CI nor a timer, and macOS has no automatic run at all | since 0.1.0 ("The first work order", item 3); "Not run" | every run reports the state of the schedule | **closed in 0.1.37 for `nightly`:** the routine "Rusterpret: nightly-Tests" (Monday to Saturday, 01:30) ran `nightly --scheduled` on 2026-12-23 (red, a guard test) and on 2026-12-24 (01:30 to 02:31 on `26836989`, green, nothing taken over, nothing incomplete, `schedule nightly active`). Open: `full` reports `not set up` until the first run of the routine "Rusterpret: full wöchentlich" on Sunday, 2026-12-27, 01:30; no CI, no automatic run on macOS |
| P7 | A toolchain or a cargo home inside the served folder was never tried with the interface; two mutations stay green for it (the order of the placeholders, the placeholder `<outside>` for an absolute file the analysis does not know) | 0.1.24, "Not supported yet" and `research/2026-12-20-0.1.24/mutations.txt` | no test | **half closed in 0.1.34:** a cargo home inside the served folder is refused as a folder of the project with 501 (`a_cargo_home_inside_the_served_folder_is_refused_as_a_folder_of_the_project`); a toolchain inside the served folder stays open on purpose, because a test would serve a folder above the toolchain of the machine, which a server may write into. The two mutations stay green **Closed on purpose in 0.1.45** (coordinator, 2026-12-28): the two mutations that stay green are, word for word from `research/2026-12-20-0.1.24/mutations.txt`, "a place nobody knows keeps its path" and "the places are tried in the order they were found". The order of the places counts only where one place lies inside another, and since 0.1.34 that is left only for a toolchain inside the served folder, the case of row P48, which stays open; a place nobody knows is reached by no path since a cargo home inside the served folder and a library outside it are refused, which was found by reading the code and not by a test, so that rule stands as a second layer; it becomes reachable again with any new place a diagnostic or a file can name that does not come from the known list of the served folder, the cargo home and the toolchain. Reopens when P48 is closed |
| P8 | Not checked by anyone behind the interface: paths that are not UTF-8, a file exchanged while the compiler runs, hard links in the folder of a crate, a toolchain behind a link on Linux (the Mac checked a second name), and a real internal error of the compiler inside Rusterpret | 0.1.24, 0.1.26 and 0.1.29, "Verification" | `behind_the_interface_a_cargo_home_named_through_a_link_answers_as_one_named_directly` holds the cargo home only | **in part in 0.1.34:** a served folder and a cargo home named in bytes that are not UTF-8 were tried; the folder found W11, the cargo home fails as `cargo run` fails there. On purpose: a file exchanged while the compiler runs, hard links in the folder of a crate (they are files of that folder), a toolchain behind a link on Linux (its path is fixed when Rusterpret is built), and the internal error **Closed on purpose in 0.1.45** (coordinator, 2026-12-28), with the reasons above for each part |
| P9 | Time as a way to tell a right guess of a path from a wrong one was never measured, neither for the cargo home and the cache folder (L1) nor for the toolchain, whose guess is refused like every absolute path since 0.1.29. If a difference shows, it is a leak behind the interface | 0.1.24, "Verification"; "Left open by 0.1.24"; no later version measured it | no test | **measured in 0.1.31** (`research/2026-12-22-0.1.31/timing/`): 1,000 pairs each for the cache folder, the cargo home and the toolchain, as a text and as a file, through `evaluate`; the medians of a right and a wrong guess differ by -0.021 to +0.013 ms at 4.7 to 5.1 ms, without a direction. A smaller difference is not excluded |
| P10 | Around the lockfile and the files of cargo: a socket in the place of a file of cargo was not run; the protection against a lockfile cargo leaves as it is has no test; no test turns red when an unreadable lockfile is taken for a missing one; a lockfile of another owner and the two moments between a check and the call of cargo were read only; a lockfile of version 1 was not checked | "Left open by 0.1.19" and "by 0.1.21" | `a_named_pipe_in_the_place_of_a_file_cargo_reads_is_refused_and_the_server_keeps_answering` holds the pipe only | **closed in 0.1.34** for the socket and the two tests: `a_socket_in_the_place_of_a_file_cargo_reads_is_refused_and_the_server_keeps_answering` binds it through `/proc/self/fd`; `a_lockfile_that_cannot_be_read_is_named_and_neither_taken_for_a_missing_one_nor_replaced`; the lockfile cargo leaves as it is has had a test since 0.1.21, `a_lockfile_that_names_a_package_for_another_target_is_not_written_anew`, red for that mutation. The rest on purpose, as read |
| P11 | Four mutations of the review of 0.1.21 that no test turns red (R2, R3, R5, R6); `links`, a foreign target for the native side and more than one change at the same moment were not in its matrix; the 5 s a cargo has to be gone after its limit were not forced; the two cases with `wasm32-unknown-unknown` hold only where that target is not installed | "Left open by 0.1.20" and "by 0.1.21"; `research/2026-12-17-0.1.21-review/mutations-32dc70b.txt`, which lies on the branch `review-0.1.21` and not on `main`; on `main` `research/2026-12-17-0.1.21/mutations.txt` names R2 and R6 | the mutations are recorded, no test; `a_cargo_that_hangs_ends_at_its_own_limit_and_the_next_request_prepares_again` holds the 5 s without forcing them | on purpose for R2, R5 and R6, each with its reason; 0.1.x for R3 and the matrix |
| P12 | In a workspace: the check of a folder with a dot before a pattern lists it (`Graph::matched`) has no test of its own, the limits of 4096 entries and of 256 folders have one case each, and the calls of the compiler per member were checked through the answers, not through the record of the calls | "Left open by 0.1.22" | `a_pattern_for_members_meets_the_folders_cargo_meets`, `behind_the_interface_no_answer_to_a_pattern_depends_on_a_name_with_a_dot_or_on_a_place_outside` (the neighbours) | **closed in 0.1.34:** `a_folder_before_a_pattern_that_is_a_link_out_is_refused_before_its_names_are_listed`, red when the check is taken out (the project is prepared again after a change behind the link) |
| P13 | `--cfg` with a name the standard library reads was not looked at; whether the cache of what the compiler told may be switched on for the cargo that prepares the standard library was not looked at; a test that sends a request over a socket of its own can still read the log before its line arrived | "Left open by 0.1.20" | no test | on purpose for the first; 0.1.x for the other two **The third closed in 0.1.44:** an answer a test reads over a socket of its own is counted like every other (`Live::answered`), so the log is read only after its line arrived; the three tests that open a socket themselves were looked at, two of them get an answer that way (408 for a slow client, 200 after `100 Continue`), and the first now reads its line in the log **The second closed in 0.1.45, on purpose:** read in cargo `ede6cefe`. The cache is the file `.rustc_info.json` in the build folder (`src/context/mod.rs`, lines 466 to 492), and cargo takes it only when the fingerprint of the compiler and of both wrappers can be made (`src/util/rustc.rs`, line 208); the empty `RUSTC_WORKSPACE_WRAPPER` and `RUSTC_WRAPPER` the preparation of the standard library sets are taken as an empty path (lines 1482 to 1501 of the context), which has no metadata to put into the fingerprint (`crates/cargo-util/src/paths.rs`, lines 124 to 145 and 151), so the cache stays off, while no wrapper runs (`crates/cargo-util/src/process_builder.rs`, line 611, drops an empty one). Switched on, it would save the questions to the compiler of one of the two calls of cargo in a preparation, because Rusterpret removes the build folder before each preparation and after it: the call that plans and the call that checks would share them. That is a few starts of the compiler in a preparation of about 15 s that runs once per toolchain and version, against a wrapper a configuration above the folder of the cache could name. Not measured; closed by reading, the files in `research/2026-12-28-0.1.45/cargo-rustc-info/`. The decision turns when a build folder outlives a preparation, or a preparation runs more than once per toolchain and version: then the cache would save the questions of every call, and the row opens again |
| P14 | Read in the code and left by the review: the race between a failed open and the reading of the metadata, in which another file could take the place; it can change only the wording of a refusal. The second point this row held, the folder named `<toolchain>`, is W9 | 0.1.28, "What the review found" and "Verification" | no test | on purpose: it changes no value |
| P15 | A `cargo config get` that hangs was not run, so it is not shown that a limit ends it; if none does, this is a hang. A failing one ends in a 500 with nothing prepared (tried by hand, `research/2026-12-21-0.1.27/seed/config/`) | 0.1.27, "Verification" | no test found | **read in 0.1.34, not run:** no way was found to make `cargo config get` wait: every file of cargo that Rusterpret knows is refused first when it is no regular file, and `credentials.toml` is not read by it (tried). Both calls run through the limited ways the tests of a cargo that hangs hold **Tried again for 0.1.42, still not run:** a configuration that includes a named pipe is refused with 501 before cargo is asked (the installed 0.1.41, by hand); cargo is taken from the folder of the toolchain and not from the path, so a test cannot put a cargo that waits in its place without a toolchain of its own. `config get` goes through `Crates::cargo`, the one way with the limit that the tests of a cargo that hangs hold **Closed in 0.1.44 as not shown (coordinator, 2026-12-27):** no way was found to make `cargo config get` wait. The three ways tried: a special file among the files of cargo that Rusterpret knows (refused before cargo is asked), `credentials.toml` (not read by this call), and a cargo of its own in the place of the real one (cargo is taken from the folder of the toolchain). The limit of the call is the one the tests of a cargo that hangs hold; that it ends this call was never run |
| P16 | The border of the playground has never run: no virtual machine, no boot, no limit, no attack against it; the eleven attempts to get out of a session ran without a border and on Linux only; a session has no limit of memory or of processor time beyond those of a request and of an analysis; the jailer needs rights the user of the agents does not have | 0.1.13; README, known limits; `research/2026-12-04-playground/border.txt` | `a_page_of_a_visitor_reaches_nothing_outside_its_session` (without a border) | later, and the owner's: access to `/dev/kvm` or another machine, then the host **Proposed to the owner on 2026-12-26: knowingly open for 0.2.x; it stays in this list until he decides.** |
| P17 | The page of the playground was opened in Chromium 158 on macOS alone; Firefox and Safari have not shown it, and the owner has not looked at it. The browser check of the README (open, edit, reload) has not been repeated since 0.0.1, and the commands of the README were not run again for 0.1.28 and 0.1.29 | 0.1.13; this section; 0.1.28 and 0.1.29, "Verification" | none in a browser: `tests/playground/page.mjs` runs 40 checks of the page in Node, and the browser of the Linux machine may not open local addresses | 0.1.x: the commands of the README; the browsers are the owner's or the debugger's **Proposed to the owner on 2026-12-26: knowingly open for 0.2.x; it stays in this list until he decides.** |
| P18 | No assistant has driven Rusterpret on Linux with a login; the plugin installed from GitHub and in Cowork was not tried; whether Codex 0.174.0 waits for a second process on Linux is open. The README still says MCP was checked "with no assistant", which the runs on a Mac of 0.1.14 overtook | 0.1.14; this section | `the_steps_of_the_section_for_assistants_run_through_every_way` runs the steps without a client | on purpose until a login exists on the Linux machine; the sentence of the README in 0.1.x **Proposed to the owner on 2026-12-26: knowingly open for 0.2.x; it stays in this list until he decides.** |
| P19 | File systems nobody could mount: the spelling of an address on a Linux folder that folds the case; on a Mac any volume that is not APFS (exFAT, a network share), for the listing through `/.vol` and for links; a chain of 33 to 40 links on macOS (read in the headers); the comparison of the cache folder with the served folder under two spellings or a bind mount | 0.1.8 to 0.1.15; this section | parts of two tests of the kind `case-folding` are skipped on Linux | on purpose on Linux; the Mac cases in a round there |
| P20 | Read in the source and not run: `Crates::stop` sends its signal to a process group by a number the system may have given away; the collection of garbage of cargo in the cargo home; a page that calls `std::env::set_var`; the name `.rusterpret-link-…` left when the server is killed between the two links; what two preparations of the standard library at the same time do | 0.1.15 and 0.1.16, reviews; this section | no test | **in 0.1.34:** `a_page_that_sets_a_variable_of_the_environment_is_refused_and_the_server_keeps_its_own` (501, `setenv`); `Crates::stop` sends no signal by a number any more, it closes the input of the guard, which ends its own group from inside, so the finding does not hold for the code of today. The rest on purpose |
| P21 | Around the standard library and the suites: a call of one of the 148 functions with `cfg_attr(miri, track_caller)` through a trait object was not run; the prepared library is not checked against the sources of `rust-src`; the fuzz target `message` runs no page; the regular test runs every seventh file of the compiler's suite, so only the deep run sees an entry of `Suite::DIFFERENT` whose reason is gone | this section | no test | on purpose, each with its cost in the item below |
| P22 | The configuration in Rusterpret's own cargo home below the cache folder is not looked at before cargo runs, and cargo reads the configuration three times while the standard library is prepared; a change between them is not noticed | 0.1.19, "Not supported yet" | no test | on purpose: who can write there can replace the prepared library as well |
| P23 | The proof of the series 0.2.x, data and memory: the catalogue of partial moves, reborrows, alignment, zero-sized types and the order of destructors, and the compiler's own files for them | "State of the series"; this section | none yet | later: it is the series 0.2.x itself **Proposed to the owner on 2026-12-26: knowingly open for 0.2.x; it stays in this list until he decides.** |
| P24 | Windows is not decided, and nothing has run there | this section | none | later, the owner's **Proposed to the owner on 2026-12-26: knowingly open for 0.2.x; it stays in this list until he decides.** |
| P25 | The probe of the interpreter as WebAssembly: the owner's look at the model, a program prepared on a Mac, Firefox, Safari and phones, and the byte in which two builds differ | 2026-12-05; `research/2026-12-05-browser/probe.txt` | none in the suite | later, the owner's decisions of section 5 of the report **Proposed to the owner on 2026-12-26: knowingly open for 0.2.x; it stays in this list until he decides.** |
| P26 | The entry of the MCP Registry for 0.1.29 is the coordinator's step and no document records it as done; the plugin was never submitted to a directory, and nothing is built for OpenAI, where a runtime that can be moved is missing | 0.1.29, "Publication"; this section (the section for assistants); 0.1.15 and 0.1.16, "Not run" (added by the check of 2026-12-22) | `registry_entry_and_plugin_stay_in_step` holds the numbers in the files, not the registry | 0.1.x: `mcp-publisher publish` and the look at the registry; the submission is the owner's |
| P27 | Behind the interface a project with a crate was not checked through `rusterpret mcp` over standard input nor in a session of the playground: the reviewers of 0.1.24 and of 0.1.26 name both as not checked, and the reviewer of 0.1.29 checked crates behind the interface through the tests only | 0.1.24 and 0.1.26, "Verification"; "Left open by 0.1.24"; 0.1.29, "Verification" (added by the check of 2026-12-22) | `the_playground_and_mcp_prepare_and_take_only_the_library_with_the_placeholder` holds the prepared library, no crate | **closed in 0.1.34:** `a_crate_behind_the_interface_answers_through_mcp_over_standard_input_and_is_refused_in_the_playground` |
| P28 | The test of the spellings of `.cargo` behind the interface (`behind_the_interface_no_spelling_of_the_folder_of_the_configuration_of_cargo_is_written`, kind `isolation-probe`) has not run on a file system that takes spellings for one: the checking agent on the Mac declined it as an attempt to get around a protected path. There `.Cargo/config.toml` is the configuration of cargo itself, and the protection is shown by the rule of names (`Dot::leads`) alone | 0.1.36, "Verification"; README, known limits | the test, on Linux, where the spellings are different names | open: not checkable on macOS by the checking agent; the owner is asked whether he runs this one test on his Mac |
| P29 | The test of an included file of the configuration of cargo swapped for a link while cargo waits behind the interface (`behind_the_interface_an_included_file_swapped_for_a_link_before_cargo_reads_it_is_refused`, kinds `fs-links`, `fs-race`, `isolation-probe`) has not run on macOS: the checking agent on the Mac declined it (2026-12-24). The check it shows, `Crates::unchecked` on the origins of the snapshot, is the same code on both systems | 0.1.37, "Verification"; README, known limits | the test, on Linux | open: not checkable on macOS by the checking agent |
| P30 | The test of an included file of the configuration of cargo that starts to include a file outside while cargo waits behind the interface (`behind_the_interface_an_included_file_that_starts_to_include_outside_before_cargo_reads_it_is_refused`, kinds `fs-race`, `isolation-probe`) has not run on macOS: the checking agent on the Mac declined it (2026-12-24). It guards `Crates::unchecked` for a file Rusterpret did not check before, the same code on both systems | 0.1.37, "Verification"; README, known limits | the test, on Linux | open: not checkable on macOS by the checking agent |
| P31 | Not run on macOS: the delta of 0.1.39 from `927262e5` to `587f47ef` (the hook of the tests around the call for the marks, the removal of what lies in the place of the build folder), the tag `v0.1.39` as a whole, and 0.1.40, so the time of the build and the speed of the interpreter with one unit are not checked on `aarch64-apple-darwin`. The thread of the agent on the Mac waited for its account from 2026-12-25 on | 0.1.39 and 0.1.40, "Verification"; coordinator, 2026-12-25 | the tests exist and pass on Linux | when the Mac is back: the acceptance of `v0.1.39` with the tests of the delta, then of `v0.1.40` with the time of an installation and fib(27) against 0.1.39; no version with a change of the program is tagged before that without the coordinator's decision **0.1.39 run on 2026-12-26:** the published 0.1.39 passed on the Mac with the tests of the delta (`research/2026-12-25-0.1.39/mac-published/`). Open: `v0.1.40` and `v0.1.41`, the latter with `DYLD_INSERT_LIBRARIES` under `[env]`, which has run as a name only **0.1.40 and 0.1.41 run on 2026-12-26:** the published 0.1.40 passed (`research/2026-12-25-0.1.40/mac-published/`); the published 0.1.41 passed but for one test: with `--analysis-memory` the server ends at its start on macOS (`research/2026-12-26-0.1.41/mac-published/`), corrected in the next version. Still open on macOS: that a library is loaded through `DYLD_INSERT_LIBRARIES` by 0.1.40 and by nothing in 0.1.41, which the agent there declined to run; the refusal with 501 is shown **Read for 0.1.42:** 16 passages of the README and the changelog say something about macOS without a run behind them (`research/2026-12-26-0.1.42/macos-claims.md`, with a task for the Mac for each) **0.1.42 run on 2026-12-26:** the candidate and the published 0.1.42 passed on the Mac, with `--analysis-memory` (`research/2026-12-26-0.1.42/mac-v0.1.42/`) |
| P32 | The longest path the interpreter takes is 4,096 bytes on every system, the `PATH_MAX` of Linux; macOS has 1,024 (`bsd/sys/syslimits.h`), and because the interpreter walks a path part by part, the kernel never sees the long one. A path of 1,024 to 4,095 bytes probably succeeds interpreted on macOS where the native program answers "file name too long": not run | the review of the fixed numbers of the file layer, 2026-12-26 (coordinator) | none | 0.1.43: in the table of the Mac against the native program; corrected with W12 if it shows **Closed in 0.1.43:** the longest path comes from the target, 1,024 bytes for macOS; on a Mac a path of 1,023 bytes is read and one of 1,024 answers "file name too long" on both sides. Not run with an older version |
| P33 | A page may hold 1,021 open files, 1,024 less the three standard streams, the usual soft limit of Linux; the usual soft limit of macOS is 256, so a page that opens 300 files probably succeeds interpreted there where the native program answers "too many open files". The limit belongs to the environment of a process, not to the system: not run | the review of the fixed numbers of the file layer, 2026-12-26 | `a_page_opens_files_up_to_the_soft_limit_of_the_server_less_what_the_server_holds`: under the soft limits 64, 256, 1,024 and 4,096 a page opens at most as many files as the same source natively, and no fewer than that less the descriptors the server holds while a request runs, counted in `/proc/<pid>/fd` (on macOS with `lsof`); error code 24 on both sides, 1,021 under 4,096 | **closed in 0.1.45 as a limit, the fear of the first column does not come true:** every file of a page is a file the server opens, so a page meets the soft limit of the process of the server first, less the descriptors the server holds itself, and fails earlier than natively, never later. Measured on Linux: 53 against 61 under 64, 245 against 253 under 256, 1,013 against 1,021 under 1,024; on macOS 27.3 arm64 the test passed with the server holding 8 descriptors while a request runs, and by hand 246 against 253 under 256 (`research/2026-12-28-0.1.45/descriptors/macos-c28d97b7/`); on Linux the server holds 7 descriptors between requests and 11 while one runs, so a page gets about 8 fewer than natively, and pages that run at the same time share that supply (`research/2026-12-28-0.1.45/descriptors/runs.txt`). The bound of 1,021 that counts the files of a page is reached only above a soft limit of 1,024, where it is the right bound. Reading the soft limit at the start (Linux `/proc/self/limits`, a probe of `/dev/null` on macOS) changes nothing that can be observed while the server keeps its own limit; it waits on the branch `wip-0.1.46-descriptors` for 0.1.46, where the server raises its own soft limit once with `setrlimit` and gives a page what the native program gets. That is the first `unsafe` in `src` and comes with an exception in the check of the test control for exactly that block, a guard test and the documents in six languages; it also ends H9. **Built in 0.1.46:** at the start the server asks for its soft limit plus 64, within the hard limit, and takes the reserve from the limit it reads afterwards; a page may hold as many files as the soft limit of the start allows, less the three standard streams and at most 1,021. `a_page_opens_as_many_files_as_the_native_program_and_the_server_keeps_a_reserve` replaces the test of 0.1.45: under 64, 256, 1,024, 4,096 and 16,384 the page opens exactly as many files as the same source natively, or 1,021, the server holds at most 64 descriptors, and its limit and that of an analysis process are the soft limit plus 64; `cargo_and_the_analysis_process_run_under_the_soft_limit_raised_by_the_reserve` reads 320 for cargo and the analysis process under 256 (Linux, from `/proc`). On macOS 27.3 arm64 the test of the page, the test of the runs left behind, the guard and the two unit tests passed on `5adb838b`, natively 61, 253, 1,021, 4,093 and 16,381 files, and a start under 65536 and under 256 printed no line about a missing reserve (`research/2026-12-29-0.1.46/setrlimit/mac-5adb838b/`); the three tests that read `/proc` do not run there. That the server raised its limit on macOS is not read from the process, which macOS does not allow; it follows from that test, where under 64, 256 and 1,024 the page opens as many files as natively while the server holds its own and a request beside a page that holds all its files is answered with 200 (H9 on macOS). A native probe there raised the limit past `OPEN_MAX` without a refusal; the server falls back to at most 10240 only after a refusal, which is read and not run, and `limits::the_second_request_for_the_limit_of_open_files_never_lowers_it` checks the computation. Sixteen mutations are red or refused (`research/2026-12-29-0.1.46/setrlimit/mutations-0830c900.txt`). What stays is P51 |
| P34 | That no page reaches the folder a copy is made through on macOS, under any name (F24 of the review of 0.1.43), was run on Linux with the standard library of macOS interpreted, where the call of the system goes through `/proc/self/fd` and not through `/.vol`; on macOS the agent of the checks declined the test, and ran the barrier of names alone | 0.1.43, "What the review found"; coordinator, 2026-12-26 | `no_page_reaches_the_folder_a_copy_is_made_through_under_any_name`, behind the kind `copy-staging` | 0.1.x: one run of that test on a Mac, by the owner or by the agent: `cargo test --release --locked --test acceptance -- no_page_reaches_the_folder_a_copy_is_made_through_under_any_name --exact` |
| P35 | A copy from one volume to another on macOS was not run: the Mac of the checks had no second volume to write to | 0.1.43, "Not supported yet" | none | 0.1.x: a disk image made with `hdiutil`, the table of the copies with the target on it **Closed on 2026-12-26, after the tag:** on the published 0.1.43 the agent on the Mac attached a disk image with APFS below the served folder, and the copy onto it gave the same as natively in both modes (`research/2026-12-26-0.1.43/mac-v0.1.43/`) |
| P36 | Which case folding APFS computes for names, and which characters it passes over, was not read from a source; the rule of names of 0.1.43 takes the full folding of Unicode 16.0 and the characters HFS+ passes over, the latter confirmed by the review from its own knowledge | 0.1.43, "What the review found"; `research/2026-12-26-0.1.43/folding/` | `no_page_reaches_the_folder_a_copy_is_made_through_under_any_name` for five spellings | later: the documentation of APFS, or a run on a Mac that makes a name of each character of Unicode beside `s` and `t`; inside one process the barrier of identity carries the rule, not this list **Read for 0.1.44, in part:** no source of Apple was read. The reference of Apple for APFS is a PDF whose text the tools here did not extract. A driver written by others from that reference and from observation (`linux-apfs-rw`, `unicode.c` at commit `9b5630a00531`) normalises a name to NFD and then folds case with the full folding, folds of several characters among them, by tables of Unicode 9.0. That fits the rule of 0.1.43 and proves nothing about the system. Which characters APFS passes over was not found there; for HFS+ the technical note TN1150 says that some are passed over, and its list was not derived again. Open as before: the run on a Mac over every character |
| P37 | `cargo-features` in the manifest of a crate of a registry or of a directory source is not read by the reader of Rusterpret: the answer stays 500 with the message of cargo, where a crate with `#![feature]` gets 501 (coordinator, 2026-12-27: stays so in 0.1.44) | 0.1.44, "An unstable feature" | `an_unstable_feature_of_cargo_in_the_manifest_of_a_crate_names_the_crate` (a directory source, with and without the interface, against `cargo run`) and the part of `a_crate_in_the_layout_of_the_registry_in_the_cargo_home_answers_and_is_named_by_its_placeholder` for `registry/src` | **closed in 0.1.45:** the reader finds the manifests of the crates by the names and versions of `Cargo.lock`, in a directory source and under `registry/src` of the cargo home, without `cargo metadata`; such a crate is answered with 501 and named, "the manifest of the crate `…`". The test that held the 500 was replaced by the one that names the crate |
| P38 | A known limit of the 501 for an unstable feature of cargo, a 501 where 500 would be more exact: a manifest names a feature cargo lets pass, cargo fails for another reason and quotes a path that holds the words of its barrier | 0.1.44, "The limits of it"; `research/2026-12-27-0.1.44/wording/README.md` | `a_known_limit_a_stable_feature_and_a_folder_named_like_the_refusal_of_cargo_answer_501` holds it as it is | none planned: cargo gives the reason of a failure as text alone |
| P39 | Who can write into the cache folder while cargo runs can lay the note of a special file, and a failed preparation of that project then answers 501 instead of 500. Behind the interface a page reaches no file outside the served folder; without it a page writes with the rights of the user | 0.1.44, "A crate that only quotes"; `research/2026-12-27-0.1.44/special/README.md` | `a_note_of_a_special_file_laid_before_the_call_decides_nothing` for a note laid before the call | none planned: the README says of the cache folder that who writes there decides what a page answers |
| P40 | A setting that needs a feature the configuration of cargo would unlock, such as `codegen-backend` in a profile beside `[unstable] codegen-backend = true`, stays a 500 in 0.1.44: cargo answers "feature … is required" and not the words of its barrier, though the project builds natively | 0.1.44, "The limits of it" | `a_codegen_backend_or_rustflags_that_a_configuration_of_cargo_unlocks_are_refused` holds the 500 of `codegen-backend`; `a_setting_a_configuration_unlocks_is_answered_by_what_the_native_program_makes_of_it` the 501 of `rustflags` | **closed in 0.1.45:** the reader finds a setting of a profile that needs a feature beside the table `unstable` of a configuration that unlocks it, and cargo's sentence "feature … is required" is read; `rustflags` with `profile-rustflags`, which builds natively, is answered with 501 and the file. What stays a 500 is row P44 |
| P41 | Three places of 0.1.44 that no test holds, each read in the code by the coordinator and the review: the limit of the reader behind the interface to manifests inside the served folder (no case reaches it, because a library outside is refused before cargo; it stands as a second barrier), and the two lines that keep the note of a special file from being written or read through a symbolic link (the test lays its link before the call, where the removal already takes it away). What the review names beside them: a hard link to a file of another, laid in the folder of the call while cargo runs, is an ordinary file, and the wrapper appends to it; that needs the right to write into the cache folder | 0.1.44; `research/2026-12-27-0.1.44/wording/README.md`; review of `f22d5ece` | since 0.1.46 `a_link_laid_where_the_note_belongs_while_cargo_waits_is_neither_written_nor_read` for the two lines of the note: it holds cargo at the gate after the removal and lays the link then, and both mutations are red (`research/2026-12-29-0.1.46/p41/mutations.txt`); none for the limit of the reader, where one mutation survives | **partly closed in 0.1.46:** the two lines of the note are held. With the link in place a crate that takes in a named pipe is answered with 500 where 501 would be more exact, because the note cannot be written; that needs the right to write into the cache folder. Open: the limit of the reader, which no case reaches, and the hard link |
| P42 | A project whose `package.workspace` points to a workspace inside the project, with nothing unstable, is answered with 501 and the sentence that the cache folder lies below a workspace ("Set RUSTERPRET_CACHE …"), though natively it runs. The sentence names the wrong cause. Belongs to the question of a workspace above, which the owner decides | found on 2026-12-27 while a test for 0.1.44 was written | `a_workspace_the_project_points_to_is_read_for_cargo_features` holds the case with `cargo-features` alone | with the decision about workspaces |
| P43 | A crate the compiler refuses for `#![feature]` is answered with 501 whatever else it reports, also when it does not build natively either, as `bumpalo` 3.16.0 with `allocator_api` (`E0308` natively as well): a 501 where 500 would be more exact. And when cargo ends after the first crate that failed, before a second crate with an error of its own was compiled, the answer is 501 until the first is taken out; in ten repetitions both were compiled | 0.1.44, "The limits of it"; `research/2026-12-27-0.1.44/real-crates/` | `a_crate_refused_for_its_feature_is_judged_by_itself_and_an_error_of_another_crate_stays_one` | none planned: a unit compiled without its features cannot be judged |
| P44 | Two settings of a profile that a configuration of cargo unlocks stay a 500 in 0.1.45, though the reader of Rusterpret could find them: `codegen-backend`, which runs natively only with a real backend of the compiler, and `panic = "immediate-abort"`, which `cargo run` refuses without a standard library built for it ("the crate `core` was compiled with a panic strategy which is incompatible with `immediate-abort`"). The list holds `rustflags` alone, the setting that runs natively (coordinator, 2026-12-28) | 0.1.45 | `a_codegen_backend_or_rustflags_that_a_configuration_of_cargo_unlocks_are_refused` holds the 500 of `codegen-backend` | when one of them can be run natively here |
| P45 | A crate and a page read `PATH` and `RUST_RECURSION_COUNT` as the cargo of the toolchain gives them, not as the proxy of rustup does: `cargo run` through the proxy puts `$CARGO_HOME/bin` in front of `PATH` and counts `RUST_RECURSION_COUNT` up by one, and Rusterpret starts the cargo of the pinned toolchain by its path. The same source, run natively three ways: through the proxy (`rustup run` and `cargo +toolchain`) `PATH` begins with `$CARGO_HOME/bin` and the count is `"1"`; with the cargo of the toolchain directly `PATH` is the one of the shell and the count is missing (`research/2026-12-28-0.1.45/environment/path-and-recursion-count.txt`) | 0.1.45, found while the environment of a crate was compared with `cargo run` | `a_crate_and_a_page_read_the_environment_of_cargo_run_in_the_environment_of_the_server` compares both names since 0.1.47 | **closed in 0.1.47 as on purpose** (coordinator, 2026-12-29): the measure is `cargo run` with the cargo of the pinned toolchain started by its path; the README names both names and the proxy, and `a_crate_and_a_page_read_the_environment_of_cargo_run_in_the_environment_of_the_server` compares both with such a cargo instead of leaving them out (red with the cargo of the proxy, run on 2026-12-29) |
| P46 | A crate from a registry reads `RUST_TARGET_PATH` as the empty folder Rusterpret gives cargo, so that the compiler finds no specification of a target of the project, where `cargo run` gives it the value of the environment, usually none. The compiler itself reads the name (`rustc_target/src/spec/mod.rs`, commit `5f4effd5`), so the value of the server is not restored before it. A page and a local library read it as natively (probe of 2026-12-29 against the native program, with and without the name, `research/2026-12-29-0.1.46/environment-p46/`). The pinned compiler has no `--env-set`: `option_env!` reads the environment of the process of rustc (`lookup_env` in `rustc_builtin_macros/src/env.rs`), so a crate reads what the compiler searches | 0.1.45, the same comparison | the same test, which leaves the name out by name | **closed in 0.1.47 as on purpose** (coordinator, 2026-12-29: safety before semantics): the empty folder is the second layer of 0.1.15 and stays. Read in the pinned source: `option_env!` reads the environment of the process of rustc (`lookup_env` in `rustc_builtin_macros/src/env.rs`) and the compiler has no `--env-set`, so a crate cannot read `None` while the compiler searches an empty folder; `Target::search` (`rustc_target/src/spec/mod.rs`) reads `RUST_TARGET_PATH` only for a target that is not built in, and without the name its value is empty, and `std::env::split_paths("")` gives one empty path (run on this machine), so the compiler would look for `<target>.json` in its own working folder, the copy of the project. Rusterpret refuses every target but its own with 501, and both targets that occur are built in |
| P47 | The comparison of the environment a crate and a page read with `cargo run` in the environment of the server, and the part of `a_page_never_reads_a_variable_rusterpret_sets_or_reads_for_itself` that reads the environment of the analysis process, run only on Linux: they read `/proc`. `ps -E` is no way to read it on macOS 27: the agent "Rusterpret Debugger" started a `sleep` with only `PROBE_X=1` in its environment, and `ps -E -p` showed the process without the marker (`research/2026-12-28-0.1.45/mac-6e0aea7a/macOS-6e0aea7a/rohausgaben/ps-probe.log`) | 0.1.45 | none on macOS | when macOS offers a way to read the environment of a process of the same user |
| P48 | A toolchain inside the served folder was never tried with the interface. A test would serve a folder above the toolchain of the machine, which a server may write into, so it stays open on purpose. It is the one case in which two mutations of P7 can act ("the places are tried in the order they were found"; by reading also "a place nobody knows keeps its path" as a second layer) | 0.1.24, split from P7 in 0.1.45 | none | open on purpose; when it is closed, P7 opens again and its two mutations need a test |
| P49 | On macOS natively compiled Rust in the release profile answers sin and cos of one value up to 1 ULP apart from the same functions asked alone, because LLVM joins the two calls into Apple's `__sincos_stret` and `__sincosf_stret`: `sin(-0.51)` in f64 `bfdf3e4bc780dba4` instead of `…dba3`, `cos(-51/7)` in f32 `3f09c5af` instead of `…c5ae`. Rusterpret answers as the debug build and as the functions asked alone. The acceptance tests run without `--release`, so they compare with the debug build; run with `--release` on a Mac, `mathematical_functions_answer_like_native_rust` fails at x=-51 (`research/2026-12-28-0.1.45/mac-sincos.txt`, `mac-6e0aea7a/`), and did so again on `c394852e` on 2026-12-31 with the same bits (`research/2026-12-30-0.1.47/mac-c394852e/`) | 0.1.45, the check of 6e0aea7a on a Mac | none: the tests run in the debug profile | when Rusterpret is to answer as a release build on macOS |
| P50 | The second layer behind the reader of the configuration: a value of `[env]` with `relative = true` for one of the names Rusterpret restores before the compiler, reaching Rusterpret still relative while the server lacks the name, is answered with 501 (`Crates::flagged`). No project reaches it, so no test turns red without it (the review of `6e0aea7a` let a relative value pass there, and every test stayed green), like the second layer of P2. It rests on two answers of cargo 1.102.0-nightly (`ede6cefea`, 2026-11-11, of the pinned toolchain): `cargo config get --show-origin` names the file for a relative value from a file of the project, also an included one, and the reader resolves it there; `CARGO_ENV_<NAME>_VALUE` and `_RELATIVE` set nothing under `[env]` ("config value `env` is not set"), so the only origin without a file is `--config`, which Rusterpret alone gives (`research/2026-12-28-0.1.45/environment/empty-environment-and-origins.txt`) | 0.1.45, the review of `6e0aea7a` (T18) | `a_relative_value_under_env_reaches_rusterpret_only_from_a_file_of_the_configuration` holds both answers and turns red when an update of the toolchain changes one of them | **decided in 0.1.45** (coordinator, 2026-12-28): stays a second layer without a test of its own; reachable again, and then in need of one, when the guard test turns red |
| P51 | Above a soft limit of 1,024 a page stops at 1,021 open files where the native program goes on to its limit: 1,021 against 4,093 under 4,096 and against 16,381 under 16,384. The answer is the one of the native program at its limit, error code 24 | 0.1.46, decision of the coordinator of 2026-12-29: the fixed bound of P33 stays | `a_page_opens_as_many_files_as_the_native_program_and_the_server_keeps_a_reserve`: 1,021 under 4,096 and under 16,384 | on purpose; README, known limits |
| P52 | Under `--analysis-memory` three things are known and open. The value below which the standard library is not prepared, 2304 MiB (`Workers::LIBRARY`, refused at `Workers::REFUSED`, 2176), was measured on one machine with 32 processors (`Workers::MEASURED`) and depends on that number, because the compiler starts a thread per processor and each stack counts; no other number of processors was run. With 1024 and an empty cache folder the compiler fails in a third form, "memory allocation of 22020112 bytes failed" with a backtrace, answered with 503 and the sentence; that was run after the publication with the installed program (`research/2026-12-29-0.1.46/publication/feature.txt`) and is in no test. And it is a change for an update: 0.1.45 did not bound cargo and answered 200 there. A failure of cargo under the option always carries the sentence, also where the limit was not the cause, and keeps its kind, so 500 with a diagnostic can stand where 503 would be more exact. The field `memory_limit_mib` carries the limit of the server alone, and only where the report ends with the sentence for that value; foreign text at the end of a report that copies that sentence for exactly the limit in force would give the field with the true value, which is accepted. And an analysis process that meets its limit inside the compiler is answered with the diagnostic of the compiler and without the sentence, as the README says since 0.1.41 | 0.1.46; `research/2026-12-29-0.1.46/h8/` | the two tests of H8 hold the sentence and the line at the start | on purpose: the cause of a failed compiler cannot be told for sure; a second machine would give a second number |
| P53 | Threads take turns and none is interrupted: a thread that waits for another without a system call, `yield_now` or `spin_loop` (`while !flag.load(..) {}`) ends at the step limit where the native program finishes. It fails, it does not compute another value | 0.1.47, design `research/2026-12-29-0.1.46/threads/DESIGN.md` on the branch `design-threads`, accepted by the coordinator on 2026-12-29 | `the_limits_of_threads_answer_as_a_system_at_its_limit_and_the_borders_are_named` (a thread that spins alone ends with `steps`); cases `spun` and `yielded` of `tests/programs/threads.rs` | on purpose in 0.1.47; README, "Threads". Later: a change of thread after a number of steps, which gives up the same way on every run only if the number is fixed |
| P54 | The stack of a started thread has the native size, 2 MiB or what `Builder::stack_size` asks for, but other frames: a deep recursion can reach the stack limit earlier than natively, never later (as P33 for files) | 0.1.47, decision 1 of the coordinator of 2026-12-29 | the same test: `stack limit of 2 MiB exceeded` at a depth of 100,000 | on purpose; README, "Threads" |
| P55 | When the first thread ends, the others are dropped. After `run` has returned they go on only while the end of the request waits for one of them; after `exit` in any thread or an error in the first thread they are dropped at once, and the thread that called `exit` is closed as natively (its thread-local values, the buffer of standard output), where natively the others run on meanwhile. Where the end of a request needs a lock a dropped thread holds, the native program hangs; here a request that returned ends as `deadlock`, and one that ended with a panic or `exit` keeps that answer (`research/2026-12-29-0.1.46/threads/closing/`) | 0.1.47, decision of the developer accepted by the coordinator on 2026-12-29 | the same test: the panic of the first thread at its line while a child still runs a destructor; `the_end_of_a_request_that_needs_a_lock_of_a_dropped_thread_ends_where_native_rust_hangs` for the lock, four cases served and one of them shown to hang natively in the test; `an_exit_in_any_thread_closes_that_thread_as_natively_and_drops_the_others` for `exit` in a child, in the first thread beside a living child and in a grandchild, compared with the native program, and two cases where a destructor waits for a dropped sibling. Three mutations red, one lives: the bound of the stack the staying thread takes over from the first (`stage2/mutations-closing.txt`) | on purpose; README, "Threads" |
| P56 | The order of output that several threads write at once is one of the orders a native program may show and the same on every run, and it is not compared | 0.1.47, order of the coordinator of 2026-12-29: compared is what is defined | none on purpose | on purpose; README, "Threads" |
| P57 | A started thread does not run before the one that started it waits or yields: 40 threads started and dropped in a loop hold their stacks at once and `spawn` fails at the 32nd with `EAGAIN`, where natively each ends before the next starts. At most 256 threads of a request have not ended, and their stacks come out of the 64 MiB of the heap | 0.1.47, found with the case `many` of `tests/programs/threads.rs`, which yields after each start for this reason | the same test: `31 WouldBlock Some(11)` with stacks of 2 MiB, `255 WouldBlock Some(11)` with stacks of 16384 bytes | on purpose; README, "Threads". Later: run a started thread to its first wait when the memory is short |
| P58 | With the default stack a request holds 31 threads at a time, not 256: the stacks of 2 MiB come out of the 64 MiB of the heap, and only a page that asks for smaller stacks reaches 256. A program that handles the error of `Builder::spawn` goes on with fewer threads and gives another answer than natively without an error: the page of the reviewer that starts 400 waiting threads counts `400 0` natively and `31 369` here; one with `thread::spawn` panics | 0.1.47, first round of the reviewer on 14ca944d (`research/2026-12-29-0.1.47-threads-review/lim.rs` on the branch `review-0.1.47-threads`), decision B1 of the coordinator of 2026-12-29: no change of code | `the_limits_of_threads_answer_as_a_system_at_its_limit_and_the_borders_are_named` | on purpose; README, "Threads" |
| P59 | A `futex` called by hand: an operation without `FUTEX_PRIVATE_FLAG` is 501, because no futex is shared between processes here (the library always sets the flag); a wake with a set of bits (operation 10) and every other operation are 501, among them a wait against the clock of the wall (`FUTEX_CLOCK_REALTIME`); until 0.1.47 a wait with a limit of time was 501 too, from 0.1.48 it is waited (row P60), and with it the plain wait of operation 0 without a time is taken like operation 9 without one, as the system takes it; a wait on an address that cannot be read is 500 `invalid memory access` where the system answers `EFAULT` | 0.1.47, findings A1 to A3 of the reviewer, decisions of the coordinator of 2026-12-29 | `a_futex_called_by_hand_answers_like_the_system_and_a_shared_one_is_refused`: nine cases as natively, three refused, and the native program hangs where a wake without the flag would have woken here | on purpose |
| P60 | A request waits at most 10 seconds for a time, where the native program waits as long as it asked: `thread::sleep` in every thread of a page really waits (`clock_nanosleep` on the monotonic clock, with a duration or with a moment), and the wait that would pass 10 seconds of waiting in one request ends the request at once and before it is waited, with 500, class `runtime`, kind `wait`. This holds where no thread can run. Where a thread yields beside a thread that sleeps past the limit, the beats run up to the limit and `wait` comes after 10 seconds: the yielding thread need not wait for the sleeper, and a page that returns while a thread it left behind still sleeps answers at once, as natively. The waits of a request are added as they were waited on the clock of the machine. The limit is fixed like the limit of steps and has no option. Refused with 501: another clock than the monotonic one and other flags. A wait for another thread with a limit of time is the system call `futex` with a time (`park_timeout`, `Condvar::wait_timeout`, `recv_timeout` of a channel, and the call by hand as operation 9 with a moment or operation 0 with a duration): woken before its time it answers as without a time, and at its time it answers -1 with `ETIMEDOUT` and leaves the list of the waiters, so that a later wake reaches the next one; a time that is no time is `EINVAL` before the value is compared, as the system does it. The time of such a wait counts toward the 10 seconds like a sleep. Among several threads a sleeping one leaves the queue until its time: while another thread can run, it runs, and the sleepers whose time has come are queued behind it in the order of their times; when none can run, the machine waits once for the earliest time, so two threads that sleep 6 seconds at the same time are one wait of 6 seconds and not 12. A thread that sleeps is not interrupted to let another one run and no running thread is interrupted for a sleeper, so a thread that computes without a pause keeps a sleeper asleep until the limit of steps. A thread that yields (`sched_yield`, the `spin_loop` of the library) while no other can run and at least one sleeps with a time makes the machine wait, once it has yielded more than 128 times in a row (`Limits::GRACE`) with no other thread running in between: until the earliest time, and 1 ms at most (`Limits::BEAT`), counted toward the 10 seconds. The count falls back when another thread runs. Up to 128 yields return at once as before, because a lock of the library spins 100 rounds before it waits (`spin = 100` in `library/std/src/sys/sync/mutex/futex.rs` and `rwlock/futex.rs` of the pinned toolchain) and the `Backoff` of a channel 91 rounds in its first seven steps before it turns to `yield_now` (`sync/mpmc/utils.rs`); 128 is the next power of two above them. So `while !handle.is_finished() { thread::yield_now() }` beside sleepers answers as natively where it reached the limit of steps after about 0.6 s, a loop that yields beside a thread that sleeps an hour still answers, and one that yields beside sleepers for more than 10 seconds ends with `wait`, not with `steps`. The beat is 1 ms because a loop then makes at most about 1,000 rounds a second (1,886 and 2,049 rounds in 2.02 s, 8,334 and 8,676 in 9.02 s, in two runs), so that over the whole 10 seconds a round may cost about 10,000 steps before the limit of steps is met, and because nothing but a time can change while no other thread can run. What follows from it and is a limit: after the 128 free yields a thread that yields alone beside a sleeper makes about 1,000 rounds a second where it made about 15 million, so a loop of 20,000 yields that no other thread shares ends with `wait` after 10 seconds (2,000 took 1.98 s). The beat holds only where exactly one thread can run: where two or more threads yield beside a sleeper, the queue is never empty when one of them yields, and they spin without a pause until a time has come or the limit of steps ends the request with its named error. That is what the native program does too, which also spins, and no third state. Without a sleeper nothing changed. A known gap of the mutations: a beat that is not cut to the earliest time, and so wakes a sleeper up to 1 ms late, turns no test red, because the tests prove no upper bound of a wait that close. One place is known and has no test: the count of yields is not set back when a request ends with `exit` or an error, so a destructor that runs then, starts threads itself and yields beside one that sleeps could meet its first beat up to 128 yields early, a pause of 1 ms that changes no output. A deadlock is named only when no thread sleeps any more. Not compared with native Rust and so a border: the order of threads whose times fall together, and the order between a sleeper whose time has come and a thread woken at the same moment. Beside a sleeping request the server answers: every connection has a thread of its own and a running page holds no lock of the server. A client that leaves does not end its page, which runs on to its end or to the limit; SIGTERM ends the process at once with every sleeping request, because the server installs no handler. macOS: not built, a sleep is 501 there as before | 0.1.48, decision of the coordinator of 2026-12-30; `research/2026-12-30-0.1.48/time/DESIGN.md` | `a_page_sleeps_at_least_as_long_as_native_rust_and_ends_before_a_wait_past_ten_seconds` (eleven cases as natively with the time of each answer at least the time asked, four waits past the limit answered in under 9 s, the sum of three waits, the limit itself waited), `beside_a_sleeping_request_the_server_answers_and_a_client_that_left_ends_at_the_limit`, `threads_that_sleep_wake_in_the_order_of_their_times_and_the_machine_waits_once_for_all` (twenty-two cases as natively, among them the loop over `is_finished` beside 25 sleepers of 2 s, a loop over the clock beside a thread that sleeps an hour, a loop of `spin_loop`, two threads that pass the turn to each other 20,000 times, 11,000 rounds of exactly 128 yields with another thread running between them, 200 contended locks beside a sleeper, two threads that spin while a sleeper holds a lock for 50 ms, a wait with a limit of 8 s that is woken and then 30,000 yields, once with the woken thread ended and once with it waiting on without a time, and 148 yields beside a thread that sleeps an hour; an exit in a thread while the first one sleeps 8 s and holds a lock the end of the request needs, answered in under 5 s; two sleeps at once against one after the other, a loop that yields beside sleepers of 11 s, a thread that computes beside a sleeper, a deadlock after the last sleeper, `park_timeout(Duration::MAX)` as a deadlock), `a_wait_for_another_thread_with_a_limit_of_time_ends_as_natively_woken_or_late` (twenty cases as natively), `a_wait_for_a_time_in_a_crate_from_crates_io_and_under_a_limit_of_analysis_memory_answers_as_natively`; 18 mutations in `research/2026-12-30-0.1.48/time/stage2/mutations.txt`, 10 in `stage3/mutations.txt` 15 in `stage4/mutations.txt`, 4 in `z1/mutations.txt`, 9 in `l3/grace.txt` and 3 in `l3/round2.txt`, among them a machine that does not sleep, one that always sleeps the whole limit, one that sleeps to the limit before it refuses and one that adds the waits of every thread | on purpose |
| P61 | Requests that wait for a time are bounded by the system only, and a request whose client has left waits on. The server has no number of requests that may wait at once: 300 requests of 5 s each brought it to 301 threads and 80 MiB, of which 74 MiB stayed afterwards (measured by the reviewer on `58fa8e04`, a search run). A request whose client closed the connection is not ended: it waits to its time or to the limit of 10 seconds, because a request thread does not watch its connection while the page runs. Together a client with short connections can leave many waiting requests behind. This is not worse than a request that computes to the limit of steps, but cheaper to cause. A bound that depends on the load would make an answer depend on the load, which is not wanted | 0.1.48, observations L1 and L2 of the reviewer, decision of the coordinator of 2026-12-30; `research/2026-12-30-0.1.48-time-review/` on the branch `review-0.1.48-time` | `beside_a_sleeping_request_the_server_answers_and_a_client_that_left_ends_at_the_limit` for the client that left; the number of requests at once is the measurement of the reviewer and has no test | on purpose |

#### Convenience

| # | What is open | From | Test | Proposal |
| --- | --- | --- | --- | --- |
| C1 | The folders of the prepared library of earlier versions stay in the cache folder, about 101 MB each and since 0.1.29 up to two per version; Rusterpret deletes none. Open is what it may delete: a folder can belong to a server of that version that still runs, or to another user of the cache | this section ("Old folders in the cache folder"); "Left open by 0.1.29" | no test found | **closed in 0.1.35** by a command, not by the server: `rusterpret cache` lists, `rusterpret cache prune` removes the folders of other versions whose `lock` and `in-use` it gets for itself at once, `--all` also those of versions before 0.1.35, which hold no `in-use`; `--dry-run` removes nothing. Tests with a link out, a folder of another name, a held `in-use`, a held `lock`, the running version and two prunes at once |
| C2 | `default-members` that leave the page out or name a member beside the package at the root, and a workspace without a package at its root, are refused with 501 where `cargo run` builds them | 0.1.22, "Where `cargo run` does not run the page" | `default_members_beside_the_root_unite_their_features_as_cargo_run_and_one_with_a_binary_is_refused`, `a_workspace_that_cargo_run_does_not_take_at_its_root_is_refused_and_no_lockfile_is_written`, `a_workspace_without_a_package_at_its_root_is_refused_and_one_with_a_member_runs` | **closed in 0.1.36** for default members beside the root: both calls of cargo that choose packages (`check --unit-graph` and `check`) name every default member with `-p`, so their features unite with those of the page as under `cargo run`, for resolver 1, 2 and 3; a default member with a binary stays 501, because `cargo run` fails there ("could not determine which binary to run"); a path dependency that only a default member uses is 501 as before. Default members that leave the page out and the workspace without a page on purpose: there is no page |
| C3 | The served folder as a member of a workspace above it is refused with 501: the everyday form of an application of several packages. Lifting it means reading and writing outside the served folder | "Left open by 0.1.22"; the question lies with the owner | `a_served_folder_that_is_a_member_of_a_workspace_above_is_refused_and_nothing_is_written`, `a_project_inside_the_workspace_of_a_folder_above_is_refused` | the owner's decision about what a served folder is; then 0.1.x or the series of the workspaces |
| C4 | On APFS a name in `members` or in `path` in another Unicode form (NFC, NFD) or another case than its folder's is refused with 501 where cargo takes it, all eight combinations | 0.1.22 and 0.1.23, "Not supported yet"; the checking agent, 2026-12-19 | `a_member_or_a_library_named_in_another_form_of_a_letter_answers_as_cargo_run_where_the_file_system_takes_the_two_for_one` (runs only on such a file system, so never on the Linux machine) | **built in 0.1.36, not yet shown:** where the canonical path differs from the written one and no link stands on the way, `Crates::alike` walks the written name from the served folder and takes it when each part is a folder whose device and inode an entry of its parent has (`lstat` only, nothing outside the served folder, at most 4096 entries per folder); the test compares with `cargo run` in three forms (composed, decomposed, case), as member and as path dependency, without and with the interface. On the Mac `c5eb895a` answered as cargo for the six members and failed for the six path dependencies: the lockfile given to cargo was quoted with an escape TOML does not know (a combining letter), and the record of the compiler was sought by the canonical name where cargo names the folder as it is written; both were corrected (`Crates::quoted_text`, `Observed::of` by device and inode), and on `dc01154d` all twelve cases answered as `cargo run` with the same lockfile (`research/2026-12-23-0.1.36/mac-dc01154d/`). A member in another case (`m/A`) answers 200 there, as cargo. **Closed in 0.1.36** |
| C5 | Patterns for members: `crates/*` and every part that begins with `*`, `?` or a set with the dot are refused behind the interface; `**`, more than 256 folders, more than 16 `*` in a part, a member by an absolute path, a member through a link or outside the served folder and a manifest over 16 MiB are refused everywhere; behind the interface also a member below a name that starts with a dot | 0.1.22, "Not supported yet" | `behind_the_interface_no_answer_to_a_pattern_depends_on_a_name_with_a_dot_or_on_a_place_outside`, `a_pattern_of_many_stars_is_met_in_time_and_one_beyond_the_limits_is_refused`, `a_manifest_of_a_member_or_a_path_dependency_over_16_mib_is_refused_unread_and_no_lockfile_is_written` | `crates/*` behind the interface moved to a later series (coordinator, 2026-12-23): `Crates::surveyed` and the plan of `build` still give cargo the manifest of the served folder, and a folder with a dot below `crates/` would make the lockfile differ from that of `cargo run`, a silent difference where the 501 is loud and has a way out (`crates/[a-z]*` or the members one by one); the limits on purpose |
| C6 | The name of a refused file is written once as `pipe` and once as `sub/../pipe` | 0.1.28, "Verification" (the reviewer) | no test found | **closed in 0.1.35:** the plain name, once (`a_page_that_takes_in_a_named_pipe_or_a_socket_is_refused_at_once` with `sub/../`) |
| C7 | What stays stale as with cargo or until a manifest changes: a change of the source text of a crate of a directory source is noticed neither at once nor at the next start, as with cargo; a library of edition 2015 that gets `src/<name>.rs` later keeps its error; a preparation that failed is kept until a file of cargo changes or the server starts | "Left open by 0.1.26" (found with the crate compiled again); this section; README | no test found for the first two | on purpose for the crate, as cargo; 0.1.x for the file of edition 2015 |
| C8 | Settings of cargo that are refused with 501 where cargo takes them: `include` in a configuration, a linker in a table `target.'cfg(..)'` above the cache, a flag for the compiler outside the ten, `profile.rustflags`, `panic = "abort"`, a `build.target` for another machine, every flag in the environment of the server behind the interface, `env!` for the path of the libraries and for `CARGO_MAKEFLAGS`, and a name beginning with `RUSTERPRET_` under `[env]`. Behind the interface a configuration that sets `[env]` refuses the project. In a configuration above the cache folder also `[env]`, `paths`, `[patch]`, an override of a package in `[profile.release]` and a table Rusterpret does not know refuse the preparation of the standard library, and a file of cargo over 16 MiB is refused | 0.1.19, 0.1.20, 0.1.21 and 0.1.27, "Not supported yet"; README, known limits | `flags_for_the_compiler_in_a_configuration_of_cargo_apply_as_cargo_run_and_others_are_refused_with_their_name`, `panic_abort_in_the_profile_is_refused_for_a_page_and_for_a_local_library`, `a_project_cannot_hand_the_settings_of_rusterpret_to_its_processes`, and for `include` `a_configuration_of_cargo_that_takes_in_a_pipe_is_refused_before_cargo_reads_it_and_a_file_is_taken`, whose control shows that cargo takes the file | **closed in 0.1.36** for `include`, which is stable in the pinned cargo (1.102.0-nightly `ede6cefea`, no `-Z`): `Crates::reached` follows the included files before cargo runs, as lists, as tables, with `optional` and nested, relative to the file that includes them; they are hashed with the watched files, so a change prepares again; a pipe or a file over 16 MiB is refused before cargo reads it, more than 64 files are refused, a cycle ends with 500 as cargo ends; behind the interface every include of a configuration in the served folder and every included file inside it was refused, as up to 0.1.35, because a program behind the interface could write such a file between `config get` and the next call of cargo (coordinator, 2026-12-23; taken again in 0.1.37 with the snapshot, see "0.1.37, what was decided on the way"; the snapshot of the configuration that lifts it is the first item of 0.1.37). The rules read the settings cargo merges (`cargo config get`), so each holds in an included file as in the configuration itself (`every_rule_for_a_configuration_of_cargo_holds_alike_in_a_file_it_includes`, 13 rules, three placements, both ways); an included file of the cargo home is taken and named in no answer. A configuration above the cache folder with `include` still refuses the preparation of the standard library. `-C debug-assertions` (C8b): page, local libraries and crates take it and `-C overflow-checks` from cargo's own call since 0.1.20, from the profile, `[profile.dev.package]` and rustflags (`the_page_takes_overflow_checks_and_debug_assertions_from_its_profile_as_cargo_run`, the `tangle_a_profile_*` tests). Found and fixed in 0.1.36: functions of the standard library that inherit the overflow checks of the crate that instantiates them (`#[rustc_inherit_overflow_checks]`: `Sum`, `Product`; `intrinsics::overflow_checks()`: `pow`) were always checked in the interpreter, so a page with `overflow-checks = false`, `debug-assertions = false`, `opt-level = 1` or `-C overflow-checks=off` answered 500 where `cargo run` wraps; they now follow the setting of the page, also in the shared functions of the cache (`functions_of_the_standard_library_that_inherit_overflow_checks_follow_the_settings_of_the_page_as_cargo_run`). A package in the graph of the page (local library, member, crate) with another `overflow-checks` than the page, which only `[profile.*.package]` gives, is refused with 501 that names the crate, both settings and the way out (`Crates::units`, from the profile of the units of `cargo check --unit-graph`; `tangle_a_profile_with_other_overflow_checks_for_one_package_of_the_chain_is_refused`, `tangle_a_page_without_overflow_checks_and_a_library_with_them_is_refused`): the function of the standard library would follow the page here and the package natively, in one direction silently (coordinator, 2026-12-23). Before 0.1.36 such a project answered as if every package had the checks on in these functions. The settings per instance are the first item of 0.1.38 (moved from 0.1.37 on 2026-12-24); another `debug-assertions` per package stays taken (`tangle_a_profile_with_other_debug_assertions_for_one_package_of_the_chain`); the checks of the standard library for undefined behaviour (`ub_checks`) stay off on purpose, because they fire only where the behaviour is undefined, which the interpreter refuses itself. One more flag each with a test beside `cargo run`; the reserved names and the two paths on purpose |
| C9 | Local libraries that are refused where cargo runs: one named by an absolute and by a relative path at once (501), one with a `[workspace]` table of its own that names members (500 with the message of cargo), one reached through a link inside the served folder, one named by an absolute path behind the interface, and `[patch]`, `[replace]` and `links` | "Left open by 0.1.18" and "by 0.1.21"; 0.1.22, "Not supported yet" | `tangle_one_library_by_a_relative_and_by_an_absolute_path_is_one_package_as_cargo_takes_it`, `a_local_library_reached_through_a_link_inside_the_served_folder_is_refused_before_cargo`, `a_local_library_named_by_an_absolute_path_answers_like_native_rust_and_is_refused_while_the_interface_is_on`, `a_patch_of_a_dependency_by_a_folder_of_the_project_is_refused` | **closed in 0.1.36** for the two paths: the copies for cargo name the library by its place in the copy (`Crates::moved`), so cargo takes one package, as `cargo run` does (`tangle_one_library_by_a_relative_and_by_an_absolute_path_is_one_package_as_cargo_takes_it`). The `[workspace]` table was no refusal of Rusterpret: a library with a workspace of its own that names members answers as `cargo run`, also with a member of it used by the page and left out with `exclude`, and inside the workspace of the page both end with the error of cargo, "multiple workspace roots" (`tangle_a_library_with_a_workspace_of_its_own_*`, 41 to 44); behind the interface the message of cargo is in the file it always goes to, because it quotes paths. The link and the absolute path behind the interface on purpose; `[patch]`, `[replace]` and `links` stay |
| C10 | A dependency with a build script or a procedural macro is refused, and so `libc` and every crate that uses it; a crate from git or from another registry is refused; a crate from crates.io may not turn on `#![feature]` (E0725), because cargo is started with `-Zallow-features=`, where a page and a local library may | since 0.1.15; coordinator, 2026-12-05; 0.1.17, "Not supported yet"; README, known limits | `a_dependency_with_a_build_script_is_refused_before_cargo_checks_anything`, `a_procedural_macro_among_the_dependencies_is_refused_before_cargo_checks_anything` | later: declared native execution is the series 0.4.x. This is the largest limit of what "runs with cargo" means today |
| C11 | Behind the interface, by decision: a crate that includes a file outside its folder does not compile, a page and a local library take in no file by an absolute path, the hint "use `mod x`" does not appear, a refused file that is no UTF-8 is named without its line, a placeholder in a path a page writes itself is resolved only in the folder of the page, and a refusal for a build script names no package of a local library | 0.1.24 to 0.1.26, "The price" and "Not supported yet"; 0.1.21, "Not supported yet" | `behind_the_interface_a_crate_is_compiled_from_the_files_of_its_folder_alone`, `a_local_library_that_includes_a_file_of_a_crate_by_its_absolute_path_is_refused_behind_the_interface` | on purpose: each is the price of a closed leak |
| C12 | `rusterpret serve --api <folder>` prints the usage and ends with 2; the folder has to come first | "Left open by 0.1.25" | no test found: `command_line_rejects_bad_invocations` has no case with `--api` before the folder | **closed in 0.1.35:** the folder may stand before, between or after the options (`the_folder_may_stand_before_between_or_after_the_options`) |
| C13 | Parameters of `run` and `post`: a 128-bit integer or `&mut str` ends with 501, `Option` wraps `&str` only, a form is `application/x-www-form-urlencoded` of at most 64 KiB without files, and a page chooses its status and a `Location`, no other header and no cookie | README, known limits; this section | `the_rule_of_the_parameters_says_exactly_what_the_entry_point_takes` | **in part in 0.1.35:** `i128` and `u128` are parameters, read as `parse` of native Rust reads them (`a_parameter_of_128_bits_is_read_as_native_rust_parses_it`); `&mut str`, `Option` of other types and files in forms stay |
| C14 | An error as data is less exact than it could be: an error of the interpreter itself comes without `error`; `access` and a limit reached inside a function come without a line; `function` is the innermost function of the page also for a panic in a local library; `unwrap_err` stands for four methods; the findings of a page beyond what the interpreter runs (501) are text, not data; types are named by their full path; a dependency of a directory source is named `<outside>`; the text of the diagnostics of one preparation ends after 128 KiB; the page of the playground does nothing with `error` | "Left open by 0.1.23"; 0.1.16; README, known limits | `the_limits_and_the_borders_of_a_request_are_kinds_of_their_own_and_a_long_chain_of_calls_stays_small` | **in part in 0.1.35:** the findings of a 501 come as data in `error.findings`, with line and column where the text names them (`what_a_page_asks_beyond_this_version_comes_as_data_beside_the_text`); the rest on purpose or with a decision |
| C15 | The interface: the MCP server sends no notifications, `pages` and the resources are cut at 5,000 files without a cursor, and the interface cannot start or stop a server | README; this section | no test found that holds them as open | later: notifications need a watch on the folder |
| C16 | The language and the system, answered with 501: threads on macOS, every wait for a time on macOS (on Linux a sleep and a wait for another thread with a limit of time run from 0.1.48, row P60), `available_parallelism` on macOS (threads on Linux, `Condvar` and `Barrier` run from 0.1.47, rows P53 to P59; `available_parallelism` answers 1 on Linux from 0.1.48), standard input, the environment at run time, calls of foreign functions, `f16`, `f128`, the fast-math intrinsics, vector operations outside `Scope::vector`, inline assembly, `handle_alloc_error`, `chown`, `copy_file_range` and `sendfile` with positions, and the creation time of a file. A panic has no backtrace. An operation outside the scope refuses a page when it is prepared and a local library only when the operation is reached | README; "The language: what is proven and what is open"; "Questions about the whole program" | `rust_outside_the_scope_is_reported`, `Suite::DIFFERENT` | later: the series of the roadmap |
| C17 | Files: a link a page makes may not hold `..` (501 where native Rust makes it); on a file system that names no open folder, permissions, links and paths through a link end with 501; a file whose path changed between the check and the delivery answers 404; a wait for a lock is up to 16 ms late; `util` stays refused on macOS | this section; README | `a_link_a_page_makes_holds_no_parent_so_that_no_move_turns_it_outward`, `the_names_the_system_library_of_macos_carries_are_taken_there_and_util_is_not` | on purpose |
| C18 | The playground: only `index.rs` can be edited, no highlighting and no completion, a file over 1 MiB is not taken, an indentation with the tab key is not undone by every browser's undo, the page has no icon for an installed application, the files of the page are sent without compression and with `no-store`, a `Location` is rewritten from the root, a link from the root leaves the preview (404), and a playground that is killed leaves the folders of its sessions until the next one starts at that port | 0.1.13; README | no test found that holds them as open | later, with the owner's look at the page |
| C19 | Leftovers after a hard end: the folder `locals/<process>` of each analysis process, the empty folders of a start that was refused, and a draft of a seed another process pruned (it is computed again) | this section | `the_folder_of_the_local_libraries_of_a_stopped_analysis_process_is_removed` holds the orderly end | **closed in 0.1.35** for `locals/<process>`: every analysis process holds `locals/<process>.lock`, and the next one removes the folders and locks whose lock is free (`two_servers_on_one_cache_sweep_only_the_folders_of_processes_that_ended`); the empty folders of a refused start stay, a draft of a seed is computed again |
| C20 | Known prices that were measured and kept: the second prepared library (14.6 to 15.0 s once, about 105 MB); the first start with `base64` 12 to 15 ms above 0.1.25, the price of compiling a crate inside Rusterpret; the wrapper, 7 to 8 ms at every call of the compiler by cargo; a page after a crate was compiled again, 93 to 120 ms once; one call of cargo more for a project with a local library for another target; 5.02 ms for an unchanged request of a workspace of 205 members; the check of a crate again after a page that does not use it, and the first check of a large crate in each analysis process (40 ms for `pxfm`); one `openat` per request (6 to 16 µs); 0.32 ms through a link to a folder of 1,000 files; the first preparation of an analysis process 1.6 to 3.8 ms above 0.1.0; a `println!` of about 2,100 steps; one process of cargo more at every preparation of the dependencies for its configuration (`cargo config get`; in 0.1.17 a later start of 274 to 285 ms against 267 to 273 ms, not measured apart since); the server, which still grows by 1.3 MiB of anonymous memory per page in the first pass of 24 pages with the interface, 43.4 MiB at the end in 0.1.27, 0.1.28 and 0.1.29; the analysis process, about 1.7 MiB per page it keeps the stock of; the installation, 1.0 to 1.5 GB for the toolchain and 15 seconds at the first start; and the first request after an edit of a larger page, 25 to 38 ms, which misses the first target of 15 ms | 0.1.0 to 0.1.29; `BENCHMARKS.md`; "Left open by 0.1.20", "by 0.1.21", "by 0.1.22", "by 0.1.27"; README, known limits | they are measurements, not tests | on purpose for the first four; 0.1.x for the kept checks of crates and the open folder; the first request after an edit is a subject of its own, see M9 |
| C21 | Decisions nobody has taken: whether module files are hidden from addresses, whether the program's messages follow the six languages, whether Clippy becomes part of the product, whether the deep run uses a release build, whether the tests read a range of ports from the environment (the Mac uses a starter outside the repository), what the browser shows of a warning, whether the example of the playground brings a style sheet of its own, and whether the wrapper becomes a second binary, which the rule of one source file does not allow. Beside them a message that is missing: an analysis stopped at its limit is not explained | this section; "Left open by 0.1.20"; README, known limits | none | the owner's or the coordinator's; none blocks 0.1.x |
| C22 | Starts and messages: with the interface on the server does not start when the cache folder lies inside the served folder below a first name without a dot, as the usual cache does on macOS when the home folder is served; a `Cargo.lock` that is a link is answered with 501 where cargo writes through it; a session of the playground never writes a lockfile; and a workspace above the cache whose members cargo cannot load is refused with 501 for a member outside the served folder, without the advice to move the cache, where the project runs natively | README, known limits; 0.1.19, "Verification" (added by the check of 2026-12-22) | no test found by name for the four as open states | on purpose for the first three; 0.1.x for the advice in the message |
| C23 | Overflow checks per instance: an instance with a check of overflow that two crates of different settings both export was answered with 501 in 0.1.38, because which of the two rustc takes for the page was not followed. Ordinary code of the standard library in two libraries often is such an instance | 0.1.38, review (B2); README, known limits | `an_instance_two_libraries_share_*` (four tests), `the_marks_read_for_the_choice_of_a_shared_instance_are_those_of_cargo_build_in_the_project`, `a_shared_instance_answers_the_same_at_a_second_start_and_after_a_change_that_compiles_nothing` | **closed in 0.1.39:** the choice changed between starts because the mark of a local library, new at every compile, went into the identity rustc orders the exporters by; and the order of rustc is that of the marks cargo gives in `cargo build`. Rusterpret reads those marks in a call of `cargo build` whose compiler starts nothing, computes the identity with the compiler's own function and takes the exporter rustc takes (`research/2026-12-25-exporter-choice/`). Left with 501: two versions of one crate or two crates of one name, an exporter of the standard library beside one of the project, different opt-levels, another target |
| C24 | A preparation that waits for something another process holds in the cache folder (a library being prepared, a lock of the folder) tells the user nothing of what it waits for within the limit of the analysis; only after the limit comes the 503 | 0.1.38, while the hang of C25 was looked into (coordinator, 2026-12-25) | no test found | later (coordinator, 2026-12-25): with C25 explained there is no case behind it; name what it waits for in the log of the server and, after a few seconds, in the answer |
| C25 | The second preparation of the test of the removed snapshot got no answer within 60 s in three runs of the whole suite (`full` on `1e8f9848`, `quick` on `0a40365b`, `nightly` on `215637c8`) | 0.1.37, `full-red/`; 0.1.38, "Verification" | `the_snapshot_is_removed_after_the_last_call_of_cargo_before_the_preparation_ends` | **closed in 0.1.39, a fault of the test:** while it held the preparation at the gate, the test looked for the folder of its server through the whole cache folder of the tests, every version and every project. In a tree whose cache had grown over many runs that search is slow when the disk has not read it lately: 92 s for the cache of the `nightly` (12 versions, 6,359 folders of projects), 307 s for the one of `full` of 0.1.37 (8 versions, 9,031), read on a quiet machine. The test of 0.1.37 alone in that tree, on a quiet machine: `0` where 200 was expected, after 391 s, at the first try. In a young tree or with an empty cache the search takes no time, which is why eight runs of the suite did not show it. The test now finds the folder of its server before it holds anything and looks only there; with the large cache of that tree it passes in 16 s, 15 of them the preparation of the library, and with the snapshot left in place it is red. Three more tests that searched the whole cache look only at the folders of their version (`research/2026-12-25-snapshot-test/`). The program was not involved |
| C26 | The random comparison of overflow checks per instance found F17, put back into the program, only just within 150 cases in 0.1.38: 147 at worst in 20 runs | 0.1.38, "Tests"; coordinator, 2026-12-25 | `deep_random_overflow_checks_per_instance_answer_as_cargo_run_or_are_refused`, `research/2026-12-25-exporter-choice/generator-check.txt` | **closed in 0.1.39:** in a mixed case one package is drawn at a lower opt-level with the checks the page has not; F17 is found after 21 cases at most in 20 runs, and the worst value of the nine faults over 110 runs is 82 (F20) |
| C27 | `rusterpret cache` adds up every folder of the cache folder with all it holds, and `cache prune` reads the same. With thousands of folders of projects on a disk that has not read them lately that takes minutes: 243 s for the cache of the tests of the tree of 0.1.35 and 388 s for the one of `full` of 0.1.37 (8 versions, 9,031 folders of projects), 1.0 s when asked again; pruning that cache freed 2,271 MB in 1,232 s. The start of a server does not grow with it: the address after 0.010 s and the first answer after 0.120 s with the large unread cache, 0.042 s with a cache of the library alone. On 2026-12-30 the first step of `testctl.py quick`, `cache prune --all` on the cache of the tests of a working tree, read about 1 MB/s for 30 minutes (2.08 GB) on the disk under a pressure of 60 to 80 percent and was ended by hand, where `testctl.py` itself waits up to 3,600 s for it; with that cache moved aside the run began at once, and removing the cache moved aside took 901 s. On the same day, after the number of the version had moved to 0.1.47, the same step removed the cache of the previous version from the tree of 0.1.48 in about 3 h 48 min in three parts (about 49 minutes inside `quick` until the time limit of the command, 120 minutes, then 3,464 s to the end), measured under a pressure on the disk of 5 to 14 percent and a load of 14 to 42; the last part freed 1,235 MB, and after 2 h 50 min the four folders still held at least 331,160 entries (two of the four counts were cut off at 600 s). On 2026-12-31 the same step was watched every 20 s in `quick` on the time branch at d192cb52 and removed nothing: the cache of the tests held four folders, all of the version of the program, 256,759 entries (130,449 of them folders) in 709 MB, and each was kept. The 1,832.6 s went into adding them up: `Shelf::read` calls `Shelf::weighed` for every folder, one `lstat` per file, to print the megabytes, also for a folder that is kept. The process had used 8.2 s of processor time when it was last seen, 30 minutes after its start, and waited for the disk the rest (pressure avg10 of 8 to 10 percent, load 16); that is about 7 ms per entry. Read again 12 minutes later the same step took 2.0 s. So renaming the folder of an old version and removing it in the background would not have shortened this run, and the rename before the removal is there already | measured on 2026-12-25 (coordinator), installed 0.1.38 and 0.1.37, a turning disk; `research/2026-12-25-snapshot-test/`; 2026-12-30: the tree of the threads at fa37151d, single run; 2026-12-31: `research/2026-12-30-0.1.48/c27/`, single run | none | later: a cache of tests is the extreme, a user has one folder per project; `cache` could add up the libraries and count the rest. **Built for 0.1.48:** a folder that is kept is named without its size, so `cache prune` adds up only what it removes or would remove, and `rusterpret cache` stays the command that adds up all; on the cache above, read shortly before, 0.010 s instead of 2.0 s, with 8 calls of `statx`. Decided on 2026-12-31 for the removal itself: no process in the background; `cache prune` names a folder in a line `removing` before it removes it, and a prune that is interrupted leaves the hidden folder to the next one. One removal was timed on 2026-12-31: `rm -rf` of a cache of tests moved aside in the tree of 0.1.47 took at least 3,824 s in two parts (the first was ended by a limit of 3,600 s, the second took 226 s), beside two runs of `quick`, at a load of 16 to 19 and a pressure on the disk of avg10 8 to 11 percent; its entries were not counted before, so no rate follows from it. One removal counted on 2026-12-31: at the change of the number to 0.1.48, `cache prune --all` of the debug build removed the four folders of 0.1.47 from the cache folder of the tests, 1,160 MB in 488,461 entries (the calls of `unlinkat`, counted with `strace -c`, which slows the run), in 253.7 s under a foreign load of 16 on 32 processors and a pressure on the disk of avg60 4.5 percent before and 7.1 percent after: 148.6 s of it adding up the four folders, each before its line `removing` (239,388 calls of `statx`), and 105.1 s removing, about 4,600 entries a second. The tests of the hours before had read these folders; removing a folder the disk has not read lately took at least 3,824 s once. More than half of the wait lay before the line `removing`, because that line named the size (`research/2026-12-30-0.1.48/c27/counted-removal.txt`). After it the line was moved before the adding up and names no size (coordinator, 2026-12-31); a file laid into the folder while the prune waits in the write of that line is counted in the line `removed`, and three changes of the order are red (`research/2026-12-30-0.1.48/c27/mutations-line-2.txt`). Open: a removal from a disk that has not read the folder, with the entries counted |
| C28 | In the random comparison against the faults put back, F17 alone still gives different numbers for one seed (8 and 21 with the seed 20261225, 2, 15 and 16 with 20261226, 1, 13 and 19 with 2), where the eight others give the same number at every run since 0.1.39. The cause is open: the analysis process of the pool that takes a request, or the timing of a state | 0.1.39, "Tests"; coordinator, 2026-12-25 | `research/2026-12-25-exporter-choice/generator-check.txt` | later: find what differs between two runs of one seed with F17 put back |
| C29 | The test `a_configuration_swapped_while_cargo_waits_moves_neither_the_build_folder_nor_the_flags` was red twice in a run of the whole suite under the load of another user, each time with `cargo must wait at the gate before it checks: Timeout` after its 60 s: in `full` on 2026-12-24 and in `quick` on 2026-12-30 with a load of 33.10 at the start. Alone it passed three times in 2.9 to 4.5 s at a load of 14, and the next run of the whole suite was green. The cause is probably the limit of 60 s under foreign load; it was not forced, and a green second run does not close it. A second test of this kind: `without_the_interface_a_crate_that_takes_in_a_named_pipe_waits_until_the_limit_of_cargo` was red once on 2026-12-30 in `quick` on the branch of the time, in the part run under `aarch64-apple-darwin`, at a load of up to 57: after the pipe was no longer taken in, the next call of cargo ran longer than the 3 s the test gives with `--cargo-limit`, and the server answered 503 instead of 200. Alone it passed three times in 8 s each at a load of 30, and in the two next runs of that part. **Changed on 2026-12-31 on the time branch.** The first test was forced: with an empty cache of the tests and 256 loops that only compute, the old form was red with exactly this message after 229.6 s (one run); under the same loops with a filled cache it passed in 56.5 s, and both red runs of the suite had followed a `cache prune`. The wait at the gate now ends with the work and not with a clock: `Race::checking` asks every 20 ms whether what must wait there has ended and is red at once if it ended without having waited, and it prints every 60 s that cargo has not reached the gate. The new form was green under the forced condition (463 s, one run), and a program without the gate before the check turns it red after 0.24 s. The second test was not forced: the old form passed 3 of 3 under 256 loops and 3 of 3 under `aarch64-apple-darwin` with 512. It now asks again, 20 times at most, while the answer is the 503 of the limit, and a pipe that stays taken in turns it red after 20 requests (69 s); the upper bound of 20 s in its first part is still a clock. A third place of this kind: commit 17bc546c widened two windows of time in the tests of the waits (`Dozing::WORKED` for case 19, and 2,000 ms instead of 60 in one case of a wait) after the load had closed them; these are clocks as well and were not forced **In 0.1.49, the places where a test waits by a clock, the two most used first.** `Live::exchange` gives a request of a test 60 s for its answer, and `Pipe::ask` gives an MCP server on standard input 60 s; 23 of 606 tests name `Pipe` in their own body, and 26 functions of the helpers touch one. The guard of the release procedure, `registry_entry_and_plugin_stay_in_step`, waits through `Pipe::ask` and was red once on 2027-01-01 with "no answer" after its 60 s, with an empty cache of the tests, three tests preparing the library at once and a load of 22; alone it passed in 23.17 s, and the cause was not forced. Both places now say that no answer came, with the load and the pressure of the moment. Three different tests were red in a fresh clone of 0.1.48 at the 30 s of the analysis under load (the publication of 0.1.48 names the runs); a server of the tests now gets 600 s, which an MCP server started through `Pipe::started` does not get. The reviewer saw `a_link_in_the_folder_of_a_project_in_the_cache_is_refused_before_anything_is_written` red once at a load of 55 and a pressure of the disk of 48 percent: no answer in 60 s after the change of the manifest, with the new message. And `registry_entry_and_plugin_stay_in_step` was red a second time, on the first run after the number became 0.1.49: the cache of the new version was empty, the MCP server prepared the standard library, and `initialize` got no answer in 60 s at a load of 26 to 74; with the library prepared it passed in 45.64 s. Open: to bind the read limit of the client to the limit of the server, with the count of red runs it would have changed and the price of a hanging server against the 900 s of the area, and the same addition for the servers behind `Pipe` | coordinator, 2026-12-30 | `research/2026-12-24-0.1.37/full-red/`, `research/2026-12-30-0.1.47/quick-red/`, `research/2026-12-30-0.1.48/c29/` | after 0.1.47, on the branch of the time: bind the wait to an event instead of the clock, or show what hangs, and guard the test against implementations that are wrong on purpose. For 0.1.47 `full` passes with this test, without an exception. Open for the second test and for the cases of 17bc546c: neither was forced, so nothing shows that the change meets the cause |
| C30 | Nothing keeps two tests from laying out a folder of the same name: `the_limit_of_memory_bounds_cargo_and_its_compilers_and_a_failure_under_it_says_so` and `a_standard_library_that_is_not_prepared_under_the_limit_of_memory_says_so_and_is_prepared_later` both used `memory-library` from 2026-12-29 on, and a run of `quick` was red on 2026-12-30 when they met. One was renamed. **Closed on 2026-12-31 on the time branch** with a register instead of a test that reads the source: `Live::directory` keeps the names it laid out in this run and is red at a second one, also when the two do not meet. Two tests with one name, run one after the other, turn the second red. The first run of the whole suite on it found three names laid out twice that no run had shown: `placed-plain` in two tests, and `crate-patched-plain` and `units-beside-an-error-false` each several times in a loop of one test. They are laid out once now, and `quick` was green on 26f4c334 (585 passed, 12 ignored). The cases that run in `full` only have not run on it yet | coordinator, 2026-12-30 | `research/2026-12-30-0.1.48/c30/` | `full` on the candidate of 0.1.48 shows the names of the cases that `quick` leaves out |
| C31 | The pages of the review that stand in a list of exceptions (`Review::DIFFERENT`, `WIDER_GROUPS`, `DETECTED`, 31 pages) run only in `full`: in `quick` every seventeenth page runs. A row that goes stale because the program got better is seen only there, as `pages/d02-environment.rs` on 2026-12-31. Running all of them in `quick` was tried and took 712 s for the two tests under a load of 16, more than the budget of `quick`. **Built on 2026-12-31 on the time branch:** the tables name the inputs instead of a number of them, read from a run of all listed pages on Linux on x86_64, and without 20,000 rounds every listed page runs beside every seventeenth, with its first input that differs and its first that agrees; with 20,000 rounds all 19 inputs run as before and the inputs are compared, not counted. The first run found two rows stale on the branch, `pages/d02-environment.rs` (1 input instead of 2) and `pages/d05-runtime-services.rs` (7 instead of 8), which `full` would have met. A row changed to an input that agrees is red. The test alone takes 91 s under a load of 16 without 20,000 rounds and 1,151 s with them. A first form with two inputs that differ took 269 s, `quick` was not green on 8d8d27c7 because the area `foreign-new` was cut off at its 300 s, and that limit stays (coordinator, 2026-12-31). Two pages run only with 20,000 rounds since then (`Review::LONG`), by their measured time in a run of that first form: `pages/w13-game-boards.rs` 71.8 s for its one input that differs and one that agrees, and `pages/l10-iterators.rs`, in no list, 65.3 s as a seventeenth page with all 19; the next were 23 s and less (`c31/sparse-times.txt`, after the change `sparse-times-2.txt`). After a change of what the interpreter supports, the tests with 20,000 rounds run before `full`. Not covered: a page that is not listed and starts to differ is still seen at every seventeenth page or in `full`; the inputs were read on Linux on x86_64, and on a Mac the test passed in both forms on `a3d7b138` (80 s and 832 s, `mac-a3d7b138/`); and with the library of macOS and 20,000 rounds together, which no area of the test plan runs, three pages that name the system differ from the native program of Linux for more inputs than listed: `pages/d02-environment.rs` also for 12, `pages/d07-process-identity.rs` also for 12 and 13, and `pages/m24-compile-time-environment.rs`, which is in no list, for 6, 8 and 12 (`c31/apple-full.txt`) | coordinator, 2026-12-31 | `research/2026-12-30-0.1.47/tables/`, `research/2026-12-30-0.1.48/c31/` | none |
| C32 | Of four prunes at once one renamed a folder, removed what it held and then failed with `Directory not empty (os error 39)`: it said `not removed`, ended with 1 and removed the rest as a left folder in the same run, and no prune said `removed` for that folder. Seen once, on 2026-12-31 in `foreign-new` of `quick` on `161e052c`, in `the_cache_command_lists_and_prunes_only_folders_it_made_of_other_versions`; 870 runs of that test after it, 150 alone and 720 in twelve at once, did not show it again. For the user: a prune reports an error, the cache folder is tidy after it all the same, and no data is touched. By the code possible since 0.1.35. The cause is not known. On macOS it was not seen in 20 rounds of four `cache prune --all` at once (`research/2026-12-30-0.1.48/mac-4ce6cf09/rohausgaben/cache-prune-race.jsonl`). A first reading is refuted: that a second prune makes the file through the new name of the renamed folder, because the left folders are opened without making anything (`remnant.held(Self::LOCK, false)` and `remnant.held(Tenancy::FILE, false)` in `pruned`) and `busy` passes over a left folder whose prune lives. The reading that stands, not shown: `Shelf::held` opens the file `lock` of a folder and makes it if it is missing in one call (`shelf.held(Self::LOCK, !dry)`), and a call that had found the folder before the other prune renamed it makes the file anew inside the renamed folder after that prune removed the old one; the two other prunes said `gone` for the folder and one `kept … holds its lock`, and the rest held 0 MB, which fits. The left folders themselves are opened without making anything (`remnant.held(Self::LOCK, false)`, twice). A change that opens first and makes in a second call was written and taken back on the same day, because nothing forced the window and no test showed that it meets the cause | `quick` on `161e052c`, 2026-12-31 | `research/2026-12-30-0.1.48/c27/foreign-new-161e052c-red.log`, `quick-161e052c.txt` | after the candidate of 0.1.48, on a branch of its own: show first from outside that the system allows it (a program that opens the folder as a handle, waits for the rename and then makes the file relative to the handle), then repair so that a prune makes nothing in a folder, and show that. Two directions to check, not built: the lock of a left folder on the folder itself instead of on a file inside, or never a `lock` made for a folder that is about to be removed |
| C33 | Two tests read the cache folder of the tests without preparing a library first: `two_servers_on_one_cache_sweep_only_the_folders_of_processes_that_ended` (`Live::lent_kinds` expects the folder) and `a_workspace_above_the_cache_that_claims_the_copy_of_a_project_is_refused_and_writes_nothing` (`Live::mirror` expects a prepared library of this version). In a tree whose cache folder is empty they are red when they run first: seen on 2026-12-31 in a new working tree with a filter of 23 tests, green when run again. A whole `cargo test` in a fresh clone did not show it (0.1.47: 576 passed), and the reading for that, not run: the tests start in the order of their names, and by the time these two start, earlier tests have prepared the library. In four earlier runs on a Mac in groups both were green (`research/2026-12-30-0.1.48/mac-a3d7b138/rohausgaben/c33-history.txt`). **Forced on a Mac on 2026-12-31** on `a3d7b138` (macOS 27.3, arm64), each call once: without `target/tmp/cache` each of the two alone ends with 101, the first at `tests/acceptance.rs:912` with `cache folder: Os { code: 2, kind: NotFound, … }` and the second at `tests/acceptance.rs:18644` with `the cache of the tests: Os { code: 2, kind: NotFound, … }`, so it stops at the missing folder and does not reach the message about the library; after `records_page_is_filtered_edited_broken_and_repaired` has prepared the library, each alone passes. The program is not touched by this, and the whole suite in its order is green; it is a known limit of the tests of 0.1.48: started alone in an empty tree, these two fail | development thread, 2026-12-31; examiner on a Mac, 2026-12-31, `research/2026-12-30-0.1.48/c33/` | the five calls on a Mac; on Linux the output of the red run was not kept beyond the two places | the first work after 0.1.48, before C32: both prepare what they read themselves or make the folder, and a guard starts every test that reads the cache of the tests once alone in an empty tree (or, if that costs too much, these two and a rule for finding more) |
| C34 | **Closed in the tests of 0.1.48.** The test `a_link_laid_where_the_note_belongs_while_cargo_waits_is_neither_written_nor_read` was red twice on 2026-12-31, in `quick` on `eb81b35c` and in `full` on `fd65edbc`, both times in its case without the interface and without a pipe: the server answered 503 with the kind `compiler` and "the dependencies of this project were not prepared within the limit of 30 s" where the test expects 500 `diagnostic`. In `quick` the load over 15 minutes was 25 at the end of the run and the pressure of the disk 2.7 percent over 300 s; `full` began at a load of 24.27; 586 tests passed in each. **The cause is the test and was forced.** While cargo waited at the gate, the test read every folder of the cache the tests share to find the calls of its server, 8,784 folders in the working tree and 5,492 in the copy of `full` after one run, and the limit of 30 s of the request ran meanwhile. One run alone with a probe reached the gate after 134 ms and had the links laid only after 8.84 s; the two cases after it took 0.22 and 0.19 s. With the unchanged test holding the gate for 31 s the answer and the log of the server are those of the two red runs. The server waits as it should and nothing hangs in it. The repair (`cedfc5b5`) moves the search before the request; the server holds its lock since the preparation at the start, and behind the gate only the 12 links are laid. With a pause of 31 s in the place of the search the repaired test passed its three cases, and against a program that reads the note through the link (`fs::metadata` for `fs::symlink_metadata`) it is red with 501 `unsupported`. What was ruled out before: under 256 loops that only compute (load 141 to 170) the test passed twice in 19.1 and 17.9 s, and it shares neither a build folder nor a home of cargo with another test. **Not forced** is the slow search itself: the page cache cannot be emptied here without rights of the system; the 8.84 s came in the first run after a write load of this thread, and six runs during that load took 0.3 to 0.5 s. The first run with the probe was red after 156 s and its output was cut off by the command that started it, so its numbers are lost. The same search stood behind the gate in 0.1.47. The other three tests with this search run it while nothing waits | development thread, 2026-12-31; own number by the coordinator | `research/2026-12-30-0.1.48/c34/` | the cache of the tests grows from run to run in one working tree and makes each of these searches slower; the growing cache of the tests is C36 |
| C35 | **Closed in the tests of 0.1.48.** The test `waiting_for_an_analysis_process_counts_against_the_limit` was red once on 2027-01-01, in the part of `quick` on `4aea8e22` that runs under `aarch64-apple-darwin`, at a load of 41 at the start and up to 61 in the run. The part was cut off at its 300 s before the summary, so **the message of that red run is not known**. The test asks four pages of a server with a limit of 3 s and expects four analysis processes at the gate before the limit of a request ends. **Forced under load:** under 256 loops that only compute it was red twice in three runs, each time with `an analysis must reach the gate: Timeout` after 60 s, and the log of the server shows a request that ran into its limit before its process reached the gate (`prepared p1.rs version 1 in 3155 ms (compiler)`, `p0.rs` in 3184 ms); the server answers as it should. Alone under `aarch64-apple-darwin` at a load of 41 it passed in 4.6 s, and in the run of the same part on the same commit 30 minutes before it passed. **The repair (`ed9147a9`, `85eef5c1`, tests only):** the test held two windows against load, the four processes at the gate within 3 s, and in fact within 2 s, because the fifth request had to read at least 1,000 ms of waiting. A limit of 15 s with the same third was still red in two of three runs under 256 loops, the four needed about 14 s to the gate. The limit is now 30 s, the window of the whole 30 s to 80 s, and the wait the fifth request has to read is half of what was left of the limit when it was sent, measured by the test: 14.5 s of 30 s on a calm machine. Three of three runs under 256 loops passed (48.5 s to 53.1 s). The test also got a bound it lacked: a program whose analysis got the whole limit again after the wait passed it before and after, so the fifth request now has to answer within 45 s; under 256 loops it answered after 30.08 s to 30.14 s, the mutation after 59.2 s. What stays: the four must reach the gate within the limit. Whether the red run of `quick` was the first window or the second is not known | development thread, 2027-01-01; own number by the coordinator; both commits read by the coordinator | `research/2026-12-30-0.1.48/c35/` | closed; the test takes 31 s in the place of 4 s |
| C36 | The cache folder of the tests grows in a working tree from run to run, and a run that is not green leaves its folders. In the night of 2027-01-01 it grew from 8,784 to 15,330 folders of projects in under three hours, over three runs of `quick` that were not green; the suite, which had taken 307 to 370 s, was cut off twice at 596 s with 580 tests passed and none failed, under a load of 14 to 60 of which an unknown part was the foreign one. With the folder removed (17 minutes for the removal) the suite passed in 466.7 s at a load of 41. How much of the time is the cache and how much the load was not separated. Beside it: a part cut off at its budget prints no summary, so the message of a test that was red before is lost, as in C35. **The isolated copy of `full` grows in the same way:** on the morning of 2027-01-01 it held 17,494 folders of projects in four cache folders and 3,870 folders left by tests, from every run of `full` since the day before, and two runs of `full` on `c9d384ac` were stopped after the suite had been cut off at the 900 s of its area with 575 and 576 of 587 tests passed and none red; with both folders moved aside the suite passed in 550.6 s. The removal after a green `full` stops at 300 s (243 of 3,395 folders removed in the night, 284 of 1,118 in the morning), and removing the folder of the copy by hand was stopped after 29 minutes with 3,267 of 3,870 folders still there. **The part `foreign-new` of `quick`** grew from 384 to 397 tests with one change to a helper that many tests use, and was cut off twice at its 300 s with 380 and 374 tests passed and none red; it had taken 247 to 270 s before **Changed in the tests and in the test control of 0.1.49, and not closed.** Where the time went: in a fresh clone of the tag of 0.1.48 the suite took 383.7 s with 1,359 folders of projects in the cache of the tests, 691.4 s with 9,553 and 1,996.3 s with 21,936 (runs A, B and C, search runs, one each); the median per test stayed at 7.4 to 8.5 s, and 13 tests that looked for the folder of their server by reading every folder of projects carried the growth. These tests and one more now read the folders from the files their server holds open, through `Live::calls` at twelve places and `Live::calls_of` at one; with 23,327 folders the suite took 489.7 s (run D, started without the start condition after a wait of 100 minutes). On macOS, where there is no `/proc`, the old way stays, and nothing of this was run there. Of the helper two mutations ran: it finds nothing, 14 of 14 tests red; it names a folder of another project as well, 3 of 14 red. The 11 tests that stay green with a foreign folder named are `a_dependency_from_another_registry_reaches_no_network`, `a_dependency_from_git_named_by_an_escaped_key_reaches_no_network`, `a_codegen_backend_or_rustflags_that_a_configuration_of_cargo_unlocks_are_refused`, `while_the_interface_is_on_a_message_of_cargo_quoting_a_file_outside_reaches_neither_the_answer_nor_the_log`, `a_local_library_that_is_a_procedural_macro_or_asks_for_cargo_features_is_refused`, `a_snapshot_is_for_its_owner_alone_and_the_next_start_removes_what_a_killed_server_left`, `cargo_features_in_every_spelling_are_refused_by_cargo_before_rustc_runs`, `a_run_an_ended_server_of_the_same_process_number_left_is_not_read`, `a_secret_of_the_configuration_of_cargo_stays_out_of_answers_logs_and_what_is_left_in_the_cache`, `a_note_of_a_special_file_laid_before_the_call_decides_nothing` and `a_link_laid_where_the_note_belongs_while_cargo_waits_is_neither_written_nor_read`: for them a helper that names too much shows nothing. `Race::held` says that a lock is held and not who holds it. The test control removes nothing in a run any more: it moves what ended tests left and the folders `crates` aside at its start, and the step `clear` removes it (see [Profiles](#profiles)). A server of the tests gets `--analysis-limit 600` unless the test names a limit or asks for the default, and a request of a test that gets no answer in its 60 s says so with the load and the pressure of the moment. A server a test starts through a shell whose script ends with `exec "$0" "$@"` gets the limit too, after `cargo_and_the_analysis_process_run_under_the_soft_limit_raised_by_the_reserve` was red at the 30 s in the first run of the suite with the addition. The limit of `foreign-new` follows the measured time since the same change: the time per test of its last passed run, times the tests, times 2, between 300 and 600 s (`the_limit_of_the_tests_new_under_the_foreign_target_follows_the_measured_time_between_300_and_600_s`); it had been cut off at 300 s with 431 of 448 tests passed. **Open:** a part cut off at its budget still prints no summary, so the names of red tests are to be read from the own log of the run; the fuzz corpus grows without a merge; the start condition is a script beside the test control and not a switch of it; removing many folders is slow on this disk (renaming 6,520 folders took 336 s) and was not made faster; and whether `a_cache_folder_below_a_workspace_…`, which asserts only a diagnostic, can borrow the prepared library was asked and not tried | development thread, 2027-01-01 | `research/2026-12-30-0.1.48/runs/`, `research/2027-01-01-0.1.49/c36/` | first after 0.1.48, before C33: clear after a run that is not green too, or an upper limit, in the working tree and in the isolated copy; a log that keeps the message of a red test when the part is cut off; and for `foreign-new` a limit from the measured time, as the budget of `quick` has, or a choice of tests by their own body without shared helpers. Proposal to the coordinator. **What an empty list of the folders of a server does (0.1.49, after two red tests on a Mac).** Without `/proc` the helper looked for the folders of a server only in the shared cache of the tests, so a test whose server has a cache of its own got an empty list there; a `Live` now keeps the cache of its server, and the two ways have names, `Live::calls_open` (the files the server holds open) and `Live::calls_searched` (the search in its cache), which `the_search_for_the_folders_of_a_server_in_its_cache_finds_what_its_open_files_show` compares for a server in the shared cache and one in its own. Fifteen places read the list, and each was read to its end: thirteen tests are red with an empty list (`a_run_an_ended_server_of_the_same_process_number_left_is_not_read`; four that ask for exactly one folder: `a_link_laid_where_the_copies_belong_is_not_followed_when_the_runs_of_ended_servers_are_removed`, `a_link_laid_where_the_folder_of_a_run_belongs_is_refused_and_a_folder_left_there_is_replaced`, `the_removal_of_the_runs_of_an_ended_server_takes_only_the_names_the_program_makes`, `a_link_in_the_folder_of_a_project_in_the_cache_is_refused_before_anything_is_written`; `while_the_interface_is_on_a_message_of_cargo_quoting_a_file_outside_reaches_neither_the_answer_nor_the_log`, which must find the message; `a_snapshot_is_for_its_owner_alone_and_the_next_start_removes_what_a_killed_server_left`; `a_secret_of_the_configuration_of_cargo_stays_out_of_answers_logs_and_what_is_left_in_the_cache`; `the_snapshot_is_removed_after_the_last_call_of_cargo_before_the_preparation_ends`; `a_new_server_leaves_the_runs_of_a_living_server_and_removes_those_of_an_ended_one`; `an_identity_the_compiler_does_not_confirm_is_refused_and_no_instance_is_chosen`; `a_note_of_a_special_file_laid_before_the_call_decides_nothing`; `a_link_laid_where_the_note_belongs_while_cargo_waits_is_neither_written_nor_read`), `Stuck::report` only writes the lines of a red run, and `Project::said` returned an empty text, which its two uses, both in that test of the message of cargo, read as "the secret is not there": it now ends the test when the list is empty, and that test passes with it: both refusals it asks for come after the first call of cargo (`research/2027-01-01-0.1.49/round2/guard-and-said.txt`). With the search reading the shared cache for every server the comparing test is red at the server with a cache of its own (`round2/mutation-fixed-cache.txt`). `Stuck::report` (the review calls it `Live::locks`) still reads the shared cache only: it writes lines for a red run and asserts nothing. **Open for 0.1.50 from the runs of 2027-01-02:** `quick` takes about 16 minutes instead of 1 to 5; the suite presses the disk to 30 to 42 percent in its own run, which is what brings it to its bound under a steady foreign load; and the start condition holds at the start alone |
| C37 | The test `a_configuration_of_cargo_that_takes_in_a_pipe_is_refused_before_cargo_reads_it_and_a_file_is_taken` was red once on 2027-01-01 in `quick` on `5bfd6226`, in its case with a pipe inside the project: `a process outlived the server`, a process `rusterpret --worker` was still there 10 s after the server had ended, which is as long as the test waits. 586 tests passed. The load was 27.30 at the start and 47 to 50 at the end, and the pressure of the disk 18.97 percent at the start and 33 percent over 300 s at the end; the run had begun 5 minutes after `full` had spent 300 s removing folders. The process was gone 18 s after the run, so it ended late and did not stay. Alone, right after it at a load of 43 to 47 and a pressure of 13 to 16 percent, the test passed three times in 10.5 to 11.1 s. It was red again in `quick` on `0ee08869`. **Forced under load:** under 700 loops that only compute (load 98 to 315) the test was red with the same message, and the process was gone 21.1 s after the server had ended. The probe found it able to run and not waiting: no voluntary change of thread and 357 forced ones, no read from the disk, 98.8 MB read in all, which is its own program of the development build. Alone, a process needs 0.80 s from its start to its first read of the pipe, 0.69 s of it processor time, and 1.07 s where no seed is in the cache. So it did not wait at the disk or inside a preparation: it had not yet come to its pipe. The whole suite under a pressure of the disk of 29 to 43 percent and a load of 52 to 114 passed with the probe in it, and under 256 loops the test passed three times. Read from the source: the server sends no signal to its analysis processes when it ends. A process ends when it reads the end of its pipe before the next job (`Frontend::work`, `src/main.rs:13182`), or at the two places where it checks that its parent is gone, after the gate and before it takes its seed (`src/main.rs:13173`) and before it stores a seed (`Stock::store`, `src/main.rs:7466`). Between them it does not look: taking the seed reads a file of the cache (`Stock::load`, `src/main.rs:7456`), and where none fits it prepares the seed with the compiler, writes it with `fs::write` and `fs::rename`, without `fsync`, and reads the folder. A process notes its parent when it starts (`Lineage::note`, `src/main.rs:13110`), so one that starts when the server is already gone never sees itself without a parent and ends only at the end of its pipe. A process that began shortly before its server ended therefore lives until its first read, which is the time of its start. The count of the test begins at the collected end of the server (`drop` of `Live` sends SIGKILL and waits, `tests/acceptance.rs:1344`), and a server ended so starts nothing; the age of 4 s that the probe shows beside its label of 14.4 s is the age 3 to 5 s after the count began, because the label is the end of the probe's own script (`c37/READING.txt`). **In 0.1.48 nothing in the program changed**, because the behaviour is old: it is a known limit in the README, and `4f08df40` lets every test that waits for the processes of an ended server wait 60 s in the place of 10 s. A process that does not heed the end of its pipe is still red, after 60 s **Changed in the program of 0.1.49, the second way.** The server hands its process number to each analysis process as an argument (`Worker::start`), and the process compares its parent with that number (`Lineage::note`) in the place of noting whoever its parent is at its start. One that starts when its server is gone ends at the check before its seed. Seconds from the start of a process to its end with its standard input at its end, less is better, 12 starts, the first left out, one run at a foreign load of 19 to 20: development build before median 0.627 and p95 0.746, now with the server gone 0.014 and 0.015; release build before 0.021 and 0.039, now 0.015 and 0.017. The first way, reading the pipe before taking the seed, was not built: it would move the taking of the seed into the first job of every process. `an_analysis_process_whose_server_is_gone_when_it_starts_ends_before_it_reads_a_job` is red after 120 s when the number is not used. Every way of starting an analysis process was read: one place, directly or through `/bin/sh` with `ulimit` and `exec`. Under 700 loops that only compute (a load of 230 to 725, development build) the assertion of the old red case held in 7 of 7 runs: once the process was gone 36.41 s after its server, inside the 60 s of the test, and in the other 6 runs none was left after 0.56 to 1.70 s. That is not faster than the 21.1 s of the old program in its one run: the process was started by the living server, and the change does not shorten a start. All 7 runs were red at the clocks of the test in its case with a file (30 s of the analysis, 20 s of its own), which belongs to C29. **What stays:** a process whose server dies while it takes its seed ends only after that, and the time the system needs to load the program is not shortened | development thread, 2027-01-01; own number by the coordinator; the change read by the coordinator | `research/2026-12-30-0.1.48/c37/`, `research/2027-01-01-0.1.49/c37/` | the test is closed since 0.1.48 and the late start since 0.1.49; the point stays open. Open, two named rests: the death of the server while a process takes its seed, and the time of the start of the program, which a process started by a living server needs before it sees that its server is gone (up to 36.41 s at a load of 230 to 725 with the development build). macOS: not run; the Mac block of the candidate runs the test there |
| C38 | Rusterpret followed a link laid in `crates/<project>/` of its cache where it expects a folder or a file of its own: through a linked `calls` it removed unlocked files named `<digits>.lock` and wrote its lock and the folder of its run, through a linked `manifests` it wrote and removed the copy of the manifests, a linked `shared` or a linked folder of the project took the build folder of cargo, `no-target-specifications` was handed to the compiler, and `message-of-cargo.txt` was written through a link. Only who can write into the cache of the user can lay such a link. **Changed in 0.1.49, and not closed.** Before its first access a preparation checks with `Crates::linked` that the folder of the project, `calls`, `manifests`, `shared` and `no-target-specifications` are folders and `message-of-cargo.txt` a file, where they exist, and answers 503 `compiler` with the path otherwise; the pass that removes the runs of ended servers skips `calls` and `manifests` when they are not folders. `a_link_in_the_folder_of_a_project_in_the_cache_is_refused_before_anything_is_written` has six cases, and with one name taken out of the check its case is red and the server answered 200 through the link. **After the review of the candidate (`research/2027-01-01-0.1.49-review/` on the branch of the review), two more ways were closed.** The folder of a run, `calls/<number>-<run>`, has a name that can be foreseen, and through a link under it the program wrote the snapshot, which can hold a token: the folder of a run and the copies in `manifests` are now made anew by `Scratch::fresh`, which removes a folder under the name and refuses a link or a file (`a_link_laid_where_the_folder_of_a_run_belongs_is_refused_and_a_folder_left_there_is_replaced`). And `Crates::linked` refuses every entry directly in the folder of the project and directly in `shared` that is a link, after `shared/marks-seen`, `.rustc_info.json`, `debug` and the folder of the target were followed; `marks-seen` is opened without following a link. The name of a copy with `-paths` holds the mark of the inputs, which the test cannot foresee, so that name has no case of its own and goes through the same function. The pattern of the removal takes only the names the program makes, and the runs behind a `.lock-pending` nobody holds are removed (`the_removal_of_the_runs_of_an_ended_server_takes_only_the_names_the_program_makes`). On a filesystem that folds case (APFS as it comes), read from the source and not run: the only names under `calls` and `manifests` that hold letters are the mark of a `-paths` copy, written in small letters (`{:016x}`), and the endings `.lock`, `.lock-pending` and `-paths`; every folder the program writes below the two goes through `Scratch::fresh`, which removes a folder found under the name in any spelling and makes it anew, and the path handed to the stand-in of the compiler names that same folder. A folder left there in capital letters is not a name the program makes, so the removal of the runs of ended servers leaves it: a rest that takes room and is used by nothing. A file `<number>.LOCK` beside a `<number>.lock-pending` counts as the lock lying beside it, so the runs behind that pending lock stay as well. `Crates::linked` asks for the six names by `symlink_metadata`, which finds an entry in any spelling, and reads the entries of the folder of the project and of `shared` as they are. Mutations: `research/2027-01-01-0.1.49/c36/delta3-mutations.txt`; the open of `marks-seen` without following a link has no mutation that a test kills, because the check before it refuses the link first. **After the second round of the review (`research/2027-01-01-0.1.49-review/round-2/` on the branch of the review, `cb08f5de`): no finding, five mutations survived, and two of them now have a test.** `reserved` without `kind.is_dir()`: the test of the names lays a link named as a run of the ended server, `<number>-8` and `<16 hex>-<number>-8-paths`, in `calls` and in `manifests`, to a folder outside with a file in it; the links stay and the file is untouched, and with the mutation the link is removed and the test is red. `Crates::cargo` laying the folder of the run again instead of refusing: `a_folder_of_a_run_that_is_gone_when_cargo_is_called_is_not_made_again` holds the server at the hook `checking`, removes the folder of the run and expects 503 `compiler`; with the mutation the answer is 200. Outputs: `research/2027-01-01-0.1.49/round2/`. **Second lines, shown by no test, their mutations survive:** `Scratch::fresh` with `create_dir_all` instead of `create_dir` (it differs only when the name appears between the look and the making); the open without following a link where `Shim` appends to `marks-seen`; the open without following a link in `Crates::text`. All three lie behind `Crates::linked` and `Scratch::fresh` and count only in the window between check and use; no test without a race was found for them, and README and changelog say nothing about them. **Read and not run: two servers at the pending lock.** A server that finds `<number>.lock-pending` of another between its creation and its lock takes the lock, removes the file and the runs of that number (there are none yet, the lock is laid before the first run). The other server then fails in `reserved`, at `try_lock` or at `rename`, with an error of the system; `build` answers that request with 503 `compiler` and the sentence of `Crates::unlaid` ("the folder of this run in … cannot be written"), the folder is not entered in `claimed`, and the next request lays the lock anew. **Corrected on 2027-01-02, from a second reading, still not run:** the last half sentence is wrong for 0.1.49. The answer of that request is kept for the state of the inputs like every failed preparation (`Crates::current` returns `yard.built` while the mark is the same), so the 503 stays until `Cargo.toml`, `Cargo.lock` or a configuration file of cargo changes or the server starts again: a race of two servers that passes in a moment leaves a 503 that stays. The changelog of 0.1.49 says the same wrong half sentence under "Read and not run". The sentence was written from reading one function and accepted without a run. Open for 0.1.50, with the answer after a removed link below: a run at a hook between the creation and the lock, before and after the change, and a preparation refused for the state of the cache folder is no longer kept. **Named by the review as not checked, besides the rests below:** a link deeper than one level below the folder of the project or `shared`; `<mark>-<number>-<run>-paths` as a link of a living server (the mark cannot be foreseen; the same function as the plain name); `calls/<ended>.lock` as a link is answered with 200, nothing is written outside and the link stays, because it is opened without following. **Named rest, three points.** The window between the check and the use: a link laid after the check, while cargo runs, is not noticed; `a_link_laid_where_the_copies_belong_is_not_followed_when_the_runs_of_ended_servers_are_removed` lays its link in that window, and in this test the program afterwards writes its copy through the link. Folders that cargo makes deeper in the build folder are not checked. A link above `crates/<project>` stays allowed, because a cache reached through a link is an ordinary case. `cache prune` was read and not run for this: it follows no link. **Open for 0.1.50, seen with the commands of the README on `189364d7`:** after the link is removed the answer stays 503 until `Cargo.toml`, `Cargo.lock` or a configuration file of cargo changes or the server starts again (`research/2027-01-01-0.1.49/verification/after-removal.txt`); the message says "Remove it" and then when the dependencies are prepared again, and it does not say that the removal alone changes nothing. Either the next request after the removal prepares anew, or the message says in its first sentence what to do | coordinator, 2027-01-01, from the reading of the removal | `research/2027-01-01-0.1.49/c36/c38-mutations.txt` | the three points are a limit in the README. Open whether the window is to be closed by opening the folders once and working below the opened folder, as the interface does for the pages |
| C39 | Four tests were red in the whole `cargo test --locked` on a Mac on `d5902f5a` (macOS 27.3 on arm64, archive `01a2d445-c9be-7701-93bd-08424a023c87`), the first block there that ran without the list `RUSTERPRET_TEST_SKIP` of the earlier blocks; with the list the four ended at a guard or ran in part, so they were never seen. The four functions are the same text on `85eef5c1` (0.1.48), `cf71635a` and `d5902f5a`; whether they would have ended the same way on 0.1.48 without the list was not run. Three rest on an assumption of Linux in the test. `a_module_that_is_a_named_pipe_a_socket_or_a_device_is_refused_at_once` links `/dev/full`, which macOS does not have, so the module is a link to nothing and the compiler answers 500 with "couldn't find file", where the test expects 501: the refusal of a device as a module is not shown on macOS. `a_socket_in_the_place_of_a_file_cargo_reads_is_refused_and_the_server_keeps_answering` binds its socket through `/proc/self/fd/<number>/<name>` and asks only for the kind `platform-proc`, which was no longer switched off there; macOS has no `/proc`, and the bind failed with `PermissionDenied` before the request the test is about. `the_tests_that_write_a_path_outside_themselves_are_named_and_every_other_answer_is_read` runs every test of its list alone with `--exact`; `a_page_reads_nothing_outside_the_served_folder_while_the_interface_is_on` is ignored where the system is not Linux, so that call runs no test, ends with 0 and writes no proof. The fourth says nothing: `an_analysis_process_that_cannot_start_is_answered_without_the_sentence_about_the_limit` copies the program `RUSTERPRET_BINARY` names and removes the copy; on the Mac of the check that name is a starter that calls the built program with `exec`, so the program itself stayed and the answer was 200, not 503. With a plain `cargo test` the test copies and removes Rusterpret itself | the checking agent on a Mac, 2027-01-02, through the coordinator | the archive (SHA-256 `e341210606cc069f4ce84de6caa8c62fb5eeefe8ef92f1189de45381ddb43cb6`, not in the repository) | 0.1.50: a device macOS has (`/dev/zero` is a case already) or the guard `platform-linux` for the case of `/dev/full`; a socket bound without `/proc` or the guard; the proof of the list leaves out what the platform ignores, and says so; one run of the fourth test on a Mac without the starter; and which kinds of `RUSTERPRET_TEST_SKIP` the Mac of the check needs, held against what the README says was run there |

#### Gap in measurement

| # | What is open | From | Test | Proposal |
| --- | --- | --- | --- | --- |
| M1 | Since 0.1.27 the analysis processes of four clients on four pages hold 19 to 21 percent more memory than with 0.1.26: 57.8 and 60.3 MiB more in the two rounds of 100,000 preparations, and 87.3 and 37.4 MiB more in the two rounds of 55,000 of 2026-12-22. The fourth arena of glibc explains 20 to 24 MiB of it; with three arenas a process still holds 73 to 82 MiB where 0.1.26 held 54 to 71 MiB. The rest is not explained, and no version is planned for it | 0.1.27 and 0.1.28, "The price"; "Left open by 0.1.29"; `research/2026-12-22-0.1.30/` | `endurance` measures, it holds no bound | 0.1.x: name where the rest lies (the three arenas, by size class), or state the bound as the number of 0.1.x. Operators without the interface can set `MALLOC_ARENA_MAX=2`; behind the interface they cannot **Measured on 2026-12-27, the spread and its cause:** 36 runs with 0.1.42, 0.1.43 and 0.1.44. No difference between the versions; after 100,000 preparations the server and its four analysis processes hold 338 to 441 MiB, one analysis process up to 113.3 MiB. The steps are arenas of the allocator of glibc: with `MALLOC_ARENA_MAX=1` a process holds 37.5 MiB without a step. No upper limit was seen without it, and Rusterpret sets none (`BENCHMARKS.md`, 0.1.44; `research/2026-12-27-0.1.45/memory/`). Open, for 0.1.45: whether Rusterpret bounds the arenas of an analysis process itself, by a measurement of what it costs in time; and the same memory on macOS, which was not measured **Decided on 2026-12-30, for 0.1.47:** two arenas cost nothing in time (2026-12-29, `BENCHMARKS.md`, 0.1.46) and hold 243.2 and 247.9 MiB at most where no bound holds 431.6 and 469.2 MiB (four runs of 100,000 preparations with 0.1.46 as installed, `research/2026-12-30-0.1.47/arenas/memory/`). On Linux the server starts its analysis process with `MALLOC_ARENA_MAX=2` when the variable is not set for the server (`Glibc::bound`); a value of the operator wins, a page that asks for the number Rusterpret set gets 501 (the mark `RUSTERPRET_ARENAS`), and a value of the project under `[env]` is read as natively. Tests `the_analysis_process_runs_with_two_arenas_of_the_allocator_and_the_page_does_not_read_that`, `a_number_of_arenas_the_operator_sets_reaches_the_analysis_process_unchanged`, `a_number_of_arenas_the_project_sets_under_env_of_cargo_is_what_its_page_reads`; mutations in `research/2026-12-30-0.1.47/arenas/mutations.txt`, one of them left for a Mac. Open: the same memory on macOS |
| M2 | On the Ryzen 9 3950X with the governor `schedutil` the thread of an analysis sometimes stays on a core at 2.2 to 2.4 GHz instead of 4.3 GHz, about 4.5 ms longer for 190 lines; why the early answer of 0.1.27 makes that more frequent was not found | 0.1.27, "The price"; "Left open by 0.1.27"; `research/2026-12-21-0.1.27/early/notes.txt` | none | on purpose as a property of the machine, after one run with the governor `performance` that shows it is one; that run was not made **Proposed to the owner on 2026-12-26: knowingly open for 0.2.x; it stays in this list until he decides.** |
| M3 | The acceptance of 0.1.7 to 0.1.x is not complete: the speed of the same pages on a quiet Mac against the previous version is not measured as the series asks, and whether a check on the MacBook stands for the Mac Studio the series names is the owner's decision. What exists: the debugger's measurement in turn of 0.1.27 against 0.1.26 on the MacBook, with the scripts of that section, not with `measure.py`. `BENCHMARKS.md` has a section on a Mac for 0.1.7, 0.1.20, 0.1.21 and 0.1.27 only, the phases `endurance`, `pages`, `long` and `interface` never ran there, and macOS gives no anonymous memory | "State of the series"; "The second platform: the Mac"; `BENCHMARKS.md`, 0.1.7 and 0.1.27 | none | the owner: a quiet Mac and the decision about the Mac Studio; then one pass of `measure.py` of 0.1.29 against 0.1.28 there, before 0.2.0 **Proposed to the owner on 2026-12-26: knowingly open for 0.2.x; it stays in this list until he decides.** |
| M4 | The save of a small file took about 20 ms during the measurements of 0.1.13 and 0.1.16, where it takes 7 ms otherwise; the cause is a guess (the kernel holds a writer back) and the trial that would show it was not run | this section; `BENCHMARKS.md`, 0.1.13 and 0.1.16 | none | 0.1.x: the trial with `/proc/pressure/io`, or closed as a finding |
| M5 | Requests that only interpret differ between passes without a change of the interpreter: two builds of one source by 1 to 3 percent (0.1.1, 0.1.2, 0.1.6), and in the passes of 0.1.28 and 0.1.29 `fib(27)` by about 1 ms and the request stopped by the step limit by about 10 ms | this section; 0.1.29, "Measured" | none | 0.1.x: the planned trial of two builds of one source and of one build started several times; without it no difference below 3 percent can be claimed for the interpreter **Answered by M16 in 0.1.43 and 0.1.44:** one program started twice lay up to 1.4 percent apart and eleven builds of nearly one source 3.7 percent, and the procedure has a threshold of 4 percent. What is left is in the plan below: the request stopped by the step limit |
| M6 | Single requests that were seen and not explained: one of 315 ms and one of 34 ms in 1,800 (0.1.27), one save through the HTTP API of 1,044 ms (0.1.26), one first request of a fresh process of 964 to 1,034 ms in every run of every version, and three slow changes of `Cargo.toml` in a row that "belong to the machine" | `BENCHMARKS.md`, 0.1.26, 0.1.27 and 0.1.29 ("about one second, as in the versions before") | none | 0.1.x for the first request of a fresh process, which repeats; the others on purpose as not repeatable |
| M7 | Older observations nobody followed: the process start 0.46 ms higher in the benchmark of 0.1.6; an analysis process with two sizes in 0.1.1; the installed command 256 bytes larger than the build in the checkout (0.1.13); the analysis process 28 MB larger after the first 100 changes of a library (0.1.17); the spread of the analysis process with 24 pages between runs (0.1.27); and single pages that lay lower or higher than the version before in the passes of 0.1.13 to 0.1.22, each marked "not looked into" | this section; `BENCHMARKS.md` | none | on purpose: each is recorded, none repeated; they close with M5 or stay findings **Proposed to the owner on 2026-12-26: knowingly open for 0.2.x; it stays in this list until he decides.** |
| M8 | The measurement of the commit `058c277` of 0.1.18 ran only under the load of another agent and was not repeated on a quiet machine; its table is an observation | `BENCHMARKS.md`, 0.1.18 | none | on purpose: later passes measured the same code quietly as part of the whole **Proposed to the owner on 2026-12-26: knowingly open for 0.2.x; it stays in this list until he decides.** |
| M9 | The time from a save to the visible page in a browser has no measurement, and the parts of the first request after an edit of the 196-line program (the analysis of the compiler, the translation) were measured in a laboratory copy only (0.1.27, `phases/`), not acted on | "Speed targets"; this section | none | later: the series of the live display; the kept functions of a page are the next step for the speed after an edit **Proposed to the owner on 2026-12-26: knowingly open for 0.2.x; it stays in this list until he decides.** |
| M10 | Not measured at all: more than four clients, more than 24 pages, the cost of Clippy as a second run of the front end, and the cost of reading the prepared library once at a cold start | `BENCHMARKS.md`, 0.1.0; this section | none | on purpose until one of them is wanted **Proposed to the owner on 2026-12-26: knowingly open for 0.2.x; it stays in this list until he decides.** |
| M11 | The speed of the interpreter has no row in the series: `fib(27)` takes about 33 ms beside 0.6 ms natively on the Linux machine, and the commands that adapt to the program were looked at, not begun | this section; `BENCHMARKS.md` | none | later, by the speed targets: a profile first **Proposed to the owner on 2026-12-26: knowingly open for 0.2.x; it stays in this list until he decides.** |
| M12 | The price of overflow checks per instance is not measured: a project whose packages have other overflow checks than the page asks the compiler for the instances each crate exports (`--emit=mir=/dev/null`) in a build folder of its own, and its first start, its later starts and a change of `Cargo.toml` have no number; such a project was refused with 501 up to 0.1.37 | `BENCHMARKS.md`, 0.1.38 | the phase `instances` of `measure.py` | **closed in 0.1.39:** `examples/crates` with other overflow checks for its one dependency takes 244.17 to 245.90 ms for a later start and 243.12 to 244.29 ms for the request after a change of `Cargo.toml`, where the build of 0.1.38 took 129.74 to 131.28 ms and 130.24 to 131.21 ms: about 113 ms per preparation of the dependencies, the call that asks cargo for the identities of the crates. A project with more packages was not measured (`BENCHMARKS.md`, 0.1.39) |
| M13 | 0.1.39 against 0.1.38 as installed, same window, medians without overlap: the request after an edit of 196 lines about 1 percent higher (35.655 to 36.062 ms beside 35.289 to 35.610 ms), fib(27) about 0.7 percent higher (31.993 to 32.148 ms beside 31.762 to 31.955 ms); the cause is open | `BENCHMARKS.md`, 0.1.39; coordinator, 2026-12-25 | `the_release_build_is_one_unit_so_that_a_build_is_the_same_in_every_folder` | repeated on 2026-12-25 from 18:08 to 18:22: the edit of 196 lines overlaps (35.483 to 35.874 ms beside 35.446 to 35.643 ms), fib(27) overlaps by 0.05 ms (31.783 to 32.417 ms beside 31.140 to 31.830 ms), and two rows that overlapped before lie higher without overlap: the request stopped by the step limit (486.584 to 486.645 ms beside 472.075 to 484.745 ms) and the process start (7.282 to 7.464 ms beside 6.969 to 7.071 ms). The edit of 196 lines is gone; the requests that only interpret lean higher in both measurements, by 1 percent at most. Next version: narrowed down by the procedure for a loss of speed | **Closed in 0.1.40, the cause found:** no line of the interpreter differs between 0.1.38 and 0.1.39; the new code of the preparation moved how rustc cuts the one crate into its 16 units of a release build, and with it what the loop of the interpreter gets inlined. Both programs built the same way, 15 rounds in turn, median of the rounds: fib(27) 31.279 ms with 0.1.38 and 31.998 ms with 0.1.39, 2.3 percent more, the request ended by the step limit 475.868 and 482.641 ms; both built as one unit: 31.336 and 31.374 ms, 472.456 and 472.154 ms. The release build is one unit now (`[profile.release] codegen-units = 1`): the candidate takes 31.390 ms beside 31.352 ms of 0.1.38 in 15 more rounds. Its price: the build takes 23.5 s where it took 16.9 s, and the program has 2,705,688 bytes where it had 3,081,352. Which function moved was not looked for. The process start, which lay higher in one of three measurements, overlaps with both programs built the same way (`research/2026-12-25-0.1.40/interpreter-speed/`) **Corrected after the publication of 0.1.40:** the installed programs took 32.185 ms (0.1.38), 31.485 ms (0.1.39) and 31.758 ms (0.1.40) for fib(27) in 15 rounds in turn; the loss was one of the build of the checkout of 0.1.39, each build of 16 units lands somewhere within about 2.5 percent, and the installed 0.1.39 was not slower. One unit makes the build the same in every folder (`research/2026-12-25-0.1.40/publication/feature-2.txt`) |
| M14 | A fault of the tool: in the phases `interface` and `playground` `measure.py` counts 0.95 to 1.02 processors as used by other processes while the list of processes shows no other work, seen in the full measurement of 0.1.38 on 2026-12-25 and in its repetition; up to 0.1.37 the same phases counted 0.02 to 0.23. Presumably it counts its own servers since they start in a session of their own; that was not looked into. It can make the bound on foreign load worthless | `BENCHMARKS.md`, 0.1.38, "The full measurement"; `research/2026-12-24-0.1.38/measurement-full/repeated/`; coordinator, 2026-12-25 | `the_measurement_counts_the_processes_it_started_itself_as_its_own` | **closed in 0.1.40, the cause found:** `Others` left out the session of `measure.py` alone, and since 0.1.38 every server the measurement starts has a session of its own, so the server and its analysis processes were counted as others. The sessions of what the measurement started are now left out as well. The same three phases on the build of 0.1.39 afterwards: 0.03 to 0.13 processors in `interface` and `playground` and 0.02 to 0.05 in `crates`, where they counted 0.95 to 1.02 and 0.41 to 0.46 (`research/2026-12-25-0.1.40/measure-count/`). Without `/proc`, on macOS, the count goes by the group of a process, and an analysis process, which has a group of its own, is still counted as another: not corrected |
| M15 | The first start of the installed 0.1.40 in an empty home directory, after the one-line installer had installed Rust there, took 36.0 s once, where it took 14.9 s with 0.1.39 and takes 14.5 to 15.2 s elsewhere. Repeated once the same night: 18.0 s. Both are single runs right after 1.5 GB of a toolchain were written to a turning disk; not looked into | 0.1.40, "Publication"; coordinator, 2026-12-26; `research/2026-12-25-0.1.40/publication/bare.txt`, `bare-again.txt` | none | later: three starts in turn in a fresh home directory, with the pressure on the disk read beside them. With 0.1.41 it took 72.7 s once on a loaded disk, with 0.1.42 14.7 s once on a quiet one (`research/2026-12-26-0.1.42/publication/bare.txt`); still single runs. With 0.1.45 29.5 s once, right after the toolchain was written; repeated three times in turn with 0.1.44 in both home directories: 40.9, 14.9 and 14.3 s with 0.1.44 and 14.9, 14.7 and 14.7 s with 0.1.45, the slow one the first start in a home directory whose toolchain had not been read for a day. The long first start goes with the first reading of the toolchain from the disk, in either version (`research/2026-12-28-0.1.45/publication/bare.txt`, `bare-again.txt`) |
| M16 | The interpreter became slower with 0.1.41 and again with 0.1.42, though neither changed a line of it: fib(27) with the installed programs in turn, 15 rounds, twice, 31.563 and 31.451 ms with 0.1.40, 31.887 and 31.773 ms with 0.1.41, 32.679 and 32.122 ms with 0.1.42, 1 to 2.5 percent per version. The build is one unit and the same in every folder, so this is no matter of where it was built; code added elsewhere still moves the loop of the interpreter. 0.1.40 said that one unit ends that | `BENCHMARKS.md`, 0.1.42; `research/2026-12-26-0.1.42/measurement/` | `the_release_build_is_one_unit_so_that_a_build_is_the_same_in_every_folder` holds the profile, not the speed | 0.1.43, first of all (coordinator, 2026-12-26): how far the speed of one interpreter moves with other code beside it, by ten builds that each add one function without meaning outside the interpreter, on installed programs; if 2.5 percent is the nature of this build, the procedure gets a threshold from which a difference counts as a loss. Then one arm for each guess: the alignment of the loop and of functions by flags of the compiler, the order of the functions, and other levels of optimisation or LTO as a diagnosis alone **0.1.43, the first part:** eleven builds, one unchanged and ten with one function without meaning: the same program started twice lay up to 1.4 percent apart, a function in front of the interpreter made fib(27) about 2 percent faster in both runs, the whole spread was 3.7 percent (`research/2026-12-26-0.1.43/one-function/`). The procedure has a threshold of 4 percent and a fixed version to compare with, 0.1.40. Open: the arms, which property of the machine code moves the time **0.1.44:** on Linux x86_64 the cause is where the machine code of the loops comes to lie: with the loops aligned to 64 bytes the eleven sources lay 0.5 to 0.8 percent apart. On a Mac with Apple Silicon the same flag made the spread three times as wide and did not lower the time, and a manifest that carries it stops every project below a checkout (decision of 0.1.44). No build was changed. Open: a means in the source that holds on both systems; none is known |
| M17 | The threshold of 4 percent is shown for Linux on x86_64 alone. On a Mac with Apple Silicon five builds of nearly one source lay 5.5 and 6.4 percent apart without any flag (two runs, 15 rounds each, on a machine that was not quiet) | `BENCHMARKS.md`, 0.1.44; `research/2026-12-27-0.1.44/mac-39237d2e/` | none | until a trial on a quiet Mac gives its spread: no statement that compares the speed of the interpreter between two versions on macOS below that spread |
| M18 | Two rows of the measurement of 0.1.45 against 0.1.44 are not explained. The request after an edit of a small page lies 0.065 to 0.247 ms (1.1 to 4.0 percent) above 0.1.44 with the libraries dropped and 0.035 to 0.100 ms (0.6 to 1.4 percent) with them written; the search for the address of standard output left by W6 explains about 0.05 ms. `vorgaenge.rs` lies 2.7 to 6.0 percent above (0.335 to 0.340 ms beside 0.316 to 0.331 ms), where the same interpreter code lay below 0.1.44 in the measurement of `5fd440a0`; not decided | `BENCHMARKS.md`, 0.1.45; coordinator, 2026-12-29 | none | 0.1.46: take the rest of the edit apart, A/B of `e27d2df0` against `164c2e36` with `research/2026-12-28-0.1.45/edit/edits.py` and more rounds; a rest counts as a loss from 2 percent of the request after an edit of 7 or 59 lines in the median of the rounds; `vorgaenge.rs` in the rounds in turn of the installed programs, with the threshold of 4 percent of the interpreter **Run on 2026-12-29, the first part:** programs of `164c2e36` and `e27d2df0`, 20 rounds in turn of 100 edits and 20 more in reverse order: the request after an edit of 7 lines 0.056 and 0.074 ms higher with 0.1.45 (1.0 and 1.2 percent), of 59 lines 0.030 and 0.035 ms (0.4 and 0.5 percent), of 196 lines 0.101 and 0.135 ms lower. Below the threshold of 2 percent, and of the size the probe gave the search for the address, 0.05 ms; the first run was quiet, the second ended under a pressure of the disk of 25 percent (`research/2026-12-29-0.1.46/m18/`). The 4.0 percent of the full measurement were not seen again. Open: `vorgaenge.rs` |
| M19 | The request after an edit of a small page was two-peaked in the rounds of 2026-12-30 with the candidate of 0.1.47 under a steady foreign load of about 16 on 32 cores: in the three settings of `MALLOC_ARENA_MAX` the median of 15 rounds was 34.31 to 34.48 ms in one order and 30.73 to 31.16 ms in the reversed one, with the same span of about 30 to 35 ms in both; seen, not examined. In the rounds of the request after an edit on 2026-12-31 the level changed with the time for four programs at once (196 lines: 31.9 to 35.2 ms in the rounds 1 to 5, 28.7 to 29.1 ms in the rounds 6 to 23, 33.6 to 34.0 ms in three of the rounds 24 to 27). And two files with the same bytes lay 3 to 8 percent apart, round after round, while they ran from paths of different lengths with a folder of the page and a cache folder per arm in a fixed order; with paths of the same length, one folder of the page and a drawn order they lay less than 1 percent apart. **Varied one at a time on 2026-12-31** with the installed program of 0.1.47, five arms of the same bytes (a base, a twin with paths of the same length, and one arm each with 48 more characters in the path of the program, of the folder of the page and of the cache folder), 30 rounds in a drawn order, 100 requests after an edit per server with every single value kept, under a foreign load of 16 to 18 on 32 processors. What it showed: (1) for `abstractions.rs` no length of a path made a difference: in a run with newly made folders the four arms lay -0.47 to +0.24 percent from the base in the same round. (2) The two levels are there, about 29 to 31 ms and 34 to 36 ms; mostly all arms change together with the time, and 19 of the 428 servers of this page changed within their 100 requests. The place in the order made at most 0.8 percent. (3) In one run the base was 3.5 to 4.1 percent faster than all four others, the twin included, above it in 20 to 25 of the 22 to 27 rounds where both were on one level and also in the fastest request of each server; the same folders crossed 20 minutes later (program, folder of the page and cache folder of base and twin in all eight combinations, 16 rounds) lay within 1 percent, and a new run with new folders did not show it. So an arm can carry about 4 percent through a whole run that is neither its bytes nor its paths nor its folders nor its place. (4) For `doubled.rs`, one run: the longer folder of the page +5.76 and the longer cache folder +4.80 percent against the base, the twin +1.41; after (3) one run does not carry that. (5) In the rounds of the release of 0.1.48 the same arm lay low through two whole runs: 0.1.47 as installed lay 1.8 to 9.6 percent below its own copy for every page in the first run and 0.3 to 6.9 percent in the second, at a pressure of the disk of 4 to 10 percent over 300 s. With programs and folders crossed on the same evening (four programs on four seats, eight Latin squares, 32 rounds, seed 20270102) nothing of it appeared: the pairs of the same bytes lay at most 0.60 percent apart and the four seats at most 1.23 percent, at a pressure of the disk of at most 0.1 percent over 60 s. So neither a program nor a folder carried it in that run, and the pressure of the disk is the one condition that differed and was not varied. Not shown: what the levels are (the frequency of the core of the server at its end does not sort them, the core of the analysis process was not read), and what gave one arm its 4 percent; one guess that was not tried is where the memory of the files of an arm lies | `research/2026-12-30-0.1.47/measurement/arenas/` and `edits/`, `research/2026-12-30-0.1.48/m19/` and `measurement/`; coordinator, 2026-12-30 and 2026-12-31 | none | whether the 4 percent of an arm follow its files in the memory of the system (read the files of one arm anew between two runs), and the core and its frequency of the analysis process per request. Every comparison of the request after an edit keeps paths of the same length and a drawn order, and reads a difference only against a control that was made anew for that run |
| M20 | The first request of a fresh process took 2.1 to 2.6 percent longer with 0.1.48 than with 0.1.47 in the full measurement of 2026-12-31: 35.410 beside 34.675 ms and 35.177 beside 34.273 ms with the libraries dropped, 34.594 beside 33.708 ms with the libraries written in the second measurement, each a median of three runs of 20 starts, with a control of 0.8, 1.4 and 0.9 percent; in the fourth table 34.351 beside 34.279 ms, 0.2 percent, where the control did not hold. Below the threshold of 4 percent and inside what the place of the code moves with one source (1.1 to 6.1 percent on 2026-12-30), but three times in the same direction. No cause was looked for. **In the measurement of 0.1.49 against 0.1.48 (2027-01-02, after a start of the machine with the kernel 7.0.0-56-generic, nearly without foreign load) the row shows no direction and has two levels:** with the libraries dropped a run of 20 starts lies at about 35 ms (34.6 to 36.2) or at about 41 ms (40.3 to 42.0); the higher level fell to two of three runs of 0.1.48 in the first measurement (41.294 beside 34.913 ms, -15.5 percent) and to two of three runs of 0.1.49 in the second (40.324 beside 35.223 ms, +14.5 percent). With the libraries written the rows read +1.0 percent (33.099 beside 32.770 ms, ranges apart, control 1.8 percent) and +0.6 percent (control not held). So the 2.1 to 2.6 percent of 0.1.48 are neither confirmed nor refuted, and the two levels are a new part of this point: their cause is not known | `research/2026-12-30-0.1.48/measurement/`; development thread and coordinator, 2026-12-31 | none | after 0.1.48, the cheap attempt first: three neutral builds of each version in rounds in turn for this one measurement. If the ranges lie in each other it is the place of the code; if not, an A/B with programs built alike. For the two levels, 0.1.50: many single starts of one program with the libraries dropped, with the time of each start and what the system had in its page cache, to see what a start on the higher level does differently |
| M21 | The anonymous memory of the server and its four analysis processes in the long run (four clients on four pages) was higher with 0.1.49 than with 0.1.48 after 20,000 preparations in both measurements of 2027-01-02: 227.5 and 238.0 MiB beside 222.9 and 220.2 MiB, 2 and 8 percent more. The two values of 0.1.49 lie 10.5 MiB apart and those of 0.1.48 2.7 MiB, and 0.1.48 had 239.1 MiB at 12,000 preparations in the first measurement. Two runs of each version neither show a difference nor rule one out. After 100,000 preparations 0.1.49 held 246.2 and 252.3 MiB; 0.1.48 was not run that far on that day, and its 235.0 and 248.8 MiB of 2026-12-31 were measured under another kernel and under a foreign load. No cause was looked for | `research/2027-01-01-0.1.49/measurement/`; development thread and coordinator, 2027-01-02 | none | 0.1.50: the long run with both programs to 100,000 preparations, more than two runs of each, and the memory read at 20,000, 50,000 and 100,000, to see a growth per preparation if there is one |
| M22 | Three sentences of the changelog of 0.1.49 that translators named as unclear, none of them wrong, left as they are in the release. Under "Verification": "a second request after 50.4 ms" does not say that the answer came after 50.4 ms (the output says `second request: 0.050444 s`); "the last sentence of the message" points to a sentence that the quotation of the message further up in the section does not hold. Under "Mistakes": "the message was written right after that" refers to 05:39:42 and reads oddly beside the 05:47 the message named | translators of round 7, 2027-01-02 | none | the first round of documents of 0.1.50 rewrites the three sentences in six languages |

#### Counts, and what is not in the tables

The tables held 82 items on 2026-12-22: 10 wrong results, 6 leaks behind the interface, 6 hangs, 27
missing proofs, 22 items of convenience and 11 gaps in measurement. L7 was added the same day, a
leak the inventory had not listed. Several rows join what the sources
list as separate points of one subject.

An independent check of 2026-12-22 read the rows P9 to P25, C1 to C21 and M1 to M11 against
their sources and against `tests/acceptance.rs`, by reading alone. It added W9, W10, P26, P27 and
C22, moved the folder named `<toolchain>` from P14 to W9, because a quoted line that differs is a
wrong result, and corrected P11, P15, P17, C5, C8, C10 to C14, C16, C18, C20, C21, M1, M6 and M10.
Two rows hold what may turn out to be of another kind once it is run: P9 (a leak, if time tells a
guess) and P15 (a hang, if no limit ends `cargo config get`).

Closed by a later version and therefore not listed: 32 points of this section and of the
changelogs. Among them the crate the real compiler compiled behind the interface, the text of a
run that confirmed a guess, the crate compiled again for `HOME`, and the module by an absolute
path that told whether a file exists (all 0.1.26); the named pipe that stopped the preparation,
the crate compiled again that was not the crate the page answered with, the message about
`#![feature]` and the warnings printed twice (0.1.28); the path of the toolchain in the prepared
library and the list of tests kept by hand on the Mac (0.1.29); the global allocator of a
dependency, the folder beside `mod.rs` and the memory over 1,000 changes of a library (0.1.17);
the large watched file and the pipe as a manifest of a directory source (0.1.19); what cargo
gives a package (0.1.20); the two tests that waited for the wrong thing (0.1.21); and `Orphan`
on a Mac (0.1.23).

Two items below still stand as written and are overtaken by the seed the server keeps once per
analysis process since 0.1.27; no sentence of a changelog closes them, the measurement does
(`BENCHMARKS.md`, "Memory with many pages in 0.1.27" and "Endurance, many pages and the long
run in 0.1.27"):

- **"Every page gets its own copy of the kept library functions"** is closed and counts among
  the 32. Until 0.1.26 the server held the seed copied for every page, about 2.2 MiB per page:
  4.4 MiB of anonymous memory before the first page and 57.2 MiB after 24 pages asked once. With
  the seed held once per analysis process a page sends only what goes beyond the seed.
- **"The server grows with the number of pages"** under "Left open by 0.1.27" is answered in
  its two questions and smaller, not gone. What the server kept per page was the seed, and the
  spread between the runs went with it: with 24 pages saved 1,000 times, 60.4 to 110.0 MiB
  anonymous in six runs (86 to 136 MiB resident) before and 9.8 to 13.0 MiB (35 to 39 MiB
  resident) with the change. On the Mac the resident memory after 1,000 changes of 24 pages
  fell from 86.0 to 87.2 MiB to 34.8 to 34.9 MiB. In the phase `pages`, with the interface,
  the server still grows by 1.3 MiB per page where 0.1.26 grew by 3.0 MiB, and holds 43.4 MiB
  at the end beside 82.7 MiB; 0.1.28 and 0.1.29 hold the same 43.4 MiB. That rest is a known
  price and stands in C20. The first draft of this inventory counted the item as closed.

Overtaken and neither closed nor listed: the checks of the published 0.1.13 to 0.1.16 on a Mac
the way a user installs them. They never ran; later published versions were checked there
(0.1.26, 0.1.29).

Not listed, because they are the design of a development server and the README says so: two
entry points per page, a `static` that starts anew in every request, no background watcher, one
thread per connection without keep-alive, only the newest content of a page kept, and undefined
behaviour in `unsafe` code that is not detected.

Sentences of the README that a later version overtook, found while reading: "The environment,
threads, other crates and foreign functions are not supported yet" (crates run since 0.1.15);
"None of this has run on a Mac" about a project with a crate (it ran there on 2026-12-15 and
since); "It was checked … with no assistant" about MCP (0.1.14); and "The server keeps about 3
MiB of memory for every prepared page" (0.1.27). They belong to the next change of the documents
in six languages.

- **The versions 0.1.18 to 0.1.28** follow the
  [plan of 2026-12-15](#plan-of-2026-12-15-compatibility-with-the-rust-ecosystem-0117-to-0125),
  one after the other.
- **The order of 2026-12-05 is done.** The local library is in 0.1.17. The first external crate
  passed on a Mac on 2026-12-15, as the debugger reports it: the published 0.1.15 from crates.io
  on an Apple M5 Max with macOS 27.0.1 (`aarch64-apple-darwin`, `nightly-2026-11-14`) answers `1`
  and after the edit of the page `3` for the project with `strsim` 0.11.1, in the same server
  process, as `cargo run` does, and `cargo test --locked` in a checkout of `v0.1.15` passes with
  151 tests, none failed and 4 ignored (two for Linux, the benchmark and the endurance
  measurement). Seven failures of a first run came from `..` in the target path of the setup of
  the check and went with it. The raw output is with the debugger on the Mac and not in the
  repository.
- **Left open by 0.1.18, local crates:** a library reached through a link inside the served
  folder and a library named by an absolute path while the interface is on answer 501; a
  `Cargo.toml` in a folder above the served one is read by cargo's search for a workspace; and
  nothing of 0.1.18 has run on a Mac, where `pthread` and `dl` are now taken and the native side
  of two tests was written from the debugger's report.
- **Left open by 0.1.19:**
  - `include` in a configuration of cargo is refused with 501, though cargo takes it natively.
    To take it: resolve the files it names, look at each as at the fixed names, watch them, and
    then allow it.
  - A directory source is looked at for the manifest and the list of checksums of each package.
    Other sources a configuration leads cargo to (a local registry, a registry of another
    address) are not looked at; `--cargo-limit` and the guard end a cargo that hangs there.
  - A linker in a table `target.'cfg(..)'` above the cache refuses the preparation of the
    standard library, because its rank against the table of the host was not shown.
  - A socket in the place of a file of cargo was not run: the path of the test folder was too
    long to bind one.
  - The protection against a lockfile cargo leaves as it is has no test (see the decisions).
  - On a Mac only the cases of the debugger ran, by hand; the tests of 0.1.19 ran on Linux.
  - One protection of 0.1.19 has no test that turns red without it: that a lockfile which cannot
    be read is not taken for a missing one (the check of the rights catches the same case).
  - Only read by the independent review, not run: a lockfile of another owner, and the two
    moments between a check and the call of cargo that follows it (the plan of the standard
    library and its build, the look at a lockfile and its writing).
  - While the preparation of the standard library fails at `--cargo-limit`, every request tries
    it again and waits up to that limit, one after the other. It should wait `--analysis-limit`
    at most while the preparation goes on in the background, as for the dependencies of a project.
    Only something that hangs in Rusterpret's own preparation leads there.
- **Left open by 0.1.20:**
  - A flag for the compiler outside the ten, `profile.rustflags`, and every flag in the environment
    of the server while the interface is on are refused. To take one more: a test beside `cargo run`
    for the page, a local library and a crate, from every source.
  - The wrapper costs 7 to 8 ms at every call of the compiler that cargo makes, because Rusterpret
    loads the library of the compiler before `main` (an empty program linked against it takes 7.3 ms
    beside 0.7 ms; `rustc -vV` directly 9.3 ms, through the wrapper 16.3 ms). Since cargo keeps what
    the compiler told it again, one preparation makes few such calls, and the project of the first
    crate starts in 115 to 118 ms beside 310 to 315 ms with 0.1.19. Open for a later version, with
    the aim to measure what is left: a small program of its own without the library of the compiler,
    a second binary of the same package, that checks the settings and passes the call on. A second
    binary needs a second source file, which the rule of one file `src/main.rs` does not allow as it
    stands; the owner is asked before it is built. The cargo that prepares the standard library
    still gets both wrappers emptied, so it runs without that cache; whether the cache may be
    switched on there was not looked at.
  - A question with `env!` or `option_env!` for the path of the libraries (`LD_LIBRARY_PATH`, on
    macOS `DYLD_FALLBACK_LIBRARY_PATH`) or for `CARGO_MAKEFLAGS` answers 501 also without the
    interface, where `cargo run` gives a value. The reason of the refusal: the native value names
    cargo's folder of the real project, and Rusterpret prepares in its copy; a 200 with another path
    would be a wrong value without a word (coordinator, 2026-12-17, after the run on a Mac).
  - While the interface is on, a page or a library gets no variable of the environment of the
    server, where `cargo run` in that environment gives the value: `HOME`, any name the operator
    sets, and `CARGO_FEATURE_*`, `CARGO_CFG_*`, `CARGO_BIN_*` and `CARGO_TARGET_DIR` when the server
    has them. The difference stays, because an answer that depended on the environment of the server
    would tell a program which names are set there.
  - Tests that read the log of the server right after an answer could read it before the thread of
    the test that keeps the log had the last lines; one failed by this once
    (`research/2026-12-17-0.1.20/log-read-before-it-arrived.txt`). Closed on 2026-12-17, for 0.1.21:
    `Live::told` waits until the log holds the line of every answer the test has read. With
    `RUSTERPRET_TEST_LATE_LOG=<milliseconds>` the reading thread of the test is slowed down; with
    5 ms the old form failed in three of three runs of the suite and the new one passed three of
    three (`research/2026-12-17-0.1.21/log-readers.txt`). Left: a request a test sends over a socket
    of its own, and lines the server writes without a request.
  - `a_newer_state_of_the_project_ends_the_cargo_of_the_older_one` failed once in `quick` while
    another agent built on the machine
    (`research/2026-12-17-0.1.20/newer-state-under-foreign-load.txt`). Closed on 2026-12-17, for
    0.1.21: the test took a short call of cargo for the one that waits and counted a second time
    between two calls. It waits now for the `cargo check` that hangs, by its process, and holds
    that the one of the older state is gone. Under 400 busy loops the old test failed 5 of 10 times
    beside the new one, which failed 0 of 10 times; two wrong servers turn the new test red
    (`research/2026-12-17-0.1.21/newer-state-window.txt`). Left: the 5 s that
    `a_cargo_that_hangs_ends_at_its_own_limit_and_the_next_request_prepares_again` gives cargo to be
    gone after its limit were not forced.
  - `--cfg` with a name the standard library reads was not looked at: natively it acts only with a
    standard library built for it.
  - The tests of the wrapper run on Linux. On a Mac the run on `66ee3a1`, before the wrapper was
    joined, passed 227 of 259 tests without `RUSTERPRET_TARGET`, with 4 ignored and 28 left out by
    the checking agent (`research/2026-12-17-0.1.20/mac-66ee3a1/exclusions.tsv`). None of the 28 is
    left out for a property of macOS or of Linux: 15 need a named pipe or a redirected source of
    cargo, one routes a build script, 8 swap a folder or a link while a call runs, and 4 are inputs
    that try to get round the border of the served folder; the rules of that agent's machine do not
    allow them. So no test got a condition for the platform, and a developer on a Mac can run all of
    them.
  - The published 0.1.20 on the same Mac, without a target named: 231 passed, none failed, 3
    ignored and 36 left out (`research/2026-12-17-0.1.20/mac-0.1.20/`). The eight more than the 28
    above, none for a property of macOS either: three name another target for the native side
    (`flags_for_the_compiler_in_a_configuration_…` and `…_in_the_environment_…` with
    `wasm32-unknown-unknown`, `the_arguments_of_a_local_library_are_those_cargo_check_gives_the_same_unit`
    with `--target`), their cases for the host ran apart; two end or hold a process on purpose
    (`analysis_process_killed_while_idle_is_replaced`,
    `analysis_that_never_ends_is_stopped_at_the_limit`); `server_ends_when_its_starter_is_gone`
    takes the starter away; `a_lockfile_that_needs_the_network_stays_as_it_is_and_the_answer_says_why`
    lays a named pipe and a redirected source; and
    `cold_start_with_the_cache_below_the_served_folder_runs_no_program_of_a_configuration_a_page_left_there`
    routes the run of cargo through a configuration, which is why 3 and not 4 count as ignored.
    The test of the empty environment behind the interface, new after the run on `a379021`,
    passed there.
- **Left open by 0.1.21:**
  - A local library named by an absolute path in one manifest and by a relative path in another
    answers 501 where `cargo run` runs. To lift it: one place for the package in the copy, by
    rewriting the path in the copied manifest, with a test beside `cargo run`.
  - A project with a local library for another target pays one call of cargo more at every
    preparation, because its lockfile names a local package the plan does not hold. To avoid it,
    the lockfile would have to be compared with what the manifests of the local packages name,
    which `Crates::traced` has read already.
  - `links`, a foreign target for the native side and more than one change at the same moment
    were not in the matrix. The tests of the matrix have not run on a Mac.
  - A local library with a `[workspace]` table of its own that names members
    (`members = ["../c"]`) answers 500 with the message of cargo, where `cargo run` runs; the
    same for a library that is built, and not new in 0.1.21 (found by the independent review).
  - A deliberate difference: a `Cargo.lock` that is a hard link to a file outside the served
    folder is replaced by a new file when it has to change, and the file outside stays as it was;
    `cargo run` writes through the link. A lockfile of version 1 was not checked.
  - Four mutations of the review that no test turns red
    (`research/2026-12-17-0.1.21-review/mutations-32dc70b.txt`): R2, `Crates::spare` looks a local
    package up by its name only; the code compares name and version, and the case of a second
    version of a local package answers and ends as `cargo run` either way, because cargo refuses
    that lockfile with `--locked` by itself. R3, the words of a failure when cargo wrote a
    lockfile before it failed. R5, the manifest of a library that is not built read without
    `Files::bound`; `Crates::traced` has read it bound before, so this is a second wall that
    counts only when the file is swapped between the two readings. R6, a failure of cargo that
    leaves the lockfile as it was reported as a lockfile that fits; no case was found in which
    cargo fails there after `cargo metadata --frozen` succeeded.
  - **Tests that hold nothing on a Mac** (found by the checking agent on 2026-12-17, read against
    `c7183b3`). `Orphan` finds the processes a server leaves through `/proc`; on a Mac it found
    none, and the process part of three tests passed without holding anything
    (`a_cargo_that_hangs_ends_at_its_own_limit_and_the_next_request_prepares_again`,
    `a_configuration_of_cargo_that_takes_in_a_pipe_is_refused_before_cargo_reads_it_and_a_file_is_taken`,
    `a_directory_source_with_what_is_no_file_is_refused_before_cargo_reads_it`). Since 0.1.21
    `Orphan::left` fails with the reason where `/proc` cannot be read, and these three run their
    process part on Linux only and print `process part not run on this platform` elsewhere; the
    test of the size of a file of cargo prints the same for its memory part. The rule: a test
    that checks nothing on a platform never passes there without a word. Left: a way for macOS
    through `ps`, which counts only after it ran on a Mac; the cases of the file system, to be
    tied to a capability that is shown, as `Swap::bound` does, and not to Linux as a whole; and
    the two cases with `wasm32-unknown-unknown` of the tests of the flags, which expect that
    `cargo run` fails for that target: that holds here, where the target is not installed, and
    was not shown with it installed. `Bench::anonymous` reads `/proc` as well and gives nothing
    on a Mac; it is a measurement and no check.
  - On the Mac of the checking agent the state `0b3970f` ran with 50 of its 312 tests left out
    (`research/2026-12-17-0.1.21/mac-0b3970f/exclusions.tsv`), where the published 0.1.20 had 36:
    19 came and 5 went. Those that came, by the reasons the agent gives: five route the run of the
    compiler or of cargo on purpose (a wrapper of rustc, a workspace wrapper, a codegen backend,
    flags of the environment, a source of git by an escaped key); nine try the border of the
    served folder or of a session (a path dependency, a target or a library outside, a link out,
    a hard link, a message of cargo that quotes a file outside, a page of another visitor); two
    swap the manifest while cargo waits; and three join an ordinary comparison with such a case,
    among them the test of the checks of a library that is not built. None is left out for a
    property of macOS. To go through them, case by case, is work of 0.1.22: a test that mixes an
    ordinary comparison with a case the machine of the check does not allow keeps the ordinary
    part from running there.
- **Left open by 0.1.22:**
  - The served folder is a member of a workspace above it: the everyday form of an application of
    several packages of one's own, and 501. To lift it, Rusterpret would have to read the manifest
    of the workspace above, with its profiles, `[workspace.dependencies]`, lints and `[patch]`, read
    and write the lockfile there, watch those files, and reach the members beside the served folder,
    all of which lies outside the folder it was given. That is a decision about what a served folder
    is, and needs the owner or the coordinator. The matrix holds the case (39) and a test holds that
    nothing is written.
  - A workspace without a package at its root (no page), `default-members` that leave the page out
    or name more than it (to lift the second: ask cargo without `-p` and treat default members as
    members the page uses), a pattern with `**`, a pattern over more than 256 folders, a part of a
    pattern with more than 16 `*`, a member named by an absolute path, a name in `members` in
    another case than the folder's on a file system that folds the case, and a manifest of a local
    library over 16 MiB.
  - On a file system that takes the two Unicode forms of a letter for one name (APFS), a name in
    `members` or in `path` whose form differs from the one the folder was made with is refused
    with 501, where cargo takes it (the checking agent, 2026-12-19: all eight combinations of
    direction, member or path dependency, and interface). To lift it: compare under normalisation,
    which needs tables this program does not have, or take the same inode with a name that differs
    only so for the same folder, and check that the copy for cargo still fits then.
  - While the interface is on, a pattern for members whose part begins with `*`, `?` or a set that
    holds the dot is refused, so `crates/*` runs only without the interface. To lift it, names
    that start with a dot would have to be hidden from cargo for good, by running every call of
    cargo in the copy only.
  - The check of a folder with a dot before a pattern lists it (`Graph::matched`) is shown by no
    test of its own: without it the member below is refused by the next check, and only the listing
    of the folder differs. The limit of 4096 entries and the limit of 256 folders are each held by
    one case.
  - Every request of a workspace reads the manifest of every member and the names in the folders
    of its patterns: 5.02 ms for an unchanged request with 205 members beside 0.72 ms with five
    (`BENCHMARKS.md`, 0.1.22). To pay it only when something changed without trusting the time of
    a file, the server would have to be told of changes by the system (inotify, FSEvents) and read
    again only then, with the reading at every request as the way back when no such message can be
    had.
  - The calls of the compiler per member were checked through the answers (a profile for one member,
    lints for another, flags and `[env]` for all), not by reading the record of the calls in a test.
- **Left open by 0.1.24:**
  - **Closed in 0.1.26. Before everything else, and 0.1.26 for itself** (it was set for 0.1.25,
    which became the parser of the compiler, see the decisions)**: a crate is compiled by the
    real compiler,
    which reads any file** (independent review of `50f6ad9`, coordinator, 2026-12-20; so since 0.1.15).
    `Shim::run` becomes the compiler for a unit that is no member (`exec`), with the rights of
    the user. Behind the interface a crate of the source includes `/proc/self/cmdline`,
    `/proc/<server>/environ`, a file of the cargo home by `..`, and the page returns it. It needs
    a crate in the source that someone wrote for it. The way to close it: the wrapper is
    Rusterpret and holds the compiler, so behind the interface it compiles the crate in its own
    process, as a local library is compiled, with a loader that reaches the folder of that crate,
    the sources of the toolchain and the metadata of its dependencies. Decided for it
    (coordinator, 2026-12-20): the wrapper starts its own program again with the emptied
    environment and calls the compiler there with cargo's arguments and a loader bound to the
    folder of the crate and the sources of the toolchain, without links that lead out and without
    `/proc`; without the interface the real compiler stays. Before any code, an inventory of every
    file the compiler reads beside the loader (`@file`, options of `-C` and `-Z` with a path,
    `--remap-path-prefix`, `-L` and `--extern`, `--out-dir`, `-C incremental`, `--emit` with a
    path, a target as JSON, the `RUSTC_…` variables, `include!` in a macro of a dependency)
    against `Setting::standing`. The four cases of the reviewer (the command line, the environment
    of the server, `credentials.toml`, `/etc/hostname`) become tests: behind the interface the
    crate does not compile and no byte of them is in an answer. A crate of a directory source
    that includes with `..` in good faith stops compiling there, loudly and documented. Measured
    with a project that uses `strsim` before and after; without the interface no byte differs;
    and the Mac.
  - **First: behind the interface a guessed path can be confirmed** (developer and coordinator,
    2026-12-20). The loader lets the compiler read the folders of the crates cargo shipped and
    the sources of the standard library, also by their real absolute path, because the compiler
    itself asks so for the standard library when a diagnostic quotes it. A page that names such a
    path in `include_str!`, `include!` or `#[path]` compiles when the path is right and not when
    it is wrong, so a program can try parts of a path, such as the name of a user. It was so
    before 0.1.24. To close it, the loader would have to tell the compiler's own reads from those
    the page asks for; both come through `read_file`. A state "the emitter runs" through
    `Notary`, `Snapshot`, `Frontend` and `Crafter` would do it, with the placeholders, also
    `<toolchain>`, as the only names from the page. It would turn round a test that holds since
    0.1.18 (`a_local_library_that_includes_a_file_of_a_source_no_longer_in_the_plan_…`: a local
    library includes a file of a crate by its absolute path and answers as `cargo run`) and three
    that take a module by `#[path]` from the toolchain or from a crate, and the compiler also
    loads sources of the standard library during the analysis, for suggestions, which would then
    miss them.
  - **Closed in 0.1.26 for the text of a run, open for the text of a diagnostic (see "Left open
    by 0.1.26"). The replacement confirms a guess, second for 0.1.26** (independent review, coordinator,
    2026-12-20). A page prints `P[<guess>/]` or uses `compile_error!("GUESS[<guess>/]")`; the
    right cargo home, toolchain or cache folder comes back as its placeholder, a wrong guess as
    written, many in one request. In `printed`, the log and the data of a diagnostic since
    0.1.23, in the text of a diagnostic since 0.1.24. Decided: once a crate is compiled inside
    Rusterpret, no source gives a program a real path, so text the program writes is no longer
    replaced behind the interface; only what Rusterpret and the compiler write themselves is. A
    test then holds that a right and a wrong guess give the same bytes. To look at with it: the
    text of a panic nobody caught names the number of the process (`thread 'main' (…)`), as
    natively, which gives a crate the way to `/proc/<server>/environ`; whether a fixed number
    stands there behind the interface is to be decided then.
  - **The path of the served folder is known to a program behind the interface**
    (`CARGO_MANIFEST_DIR` of the page and of a local library, `current_dir`, `canonicalize`,
    `path::absolute`, and messages about the project). Decided not to close in 0.1.24 and said
    in the README. To close it, the folder would need a root of its own inside the machine, a
    name that stands for it in every call of the system and at compile time.
  - Closed in 0.1.26. A crate that asks `option_env!` for a variable cargo itself has (`HOME`, `PATH`, `TMPDIR`,
    `CARGO_HOME`) is compiled again at every preparation behind the interface, and with it every
    crate that depends on it (the independent review: 200 ms instead of 140 ms with tiny crates,
    three of three; set for 0.1.26, with a test that an unchanged crate is not compiled again):
    dep-info notes
    "not set", and cargo, which has the variable, takes the crate for stale. With three small
    crates a preparation takes 139 to 150 ms either way (`research/2026-12-20-0.1.24/recompiled.txt`);
    a large crate costs its check each time. To lift it, the wrapper would have to take the
    lines of the variables it removed out of dep-info, which means waiting for the compiler
    instead of becoming it.
  - Not checked by anyone: a toolchain or a cargo home inside the served folder, paths that are
    not UTF-8, `rusterpret mcp` over standard input and the playground with a crate, crates from
    git, and time as a way to tell a right guess from a wrong one. The layout of the registry of
    crates.io in the cargo home was run once by hand (`research/2026-12-20-0.1.24/registry.txt`)
    and has no test.
  - Three mutations stayed green, each for a reason (`research/2026-12-20-0.1.24/mutations.txt`):
    the placeholder `<outside>` for an absolute file the analysis does not know, which nothing
    reaches while B renames the crates; the order of the placeholders, which matters only when
    the toolchain or the cargo home lies inside the served folder, which was not tried; and the
    wrapper leaving a member alone, which changes nothing, because a member is compiled from an
    empty file in that call.
  - The resolution of a placeholder by the loader works where the compiler hands the path on
    unchanged, in a file in the folder the page lies in. In a file below it, `<outside>` is the
    name of a folder there.
  - Nothing of 0.1.24 was measured on a Mac. The candidate ran there once before the publication
    (changelog, "Verification of 0.1.24"); eight of the ten new tests of the places were left out
    by the rules of the machine of the check, because their pages read a place on purpose.
- **Left open by 0.1.37:**
  - **A list that a configuration of cargo and the environment of the server both set** is
    answered with 501 (a convenience): cargo joins the two, the snapshot would take the place of
    the files and outrank the environment. To lift it, the joining is rebuilt for each such key and
    shown beside `cargo run`; `rustflags` and `rustdocflags` under `build`, `target` and `host` are
    the lists cargo reads so, and the rule holds for every key `config get` shows as a list.
  - **A configuration of cargo above the cache folder that is not above the project** is answered
    with 501: every call of cargo after `config get` runs below the cache folder, where cargo
    would take that file for the project.
  - **The configuration of the cargo home is read alive** by every call of cargo, beside the
    snapshot; it is the operator's, and no program behind the interface reaches it.
  - **A value of the configuration of cargo with a line break** is answered with 501: the snapshot
    is written from the lines of `config get --show-origin`, where such a value cannot be told
    apart. 0.1.36 answered as `cargo run` (review of 0.1.37).
  - **The overflow checks per instance** are the first item of 0.1.38; until then a package with
    other `overflow-checks` than the page is answered with 501 (coordinator, 2026-12-24).
  - **The gaps of the measurement M1, M4, M5 and M6** move to 0.1.39.
  - **An error of cargo about a value of the configuration quotes that value,** as it did with the
    files; a secret that is itself the wrong value would be in `message-of-cargo.txt`.
- **0.1.37, what was decided on the way:**
  - **The snapshot is what is checked.** `Crates::frozen` writes it from `cargo config get
    --show-origin` (`Frozen::of`), and `Crates::cargo` runs every call but that one in
    `calls/<run>/apart` with `--config calls/<run>/snapshot.toml` before the overrides of 0.1.36, so
    `cargo config get --format json`, whose answer the rules read, reads the snapshot already. A
    line `Frozen::of` cannot read is a finding with the line, never a line left out.
  - **A relative value is resolved by the folder above the folder of its file,** also for the
    cargo home, where that is the folder above the cargo home; the first probe took the cargo home
    and differed from cargo.
  - **The page keeps `PWD` of the project.** The shell that starts cargo sets `PWD` to the folder
    it runs in, since the snapshot `calls/<run>/apart`; the record of the calls of the compiler
    (`Shim::record`) took that as a variable cargo gives the page, so a page read a path of the
    cache and every preparation asked for a new analysis process (`Workers::take` compares the
    variables). `Crates::cargo` hands the project folder as `RUSTERPRET_CALLS_STOOD`, and the
    record writes it in the place of `PWD`. Found by the measurement of 2026-12-24 (170 ms beside
    120 ms after a change of `Cargo.toml`), traced with `strace` to the one variable that differed
    between two starts of the analysis process.
  - **A hook of the tests for the first step** (`RUSTERPRET_GATE_SNAPSHOT`, a second unit graph with
    the snapshot, compared) existed for one day and was removed with the second step.
  - **The window is shown with a named pipe:** `[env] LD_PRELOAD = <pipe>` written while cargo
    waits; the test tries to open the pipe for writing without waiting, which succeeds only while a
    process has it open for reading (`a_variable_written_under_env_while_cargo_waits_reaches_no_process_cargo_starts`).
- **Left open by 0.1.36:**
  - **A variable under `[env]` written into a configuration between `config get` and the next
    call of cargo** reaches the processes cargo starts in that one run. A program behind the
    interface cannot write a configuration of cargo (`research/2026-12-23-api-writes/`), and one
    with a second name is refused behind it since 0.1.36. To close it, cargo must read no live
    configuration after the check: a snapshot of the checked table for every later call. First
    item of 0.1.37 (coordinator, 2026-12-23). **Closed in 0.1.37** by the snapshot.
    The plan the coordinator took on 2026-12-23: the calls after `config get` get a private, empty
    working folder below the cache, so cargo finds no configuration of the project, and one file
    `--config <snapshot>` made from `cargo config get --show-origin`, with every relative path made
    absolute by the file that defined it (`source.*.directory`, `local-registry`, `[env]` with
    `relative`, a `file:` index, `http.cainfo`, `build.dep-info-basedir`), each beside `cargo run`
    from the project, a folder above and the cargo home. The snapshot is written with mode 0600,
    removed after the run and named in no answer and no log. To show before the change: the unit
    graph and the metadata are the same alive and with the snapshot, and the matrix of 0.1.22 is
    byte for byte the same; a `rust-toolchain` above the cache has no effect; the environment of
    the server keeps its rank beside the snapshot. The configuration of the cargo home stays read
    alive, a named border. Behind the interface `include` inside the served folder returns then;
    an include of the cargo home into the served folder stays 501. **Done in 0.1.37** after the
    review of stages one and two (coordinator, 2026-12-24), under the three conditions of the
    reviewer: `Crates::unchecked` reads the origins of exactly the output that goes into the
    snapshot and refuses one Rusterpret did not check before or one in the served folder that has
    changed its form; `Crates::reached` refuses an included file outside the served folder from a
    configuration in it and one in it reached through a link or with a second name
    (`Crates::lone`); the included files are hashed with the watched ones. An include of the cargo
    home into the served folder is taken too, under the same form rule. The halt before `config
    get` for the test of the window is the hook `RUSTERPRET_GATE_SNAPSHOT`, one of `Gate::HOOKS`.
  - **The findings of the review (F12 to F15).** F12: `Frozen::of` takes the base of a relative
    value under `[env]` from the origin of its `value`, as `value.definition.root` in the pinned
    cargo. F13: `Crates::reserved` holds `calls/<pid>.lock` for the life of the server and removes
    the runs of a server whose lock is free, and the snapshot is removed after the last call of
    cargo. F14: `Site::logical` keeps the folder as the server was given it (its `PWD` when that
    names the same folder, then the path joined and made plain), and `Crates::cargo` hands it as
    `RUSTERPRET_CALLS_STOOD`. F15: `Shim::record` puts it in the place of `PWD` only when `PWD` is
    the folder the shell set for cargo. Second round of the review (T1 to T3, F16): a test for an
    included file that starts to include outside in the window (`Crates::unchecked` is the only
    guard there), one for the runs of a living server, one at the hook `after-snapshot` (also
    behind `RUSTERPRET_GATE_SNAPSHOT`) for the removal of the snapshot; an included path is made
    plain as `paths::normalize_path` in the pinned cargo does (`Crates::reached`, `Crates::unchecked`);
    the lock of a server is opened with `O_NOFOLLOW | O_NONBLOCK` as `<pid>.lock-pending`, locked
    and then renamed, so a server that cleans never takes a lock that is not yet held. The test of the budget holds every profile; the mutation
    that applies the calm budget to every profile is equivalent, because the fixed budgets of
    `nightly` and `full` lie above the most of `quick`.
  - **The overflow checks per function:** a function of the standard library that takes the
    checks of the crate that calls it gets those of the page; a package with other checks is
    refused with 501 until the setting is taken per instance. Planned as the second item of
    0.1.37, moved to the first item of 0.1.38 (coordinator, 2026-12-24), with the native rule and
    the plan in `research/2026-12-24-overflow-per-instance/NOTES.md`. 0.1.37 shows that the 501
    covers every case it has to: in eight settings (opt-level 0 and 3, page and library on and off)
    each of 16 calls answers as `cargo run` where page and library agree and 501 where they differ,
    also where the page natively takes an instance of `Iterator::sum` the library made and wraps
    (`overflow_checks_that_differ_between_a_page_and_its_library_are_refused_where_each_instance_would_follow_its_own_crate`).
  - **`Cargo.toml`, `Cargo.lock` and `rust-toolchain(.toml)` stay writable behind the
    interface, on purpose:** writing them is what a program does with a project. What cargo
    reads of them goes through the copy in the cache, made before a later write could reach it,
    and the wrapper refuses every call that makes more than metadata; `rust-toolchain` has no
    effect, the toolchain is fixed when Rusterpret is built. Shown by the races of the helper
    with a crate with a build script (`research/2026-12-23-api-writes/`, `out/20-*`, `out/21-*`).
  - **`members = ["crates/*"]` behind the interface** stays 501 (C5): two calls of cargo still
    read the manifest of the served folder, where cargo's glob meets names with a dot, and a
    folder with a dot below `crates/` would make the lockfile differ from that of `cargo run`.
    The 501 has a way out (`crates/[a-z]*`, or the members one by one); moved to a later series
    (coordinator, 2026-12-23).
- **Left open by 0.1.35:**
  - **The full measurement of the release** did not run on the code of the tag, because the
    daily check of the system's files loaded the disk; it follows after the publication.
  - **`prune` on a file system without locks** keeps every folder, which was read and not run.
  - **A rename onto an empty folder** of the same hidden name replaces it; nothing is lost, and no
    test holds it.
  - **The line about other versions** is counted in the main thread before the first connection
    is taken; on a slow file system or with very many versions the first request waits for it.
- **Left open by 0.1.34:**
  - **A toolchain inside the served folder** was not tried with the interface (P7), and two rules of
    the remap of a session that match at once, a project's own `--remap-path-prefix` beyond its 501
    and crates shown as `<outside>` were not run by the review.
  - **Read, not run:** a `cargo config get` that hangs (P15), a file exchanged while the compiler
    runs, hard links in the folder of a crate and a toolchain behind a link on Linux (P8).
  - **Requests that only interpret move by a few percent between builds of the same code** (M5):
    `collections.rs` and `integers.rs` lay 2 to 3 percent higher in the measurement, and so did the
    code of 0.1.33 built under the number 0.1.34.
  - **On macOS** five of the ten new tests are left out by their kinds.
- **Left open by 0.1.33:**
  - **A page that is natively a module** keeps the name `rusterpret_source`, and so do files below
    `examples`, `tests` and `benches` that cargo finds by itself (W5).
  - **The first request of a start** of a page with a name of its own translates more functions
    of the library, 2 to 4 ms once; a seed for every name was not built.
- **Left open by 0.1.32:**
  - **A short `--cargo-limit` while another process prepares the standard library** gives 503
    until that process is done; the wait at the lock has no limit of its own.
  - **Behind the interface the short refusal of the standard library tells five reasons apart.**
- **Left open by 0.1.31:**
  - **The short refusal of the standard library behind the interface** still tells four reasons
    and 501 from 503 apart, on purpose.
  - **`about` in a session of the playground** (L5) stays with the border of the playground.
- **Left open by 0.1.30:**
  - **The inventory above** is what is open; 0.1.30 closed W1, W2 and P1 in it and gave H1 its
    test. The order that follows: 0.1.31 the guess of the cargo home and the cache folder (L1),
    0.1.32 the limits of the preparation of the library (H2, H3), then the name of the crate of a
    project page, then the proofs that are tests only.
  - **A page whose item in `.ctors` or `.dtors` does nothing under the linker of the toolchain**
    answered until 0.1.29 and gets 501 now. Rusterpret does not read which linker a project
    names; reading it would let the item run or not run as natively.
- **Left open by 0.1.29:**
  - **The analysis processes hold more memory than with 0.1.26, since 0.1.27** (coordinator,
    2026-12-21, as 0.1.30). Measured after the publication of 0.1.29
    (`research/2026-12-22-0.1.30/`, BENCHMARKS): the fourth arena of glibc comes from the thread
    of the pool of the last analysis, which still lives when the next analysis starts. An analysis
    process that waits for it takes no fourth arena, but still holds more than with 0.1.26 in its
    three arenas, and four clients on one page wait 0.4 ms more; not taken. The rest of the
    difference is open, and no version is planned for it.
  - **The folders of the prepared library of earlier versions stay in the cache folder**
    (coordinator, 2026-12-21). After an update from 0.1.27 to 0.1.28 two folders of about 101 MB
    each were there, and since 0.1.29 there can be two per version, one for each way. Rusterpret
    deletes none of them. Open is what it may delete by itself: a folder of another version can
    belong to a server of that version that still runs, or to another user of the same cache folder.
  - **A guessed path of the cargo home or of the cache folder** can still be confirmed behind the
    interface through the text of a diagnostic, which is replaced for those two; the toolchain no
    longer, since 0.1.29.
- **Left open by 0.1.28:**
  - **The analysis processes of four clients on four pages hold 19 to 21 percent more memory than
    with 0.1.26,** over 100,000 preparations each in turn, and the plateau is higher, not only
    reached earlier (`research/2026-12-21-0.1.28/long/hundred-thousand.txt`). In two or three of
    the four processes of 0.1.27 glibc keeps a fourth arena of threads; no process of 0.1.26 has
    one. A limit of two arenas for the analysis process removes the difference and was measured as
    an arm (`research/2026-12-21-0.1.28/arena/`): about 40 percent less memory than the candidate, and the request after a save 0.14 to 0.20 ms slower in median in every round, so it was not taken. Without the interface an operator can set `MALLOC_ARENA_MAX=2` for the server and the analysis process gets it; behind the interface it does not. The cause, two threads that allocate
    at the same time since the answer leaves before the teardown, is a reading, not a proof; it is
    the next point of the work on memory.
  - **Without the interface a crate that takes in a named pipe** waits in cargo until
    `--cargo-limit`, as natively, and is answered with 503. Behind the interface it gets 501.
  - **A link that leads nowhere** is answered behind the interface with the diagnostic of the
    compiler (500); no test asks for it, and the mutation that counts a link as a special file
    stays green (review of 0.1.28).
  - **On macOS not checked:** a module file that is a named pipe without the interface (F4 of the
    review) and the test of modules that are pipes, sockets or devices as a whole; the socket in the
    place of a module was checked there by hand, 501 in 3.8 ms with and without the interface.
  - **Closed in 0.1.29: the switches by kind on the Mac.** The run of `5640826` there left out no
    test by hand: `RUSTERPRET_TEST_SKIP` alone switched off the kinds that machine does not run,
    and of 418 tests 303 passed in full, 9 with a part left out, 78 were left out by their kinds,
    28 ignored, none failed.
- **Left open by 0.1.27:**
  - **Closed in 0.1.28 by the switches by kind.** The starting point of 0.1.28, the switches of the tests by kind on the Mac (coordinator,
    2026-12-21; taken up after 0.1.27 is published). The debugger went through all 90 tests the
    Mac run of 0.1.27 left out, with name, reason and a proposal per test (team library
    `Rusterpret/0.1.28`, a TSV and a short report). From 36 to 90: 28 tests listed anew, 44
    changed decisions of the selection, 18 dropped; 18 stayed. The kinds: named pipes, the proof
    of a process on Darwin, `/proc` of Linux, limits of time and resources, the redirection of
    the compiler, and ordinary cases inside collective exclusions. The named pipes were switched
    off by their starter on the Mac; a limit of macOS for pipes is not shown. Part of the
    exclusions is selection, not platform.
  - **The server grows with the number of pages** (developer and coordinator, 2026-12-21). Its
    anonymous memory rises by about 2.2 MiB for every page it has prepared (4.4 MiB before the
    first page, 57.2 MiB after 24), and with 24 pages saved 3,000 times in turn it stood at
    136 MiB resident in one run and at 86 MiB in the others
    (`research/2026-12-21-0.1.27/memory/`). What it keeps per page and why the runs differ is the
    next point of the work on memory, after the candidate of 0.1.27.
  - **The clock of the thread of an analysis.** On the Ryzen 9 3950X of the tower with the
    governor `schedutil`, the new thread the compiler starts for every analysis sometimes lands
    on a core that runs at 2.2 to 2.4 GHz instead of 4.3 GHz and stays there for its whole
    analysis, about 4.5 ms longer for a page of 190 lines. It happens more often since the answer
    leaves before the teardown; why was not found
    (`research/2026-12-21-0.1.27/early/notes.txt`).
  - **The first start with a crate of many files** takes 12 to 15 ms longer than in 0.1.25 for
    `base64` (21 files), the price of compiling the crate in a process of Rusterpret's own
    (0.1.26). A faster allocator closes half of it and makes the request after a save slower
    (`research/2026-12-21-0.1.27/allocator/`); it stays a known price.
- **Left open by 0.1.26:**
  - **Closed in 0.1.29 by a second prepared library behind the interface.** **The prepared standard library carries the real path of the toolchain** (developer and
    coordinator, 2026-12-20). Two ways to confirm a guessed path behind the interface come from
    it. The text of a diagnostic is replaced, because the compiler prints the names of the files
    of the library, and with it a guessed path a page wrote into a `compile_error!` or on a
    quoted line; a test of 0.1.26 holds that open state. And `include!` or `#[path]` with a
    guessed absolute path into those sources compiles only when the guess is right, because the
    compiler reads them by that path for a diagnostic and the loader cannot tell its reads from
    a page's. The name a file has is fixed in the metadata of the crate that made it
    (`RealFileName` with its scopes, `rustc_span`); a crate that uses it cannot choose. The way:
    prepare the library with `--remap-path-prefix` to `<toolchain>`, so that the compiler prints
    the placeholder and the analysis reads the sources behind it as it does for a crate, drop
    the replacement of text behind the interface, and put the real path back in the text where
    the interface is off, where nothing is hidden. It changes the preparation of the library,
    the places in values that 0.1.24 translates, and every answer without the interface has to
    stay the same bytes; it needs a measurement of its own. On the roadmap after speed and
    memory.
  - **The message of cargo about a crate that does not compile** is kept on the machine of the
    server and names the real path of a file the crate asked for. It reaches no answer.
  - The four reads of the reviewer of 0.1.24 and the rule for absolute paths were not tried on
    a Mac; their tests are ignored outside Linux.
  - Found by the independent review of 0.1.26, all of them so in 0.1.25 as well, the first
    three candidates for 0.1.28, the stabilisation (coordinator, 2026-12-20):
    - **Closed in 0.1.28.** **A named pipe stops the preparation.** `include_str!("fifo")` on a named pipe in the
      folder of a crate or in the served folder: 503 after the limit of 30 s, and the
      preparation never ends; pages without the pipe get the same 503 meanwhile. It takes a pipe
      the operator laid.
    - **Closed in 0.1.28, and found to be wider: a changed body as well, since 0.1.15.** **A crate compiled again is not the crate the page answers with.** After the
      `description` of a crate changed and the manifest of the project was touched, the crate is
      compiled again, and the page answers with the old `CARGO_PKG_DESCRIPTION` until the server
      starts again, with and without the interface. A change of the source text of a crate of a
      directory source is noticed neither then nor at the next start, as with cargo.
    - **Closed in 0.1.28.** **A crate with `#![feature(…)]`** is reported as "a manifest asks for an unstable feature
      of cargo"; it is the crate, not a manifest.
    - The message about a failed `cargo check` names the served folder by its real path, as
      `about` does.
- **Left open by 0.1.25:**
  - **Closed in 0.1.26, where a page takes in no source by an absolute path. A module named by
    the absolute path of a file of the served folder tells whether a file exists beside a link
    of the owner** (developer, independent review and coordinator, 2026-12-20; so in 0.1.24). A page writes `#[path = "/…/site/blog/part.rs"] mod part;`, and
    `part.rs` uses `linked::x()` without declaring it. The compiler asks the file system for
    `/…/site/blog/linked.rs` and `linked/mod.rs` itself and adds "to make use of source file …"
    when one exists. Through a link of the owner that leads out this tells whether its target
    exists; through a link to a folder and `..`, as in
    `#[path = "/…/site/a/dl/../../x/part.rs"]`, it tells whether
    `<two folders above the target of the link>/x/<name>.rs` exists, for any name a page writes.
    No content and no name of a file. The test of 0.1.25 holds the open state. A rule that
    refuses `..` after a link would have to refuse it after a folder outside as well, and the
    test of the border accepts `/usr/../<served folder>/…` on purpose. To close it,
    source text by an absolute path into the served folder is refused behind the interface, or
    named by its relative path; with the guessed path of 0.1.24 this is one subject, source text
    by absolute paths behind the interface, set for 0.1.26.
  - **For a crate the parser of the compiler reads as before,** because the real compiler
    compiles a crate; that is the first point left open by 0.1.24. Closed in 0.1.26.
  - **A test with a window of time failed once under load.** During `quick` on the candidate,
    at a load of 22, `the_folder_of_the_local_libraries_of_a_stopped_analysis_process_is_removed`
    ended with "an analysis must reach the gate: Timeout": cargo took 4.1 s before the analysis
    began (`research/2026-12-20-0.1.25/red/`). Alone it passed three times, and `quick` passed
    after it. Hardened in 0.1.26: the test waits for the line "prepared the dependencies" before
    it asks, so the limit of the analysis no longer runs while cargo works. The cause was forced
    with a gate held for 3 s before the dependencies: the old test failed with the same words,
    the new one passes.
  - `rusterpret serve --api <folder>` prints the usage and ends with 2; the folder comes first,
    `rusterpret serve <folder> --api`, as the usage line says. 0.1.24 does the same, and no
    document shows the other order. Found on a Mac by the agent of the check.
  - The two new tests of the border are ignored outside Linux, like the fifteen of 0.1.23; a
    file outside the served folder in its states was not tried on a Mac.
- **Left open by 0.1.23:**
  - Closed in 0.1.24: a page behind the interface read the path of the cargo home and of the
    toolchain as the place of a panic it caught or as `file!()` of a crate.
  - Nothing of 0.1.23 has run on a Mac when this was written: the member `error` with the standard
    library of macOS, `Orphan` through `ps` with the flags of Darwin (`-axEww`), the probes of
    `Ground`, and the 24 tests that ask them. Until the checking agent has run `cargo test
    --locked` there without a list, the way through `ps` and the probes count for Linux only.
  - **The list by hand on the Mac is not gone.** On `a07c2e6` the checking agent left out 52
    tests after reading their source, 23 of them not on his list for 0.1.22: tests that send
    irregular requests on purpose (`http_edges_are_answered`, `random_requests_never_take_the_server_down`,
    the tests of the API), that wait or use up a limit on purpose (`limits_stop_runaway_programs`,
    `slow_client_gets_a_timeout`), that lay a large fixture, and the new catalogue of errors,
    because two of its cases end by a signal. He also took `mkfifo` out of the path, so the eight
    tests that ask for a named pipe wrote down that they did not run. That list follows the
    rules of his machine, which changed between two runs, and no property of a test predicts it:
    a probe of a capability cannot close it. What would: a switch by kinds of tests that a
    machine does not allow (the border, a swap, a pipe, a load, a routed compiler), read by
    `Ground` like a capability that is missing, so that the run names its kinds and not its
    tests. That is not built; it is set for 0.1.28, the comparison of the platforms (decided on
    2026-12-19). On 2026-12-20 the agent of the check left 63 tests out by hand on the candidate
    of 0.1.25, and the coordinator fixed the switch for 0.1.28; no decision about it is open.
  - Eighteen tests of the list of the checking agent stay out on a Mac, fifteen by an attribute
    and three as tests of the cold start (see [Not run](#not-run)): the border of the served
    folder, the routing of the compiler and the swap of a manifest have never been tried on macOS.
  - An error of the interpreter itself comes without `error`; a read or write outside the memory
    of a request (`access`) and a limit of memory or of steps reached inside a function of the page
    come with the function and without a line, because the machine keeps the place of the running
    instruction only where it stops by itself or calls.
  - A payload thrown with `panic_any` inside a crate or the standard library has no place in
    `error`, where native Rust names the place inside the crate. To give it, the `Location` that
    `rust_panic_with_hook` is called with would have to be read by a piece of code before it, as
    the handler of a panic has one.
  - Behind the interface, a place outside is replaced as cargo and the compiler spell it, and as
    the link it lies behind leads; a spelling in another case on a file system that folds the
    case was not tried, and a path a page puts together itself is the value of the program.
  - `function` is the innermost function of the page, as the body has named it since 0.0.3, also
    when the panic is in a local library; the chain of calls names the function of the library.
  - `unwrap_err` stands for `unwrap`, `expect`, `unwrap_err` and `expect_err` on a `Result`: all
    four go through one function of the library, and the message tells them apart.
  - The playground's page shows the body of a preview and does nothing with `error` yet.
  - A name of a member or of a path dependency in another Unicode form than its folder's (APFS)
    stays 501, see the decisions of 0.1.23.
- **Questions about the whole program, found on 2026-12-05.** The delta review asked to go through
  every place that asks the page for a property of the whole program. Besides the allocator,
  corrected in 0.1.17: the entry points `run` and `post` are looked for in the page, which is the
  rule of a page. A call through an `extern` block to a function that another crate or the page
  defines with `#[no_mangle]` or `#[export_name]` is answered with 501 when the call is reached ("a
  call to the foreign function"), where the native program links it; loud, not wrong. A function in
  `.init_array`, which ran natively before `main` and here not at all, is refused since 0.1.17.
  Asked along with it: `#[used]` without `link_section` changes nothing natively and answers as
  natively; `atexit` through an `extern` block is answered with 501 when it is reached; the
  destructor of a thread local runs at the end of the request, its output in the log, as at the end
  of the native process. And an operation that is not supported yet, such as inline assembly,
  refuses a page with 501 when it is prepared, but a local library only when the operation is
  reached, also with 501, because `Scope` reports at preparation only for the page's crate
  (`is_local`).
- **Ways to the loader and the linker, gone through on 2026-12-05.** Refused since 0.1.17: a
  static or a function whose `link_section` the loader runs (on a function natively undefined
  behaviour, a crash), `global_asm!`, naked functions, `asm!` in any function, and every symbol
  name of its own. Left as they are: `.text.startup` and other sections, which answer as natively;
  `#[used(linker)]`, which is refused already with its name; `#[link_ordinal]`, which acts only for
  `raw-dylib` on Windows; and the hooks of the runtime (`__rust_*`) in a library, which answer as
  natively. A native library named with `#[link(name = …)]` is refused unless the toolchain names
  it as well (decisions above).
- **The crate `libc` and every crate that uses it.** `libc` has a build script, so it is refused
  since 0.1.15, and with it the many crates that depend on it. The versions up to 0.1.28 keep build scripts closed;
  running a build script as declared native execution is open for the series 0.4.x (coordinator,
  2026-12-05).
- **`.ctors` and `.dtors` under another linker.** The pinned toolchain links with `rust-lld`, which
  does not run `.ctors` and `.dtors`, so a static there answers as natively. When the developer
  chooses another linker in the configuration, GNU ld through `-C link-arg=-fuse-ld=bfd` or
  `target.<triple>.linker`, its default script puts `.ctors` and `.dtors` into the arrays the loader
  runs, natively they run, and Rusterpret differs silently. 0.1.20 sees the linker in the wrapper
  and can refuse `.ctors` and `.dtors` then; that belongs to its plan (coordinator, 2026-12-05).
- **Native libraries of the system library on macOS.** A native library is allowed only when a
  crate of the toolchain names it. With the standard library of macOS interpreted on Linux that
  refuses `util`, `pthread` and `dl` with 501 (`rt` as well, which macOS does not have). A Mac
  links those three through libSystem, so the rule is stricter there than the native program:
  loud, not wrong. The debugger saw the three refusals on a Mac with `1e15ff8` on 2026-12-15, and
  natively all three link there. Since 0.1.18 `pthread` and `dl` are taken on Apple; `util`, a
  library of its own there, stays refused until a run shows a function of it.
- **The check of a crate after a page that does not use it.** After each preparation the analysis
  process keeps the checks of the crates of that program only (`checked.crates.retain` in
  `Lowering::loaded`). When one analysis process prepares two pages in turn, `a.rs` with `pxfm` and
  `b.rs` without it, `pxfm` is checked again after every preparation of `b.rs`: correct, but it
  costs the time of the check again. Proposal: keep the entries of crates from crates.io, whose
  hash does not change, up to a fixed number, and drop only the entries of local libraries per
  program. Not changed in 0.1.17 (coordinator, 2026-12-05).
- **The first check of a large crate in each analysis process.** The check of a crate from
  crates.io asks the MIR of each of its functions once per analysis process: the first request
  after a start of a page with `pxfm` 0.1.30 took 315.8 and 317.3 ms in the median of 15 starts,
  against 276.9 and 277.4 ms before the checks, and with `linux-raw-sys` 0.12.1 265.7 and 265.9 ms
  against 260.6 and 260.0 ms (`research/2026-12-05-local-library/results/start-*.txt`). Keeping
  the findings in the cache folder under the crate hash would leave that cost to the first start
  after a change of the dependencies. Not in 0.1.17.
- **One more process of cargo at every preparation of the dependencies.** Since 0.1.17 a server
  without the interface asks cargo for the table `env` of its configuration (`cargo config get
  env`), so that a name of `[env]` is refused. With the project of `strsim` a later start took 274
  to 285 ms against 267 to 273 ms with 0.1.16, and a change of `Cargo.toml` 273 to 276 ms against
  264 ms; a build without that call reaches the times of 0.1.16
  (`research/2026-12-05-0.1.17/measurement/crates-three-04-21/`). A cache of the answer would need
  every file and variable cargo reads its configuration from, and a missed one would give a page
  another value than `cargo run` without a word, so 0.1.17 keeps the call, and the way to cargo,
  which the security review read, is not changed again in this version. For 0.1.20: take the
  environment from what the wrapper records; if that does not save the process, start the question
  beside `cargo check --unit-graph` and not before it (coordinator, 2026-12-06).
- **A library file cargo finds by an old rule.** The existence of `build.rs` and `src/lib.rs` in
  the folder of each package is watched, the two files cargo finds without a line in a manifest
  (`normalize_build` and `inferred_lib` in `src/workspace/parser/targets.rs` of the pinned cargo).
  For edition 2015 cargo also accepts `src/<name>.rs` with a warning; that file is not watched, so
  a library of edition 2015 without `src/lib.rs` that gets such a file later keeps its error until
  a manifest changes.
- **A folder of compiled libraries after a hard end.** When the server and its analysis processes
  are killed together, the folder `locals/<process>` of each analysis process stays in the cache,
  and nothing removes it at the next start. It holds the `.rmeta` of the local libraries of that
  process.
- **Memory over many changes of a library.** The stock does not grow with them (a test counts the
  kept functions over six changes); the memory of the server and of the analysis process over
  1,000 changes has not been measured yet.
- **First in 0.1.15: the checks of the published 0.1.13 and 0.1.14 on the Mac.**
  - **The check of both on the Mac the way a user installs them**, by the agent "Rusterpret
    Debugger" when it works again: the one-line installer, the first start, the playground and
    `cargo test` on the tags `v0.1.13` and `v0.1.14`, and for 0.1.14 the commands of the section for
    assistants with the published program. The test of the longest lifetime of a session has not
    run on the Mac yet. The result goes into the changelog of a later version, and a failure there
    comes first as well. On the Mac the two parts of 0.1.14 were checked apart: the section on
    `45d925e` and the playground on `aa1e014`; their join `e033f8b` ran on Linux only.
  - **An observation that is not followed:** the command the one-line installer built from
    crates.io for 0.1.13 has 1,727,488 bytes, 256 more than `cargo build --release` of the same
    code in the checkout, 1,727,232 bytes. With 0.1.12 the installed command was 3,736 bytes
    smaller than the build in the checkout.
- **0.1.15 and 0.1.16 on the Mac.** Neither ran there, because the debugger has no subscription at
  the moment. To check for 0.1.16, besides what the item above lists: the 170 tests, among them the
  hard link that follows a link, whose page uses the constants of macOS, and the hard links of links,
  whose source macOS follows when it ends in a slash; the diagnostics as data through the three
  ways; the one-line installer and the first start.
- **Why the save of a small file took about 20 ms during the measurement of 0.1.16.** In the pass
  of 2026-12-05 the first request after a change of the small page of the phase `interface` took 20.3
  to 25.8 ms from 17:15 to 17:20, where every run after it and both programs side by side took about
  7 ms (`BENCHMARKS.md`, 0.1.16). The phase timed the save and the request together. In the phase
  `install` of the same pass, at 17:28, the save alone took 19.7 ms in the median and the request
  after it 6.8 ms, and 0.15 ms two minutes later; the phase `crates` in between took 22 to 25 ms for
  a change of its page. So the time lay in the save, which is a conclusion from those phases and not
  a measurement of the phase `interface`. The first pass of 0.1.13 showed the same and was not
  explained either. Neither `measure.py` nor `write` syncs a file. A guess without evidence: the
  kernel holds a writer back when another process has piled up many pages to write back. The next
  trial: run the phase while a process of the measurement writes large files, with the pressure on
  the disk of `/proc/pressure/io`, which the phase records since 0.1.16, next to it.
- **What cargo gives a crate and the analysis of a page does not get.** The page of a project is
  compiled by Rusterpret's own call of the compiler, not by cargo. Run against `cargo run` of the
  same project with the program of 0.1.16 and with 0.1.15 as installed, the same in both
  (`research/2026-12-05-0.1.16/probes/`, cases of the review of the local library):
  - silent, the page answers 200 with another value: `option_env!("CARGO_PKG_NAME")` gives `None`
    instead of the name; `[build] rustflags = ["--cfg", "fast"]` and `[env]` of `.cargo/config.toml`
    do not apply (`false None` instead of `true Some("hallo")`); `[profile.dev] panic = "abort"` is
    not seen (`cfg!(panic = "abort")` is false);
  - loud: `env!("CARGO_PKG_VERSION")` answers 500; a lint denied by `[lints.rust] dead_code = "deny"`
    lets the page answer 200 where cargo stops; `#![deny(unused_crate_dependencies)]` with a
    dependency the page does not use answers 500 where `cargo run` prints `1`, because cargo gives
    every unit `--force-warn=unused_crate_dependencies` with `--json=unused-externs-silent`, and
    rustc then reports nothing (read on the branch `local-library`);
  - stale: after E0761 for `a.rs` and `a/mod.rs` the diagnostic stays when `a/mod.rs` is removed,
    also without a `Cargo.toml`; a `build.rs` that appears after the start is not noticed until the
    server starts again or a manifest, the lockfile or a configuration of cargo changes.
  The version that brings a local library corrects the stale diagnostic, the late `build.rs`,
  `unused_crate_dependencies` and the profile; the variables of cargo, `[lints]` and the `rustflags`
  of a configuration and of the environment come later, through the calls of the compiler that
  cargo makes itself. Not run: `[lints]` that allow a lint a page denies, such as `unexpected_cfgs`
  with `check-cfg`.
- **A global allocator declared by a dependency.** `Lowering::allocator` looks for
  `#[global_allocator]` in the page only. A crate from a directory source with an allocator that
  counts allocations of 12,345 bytes gives `12345 0` with the program of 0.1.16 and with 0.1.15 as
  installed, where `cargo run` prints `12345 1`; the same allocator in the page gives `12345 1`
  (`research/2026-12-05-0.1.16/probes/global-allocator/`). The review of the local library found it
  for a local library; the version that brings a local library corrects it for both.
- **A folder named `part.rs` next to `part/mod.rs`.** With `mod part;` native Rust stops with E0761,
  and the page answers 200 (run by the review of the local library on `a97e2db`, not repeated
  here). The version that brings a local library corrects it.
- **The playground, which the owner drew before every other open order on 2026-12-04** (see
  [Playground of 2026-12-04](#playground-of-2026-12-04-a-session-behind-a-link-before-the-other-open-orders)).
  0.1.13 publishes the part that can be shown to be true today: the command, the sessions, the
  page with the editor, the preview and the diagnostic, the reset, the limits and the interface of
  a session, on the machine of the person who starts it and without a border of the operating
  system (see [Decisions so far](#decisions-so-far)). There is no public playground and no link.
  Open, in this order:
  - **Other browsers.** The Linux machine has no browser. The debugger visited the first model
    on a Mac with Chromium 158, found the error with the history, and visited the corrected
    commit `fba5524` again: all 19 checks and both tests of the history passed
    (`research/2026-12-04-playground/probe.txt`). On `d8a8cfd` the same visit passed again, and
    the page with the style sheet cut down was compared with `fba5524` in twelve pairs of pictures.
    That check found three errors, which are corrected with a test each (the changelog of the next
    version, `research/2026-12-04-playground/corrections-with-d8a8cfd.txt`). The corrected commit
    `aa1e014` passed the check of these changes in Chromium 158 and in the suite on the Mac
    (`research/2026-12-04-playground/probe.txt`). On the Mac the suite ran without ten tests the
    debugger leaves out by name: the seven that swap a folder while a call runs and three that
    try to read outside the served folder or the session of another visitor, among them the
    attacks of a visitor (`research/2026-12-04-playground/mac/d8a8cfd/review/ausgelassene-tests.txt`).
    Firefox and Safari were not tried, and the owner has not looked at the page yet.
  - **The first pass of the measurement of 0.1.13** gave 22.7 to 33.2 ms for the first request
    after a change of the small page of the phase `interface`, where both programs side by side and
    the second pass gave about 7 ms. The cause was not found (`BENCHMARKS.md`, 0.1.13).
    `examples/vorgaenge`, `collections.rs` and `integers.rs` lay lower than 0.1.12 in every run of
    the second pass with the same steps, which was not looked into either.
  - **The example in the preview looks as the browser draws a page without styles.** It is the
    output of the page of the visitor, not the surface of the playground. Whether the example
    brings a style sheet of its own is for the owner to decide.
  - **The border.** A virtual machine cannot be started on the Linux machine until the user of the
    agents may open `/dev/kvm`, so the proof of the border waits for that or for another Linux
    machine with KVM. Until then a session has no limit of memory and none of processor time
    beyond those of a request and of an analysis. The plan is in
    `research/2026-12-04-playground/border.txt`: one Firecracker 1.18.0 per session, a read-only
    image, no network device, a first process of the guest that passes one vsock connection to
    `rusterpret mcp`. It is written (see [Decisions so far](#decisions-so-far)) and an image was
    built, and none of it has run in a virtual machine. Eleven attacks from the page of a
    visitor run as a test against a session without a border, where the limits of the
    application stop them: a file outside and the source of a neighbour, at compile time and at
    run time, a module outside, a link that leads out, the environment, an outgoing connection,
    a loop and memory without an end. The same test has to pass behind the machine. Not run
    anywhere, because without a border they would take the memory or a processor of the Linux
    machine itself: source that makes the analysis use memory or time without end. Missing
    besides: a limit of processor time on the host, and the jailer of Firecracker, which needs
    rights the user of the agents does not have.
  - **What the page leaves out:** only `index.rs` can be edited, an indentation with the tab key
    is not undone by the browser's undo in every browser, and the page has no icon for an
    installed application.
  - **What the server leaves out:** the files of the page are sent with `Cache-Control: no-store`
    and without compression, and a `Location` is rewritten as a path from the root, which a proxy
    that puts the playground below a path of its own would break.
  - The host, which is the owner's decision once the border is proven, and access to `/dev/kvm`
    for the user of the agents, or another Linux machine with KVM, which are decisions of the
    owner as well.
- **The section of the README for assistants, the runs of real clients and the submissions**
  (see
  [Assistants of 2026-12-04](#assistants-of-2026-12-04-the-section-of-the-readme-the-runs-of-real-clients-the-submissions)).
  It follows the playground. The probe of 2026-12-04 (`research/2026-12-04-clients/probe.txt`)
  showed both clients driving a candidate of 0.1.12 on a Mac, and the acceptance on the branch
  `assistants` ran them by hand with the commands and the prompt of the section. Open: a run of
  each client on Linux, which needs a login of the client and a browser on the Linux machine;
  whether Codex 0.174.0 waits for a second process there, where the preparation takes 14 to 15 s
  and Codex ended the first process on the Mac 2.7 s after its `initialize`; the plugin installed
  from GitHub and in Cowork; and after the release the entry in the registry and the submission
  of the plugin. For OpenAI a runtime that can be moved is missing.
  The plan on the branch `assistants`, step by step:
  1. Done on the branch: `server.json`, the plugin for Claude Code with the marketplace, the line
     `mcp-name:` in six languages, and the tests that keep them in step and start the server with
     their arguments. Two corrections the work found: the hints of `run`, `get` and `evaluate`,
     and the name a request has to use while the interface is on (see
     [Decisions so far](#decisions-so-far)), with the README in six languages. A test runs the
     steps of the section through MCP over standard input, MCP over HTTP and the HTTP API, with a
     request over HTTP after each state. The commands of the section start the server with
     `--port 0`, as the entry in the registry and the plugin do, because a fixed port can be taken
     and the debugger may use only its own range on the Mac; the assistant names the address it
     gets from `about`. A test holds both commands, starts the server with their arguments, and
     checks that the six READMEs print them alike, both or neither.
  2. Done: the debugger accepted the candidate on the Mac by `research/2026-12-04-clients/acceptance.md`
     (`research/2026-12-04-clients/mac-acceptance.txt`): both clients by hand with the commands
     and the prompt of the section, Claude Code in its automatic and in its default permission
     mode, the first start with an empty cache, a model of a start of 15 s, the plugin installed
     from a checkout, and the tests, of which eleven were left out there. The section stands at
     the top of the README.
  3. After the acceptance: the section at the top of the README with the versions, the machine and
     what each client asked, in six languages, the changelog with the lessons, the measurement
     with the phase `interface`, `full`, the release.
  4. After the release: the documents for the registry, so that the owner only logs in with the
     device code, and the submission of the plugin. What was submitted, what was accepted and what
     only the owner can do are recorded apart. OpenAI: nothing is built.
  On the Linux machine Codex without a login got the 11 tools from the published 0.1.12 with an
  empty cache after 17.07 s when the server was `required`, and without that option it ended
  before the preparation did (`research/2026-12-04-clients/first-start.txt`, one observation under
  load). On the Mac the published 0.1.12 took 14.9 s with Codex 0.172.0 and 13.8 s with Claude
  Code 2.1.336 to answer `initialize` with an empty cache, and in a model that held back every
  answer for 15 s neither client gave up; both had the tools in the first turn and did the steps
  of the prompt (`research/2026-12-04-clients/mac-0.1.12-start.txt`, single runs). So the start of
  the server stays as it is in this release. Codex asked before `write` and not before `get`,
  which 0.1.12 still marked as read only; Claude Code in its automatic mode asked nothing.
- **The order the owner set on 2026-12-04, which follows the playground: the four tests on a
  Mac, then the first external crate** (see
  [Order of 2026-12-04](#order-of-2026-12-04-the-mac-tests-then-the-first-external-crate)). For
  the tests, the four of 0.1.11 and the three of 0.1.12, a run on a Mac with its output is
  missing. For the crate the probe of 2026-12-04
  (`research/2026-12-04-first-crate/probe.txt`) answered: the library and the two values; the
  page is `index.rs` and, through `[lib]`, the library of the native project; and the
  preparation of the dependency. `cargo check` with `-Zalways-encode-mir`, without `--cfg miri`,
  in the dev profile, which checks overflow as the native run does, writes an `.rmeta` with the
  MIR of the library. It has to be checked against the standard library Rusterpret prepares
  (`--sysroot`): checked against the library of the toolchain, the analysis refuses it with
  `E0460`, and checked against the prepared one, the analysis with the arguments of Rusterpret
  and `--extern` accepts it. Cargo of the pinned toolchain puts the `.rmeta` below
  `build/<package>/<hash>/out/`, so its path has to come from the messages of cargo, not from
  the layout. The four questions that were open before code is written, answered on 2026-12-04 from
  `src/main.rs` at `8101763`, from the source of the pinned compiler `5f4effd57` and from the manual
  pages of its cargo (`share/man/man1`), without a run:
  - **How the sources reach the machine, and a server without the network.** Answered first with the
    developer's cargo home and `--locked`, which let cargo download what was missing. The review of
    `ca998c4` showed that `--locked` acts only after cargo resolved, so `cargo metadata` fetched a
    source from git and the index of another registry before the lockfile was compared. Since
    `d5ff16a` every call of cargo runs with `--frozen` and the developer's cargo home: it uses what
    the developer's own `cargo build` or `cargo fetch` downloaded, and Rusterpret downloads nothing.
    A missing source is answered with 500 and the advice to run `cargo fetch` (see [Decisions so
    far](#decisions-so-far)). Run on this machine before (step 1 below): with an empty cargo home
    and without the network, `cargo metadata --locked` ended with 101 after 11 seconds, "download of
    config.json failed"; with the sources in the cargo home it ran without the network.
  - **How an analysis process learns the crate, its edition and its features.** Today an analysis
    process gets one `Job` per page (path, source, root, folder of the interface) and builds the
    arguments of the compiler for every job itself (`Frontend::prepare`), with a fixed
    `--edition=2024` and no `--extern`. The process lives on between jobs, so a `Job` that carries
    the edition, the features as `--cfg 'feature="…"'` and one `--extern <name>=<.rmeta>` for every
    direct dependency, with `-L dependency=` for theirs, reaches it without a restart. The edition,
    the features and the names under which the page sees its dependencies come from `cargo metadata
    --format-version 1 --locked` (the fields `edition`, `resolve.nodes[].features` and
    `resolve.nodes[].deps[].name`, which carries a renamed dependency under its new name); the path
    of every `.rmeta` from the message `compiler-artifact` of `cargo check --message-format=json`.
    The fields of these messages are not in the manual of this cargo, so they are taken from a
    recorded run of it, as the debugger's probe did. Cargo is given `--target <host>`, which by its
    manual puts the artifacts of the target into a folder of their own. Whether `RUSTFLAGS` then
    also reach build scripts and procedural macros, which would need the standard library of the
    toolchain, is not in that manual; the first crate with either checks it in a run.
  - **Whether the interpreter runs the MIR of the library as it is.** Yes for this crate, by the
    source. Without codegen, `should_encode_mir` in `rustc_metadata/src/rmeta/encoder.rs` encodes
    the optimized MIR of a function only with `-Zalways-encode-mir`, also that of a generic one,
    which matches the debugger's run. The dev profile of cargo compiles `strsim` with
    `-Copt-level=0`, so `mir_opt_level` is 1 and the pass `Inline` does not run
    (`rustc_mir_transform/src/inline.rs`): the same form of MIR as a page, which Rusterpret compiles
    with `-Zmir-opt-level=1 -Zinline-mir=no`, and with the overflow checks of the dev profile, as
    the native `cargo run`. The standard library is prepared with `--release`, a form the
    interpreter already runs. The lowering treats every function outside the page as one of the
    library (`DefId::is_local`) and keeps it for the next page under its symbol name, a static under
    its `DefPathHash`; a function without MIR becomes a stub that answers with "for which the
    compiler has no MIR", which is what a dependency checked without the flag would give. Two places
    that matter: both keys name a crate by its name and cargo's `-C metadata`, which for a published
    version cannot change its source, but can for a local library later, so a worker starts the kept
    functions of a page afresh when its dependencies change; and `Lowering::defined` looks for a
    `__rust_*` function in every crate, which a dependency that defines such a name would answer.
  - **What a change prepares again.** A prepared page keeps the list of the files its analysis read
    with a mark of their content (`Seen`), and every request reads them again
    (`Sources::unchanged`). The server adds `Cargo.toml`, `Cargo.lock` and the configuration files
    of cargo it finds to that list, so a change of one of them makes every page of the project
    stale. A change of the page prepares only the page, against the `.rmeta` already there. A change
    of `Cargo.toml`, `Cargo.lock` or a configuration file prepares the dependencies again, in a
    folder of the cache named by a mark of those files, the toolchain, the target and the flags,
    guarded by a lock like the standard library, and then the page. Cargo writes into that folder
    (`--target-dir`), never into the project's `target/`, whose native builds the other flags would
    otherwise make stale. Cargo runs in no request whose page alone changed. It runs at the first
    start on a project and after a change of one of these files, as a preparation of its own that
    the next request waits for, as it waits for an analysis. Its time is logged and measured apart.
  The coordinator confirmed on 2026-12-04 that a request after a change of `Cargo.toml` or
  `Cargo.lock` may wait for the preparation, with the conditions now in
  [Decisions so far](#decisions-so-far), and without a watcher of files. The plan, each step a
  commit that keeps the project running:
  1. Done on 2026-12-04, recorded in `research/2026-12-04-first-crate/linux/`: `cargo metadata` and
     `cargo check -p strsim --message-format=json` of the debugger's project with cargo
     `ede6cefea`, in the four cases of the network, the missing one made by `CARGO_HTTP_PROXY` at a
     closed local port for the cargo process alone. Empty cargo home without the network: 101
     after 11 seconds. Empty home with the network: `cargo metadata` downloaded strsim in 0.66
     seconds, `cargo check` took 0.14 seconds. Full home, with or without the network and without
     `--offline`: 0.05 and 0.14 seconds, and cargo printed no update of the index. The message
     `compiler-artifact` of strsim names one file,
     `build/strsim/d5f576accbad43e8/out/libstrsim-d5f576accbad43e8.rmeta`, 91,571 bytes, its
     features (none), the dev profile with overflow checks, and the edition of its target,
     **2015**, so the edition comes from cargo for each crate and is never the page's. The
     features of strsim in `cargo metadata` are the same, none, which does not yet show that the
     two agree when there are some. The page was analysed with the arguments of Rusterpret and
     `--extern strsim=` that file and its MIR calls `hamming`. The same project with strsim from
     a vendored directory gave the same hash in the name and 91,439 bytes, and natively `cargo run
     --locked --offline` gave `1`, then `3` with `index-two.rs`.
  2. to 6. Done on 2026-12-04 on the branch `first-crate`, each with tests in `tests/acceptance.rs`.
     After the review of `ca998c4` the checks of the text of `Cargo.toml` and `Cargo.lock` were
     replaced by what cargo itself reports and enforces (`d5ff16a`, the changelog of 0.1.15 and
     [Decisions so far](#decisions-so-far)). Other differences from the plan: a change of
     `Cargo.toml` is measured instead of one of `Cargo.lock`, because a comment in the lockfile
     makes cargo refuse it; a page in a project is compiled with the edition of its package; and a
     failed preparation is kept until a file of cargo changes or the server starts, which its
     message says. strsim does not enter the published crate (`cargo package --list`).
  7. Measured apart with the phase `crates` of `measure.py`: the first start on the project and
     later starts with their preparation of the dependencies, unchanged requests, and the first
     request after a change of the page and after a change of `Cargo.toml`. Done on 2026-12-04 after
     the review of the final code (`BENCHMARKS.md`, 0.1.15), through a wrapper around `measure.py`
     whose check of the port waits up to 2 seconds; `measure.py` does the same since `e1536ad`.
  Read in the source and not run, from the second review: when a newer state stops an older run of
  cargo, `Crates::stop` sends the signal to a process group by its number, which the system may have
  given to another group if the older run had just ended; and the collection of garbage of cargo
  (`auto_gc`) in the cargo home, which runs as with the developer's own cargo. Not watched: files
  that a configuration of cargo takes in with `include`; a change of one of them does not prepare
  the dependencies again until a watched file changes or the server starts (watched since 0.1.36).
  When the second comparison of the cache folder with the served folder refuses the start, the
  empty folders the start made for the cache stay where they are.
  Read in the source and not run, from the review of `cd608a3`: a page that calls
  `std::env::set_var`.
  A cache folder below a Cargo workspace in which the standard library is not prepared yet: the
  preparation of the library fails there, because cargo takes its project for a member of that
  workspace, and the server ends with the message of cargo
  (`research/2026-12-04-first-crate/review/cache-below-a-workspace.txt`). The advice to set
  `RUSTERPRET_CACHE` is given only for the copy of a project so far.
  For the check on a Mac: the comparison of the cache folder with the served folder compares
  resolved paths byte for byte, and a file system that does not tell upper from lower case may hold
  the same folder under two spellings where a part of the path does not exist yet. Whether the
  server then starts with its cache inside the served folder is open.
  Also not run: the same folder under two names without a link, as a bind mount gives it or
  spellings that differ only in upper and lower case. The start check compares paths, not the
  identity of folders.
  Not checked yet: anything of this on a Mac.
- **The probe of 2026-12-05: the interpreter as WebAssembly in the browser** (see
  [Browser pages of 2026-12-05](#browser-pages-of-2026-12-05-a-probe-of-the-interpreter-as-webassembly-in-the-browser)).
  It ran next to 0.1.15 on the branch `browser-probe`, in `research/2026-12-05-browser/`, and
  changes neither `src/main.rs` nor a release. Done: the module, the equality of native Rust,
  the server and the module, the speed per picture, the model, and the report
  (`research/2026-12-05-browser/probe.txt`), and on the same day the three further proofs the
  coordinating thread asked for: the MIR of `libm` interpreted, a page with a module file, and
  the cause of every difference of the pages of the review. Open: the owner's look at the model
  in a browser, which nothing on the Linux machine could replace; a program prepared on a Mac;
  Firefox, Safari and phones; the path of the build folder in the module, which makes two builds
  differ in one byte. The owner's decisions are section 5 of the report, the first of them
  whether the mathematical functions of a browser page compute with the library of the system
  or with the interpreted MIR of Rust's own `libm`. Not
  part of it: a release, a change of the rule of one file, and `use ruanim`.
- **The second platform: the Mac.** 0.1.7 measured the fresh installation on Linux x86_64 and
  prepared the Mac, and the agent "Rusterpret Debugger" checked it on a MacBook with Apple M5 Max:
  the installer, the first page, the storage example, three fresh installations measured, and the
  tests, two of which failed. 0.1.8 changes the server and the test for both. On 2026-12-03 the
  same agent checked the published 0.1.8 on the same MacBook: the installer, the first page and its
  change, the early check of the port of `measure.py`, and the tests, all 80 of which passed, among
  them both that had failed (see the changelog of 0.1.9). The code and the tests of 0.1.9 passed all
  84 tests there after 0.1.9 was published, and candidates of 0.1.10 ran the tests and every page of
  the review there (see the changelog of 0.1.10). The published 0.1.10 passed the steps 1 to 4
  there, and candidates of 0.1.11 found two differences of macOS that 0.1.11 corrects (see the
  changelog of 0.1.11). The published 0.1.11 passed the steps 1 to 4 there with 86 of its 90 tests
  (see the changelog of 0.1.12). Before 0.1.12 was published, its code passed 86 of its 93 tests there as the
  candidate `714fb6c`. The tests that change a folder while a call or a read runs, four
  of 0.1.11 and three of 0.1.12, have not run on a Mac: the agent does not reproduce a swap of a
  path during a running access to a file, so they are for the owner's check by hand. Open: the benchmark against the previous version
  on a quiet Mac, which the owner frees for it, and the owner's repetition of the check with the
  steps under [Checking a Mac by hand](#checking-a-mac-by-hand). What fails there comes first.
- **The spelling of an address where no check reached it.** Since 0.1.8 an address finds a file
  only in the spelling its folder holds. On Linux a folder that does not tell upper from lower case
  (casefold with `chattr +F`, vfat, exFAT, NTFS) takes the way that reads the folders, because
  the other spelling of a name leads to a file there. No such folder could be mounted on the Linux
  machine: unprivileged user namespaces are refused, and FUSE fails because the processes of the
  runner cannot gain rights (`NoNewPrivs`). So that way is run on Linux only for names without a
  letter and for links. On macOS the check relies on `realpath` giving the name the folder holds,
  which Apple's source does with `getattrlist` where the file system answers it. A file system of
  the Mac that does not, and a file system that ignores the form of accented letters but not
  case, were not tried.
- **An address through a link reads the folders on its way.** Through a link to a folder of 1,000
  files a request took 0.32 to 0.33 ms longer in the measurement of 0.1.8 (`research/2026-12-01-spelling`).
  Reading only the folders whose spelling the canonical path cannot show would save most of it.
- **Every request opens the served folder.** Since 0.1.12 the source of a page and a delivered file
  are read relative to the served folder, which every request opens by its canonical path: one
  `openat`, one `close` and one `lseek` more than in 0.1.11, and 6 to 16 µs more for the fastest
  request of a prepared page in the benchmark (`BENCHMARKS.md`, 0.1.12). Keeping the descriptor open
  for the life of the server, and opening it again only when the canonical path changes, would save
  the call; how a folder renamed while the server runs is then answered has to be decided first.
- **Processor features and the library for Miri.** The prepared library reports every feature of
  the processor that the target does not enable at compile time as missing, and
  `mem::uninitialized` does not fill the memory with `0x01` (see the changelog of 0.1.10). Answering
  `is_x86_feature_detected!` and `is_aarch64_feature_detected!` like the processor needs the vector
  operations of those features in the interpreter first. `std::alloc::handle_alloc_error` ends with
  501 at `__rust_alloc_error_handler`, where a native program prints its message and aborts.
- **The rest of the file calls.** 0.1.11 answers changing the working folder and the times of a
  file. Not answered yet: the owner of a file (`chown`), `copy_file_range` and `sendfile` with
  positions of their own, which the standard library does not pass, and setting the creation time
  of a file on Linux. `fs::copy` on macOS copies no extended attributes.
- **`move` of the interface can replace a file** that appears at its new path between the check and
  the rename. The standard library has no rename that refuses to replace, and `renameat2` with
  `RENAME_NOREPLACE` on Linux or `renamex_np` with `RENAME_EXCL` on macOS would need `unsafe`. The
  file lies inside the served folder.
- **A range of ports for the tests.** The tests take free ports from the system (port 0). A checker
  whose rules allow only a range of ports, as the agent "Rusterpret Debugger" on the Linux machine,
  cannot run the tests that need a gate or a server. Reading a range from the environment would let
  it.
- **A file whose path changed between the check and the delivery answers 404,** also when the new
  path leads to a file inside the served folder, because the delivery opens the canonical path
  without following a link. Following it with `Walk` would deliver it, at the cost of a walk for
  every file.
- **A file system that names no open folder.** A change of permissions, a folder with a mode,
  links and every path through a link need `/proc/self/fd` or `/.vol` and end with 501 without
  them, and the operations of the interface do not read or write through a link there (500). On a Mac only the APFS volume of the MacBook was tried; a volume of another file system,
  such as exFAT or a network share, was not.
- **A chain of links on macOS** is followed up to 40 links, the limit of Linux, where the kernel of
  macOS stops after 32. Read in its headers, not run.
- **A listing on macOS goes through `/.vol`.** There is no `/proc/self/fd` on macOS, and
  `/dev/fd/<n>` of a folder answers `NotADirectory` there. Since 0.1.10 a folder is listed through
  `/.vol/<device>/<inode>`, which the APFS volume of the MacBook answered. On a file system that
  does not answer it a folder is listed by its path, and a listing whose path no longer leads to
  the open folder ends with 501. Not tried: a volume of another file system on a Mac.
- **A wait for a lock tries again every 1 to 16 ms.** The standard library has no wait for a lock
  with a limit, and a thread blocked in `flock` cannot be stopped without `unsafe`. A released lock
  may be taken up to 16 ms later than natively, and the wait does not show in `/proc/locks`.
- `close` of the descriptors 0, 1 and 2 answers "bad file descriptor", where a native program closes
  the stream. The standard library never does this.
- **`Option` around other types than `&str`,** and `multipart/form-data` with files, once a page
  needs them.
- **The proof for the series 0.2.x, data and memory.** A catalogue like the one for arithmetic:
  nested fields read and written, partial moves, reborrows, alignment, zero-sized types, cleanup
  across several calls and the order of destructors, each compared with native Rust. And the
  compiler's own files for these subjects, run as `tests/suite/numbers-arithmetic` is.
- **Read the prepared library once when the server starts.** A preparation is 0.5 to 3.7 ms slower
  when the analysis processes were the first to touch the library in the page cache, and as fast
  as with a freshly written library when its files were read once from start to end before
  (`BENCHMARKS.md`, 0.1.0). The server does not do that yet. It has to happen before the first
  analysis process starts, and its cost at a cold start has to be measured.
- Four of the compiler's files for arithmetic do not end like the native programs: two start
  threads, one uses `f16` and `f128`, one the fast-math intrinsics. They are listed in
  `Suite::DIFFERENT` in `tests/acceptance.rs`, and each entry is to be removed when its reason is.
  The regular test runs every seventh file, so only the deep run notices an entry whose reason is
  gone.
- **The first request after an edit is too slow for larger pages.** Since 0.1.4 it takes 6.3 to
  6.6 ms for a 7-line page and 8 ms for 59 lines, which meets the first target of 15 ms. It takes
  25 ms for the acceptance example with its module and 36 ms for a program of 196 lines. Library
  functions are kept and sent once now. What remains is the compiler's own analysis and the
  translation of every function that carries a type of the page. Next: measure the two parts for
  the 196-line program, and keep the functions of the page that an edit did not touch.
- **Every page gets its own copy of the kept library functions.** The analysis process keeps the
  functions of every page apart, so the first preparation of every page sends all of them, and
  the server holds one copy per page: about 3 MiB for each of 24 pages (`BENCHMARKS.md`, 0.1.4).
  One stock per analysis process for all pages, with the page's own functions apart, would let
  the server hold one copy per analysis process.
- **The first preparation of an analysis process is 1.6 to 3.8 ms slower than in 0.1.0** when the
  request comes 0.2 seconds or more after the start, because the compiler is no longer warmed by
  the translation at the start. An analysis process could prepare its small page while it waits
  for its first job, if a job that arrives in between does not have to wait for that.
- **Two builds of one interpreter differ by 1 to 3 percent, and single runs by more.** In the
  measurement of 0.1.1 one of three runs of `integers.rs` and of `math.rs` took 9 to 12 percent
  longer than with the installed 0.1.0. In the two series of 0.1.2 that did not happen again,
  but `fib(27)` was 1 to 3 percent slower in one build and not in the other, and each series
  showed other pages above the older version. The interpreter did not change in either version.
  Next: run the benchmark several times against two builds of one source, and against one build
  started several times, to see whether the placement of a build or of a process is what
  differs, and whether the loop of the interpreter can be laid out the same in every build.
  In 0.1.6 the source of 0.1.5 built in a checkout was 2.6 to 4.0 percent slower for `math.rs`
  than the same source installed with `cargo install`, and `math.rs`, `integers.rs` and
  `system.rs` were 0.8 to 7.1 percent slower than in 0.1.5 without opening a file. Moving the code
  for files out of the host function made it slower (`BENCHMARKS.md`, 0.1.6).
- **The process start of 0.1.6 lies about 0.46 ms higher in the benchmark** and not when the
  programs are started side by side. The benchmark creates a folder and writes the source before
  every start and starts 20 times in a row. Find out which of these steps differs.
- **An analysis process had two sizes in the measurement of 0.1.1.** With one client it had about
  122 or about 140 MiB at the readings of `endurance`, in one run both, where 0.1.0 stayed at
  126.5 MiB. In the measurement of 0.1.2 it stayed at 123 MiB in every run, with the same code
  in the analysis process. It does not grow. The log of the server showed in 0.1.2 how small
  lasting allocations hold memory (see the changelog), and the same may happen here.
- **A start that waits for the preparation of another process waits without a limit and says
  nothing.** `Library::build` takes an exclusive lock on the file `lock` of the cache folder before
  it prepares the standard library, and checks for `ready` again once it has the lock, so two
  processes never prepare at the same time, and a second one takes over only what a first one that
  ended left undone. While it waits for the lock it has no limit of time and writes no line to its
  log: the note that the standard library is being prepared comes after the lock. A `cargo` that
  hangs therefore holds up every later start, as it holds up a single one. Read in the code, not
  run. Codex 0.174.0 ends the first process when neither `server/discover` nor the `initialize` it
  falls back to is answered within about 15 s, and starts a second one. On the Mac, with an empty
  cache, the first one had finished the preparation by then; in the model that held back every
  answer for 15 s from the first message of the client, with a prepared cache, the tools came over
  the second connection (`research/2026-12-04-clients/`). What two preparations at the same time
  do was not run, and no document claims it.
- **Pruning the seeds can remove the draft of another process.** `Stock::store` writes a seed to a
  draft named with its process number and renames it, and keeps the newest three files whose names
  start with `seed-`. The drafts of other processes have that prefix too, so one can be removed
  before it is renamed. That process then keeps no seed, and a later start computes it again.
  Nothing wrong is read, because a seed is checked against its mark when it is loaded.
- **Old folders in the cache folder.** Every version prepares a standard library of its own, 100 MB,
  and never removes the folder of an older version. Decide whether a version removes the folders
  it can no longer use.
- **The priority of 2026-12-04: an agent drives Rusterpret through the interface** (see
  [Priority of 2026-12-04](#priority-of-2026-12-04-an-agent-drives-rusterpret-through-the-interface)).
  Open for it: a run of an assistant on Linux, and the notifications (below). Done: the
  acceptance of the first external crate through the interface (a test since 0.1.15), the
  warnings and the diagnostics as data and the types of the parameters of a page before a first
  501 (0.1.16).
- **A name with a dot left by a hard link when the server ends.** When the server is killed between
  the two links of `Files::hard_link`, its name `.rusterpret-link-…` stays in the folder; a link
  with `..` is never among them, because the source was checked before. Read, not checked.
- **What 0.1.16 leaves open around the diagnostics as data.** What the browser shows of a
  warning is not decided. The findings of a page that compiles but goes beyond what the interpreter
  runs (501, with line and column) are text only, not data. Rusterpret names types in a diagnostic
  with their full paths where `rustc` shortens them; shortening them would change the text of
  0.1.15, so it waits for a decision. The source of a dependency from a directory source of cargo is
  named `<outside>`, not by its package.
- **Clippy is not decided.** On 2026-12-03 the debugger proposed its lints as further hints. It
  is a second run of the compiler front end in a process of its own, with the arguments, the
  root, the target and the library of the page, and what it costs in time, processor and memory
  for a page of Rusterpret is not measured. Whether it becomes part of the product is for the
  owner to decide. The trial the debugger proposed: on the same quiet machine, three series of
  300 changes of the 7-line page and 5,000 requests of the prepared page, with and without the
  lints, and a known warning that is added, removed and moved into a module. Proposed limits: the
  p95 of the answer after a change at most 10 percent above a base measured freshly, the warning
  there within 500 ms at p95, and no message about replaced source. The developer asked for the
  same series on the MacBook as well.
- **Commands of the interpreter that adapt to the program: looked at, not begun.** On 2026-12-03
  the debugger compared rustc, Clippy, rust-analyzer and the specialising interpreter of CPython
  (PEP 659) with the code of 0.1.10, reading only. For Rusterpret: the types are known before the
  run, so counting at run time to discover them buys little. Two commands that often follow each
  other, joined into one when MIR is translated, are the first thing to measure, and a cache at a
  call through a trait object the second. This falls under [Speed targets](#speed-targets): a
  profile first, the values before and after, the same semantic tests, and no generation of
  machine code. The proposed trial: `tests/programs/fib.rs`, whose request for `fib(27)` took
  33.47 to 33.78 ms in the median in 0.1.11, against 0.608 to 0.650 ms natively inside the test
  process, which has no HTTP and no check of the cache (`BENCHMARKS.md`); one pair of commands
  that a profile found; at least 10 percent less in that median and no higher p95 for the 7-line
  page; and any difference in a result, in the limit of steps, in an overflow, in the place or
  the kind of a panic or in the order of destructors ends it. The series of 2026-11-30 have no
  row for the speed of the interpreter. The replaced series of 2026-11-28 had one, 0.9.x.
- **MCP was tried with two assistants on a Mac, not on Linux.** Besides its own tests in both
  generations of the protocol and the official TypeScript client, which speaks `2025-11-25`, Codex
  CLI 0.172.0 and 0.174.0 and Claude Code 2.1.336 drove the server on 2026-12-04
  (`research/2026-12-04-clients/`). Claude Code and Codex 0.174.0 open with `server/discover` of
  the revision `2026-07-28` and send `initialize` as well when no answer comes; the messages of
  Claude Code 2.1.332 on the Linux machine name `2026-07-28` in their `_meta`. Codex 0.172.0 opened
  with `initialize` of `2025-06-18`. On Linux no client has run with a login.
- **The MCP server sends no notifications.** It does not tell a client that a file or the list of
  files changed, and `subscriptions/listen` and `resources/subscribe` are not there. A client asks
  again. Telling it needs a watch on the folder, which the program does not have.
- **Long lists of the interface are cut.** `pages` and the resources of MCP list at most 5,000
  files and say when there are more. There is no cursor to ask for the rest.
- **A call of one of the 148 functions with `cfg_attr(miri, track_caller)` through a trait object
  or a pointer to a closure** was not run. The caller of a virtual call decides by the method of the
  trait, the body by the method of the implementation, and none of the declarations of a trait in
  the pinned library has that attribute; this is read, not run.
- **The prepared library is not checked against the sources it came from.** Its folder is named
  after the version of Rusterpret, the recipe, the toolchain and the target, and the commit of the
  compiler is bound because the program loads `librustc_driver-<hash>.so` of that toolchain. Sources
  of `rust-src` changed under the same name are not seen. A walk over its 3,730 files with their
  sizes and times took 1.66 s cold and 0.02 s warm on the Linux machine, too much for every start.
- **The deep run of the pages of the review takes 17 minutes**, because the tests run the
  program without optimisation and 27 of the comparisons end at the limit of 100,000,000 steps.
  Decide whether the deep run should use a release build of the program.
- **A `println!` costs about 2,100 steps.** 60,000 lines end a request at the limit of steps.
  Look at where the steps go: the formatting, the line buffer, the lock.
- **What the review of 0.1.3 reached and is still answered with 501:** `Condvar` and `Barrier`
  until 0.1.47 (the system call `futex`; from 0.1.47 its row names the seven sizes of its
  arguments, and the further ones are read only after the branch on the operation),
  `available_parallelism` until 0.1.48, which asks the system for the processors of the process
  (`sched_getaffinity`) and, prepared for Miri, does not see the quota of a cgroup (from 0.1.48
  on Linux the answer is a mask of one processor, so it counts 1, as a native program does
  under `taskset -c 0`; a size of the mask of 0 or not a multiple of 8 is `EINVAL`, another
  process than the own is 501), standard input, and the vector
  operations that are not in `Scope::vector`.
- **The crate of a page is called `rusterpret_source`.** `type_name` and `module_path!` show
  it. Naming the crate after the file would show what a native build shows, but a file called
  `std.rs` or one whose name is no identifier needs a rule first.
- **The differences a comparison has to leave out.** The number of the thread in a panic
  message is the process number of the server, and the note about `RUST_BACKTRACE` is not
  printed. `Process::told` in the tests removes the number from both outputs, and
  `Process::heard` removes the note from the native output as well, the first one after the
  report of a panic, where the default hook writes it. A line of the page that reads like the
  note is compared.
- **Output in the buffer is lost when the interpreter stops a page.** After a limit or an
  unsupported call the cleanup of the library does not run, because the program is in a state
  the library did not leave by itself. Decide whether the buffer can be written out safely.
- **An analysis has a limit of time and none of memory.** Source that makes the compiler build
  huge types or expand macros without end is stopped after the limit of the analysis, and until
  then the analysis process may take as much memory as the system gives it. Through the interface
  a program can send such source.
- **The fuzz target `message` runs no page.** A fuzz program cannot start an analysis process, so
  `describe`, `run`, `evaluate` and `get` for a page end there with the answer of a failed start.
  What comes after the analysis is reached by the tests only.
- **macOS has no automatic run.** It is checked by hand (see the first item). The deep runs
  interpret the standard library of macOS on Linux: that runs the code of the library for macOS,
  but neither the server nor the interpreter on macOS.
- Decide what to do about Windows. The tests for a killed analysis process use `pkill` and signals.
- The first automatic run of `full` (2026-12-27); CI and an automatic run on macOS.
- Decide whether the program's own messages should follow the six languages of the documents.
- Every `.rs` file of a folder is a page, a module file too. Decide whether module files should be
  hidden from addresses.
- The browser check of the README (open the address, edit, reload) has not been repeated since
  0.0.1: the browser of the Linux machine may not open local addresses.

### The language: what is proven and what is open

The goal is ordinary Rust: a function with its own data types, modules and library code is taken
over unchanged and answers after a save and a reload. The scope is the Rust reference for edition
2024, the pinned compiler and the standard library of the platform.

Proven by tests that compare with native Rust (`tests/programs/`, `examples/vorgaenge/`,
`examples/formular/`, `tests/suite/`):

- integer types including `isize`, `u128` and `i128`, floats, `char`, every operator, casts, overflow
  checks with the native messages
- the mathematical functions of `f64` and `f32`, bit for bit, with arithmetic, comparisons,
  conversions, output and parsing of floats (`tests/programs/math.rs`)
- the operations of the twelve integer types: bit counting, rotation, byte order, wrapping, checked,
  saturating and overflowing arithmetic, shifts, conversions, output in other bases, parsing
  (`tests/programs/integers.rs`), and `macro_rules!` inside a page
- structs, enums, `match`, references, moves, destructors in the native order
- arrays, slices, `Vec`, `String`, `Option`, `Result`, `?`, `BTreeMap`, iterators, `for`, sorting
- generics, traits, associated types and constants, trait objects, closures, function pointers
- `Rc`, `RefCell`, `Cell`, `Box`, operator overloading, `Display` and `Debug`, `format!` with options
- local modules, a shared module, a module file that appears later, nested module folders in both
  forms (`outer.rs` with `outer/inner.rs`, and `tree/mod.rs`), a page in a subfolder with a module of
  its own, `include_str!`
- patterns with `@`, slice patterns, `let else`, `while let`, `matches!`, closures passed as `Fn`,
  `FnMut` and `FnOnce`, `where` clauses, `const fn`, `VecDeque`, text functions
  (`tests/programs/details.rs`)
- `Instant` and `SystemTime` (`tests/programs/clock.rs`, and the seconds a page reads compared with
  the clock of the test). Since 0.1.7 an `Instant` follows a clock of its own that never goes back
  and can be moved back by a minute, as natively (`tests/programs/instant.rs`)
- reductions over NEON lanes, `vmaxvq` and `vminvq` for six integer types, and `is_ascii`, whose
  NEON path uses them, with the standard library of macOS on Apple Silicon interpreted on Linux
  and compared with the native run on x86_64 (`tests/programs/lanes.rs`)
- `f16` and `f128` are not supported: 17 operations on them answer 501 or the number native Rust
  calculates (`tests/programs/exotic.rs`)
- `HashMap`, `HashSet`, statics, atomics, `Mutex`, `OnceLock`, `Arc`, unions, raw pointers,
  `transmute`, `Box::into_raw`, labelled `break` and `continue` (`tests/programs/system.rs`)
- `async fn`, `.await`, a future written by hand, a waker and an executor written in the page
  (`tests/programs/waiting.rs`)
- the arithmetic of every integer type, of `f32` and `f64`, of characters and booleans on a
  catalogue of 25,456 edge cases (`tests/programs/arithmetic.rs`), and the compiler's own 70 files
  for arithmetic, of which 66 end like the native programs and four are answered with 501
- panics: `catch_unwind`, `resume_unwind`, `panic_any`, payloads of three kinds, destructors during
  unwinding in the native order, `std::thread::panicking()`, a panic inside a destructor, a hook of
  the page (`tests/programs/unwinding.rs`, `tests/programs/hook.rs`)
- function pointers made from closures, with arguments of size zero in every position,
  `Box<dyn FnOnce>` and `Box<dyn FnMut>`, `Rc` and `Arc` of trait objects and of slices, a trait
  object converted to its first and to its second supertrait, and `thread_local!` with constant
  and with computed initial values, with and without destructors (`tests/programs/pointers.rs`)
- the output of a page up to the end of its process: `print!` without a line feed, the buffer of
  standard output, a panic that leaves the page, and the destructors of thread-local values,
  compared with the same file built as a native program (`tests/programs/printing.rs`)
- `std::thread::current()` with its name and number, `std::alloc::System` with blocks of six
  sizes and alignments, and the keys of the thread library, compared in the same way
  (`tests/programs/process.rs`)
- from 0.1.47, on Linux: threads that take turns in the one machine of a request, with `spawn`,
  `Builder`, `scope`, `join`, `park`, `Mutex`, `RwLock`, `Condvar`, `Barrier`, `Once`, channels,
  atomics and thread-local values of each thread, 25 cases with four inputs compared with the
  native run where the program fixes the result (`tests/programs/threads.rs`), and four pages
  that hang natively and end as a deadlock (`tests/programs/stuck.rs`)

Open, in the order planned:

1. **One real dependency written in pure Rust.** Prepared by cargo with the same flags as the
   standard library, with build scripts and procedural macros as part of that preparation, and the
   settings of that preparation tracked for the cache.
2. **Platform input and output.** Files, directories, the environment, the clock in all its forms.
   Each is an operating system call the interpreter must make itself and name as such.
3. **Threads.** `std::thread`, with atomics and locks that are then really shared. From 0.1.47
   on Linux, one thread at a time (rows P53 to P59). From 0.1.48 `available_parallelism`
   answers 1 on Linux through `sched_getaffinity` with a mask of one processor (decision of
   the coordinator of 2026-12-29). From 0.1.48 a sleep and every wait with a limit of time run on Linux, with at most 10
   seconds of waiting in one request (row P60). Open: macOS, and a check that finds a race.
4. **The rest of `async`.** `async` closures, and a runtime from a crate once crates are supported.
5. **Foreign functions and `unsafe` with defined behaviour.** Calls into C libraries, and a check of
   pointer accesses against the allocation they belong to.
6. **More cases from the compiler's own test suite** (`tests/ui` at the pinned commit), run natively
   and interpreted. The 70 files for arithmetic are in. The folders for data and memory are next,
   as the proof of the series 0.2.x.
7. `f16`, `f128`, the fast-math intrinsics, SIMD, inline assembly, tail calls.
8. A backtrace for a panic.

The source of the compiler at the pinned commit `5f4effd579500175af844241eb179e756190f1e7` is the
reference for every interface used (`https://github.com/rust-lang/rust/archive/<commit>.tar.gz`).
