# Independent review of the candidate for 0.1.24

Candidate: `origin/dev-0.1.24` at 50f6ad9 (program and tests of 15ce4ac), on `main` eece99a.
Delta read afterwards: e5fca67. Between 50f6ad9 and e5fca67 `src` is unchanged and `tests` differs
in one line, the name of one test. The reviewer wrote none of the code and changed none of it.
Machine: towerserver, Linux x86_64, 32 threads, shared with other runs (load 2 to 6).
Compared with: 0.1.23 built from eece99a.

## Verdict

Release. D3 holds for what it promises: a page and the local libraries of a project learn no
place outside the served folder behind the interface, and nothing changed without it. Three
findings, none of them an obstacle, all of them to be said in the documents (the first two already
are in e5fca67).

## Findings

1. **A crate reads any file the user of the server can read, also the environment of the server.**
   In published versions as well: 0.1.23 answers the same. Folder `c1`.
   - Case: behind `--api`, a crate of a directory source with `include_bytes!`/`include_str!` and
     an absolute path or `..`.
   - Expected: no place outside the served folder and no secret of the server reaches a program.
   - Found, each with status 200 through `/.rusterpret/api/run`:
     `/proc/self/cmdline` gives the line of the compiler with the real cargo home, toolchain and
     cache; `/proc/<pid of the server>/environ` gives `SECRET_PROBE=geheim-4711
     RUSTERPRET_TOKEN=review-token`; `../../../credentials.toml` gives the file in the cargo home;
     `/etc/hostname` gives `towerserver`. `/proc/self/environ` holds only what C left.
   - A process number is at hand: the text of an uncaught panic names the thread,
     `thread 'main' (3570864) panicked`, as native Rust does.
   - Cause: `Shim::run` in `src/main.rs` starts the real compiler for a crate; nothing bounds what
     it reads.
   - Reach: it takes a crate whose source the attacker wrote. No way was found for a program
     behind the interface to bring one in, see "Held".
   - Recommendation: not for 0.1.24. Say that a crate is trusted (done in e5fca67) and compile
     crates inside Rusterpret with the loader (planned as 0.1.25).

2. **A crate that asks for a variable the compiler no longer gets is compiled again at every
   preparation, with every crate that depends on it.** New with C. Folder `c4`.
   - Case: `option_env!("HOME")` in a crate, two crates above it; three starts, two changes of
     `Cargo.toml` each.
   - Expected: nothing is compiled again (0.1.23: nothing after the first start).
   - Found: 3 of 3 crates at every start and every change behind the interface, none without it.
     `env!("CARGO_MANIFEST_DIR")` and `CARGO_PKG_VERSION` do not cause it.
   - Cause: the compiler writes `env-dep:HOME` without a value, cargo has the variable
     (`Crates::KEPT`) and takes the crate for stale.
   - Measured: 200 ms against 140 ms for three tiny crates. For a real crate low in a tree the
     cost is the tree above it; not measured.
   - Recommendation: document (done in 613cbeb, with the dependents), repair later.

3. **The replacement of paths confirms a guess, many in one request, and also for the cache.**
   In `printed`, in the log and in the data of a diagnostic since 0.1.23; new in 0.1.24 in the
   text of a diagnostic. `c3/out/oracle-r24.txt`, `oracle-r23.txt`.
   - Case: a page prints `P[<guess>/]`, or `compile_error!("GUESS[<guess>/]")`.
   - Found: the right cargo home comes back as `<cargo-home>/`, the right toolchain as
     `<toolchain>/`, the right cache as `<cache>/`; a wrong guess comes back as written. A page
     can print a list of candidates and read which line changed.
   - Weaker than what 0.1.23 did (the text named the path outright), and of the class the
     changelog names under "A guessed path can be confirmed", which describes only the way through
     `include_str!` (confirmed here: `c3/out/diag-r24.txt`, cases `d3-abs-…`; 0.1.23 alike). A
     relative path does the same without the name of a user, `../home/vendor/…`.
   - Recommendation: one sentence in the documents that the replacement itself confirms a guess,
     the cache included. To close it, stop replacing text a program wrote once crates are enclosed.

4. Small.
   - A mutation stays green in the whole suite (374 passed): without `veil.extend(spelled(within,
     ""))` in `Stock::veil` no test fails. The line is reached: in a module a page includes by the
     absolute path of a file of the served folder, `Location::caller()` gives `mylib/src/lib.rs`
     and `file!()` gives the absolute path (`c3/out/within.txt`). Both are the served folder, so
     nothing leaks.
   - `include_str!("<cargo-home>/vendor/<crate>/data.txt")` in a page compiles behind the
     interface and not without it. The changelog says so under "Not supported yet".

## Held

- **42 sources of a place** in a crate, a page and a local library (`c3/site/index.rs`): `file!()`,
  constants and statics, `Location::caller()` plain, `const`, through a closure, a function
  pointer, a trait object and `Option::map`; panics by `unwrap`, `expect`, index, overflow,
  division, `assert!`, `unreachable!`, `todo!`, `RefCell`; `dbg!`; `#[path]` and `include!` inside
  the crate; macros of the crate used in the page; panics inside the standard library; 20
  variables with `option_env!`; the place in hexadecimal, backwards and as a length. With nine
  spellings of the cargo home: plain, a trailing slash, a double slash, `..`, relative, through a
  link, relative through a link, with a space, an umlaut and an apostrophe, and a source named
  through a link beside a home named directly. No real cargo home, toolchain, cache or secret in
  the answers, in `printed`, in `describe`, in the log or in the output of the server, raw, in
  hexadecimal, backwards or escaped. The length case gives the length of the placeholder.
- **The loader behind a placeholder** (`Snapshot::unveiled`, `Snapshot::reached`): 30 cases through
  `evaluate` (`c3/diag.py`). Reached: files of a crate the project uses. Refused or not found:
  `..` to a file of the cargo home, `..` to a crate the project does not use, that crate by its
  placeholder, a file with a dot, a link out of the crate, a link to the neighbour crate,
  `<toolchain>/…`, `<outside>/…` for a crate below the home, a second absolute path after the
  placeholder, `#[path]` to an unused crate. An existing and a missing file outside get the same
  refusal. A read at run time is refused.
- **A crate of a source outside the cargo home** is `<outside>/outer-0.1.0`, its file is found,
  and a package missing from that source gives no message of cargo.
- **MCP, `about`, the browser's way**: the same cases through `/.rusterpret/mcp` and a `GET` hold
  no real path (`c3/out/mcp.txt`).
- **The cache per mode**: without the interface on a cache that served with it, the answers are
  those of a fresh cache; with it on a cache that served without, and again after that, no real
  path.
- **Without the interface**: 41 cases byte for byte as 0.1.23 at the same cache path, apart from
  the number of a process in the name of the `calls` folder and the name of the program; the
  output of the server is the same apart from times. 32 of 41 bodies are those of `cargo run`; the
  nine that differ are the known ones (the library's own path, a backtrace, a thread, an uncaught
  panic).
- **Ways to bring a crate in** behind the interface, all refused: a directory source inside the
  served folder ("taken from a folder of the project"), a path dependency to a folder outside,
  reading a file with a dot through the API. Git and other registries are refused by the README;
  not run here.
- **Tests**: the whole suite on 50f6ad9, 374 passed, 7 ignored, 487 s with four threads. The
  renamed test on e5fca67 passes; `cargo fmt --check` and clippy pass there.
- **Mutations by hand**, eleven, against the 58 affected tests (`mutations.txt`): nine red. Green:
  number 3, see finding 4, and number 4 (the loader knows a crate by the given spelling only),
  which changes nothing a case reaches, because both spellings give the same placeholder.

## Not checked

- macOS, and any toolchain but the pinned one.
- A cargo home with the layout of the registry of crates.io; all probes use directory sources.
- A toolchain or a cargo home inside the served folder, paths that are not UTF-8.
- `rusterpret mcp` over standard input, the playground.
- Timing as an oracle was not measured.
- `testctl.py quick` as a whole and the measurements; the suite was run directly.
- The cost of finding 2 on a real tree of crates.
- The two links of `c3` (`leak`, `sidelink`) are not in this folder; `c3/diag.py` needs them:
  `ln -s /etc/hostname home/vendor/spots-0.1.0/leak`, `ln -s ../unused-0.1.0
  home/vendor/spots-0.1.0/sidelink`.

## How to run a probe again

`c3/variant.sh <work> <label> <CARGO_HOME> <directory of the source> <program> api <port> <folder of config.toml> <sysroot>`
lays the configuration, starts the program with a cache of its own and asks 42 cases through
`probe.py`, which reports every needle it finds. `c4/again.sh` counts what is compiled again.
`mutate.py <worktree> <file>` builds the mutations.
