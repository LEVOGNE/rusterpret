# Contributing to Rusterpret

Everything you need to try Rusterpret from source, to test it and to change it. This document also
holds the test plan, the rules of the code, the decisions taken so far, the release procedure and the
open work. It is the one working document of the project. Nothing is kept outside the repository.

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
`rustc-dev`, `llvm-tools`, `rustfmt` and `clippy` (about 1 GB). Your default toolchain is not changed.

Open http://127.0.0.1:8787/ and edit `examples/calculator.rs` while the server runs.

## Run the tests

```console
$ cargo test
```

29 tests, about 5 seconds. 28 of them start the real server as a separate process on a free port and
talk to it over real HTTP. One checks the documentation and the installer.

How the results are checked: the example and the programs in `tests/programs/` are compiled natively
into the test program (as `#[path]` modules) and interpreted by Rusterpret from the same text. Both must
give the same result. Where native Rust panics with an overflow, Rusterpret must answer with an overflow
error. Expected values are never calculated by hand.

Before you open a pull request:

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
```

## Layout

| Path | Content |
| --- | --- |
| `src/main.rs` | the whole program: interpreter, translation from MIR, compiler front end, analysis processes, cache, folders and files, HTTP, command line |
| `tests/acceptance.rs` | all tests and the benchmark (ignored test `benchmark`) |
| `tests/programs/*.rs` | test programs, compiled natively and interpreted |
| `examples/calculator.rs` | the example from the README |
| `examples/site/` | the example site from the README: a Rust start page, a number page, a static page, icon and manifest |
| `research/` | records of experiments, in the repository but not in the published crate |
| `build.rs` | sets the rpath to the compiler libraries of the pinned toolchain |
| `install.sh` | the one-line installer |
| `testctl.py` | test control: decides what has to run and records what ran |
| `docs/<language>/` | README, changelog and benchmarks in German, Spanish, French, Turkish and Arabic |
| `docs/logo.png` | the logo, 512 × 512 pixels, shown at the top of every README, in the repository but not in the published crate |

## Rules of the code

- **One file per concern.** The program is one file, the tests are one file. Structure comes from
  types (`Machine`, `Lowering`, `Frontend`, `Workers`, `Workshop`, `Site`, `MediaType`, `Request`,
  `Response`, `Server`, `Cli`), not from files. No utility modules, no helper folders.
- **Everything belongs to a type.** No free functions except `main` and the test functions the test
  framework requires.
- **No comments in the code.** Names and structure carry the meaning.
- **No dependencies from crates.io** in 0.0.x. HTTP is written by hand on `std::net`.
- **No `unsafe`.** If that ever changes, Miri tests come first.
- **The interpreter is the only thing that runs user code.** The server never starts `cargo run`, a
  generated native program or Miri for it.
- **The compiler never runs inside the server process.** The analysis runs in a process of its own
  (`rusterpret --worker`), which the server starts, keeps and replaces when it fails. What crosses
  the boundary is declared with `wire!` next to the type.
- **The representation of a value follows from its type alone.** Two representations of one type
  need a test for every place that reads the value.
- **Valid Rust outside the supported part is reported, never guessed.** Every path of the translation
  that produces nothing must have reported a finding with a position first.
- **Compiler interfaces are read, not remembered.** Rusterpret uses `rustc_private`. Before writing
  against an interface, read the compiler source at exactly the pinned commit
  (`https://raw.githubusercontent.com/rust-lang/rust/<commit>/compiler/...`). A new nightly is a task of
  its own and invalidates all earlier test results.
- **Errors never end the server silently.** Catch, answer clearly, keep serving.
- **Measurements only from the release profile**, several runs, with the load of the machine noted, and
  only in `BENCHMARKS.md`.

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
```

The script is plain Python without dependencies. `uv run` is how it is run on the development machine.

### What is there

| Item | State |
| --- | --- |
| Crates | one: `rusterpret` (binary), no dependencies from crates.io |
| Features | none |
| Platforms | `aarch64-apple-darwin` (0.0.1) and `x86_64-unknown-linux-gnu` (since 0.0.2), nothing else is checked |
| Toolchain | `nightly-2026-11-14` with `rustc-dev`, `llvm-tools`, `rustfmt`, `clippy` |
| Tests | `tests/acceptance.rs`, 29 tests and the ignored benchmark |
| `unsafe` | none |
| Own synchronisation | the cache of prepared pages and the pool of analysis processes: `Mutex`, `Condvar` and `Arc` from the standard library, no atomics, no lock-free code |
| Persistence | none |

### Critical areas

| Area | Why it is critical | Checked by | Maximum age |
| --- | --- | --- | --- |
| Connection to the compiler front end | internal compiler interfaces, called many times in one process | `acceptance` (edit, diagnostic, recovery) | 7 days |
| Analysis processes and the cache of prepared pages | several requests, several processes, failures of the compiler | `acceptance` (analysis stopped at the gate, shared preparation, order of results, abort, kill, panic) | 7 days |
| Translation of MIR and interpreter | wrong results would be silent errors | `acceptance` and `random-deep` (comparison with native Rust) | 7 days |
| HTTP parser (written by hand) | processes input from outside | `acceptance` (edge cases) and `random-deep` (random requests with new seeds) | 7 days |
| Limits (steps, depth, memory) | protect the server from user code | `acceptance` | 7 days |
| Delivery of folders | decides which files leave the machine | `acceptance` (18 addresses that must answer 404, links, encodings) | 7 days |

### Areas

All areas depend on the same state: a hash over `src/`, `tests/`, `examples/`, `docs/`, `build.rs`,
`install.sh`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, the three public documents,
`rustc -vV` and `cargo -V`. With a single crate nothing finer is distinguished, on purpose.

| Area | Command | Profiles | Kind |
| --- | --- | --- | --- |
| `format` | `cargo fmt --check` | quick, nightly, full | deterministic |
| `lint` | `cargo clippy --all-targets -- -D warnings` | quick, nightly, full | deterministic |
| `acceptance` | `cargo test` | quick, nightly, full | deterministic (fixed seed) |
| `random-deep` | `cargo test --test acceptance -- like_native_rust random_requests` with `RUSTERPRET_SEED=<new>` and `RUSTERPRET_ROUNDS=20000` | nightly, full | varying, cumulative |
| `package` | `cargo package --allow-dirty --target-dir target/verify` | nightly, full | deterministic |

### Profiles

| Profile | When | What | Budget |
| --- | --- | --- | --- |
| `quick` | after every finished change | `format`, `lint`, `acceptance`. Unchanged, valid results are reused | 5 minutes |
| `quick --force` | before merging and before a release | the same areas, nothing reused | 5 minutes |
| `nightly` | at night | only what is due (changed, failed, older than the maximum age), and always `random-deep` with a new seed | 90 minutes |
| `full` | weekly and before every release | everything, nothing reused | 60 minutes |

The benchmark belongs to no profile. It runs separately and its results go to `BENCHMARKS.md`:

```console
$ cargo test --release --test acceptance benchmark -- --ignored --nocapture
```

### Changes that need more than `quick`

| Change | Run at once |
| --- | --- |
| HTTP parser (`Request`) | `quick`, then `nightly` for `random-deep` |
| Translation or interpreter (`Lowering`, `Machine`) | `quick`, then `nightly` for `random-deep` |
| `rust-toolchain.toml` or `Cargo.lock` | all earlier results are invalid (the hash changes): `full` |
| New `unsafe` | would be new in the project: set up Miri tests first |

### Recorded state

`.teststatus/status.json`, written atomically, not in git. For each area: last attempt, last success,
checked state (hash), commit (only if the working tree is clean), command, configuration, tool
versions, duration, result, log file, next due date, and for `random-deep` the seeds and the
cumulative rounds. Logs are in `.teststatus/logs/`. A lock file prevents two runs at once.

If the state is missing or damaged, all areas of the profile run.

### Report

Every run lists separately: `executed`, `reused` (explicitly taken over), `skipped` (with the reason)
and `incomplete` (failed, aborted, out of budget). An incomplete area stays due and the run ends with
an error code.

`random-deep` reports "nothing found in budget". That means nothing was found within the budget. It
does not mean the code is correct.

### Not run

| Tool | State | Reason |
| --- | --- | --- |
| Miri | not applicable | no `unsafe`. The program needs `librustc_driver`, sockets and child processes, which Miri does not run |
| cargo-fuzz | missing | not installed. `random-deep` with new seeds stands in. This is open |
| Loom | not set up | the coordination uses only `Mutex` and `Condvar`. It is tested with real requests and an analysis stopped at the gate, not with a model |
| Other platforms | not checked | one Mac and one Linux machine are available. Windows is open |

No schedule is active, neither CI nor a local timer. `nightly` and `full` only run when someone starts
them. Deep runs use the working tree, not a separate worktree. The tests change no project files, and
a result is assigned to a commit only if the working tree is clean.

### Protection against a stale program

On 2026-11-28 tests ran against a stale program. After `cargo package` in the shared target directory,
cargo reported the program as `Fresh` although the source had changed. Since then:

- `cargo package` and `cargo publish` always run with `--target-dir target/verify`.
- Every test checks, before it starts the server, that the program is not older than `src/main.rs`.
- When in doubt: `cargo clean`.

### Stopping an analysis in a test

Tests that need an analysis to be in progress do not wait for a fixed time. When the environment
variable `RUSTERPRET_GATE` holds an address, every analysis connects to it after type checking, sends
`analysis <file>` and waits for one line: `go` continues, `abort` aborts the analysis process inside
the compiler callback, `panic` panics there. `Gate` in `tests/acceptance.rs` is the other end. The
server log is the second signal: a request that joins a running preparation logs
`<file> waits for the preparation of version <n>`, and the tests read that line instead of sleeping.
Without the variable the gate does nothing.

### Found errors stay as tests

Every error that was found stays as a test. If `random-deep` fails, the seed is in the log and in the
recorded state. It becomes a fixed case in `tests/acceptance.rs`.

## Decisions so far

- The name is Rusterpret, the crate and the command are `rusterpret`.
- The toolchain is pinned to `nightly-2026-11-14` with `rustc-dev` and `llvm-tools`.
- The compiler runs in analysis processes, at most four, never in the server. A failure of the
  compiler process is answered with 503 and is not kept, so the next request tries again.
- Failures have four kinds, named in `X-Rusterpret-Error`: `diagnostic` (500), `unsupported` (501),
  `runtime` (500) and `compiler` (503).
- The address is the bare `/`. The value lives in the file (`pub fn run() -> i32`). A parameter
  `run(x: i32)` takes its value from `?x=`. `/run` is a second name for `/`.
- A folder is a website. Every `.rs` file is a page addressed without `.rs`, `index` answers for a
  folder, a program wins over an `.html` file of the same name, every other file is delivered as it
  is. `.rs` sources, names starting with a dot and anything outside the folder are never delivered.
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
- After every successful 0.0.x the version is published on GitHub and crates.io. Nothing is published
  before the owner of the project has seen and approved it.
- The repository and the owner's working folder are identical. No file of the project lives only on
  one machine.

## Release procedure

1. All six languages of README, changelog and benchmarks are up to date, and every feature in the
   working tree is described in them.
2. If the interpreter or the request path changed, the benchmark has run three times and every number
   the documents quote agrees with it.
3. `version` in `Cargo.toml`, `version` and `toolchain` in `install.sh`, and the install commands in
   the README agree with `rust-toolchain.toml`. The test checks this.
4. `examples/calculator.rs` is the example shown in the README.
5. `uv run --no-project testctl.py full` passes.
6. The owner has approved the version.
7. Commit, tag `v<version>`, push.
8. `cargo publish --target-dir target/verify`.
9. GitHub release for the tag.
10. Run the installation as a user would, outside the checkout, and start the result: the one-line
    installer from the README into an empty directory (`sh -s -- --root <directory>`). If `install.sh`
    changed, also run it as on a machine without Rust:
    `env -i HOME=<empty directory> PATH=/usr/bin:/bin:/usr/sbin:/sbin SHELL=<shell> sh install.sh`,
    with `/bin/zsh` on macOS and `/bin/bash` on Linux.
    Record the result in the changelog, in all six languages.

A published version can never be replaced. Steps 1 to 6 exist because of that.

## Open work

- Run 0.0.2 on a Mac: the tests, the benchmark and the installer. 0.0.2 was built and checked on Linux
  only.
- Decide what to do about Windows. The tests for a killed analysis process use `pkill` and signals.
- An analysis that never ends is not stopped. Decide on a time limit for the analysis.
- Measure the memory of the analysis process over many preparations.
- Install `cargo-fuzz` and fuzz the HTTP parser.
- Set up a schedule for `nightly` and `full`, or CI.
- Decide whether the program's own messages should follow the six languages of the documents.
- In a folder, a page whose `run` takes `x` answers a missing `x` with the example `/?x=7` instead of
  its own address (for `/double` it should say `/double?x=7`). Found on 2026-11-28 while checking the
  example site.

### The next version: the language

The goal of the next version is ordinary Rust: a function with its own data types, modules and
library code is taken over unchanged and answers after a save and a reload. The plan, in the order of
its dependencies. Nothing of it is in the code yet, apart from what is marked as tried.

1. **A new interpreter core.** The analysis process translates monomorphic MIR, starting from `run`,
   into instructions that work on bytes: the layouts come from the compiler (`layout_of`), memory is
   one flat block per request with a null page, constants and statics, a stack and a heap, and a
   pointer is an offset into it. This replaces the typed values of 0.0.1 and with them the question
   of one type with two representations. First the everyday operations (`/`, `%`, unary `-`, `!`, all
   integer types, `char`, floats, casts), then structs, enums, `match`, references, moves and drop
   glue, then arrays, slices, generics, trait calls and closures.
2. **Library code from the library's own MIR.** The shipped standard library carries MIR only for
   generic and inline functions. Tried on 2026-11-28: with the component `rust-src`,
   `cargo check --release -Zbuild-std=std,panic_unwind` and `RUSTFLAGS="-Zalways-encode-mir --cfg miri"`
   build a standard library with complete MIR in 15 seconds on the Linux test machine. `rust-src`
   brings the sources of its dependencies along, but the build failed with `--offline`. The analysis
   would then run with `--sysroot` on that library, and `Vec`, `String`, `Option`, `Result`, iterators
   and `format!` run as the library wrote them, not as copies made by hand. This build happens when
   the server starts or is installed, never during a request. `--cfg miri` makes the library avoid
   processor-specific code. Operations the interpreter must provide itself (allocation, panics,
   intrinsics, calls into the operating system) are listed and compared with native Rust one by one.
3. **Several files.** Local modules, with every file the compiler read or looked for recorded for
   the page, so that an edit of a shared module prepares all pages that use it again, and so does a
   module file that was missing and now exists. Then one real dependency written in pure Rust,
   prepared by cargo without machine code where possible, with build scripts and procedural macros
   as part of that preparation.
4. **The first practical acceptance.** `/vorgaenge?status=offen` with three records and a filter
   function in a second module that is also tested natively, an edit of a record while the server
   runs, a type error and its correction. For it `run` takes its parameters from the query by name.
5. **The rest of the language**, derived from the Rust reference for edition 2024, the pinned
   compiler and the standard library of the platform: `async`/`await`, threads and atomics, `unsafe`
   with defined behaviour, platform input and output, foreign functions. What is proven and what is
   open is recorded here. Cases from the compiler's own test suite are run natively and interpreted.

The source of the compiler at the pinned commit `5f4effd579500175af844241eb179e756190f1e7` is the
reference for every interface used (`https://github.com/rust-lang/rust/archive/<commit>.tar.gz`).
