# Changelog

**English** · [Deutsch](docs/de/CHANGELOG.md) · [Español](docs/es/CHANGELOG.md) · [Français](docs/fr/CHANGELOG.md) · [Türkçe](docs/tr/CHANGELOG.md) · [العربية](docs/ar/CHANGELOG.md)

The development memory of Rusterpret. It records what each version contains and also why it is built
the way it is: decisions with their reasons, security measures, mistakes made on the way and what was
learned from them. Newest version first. Dates are `YYYY-MM-DD`.

Measurements belong in [`BENCHMARKS.md`](BENCHMARKS.md).

---

## Next version (not published)

### A logo

Rusterpret has a logo: a red gear around the letter R, with a terminal prompt inside the letter. The
file is `docs/logo.png`, 512 × 512 pixels with a transparent background, and it stands at the top of
the README in all six languages. GitHub shows it from the repository. crates.io has no logo of its own
for a crate: it shows the README of a published version and loads the picture from the repository.
The page of 0.0.2 is fixed, so the logo appears there with the next published version.

---

## 0.0.2 (2026-11-28)

0.0.2 makes the path of 0.0.1 correct and reliable. It fixes a wrong answer, lets pages be prepared
independently of each other and moves the compiler into a process of its own, so that a failing
compiler no longer ends the server. The supported part of the language is the same as in 0.0.1. The
work on the language itself is the next version.

0.0.2 was developed and tested on Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04). 0.0.1 had only
been run on one Mac, and 0.0.2 has not been run on a Mac yet.

### A pair of a number and a flag has one representation

A review of 0.0.1 named a concrete suspicion: the interpreter might confuse an ordinary tuple of type
`(i32, bool)` with the internal result of a checked calculation. The suspicion was right. This program
is valid Rust and returns `21` for `x = 21` when it is compiled natively:

```rust
fn wert(paar: (i32, bool)) -> i32 {
    paar.0
}

pub fn run(x: i32) -> i32 {
    wert((x, true))
}
```

Rusterpret 0.0.1 answered `/?x=21` with HTTP 500:

```console
$ curl 'http://127.0.0.1:8787/?x=21'
rusterpret: runtime error in `wert`: internal interpreter error: result read from a non-checked local
```

**Cause.** In MIR a checked `+`, `-` or `*` has the type `(i32, bool)`: the result and the overflow
flag. The interpreter kept such a value in a compact form of its own and every other tuple as a group
on its heap. The translation decided from the type alone how a field is read, so `paar.0` on a
`(i32, bool)` always expected the compact form, while `(x, true)` had built a group. One type had two
representations and the reader knew only one of them.

**Fix.** The type decides the representation and nothing else does. Every `(i32, bool)` is the compact
pair, whether a calculation or an ordinary tuple expression produced it. The names in the code follow:
the value is a `Pair`, its fields are read as `Number` and `Flag`.

**Test.** The program above is `tests/programs/pair.rs`, unchanged, compiled natively and interpreted.
Three more programs cover the second field with `true`, `false` and a computed flag across a function
boundary, a real checked `x + 1` next to an ordinary pair (it overflows at `i32::MAX` natively and in
Rusterpret), and pairs as a local variable, as a copy, as a return value, behind a reference and nested
in another tuple. The test failed before the fix and passes after it. No test of 0.0.1 contained a
tuple of type `(i32, bool)`.

### Pages no longer wait for each other

In 0.0.1 one lock protected the whole cache, and it was held while the compiler analysed a file. While
`a.rs` was being analysed, a request for the already prepared `b.rs` had to wait.

- **Each page has its own slot.** The lock of the whole cache is held only to find the slot. The lock
  of a slot is held only to read the file and compare it. No lock is held during the analysis.
- **Requests for the same new content share one preparation.** A request that finds its content
  already being prepared waits for that preparation and gets its result. Such an answer carries
  `X-Rusterpret-Prepared: shared`, and the log names the version the request waits for.
- **An older result never replaces a newer one.** Every preparation gets its number at the moment the
  file is read, under the lock of its page. A finished preparation is kept only if its number is
  higher than the number of the one that is kept. An older preparation that finishes late still
  answers the requests that wait for it, and changes nothing else.

**How it is tested.** A fixed waiting time would prove nothing, so the tests stop the analysis at an
exact point. When the environment variable `RUSTERPRET_GATE` holds an address, every analysis connects
to it after type checking, says which page it analyses and waits for the answer. The test is the other
end: it knows that `a.rs` is inside the compiler, sends real requests to `b.rs`, a static file, a
missing page and a third page that needs its own analysis, and only then lets `a.rs` continue. The
order test holds an older preparation, lets a newer one finish and releases the older one last. With
the comparison of the numbers removed that test fails, which was tried once. The gate exists for the
tests and does nothing when the variable is not set.

### The compiler runs in a process of its own

0.0.1 ran the compiler inside the server process and caught its panics with `catch_unwind`. That
catches only panics that unwind the stack. An abort, a stack overflow, a failed allocation or a signal
would have ended the whole server.

The analysis now runs in a separate, long-lived process: the same program, started by the server with
`--worker`. The server sends the name and the content of a file and receives either the translated
program or a report. One analysis process is started together with the server, more are started when
several pages are analysed at the same time, at most four. The interpreter stays in the server
process, so a request for a prepared page never touches the analysis process.

What is proven by tests, each with real requests:

| What happens during the analysis | Answer to the waiting request | Afterwards |
| --- | --- | --- |
| The compiler reports an error in the file | 500 with the diagnostic, `X-Rusterpret-Error: diagnostic` | the answer is kept until the file changes |
| The file is valid Rust outside the supported part | 501 with position and construct, `X-Rusterpret-Error: unsupported` | the answer is kept until the file changes |
| The compiler panics and unwinds | 503, `X-Rusterpret-Error: compiler` | that process is retired, the next request starts a new one and is served |
| The analysis process aborts inside the compiler (`abort`, signal 6) | 503 with the exit status, `X-Rusterpret-Error: compiler` | the next request starts a new process and is served |
| The analysis process is killed from outside (signal 9) | 503 with the exit status, `X-Rusterpret-Error: compiler` | the next request starts a new process and is served |
| The analysis process dies while it is idle | at most one request gets the 503 | the next request is served |
| The program fails while it runs (overflow, a limit) | 500 with function and cause, `X-Rusterpret-Error: runtime` | nothing to repair, the prepared program is kept |

Prepared pages keep answering through all of this. A failure of the compiler process is not kept: the
same content is analysed again by the next request, because the failure may have had nothing to do
with the file.

**Not guaranteed.** An analysis that never ends is not stopped. The request that started it waits, and
so do requests for the same content. Other pages are served. A fault inside the interpreter itself
would end the thread of that one request without an answer. The limits for steps, call depth and
memory exist so that a program cannot cause that.

**The cost, measured.** On the Linux test machine the first request after an edit of the 7-line
program took 6.1 to 6.3 ms (median of 300, three runs) with the compiler inside the server, and 4.7 to
4.9 ms with the separate process. Sending the file and receiving the program costs less than what is
saved by analysing on a thread that stays, instead of on a new thread for every connection. The very
first request after the server started became slower, 13.2 to 14.0 ms instead of 8.4 to 8.6 ms,
because the analysis process is still loading the compiler library at that moment. All numbers are in
[`BENCHMARKS.md`](BENCHMARKS.md).

### The installer on Linux

0.0.1 was installed on a Mac only, and the installer knew one thing about the system: on macOS it
stops before any download when the Command Line Tools of Xcode are missing, because without them
nothing can be linked. On Linux the same problem has another name. Rust links with the C compiler
`cc`, and a fresh system does not always have one. The build would then fail after the download of
the toolchain. The installer now checks for `cc` on Linux first and names the package to install.
The toolchain needs 1.4 GB on Linux and 1.0 GB on macOS, and the installer and the README say so.

### Verification of 0.0.2

- 29 tests in `tests/acceptance.rs`, all on Linux. 28 of them run against the real server over real
  HTTP, one keeps the six languages and the installer in step. Six tests are new: pairs compared
  with native Rust, a prepared page that answers while another page is in the compiler, one shared
  preparation for several requests, an older preparation that finishes after a newer one, the three
  ways an analysis process can fail, and an analysis process killed while idle.
- The three kinds of failure that are kept or answered at once (`diagnostic`, `unsupported`,
  `runtime`) are checked by their header in the tests that already existed for them.
- `uv run --no-project testctl.py full` passed on the final code: format, lint, the tests, the deep
  random run with a new seed (20,000 rounds each for the comparison with native Rust and for random
  requests, nothing found in that budget) and `cargo package`.
- The benchmark ran three times on the final code. Every number the documents quote for 0.0.2 comes
  from those runs.
- Every command of the table "What was actually run" in the README was run on the Linux machine,
  with the packaged crate installed outside the checkout. One line was not repeated: opening a page
  in a browser. The browser of that machine may not open local addresses.
- Not run: anything on macOS, and anything on Windows.

### Publication of 0.0.2

Published on 2026-11-28 after the owner's approval: the commit `c424a05` with the tag `v0.0.2` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.0.2 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a new user runs it, outside the checkout, on Linux:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.0.2 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 2.9 seconds, the build 2.4 seconds. The installed command served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. It also served `examples/site/`: the start page with `21 doubled is 42.`, and `42` for `/double?x=21`.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain (1.4 GB), which rustup made the default, then `rusterpret` 0.0.2. 21 seconds in total, 2.5 seconds for the build. The installer of rustup reported that the home directory was not the one of the user, which is exactly what the simulation does, and went on. A new bash in that home directory found `rusterpret`, and `hello.rs` answered `42`, then `48`.
- Before the release the installer was also run with no C compiler in its path. It stopped before any download and named the package to install.
- A fresh clone of the repository passed `cargo test` with 29 tests.

Nothing on the machine was replaced. The same check on a Mac is open.

### Known limits of 0.0.2

- The language is the one of 0.0.1. Everything in "Known limits" of 0.0.1 below still holds.
- An analysis that never ends is not stopped.
- Each analysis process holds the compiler in memory. One reading showed 198 MiB for one process, and
  up to four can exist. Whether a process grows over many preparations is not measured.
- A page whose `run` takes `x` names the example `/?x=7` when `x` is missing, also when the page has
  another address, such as `/double`.

### Mistakes and what they taught in 0.0.2

- **One type, two representations.** The pair error above came from an optimisation: a compact value
  for the result of checked arithmetic, next to the general tuple. Rule: the representation of a value
  follows from its type alone. Where two representations of one type seem useful, every place that
  reads the value must be shown to accept both, by a test.
- **A test waited for an analysis that never started.** The first version of the test
  for a failing compiler process restored the same file content between its rounds. The server
  rightly reused the kept result, no analysis started, and the test waited for one. Rule: a test that
  needs a fresh preparation must change the content, because the cache works by content.
- **A command that ends processes by their command line ended the shell that ran it.** While the
  release was checked, a leftover server was to be ended with `pkill -f` and a part of its path. The
  shell that ran the command carried the same text in its own command line and was ended too. Rule:
  end a process by its number, which is known from the moment it was started.
- **A background command hid the process it started.** The check for `hello.rs` started the server
  at the end of a chain of commands joined with `&&` and put the whole chain into the background.
  The number the shell gave back belonged to the chain, not to the server. The server stayed alive
  on its port, the next check could not open the port, and its requests were answered by the old
  server with the old file. The answers looked plausible and were wrong. Rule: put the server alone
  into the background, and let every check read the first line of the server log to see which file
  it serves.

## 0.0.1 (2026-11-28)

The first complete path: a real `.rs` file goes through the Rust compiler front end, becomes MIR, is
translated into Rusterpret's own instructions, is executed by Rusterpret's own interpreter and answers
over HTTP. The file can be edited while the server runs. A folder of such files is a small website:
pages written in Rust that answer with HTML, next to ordinary files.

The name joins Rust and interpret. Before the choice, crates.io and GitHub were checked: `rusti`,
`irust` and `rustint` are taken, `rusterpret` was free on both.

### Pages and sites

- `rusterpret serve <folder>` serves a folder as a website. Every `.rs` file is a page: `/` is
  `index.rs`, `/about` is `about.rs`, `/blog/` is `blog/index.rs`. Where there is no `.rs` file, the
  `.html` file of the same name answers. Every other file is delivered as it is, with a content type
  that follows its extension. Without a target the current folder is served, and the word `serve` may
  be left out.
- `run` may return `String` or `&str`. The text is sent as `text/html; charset=utf-8`, so a page
  written in Rust answers with HTML. An `i32` is still sent as plain text.
- The supported language grew by text and what pages need: `&str` and `String`, `String::new`,
  `String::from`, `push_str`, `as_str`, `clone`, `to_owned`, `to_string` on `i32`, `bool` and text,
  `+ &str`, `==` and `!=` on text, `format!` with `{}`, named (`{x}`) and numbered (`{0}`) arguments
  and `{{ }}`, tuples, references to local variables and `*`.
- Each page is prepared and cached on its own. An edit of one page leaves the others untouched.
- `examples/site/` is a small site: a start page in Rust built with `format!`, a page that returns a
  number, a static HTML page, an icon and a web manifest.

**The address names the page, not the file.** `/about`, not `/about.rs`. A `.rs` file is never
delivered as a file, in no spelling (`.RS`, `.r%73`), so the source of a page cannot be read through
the server. The 404 for `/about.rs` names the right address.

**A program wins over an HTML file of the same name.** Both exist for a while when a static page
becomes a Rust page. The answer then carries `X-Rusterpret-Hidden` with the hidden file, and the log
says which file takes precedence, so the shadowing is visible.

**Only what lies visibly inside the folder is delivered.** Every path is decoded, resolved with
`canonicalize` and must still lie inside the folder. Names that start with a dot (`.env`, `.git`) are
refused at every level, as are backslashes and NUL bytes. A symbolic link that leads out of the folder
or to a `.rs` file is not followed.

**A folder address without a slash is redirected.** `/blog` answers 301 to `/blog/`, with the query
kept, so that relative links inside `blog/index.html` stay inside the folder.

**Files are streamed.** A file is sent from its open handle with its length and is not read into
memory first. A test sends a file of 24 MiB.

**HTML gets its own content security policy.** Text from a page and `.html` files are sent with
`default-src 'self'; frame-ancestors 'none'`: a page may load styles, scripts and images from the same
server and nothing else, and no other site can frame it. Every other answer keeps `default-src 'none'`.

**`format!` is read from the compiler's own template.** At the pinned commit `format!` becomes a call
of `Arguments::new` with a byte-encoded template: pieces of literal text with their length (one byte up
to 127, two bytes beyond), markers for the next argument and for an argument by number, and an end
byte. Rusterpret decodes that template once while the file is prepared and fills it in at run time.
Everything else (`{:?}`, `{:x}`, width, precision, alignment) is reported with its position.

**Text has a memory limit.** Text and tuples of one request count against 64 MiB, plus a fixed cost per
piece. A page that doubles a text in an endless loop ends with
`memory limit of 64 MiB for text and tuples exceeded`, and the server stays available.

### Installation in one command

The README asked for two commands: Rust's own installer, then Rusterpret's. The owner asked for a single line. `install.sh` now does both:

- If `rustup` is missing, the script runs the official installer from rustup.rs unattended: `sh -s -- -y --default-toolchain none`. Without a default toolchain only the pinned nightly is downloaded, not an additional stable one. rustup adds `~/.cargo/bin` to the PATH of new terminals, as it always does. rustup's default profile is left alone.
- On macOS the script first checks `xcode-select -p`. Every Rust program needs the system linker from the Command Line Tools. Without them `cargo install` would fail only after the 1 GB download. Now the script stops at once and names `xcode-select --install`.
- If rustup still cannot be found after its installer ran (no network, for example), the script stops with a clear message instead of failing later at `rustup: not found`.
- The README starts with one command. The two commands for typing it yourself remain, and the system linker is listed under the requirements.

Checked before publication:

- Without the Command Line Tools (simulated by an `xcode-select` that fails): the script stopped with exit code 1 before downloading anything and created no file.
- Without Rust, in an empty home directory: rustup installed itself, then the pinned toolchain (1.0 GB), and made that toolchain the default, as rustup does when no default is set. The README says so, together with `rustup default stable` to change it. A sentence about what an installer leaves behind is only written after the installer was run in an empty home directory.

The run of the published version from crates.io is recorded under "Publication".

### What 0.0.1 does

- `rusterpret serve <folder>` serves a folder as a website, `rusterpret serve <file.rs>` serves one
  Rust source file, both on `127.0.0.1`, port `8787` by default. `--port 0` lets the system choose a
  free port.
- With one file, `GET /` calls `pub fn run()` of that file. With a folder, the address chooses the
  page. A returned `i32` is sent as plain text, returned text as HTML.
- If the entry point is `pub fn run(x: i32)`, the value comes from the address: `GET /?x=7`. With one
  file, `/run` is a second name for `/`.
- Parsing, type checking and borrow checking are done by the real compiler front end, in process,
  through `rustc_driver`. The compiler's diagnostics are returned unchanged.
- Supported language: functions (also nested and recursive), `i32`, `bool`, literals, `const` items,
  local variables with `mut` and shadowing, `+`, `-`, `*`, the six comparisons, `&&`, `||`, `if`/`else`,
  early `return`, direct calls to non-generic functions of the same file, and for pages text, tuples,
  references and `format!` (see "Pages and sites").
- Also working and tested, because they produce the same MIR operations: `while`, `loop` with `break`,
  `match` on `i32` and `bool`, functions without a return value.
- `i32` overflow is a runtime error that names the function, the operation and both operands.
- Valid Rust outside this part is reported with line, column and construct (HTTP 501) instead of
  being executed wrongly.
- The content of a page file is compared on every request. Only new content is prepared. Prepared
  instructions are reused for all following requests. Failures are remembered the same way.
- Each request is limited to 10,000,000 interpreter steps, 1,000 nested calls and 64 MiB of text and
  tuples.
- Response headers `X-Rusterpret-Version`, `X-Rusterpret-Prepared` (`fresh` or `reused`),
  `X-Rusterpret-Steps` and `X-Rusterpret-Hidden` show what happened.
- `install.sh` installs the pinned toolchain and the `rusterpret` command with one line.
- README, changelog and benchmarks exist in six languages: English, German, Spanish, French, Turkish
  and Arabic.
- Licensed under `MIT OR Apache-2.0`.

### Acceptance

All points were shown with real HTTP calls against the release build started by
`cargo run --release -- serve ./examples/calculator.rs`. The server process was the same from the first
to the last call. At that time the example took its value from the address (`run(x: i32)`, `x * 2`) and
was called as `/run?x=`. That program is kept as `tests/programs/doubled.rs`.

| Step | Request | Answer |
| --- | --- | --- |
| Original file, `x * 2` | `/run?x=7` | `14` |
| | `/run?x=-1` | `0` |
| File changed to `x * 3` while the server runs | `/run?x=7` | `21`, version 2, `fresh` |
| | `/run?x=8` | `24`, version 2, `reused` |
| File changed to `x * true` | `/run?x=7` | HTTP 500 with `error[E0277]: cannot multiply i32 by bool`, version 3 |
| File corrected to `x * 2` | `/run?x=7` | `14`, version 4, no restart |
| Invalid `x` | `/run?x=abc`, `/run?x=2147483648`, `/run?` | HTTP 400 each |

The server log of that session shows one preparation per file content: version 1 in 6 ms, version 2
in 3 ms, version 3 (rejected) in 8 ms, version 4 in 3 ms.

### First use in a browser, and what it changed

The first person to use Rusterpret in a browser edited the example to `x * 4` and got `32` for `x=8`.
Two things followed from that session.

**The address became `/` and the value moved into the file.** Typing `/run?x=...` is not the rhythm
Rusterpret is after. The example now reads `pub fn run() -> i32` with `let x = 8;` inside, and the
address is the bare `http://127.0.0.1:8787/`. Shown with real calls:

| Step | Request | Answer |
| --- | --- | --- |
| Example as shipped (`let x = 8;`, `x * 4`) | `/` | `32` |
| `let x = 8;` changed to `let x = 9;` | `/` | `36` |
| Entry point changed to `run(x: i32)` | `/?x=7`, `/?x=-1` | `28`, `0` |
| | `/` | HTTP 400, `Parameter x is missing: run takes x: i32` |
| | `/?x=2000000000` | HTTP 500, `i32 overflow: 2000000000 * 4 does not fit in i32` |
| | `/run?x=7` | `28` |

**Unused browser connections were treated as broken requests.** See "Mistakes" below.

The example was then set back to `x * 2`, so the shipped `examples/calculator.rs` answers `16`, and `18`
with `let x = 9;`.

### Decisions before publication

**Installing must be as easy as it is for the scripting languages.** Rusterpret needs an exact nightly
toolchain with two extra components, and nobody should have to know that. `install.sh` does it in one
line: it installs that toolchain next to whatever Rust is already there and builds the command. The
README starts with the installation and a first page, not with the internals. What remains is one
honest prerequisite, Rust's own installer `rustup`, and about 1 GB for the toolchain. A version that
needs no Rust on the machine at all would have to ship the compiler libraries itself. That is not part
of 0.0.1.

**The installer names its version and its toolchain.** `install.sh` installs `rusterpret@0.0.1` with
`nightly-2026-11-14`, not "the newest". A newer version of the crate may need a newer toolchain, and
the two must never drift apart. A test compares both values with `Cargo.toml` and
`rust-toolchain.toml`.

**Six languages, kept in step by a test.** The public documents are written in English and maintained
in German, Spanish, French, Turkish and Arabic under `docs/<language>/`. Translations go stale silently,
so a test compares every translation with the English original: the same code blocks byte for byte,
the same headings by level and count, the same number of table rows. An edit to one language fails
the test until the others follow. The program's own messages stay English in 0.0.1, as do the
compiler's diagnostics.

**One English document for everyone who wants to test or contribute.** The working notes of the first
day (project notes, test plan, task list, lessons) became `CONTRIBUTING.md`. The mistakes and their
rules stay in this changelog. Nothing is kept only on the author's machine: the repository and the
working folder are the same.

**Dual licence `MIT OR Apache-2.0`.** It is the licence of Rust itself and of most of its ecosystem.
Users choose: MIT is short and compatible with almost everything, Apache-2.0 adds an explicit patent
grant.

**English names in the example.** The example folder, its file and its function were called `beispiele/rechner.rs` and `doppelt` during the first day and were renamed to `examples/calculator.rs` and `double` before publication. The commands and outputs in this changelog show the new names. Cargo would treat files in `examples/` as programs of their own, so `autoexamples = false` is set.

### Architecture decisions

**The compiler front end is linked, not called.** Rusterpret is a `rustc_private` program. It calls
`rustc_driver::compiler_entrypoint` with its own `Callbacks`, lets the compiler run until analysis is
finished and then stops it (`Compilation::Stop`). No code generation, no linker, no output files. This
is what makes a preparation cost 2 to 4 ms instead of the seconds a build takes.

**MIR after borrow checking, without optimisations.** Rusterpret reads `optimized_mir` with
`-Zmir-opt-level=0`. This MIR has passed type checking and borrow checking and is still a direct image
of the source, so the interpreter performs every operation itself and nothing is folded away by the
compiler. `-Coverflow-checks=on` is fixed, so arithmetic has the semantics of a debug build no matter
how Rusterpret itself was built.

**An own small representation.** MIR is translated once into `Program`, `Function`, `Block`, `Assign`,
`Rvalue`, `Terminator` and `Operand`. It has no lifetimes and no reference into the compiler, so it
outlives the compiler session and is shared between requests. It knows exactly what 0.0.1 supports:
`Use`, checked arithmetic, comparison, tuples, borrows of local variables, `Goto`, `Switch`, `Call`,
`Assert`, `Return`, `Unreachable`. A call goes either to a function of the same file or to one of a
fixed set of library functions for text and formatting. Literal texts and `format!` templates are kept
in tables of the program, text created at run time lives in the machine of the request.

**Checked arithmetic follows MIR exactly.** The compiler turns `x * 2` into a multiplication that
yields a pair of result and overflow flag, followed by an assertion on the flag. Rusterpret keeps that
shape: `Value::Checked(i32, bool)`, operands that read the result or the flag, and an `Assert`
terminator that carries the operation and both operands for the error message. The runtime error is
therefore raised at the same place where native Rust would panic.

**The interpreter has an explicit call stack.** One `Frame` per call with function, current block,
base of its locals and the place where the caller wants the result. All locals of all frames live in
one vector. A call extends it and a return truncates it, so a call only allocates when the vector has to grow.
The interpreter never recurses on the host stack, so deep recursion in user code cannot overflow
the server's stack.

**Limits are counted per basic block.** A step is one assignment or one terminator. The counter is
increased once per block by the number of its assignments plus one and compared once. The depth limit
is checked when a frame is pushed.

**Change detection compares content, not time stamps.** Every request reads the file and compares the
text with the prepared text. Time stamps can be equal for different contents and different for equal
contents. The file is small and reading it is far cheaper than a request.

**The compiler receives exactly the text that was compared.** A custom `FileLoader` hands the compiler
the snapshot that was read for the comparison. Otherwise the file could change between comparing and
compiling, and the cache would hold instructions that do not match its remembered text.

**Exactly one source file per page is enforced, not assumed.** The same loader refuses every other file. `mod
other;` and `include!` therefore fail with the message `rusterpret 0.0.1 reads exactly one source file`.
Without this, a second file could change without the server noticing.

**One cache slot per page file, and failures are cached too.** `Workshop` holds the newest prepared
content of every page file behind one mutex. A file that does not compile or is not supported is stored
like a program, so a broken file is not analysed again on every reload. The mutex is held during
preparation, so parallel requests for new content prepare it once. Requests interpret outside the
lock.

**Unsupported Rust is found during translation.** Every MIR statement, value, operand, terminator and
local type that Rusterpret does not know produces a finding with a source position. Each finding has a
weight. A division produces helper checks at the same position, and they would otherwise appear as
separate, confusing findings. The heavier finding ("division") hides the lighter ones at the same
position. Everything that comes out of a macro or a desugaring is reported once as that macro or
construct, at the place where the user wrote it.

**Item kinds are checked as well.** Structs, enums, traits, impls, modules, statics, macros and
closures are reported even if `run` never uses them, so the limits of the version are visible at once.

**The entry point decides whether the address carries a value.** `run()` needs nothing, `run(x: i32)`
needs `?x=`. An `x` that is present must always be a valid `i32`, and that is checked before the file
is looked at, so a malformed `x` is a 400 even while the file is broken. Whether a missing `x` is an
error is only known after the file was prepared. An `x` given to a `run()` without parameter is
ignored.

**HTTP is written by hand on `std::net`.** Rusterpret handles HTTP itself, as the goal requires, and has
no dependency from crates.io. One thread per connection, read and write timeouts of 5 seconds, a
request head of at most 8 KiB, `Connection: close`. After answering, the server closes its sending
side and drains what the client still sends, so that an early error answer (for example 431) is not
lost to a connection reset.

**Status codes separate causes.** 301 for a folder address without a slash, 400 for a bad `x`, 404
for an address without a page or file, 500 for a file that does not compile and for runtime errors, 501
for valid Rust that this version cannot run.

**One file per concern.** The whole program is `src/main.rs`, the whole test suite is
`tests/acceptance.rs`. Structure comes from types: `Machine`, `Lowering`, `Frontend`, `Workshop`,
`Site`, `MediaType`, `Request`, `Response`, `Server`, `Cli`. The code has no comments. Names carry the meaning.

**The benchmark lives next to the tests.** It needs the same server harness. A separate benchmark
target would have duplicated it. It is an ignored test and only runs when asked for.

### Toolchain

- Pinned to `nightly-2026-11-14` (rustc 1.102.0-nightly, commit `5f4effd57`, 2026-11-13) in
  `rust-toolchain.toml`, profile `minimal`, components `rustc-dev`, `llvm-tools`, `rustfmt`, `clippy`.
- `rustc-dev` provides the compiler crates. `llvm-tools` was tested to be required: without it the
  build fails at link time with `ld: library 'LLVM' not found`.
- `build.rs` asks the compiler for its sysroot and adds its `lib` directory as an rpath, so the
  program finds `librustc_driver` without environment variables, also when started without cargo and
  when installed.
- The compiler interfaces were read from the compiler sources at exactly the pinned commit, not from
  memory. That mattered: at this commit the driver entry point is `compiler_entrypoint` (not
  `run_compiler`), `Rvalue::Use` carries a second field, `TerminatorKind::Goto` carries loop hints,
  the diagnostic emitter is `AnnotateSnippetEmitter` writing into an `AutoStream`, and `DefKind` has
  no `InlineConst`.
- Calling the compiler many times in one process works. 2,000 preparations in a row showed no memory
  growth worth naming (see `BENCHMARKS.md`).

### Security

- The server binds to `127.0.0.1` only.
- All answers carry `X-Content-Type-Options: nosniff`, `Cache-Control: no-store` and
  `Referrer-Policy: no-referrer`, set in one place. Numbers, compiler diagnostics, error messages and
  echoed input are `text/plain` with `Content-Security-Policy: default-src 'none'; frame-ancestors
  'none'`, so a browser cannot interpret them as markup. Only text returned by a page and `.html` files
  are HTML, with `default-src 'self'; frame-ancestors 'none'`.
- Request heads are limited in size and time. Request lines are stripped of control characters before
  they are written to the log.
- User code cannot block the server: step limit, depth limit, no host recursion.
- User code cannot make the server read other files: one-file loader per page.
- The server delivers only files that lie inside the served folder, never `.rs` sources, never names
  that start with a dot and never the target of a link out of the folder (see "Pages and sites").
- A crash inside the compiler is caught and answered as an error, so the server keeps running. This
  path is implemented but not covered by a test, because there is no reliable way to make the compiler
  crash on purpose.
- Rusterpret contains no `unsafe` code.

### Verification

- 23 tests in `tests/acceptance.rs`. 22 of them run against the real server over real HTTP, one keeps
  the six languages and the installer in step.
- Results are compared with natively executed Rust. The example and six test programs are compiled
  into the test program (`#[path]` modules) and interpreted by Rusterpret from the same text. Both must
  agree for -150 to 150, for edge values around `i32::MIN`, `i32::MAX` and the overflow boundary, and
  for seeded random inputs. Where native Rust panics with an overflow, Rusterpret must answer with an
  overflow error.
- Pages that return text are compared with native Rust character by character: `tests/programs/page.rs`
  for -20 to 20, edge values and seeded random inputs, a table of 20,000 rows built with `format!`, a
  page that returns `&'static str`, and the memory limit.
- Folders: addresses of pages, HTML files and other files with their content types and policies,
  redirects, a file of 24 MiB, 18 addresses that must answer 404 (sources in every spelling, hidden
  files, links out of the folder, `..` encoded in several ways, NUL, backslash), pages cached
  separately, a page removed and restored, an edited HTML file, and a broken page whose diagnostic does
  not reveal the folder's location on disk.
- Further tests: the root address with and without parameter, live edit and reuse, type error and
  recovery, borrow error, 18 invalid forms of `x`, 22 kinds of unsupported Rust with their exact
  messages, second source files, both limits, HTTP edge cases, a slow client, a silent client, random
  and malformed requests, parallel requests before and after an edit, an unreadable file, the command
  line.
- Every test first checks that the program under test is not older than `src/main.rs`.
- `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` are clean.
- `testctl.py` records which checks ran on which state of the inputs. See `CONTRIBUTING.md`.

### Publication

Published on 2026-11-28 after the owner's approval: the repository https://github.com/LEVOGNE/rusterpret with the tag `v0.0.1`, and the crate `rusterpret` 0.0.1 on crates.io.

Afterwards the installation was run the way a new user runs it, outside the checkout:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.0.1 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 7 seconds, the build 5.4 seconds. The installed command served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. It also served `examples/site/`: the start page with `21 doubled is 42.`, and `42` for `/double?x=21`.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain (1.0 GB), which rustup made the default, then `rusterpret` 0.0.1. 113 seconds in total, most of it the download, 6.1 seconds for the build. A new zsh in that home directory found `rusterpret`, and `hello.rs` answered `42`, then `48`.
- A fresh clone of the repository, whose history starts with this version, passed `cargo test` with 23 tests.

Nothing on the machine was replaced.

### Mistakes and what they taught

- **Tests ran against a stale program, and cargo said nothing.** `cargo package` verifies the crate
  by building a copy under `target/package/`. With the pinned nightly's cargo, that build shares its
  place in the target directory with the normal build of the program. Afterwards cargo watched the
  untouched copy instead of `src/main.rs` and reported the program as `Fresh` after every edit. The
  next test run started the old program, and almost every test failed with answers of the old version.
  Had the edit been smaller, tests could have passed against code that was no longer there. It was
  reproduced on purpose: `cargo package`, `touch src/main.rs`, `cargo build -v` prints `Fresh`. With
  `cargo package --target-dir target/verify` it prints `Dirty` and rebuilds. Rules: package
  verification always gets its own target directory, also for `cargo publish`. And every test refuses
  to start a program that is older than its source.
- **Unused browser connections were treated as broken requests.** Browsers open a second connection
  in advance and often never use it. After 5 seconds Rusterpret answered it with 408 and wrote
  `unreadable request -> 408 Request Timeout` to its log, once per page load. No test had covered a
  connection that sends nothing, because `curl` never does that. It was found in the log of the first
  browser session, reproduced by a test and fixed: a connection that never sends a byte is closed
  silently. A request that was started and not finished still gets 408. Rule: test what browsers do,
  not only what `curl` does.
- **The fix for silent connections broke an expectation of the random test, and the deep run found
  it.** With a fresh seed the random test produced a completely empty request in round 261. Since the
  fix above such a connection is closed without an answer, and the test still expected one. With the
  fixed seed of the normal test run this request never occurs, so only the deep run with fresh seeds
  could find it. The expectation was corrected and the run repeated with the same seed.
- **A cause was written down after a single measurement.** One benchmark run showed half the time
  for a reused request, directly after the test client had been corrected, and the difference was
  attributed to the client. Five further runs disproved it. Rule: a cause is written down only after it
  was reproduced, and a benchmark claim needs several runs. See the last section of `BENCHMARKS.md`.
- **The test client closed the connection first.** It shut down its sending side right after the
  request. Every connection then left a client port in `TIME_WAIT` for 30 seconds. The first deep run
  of `testctl.py` (80,000 requests) used up all 16,384 ephemeral ports and failed with `Can't assign
  requested address`. The server was not at fault. Rule: a test client behaves like a browser and lets
  the server close first. It only closes its sending side for requests that are incomplete on purpose.
- **The random request test could have failed on a correct answer.** It accepted only 200, 400, 404,
  405 and 431. A random query can be a valid large number, and then an overflow error (500) is the
  right answer. It did not happen in the runs so far, and the test now accepts it.
- **Expected values computed by hand were wrong.** The first anchors for the scope test program were
  calculated in the head and three of four were wrong, while Rusterpret was right. Rule: expected values
  in tests come from native Rust, and fixed anchors are asserted against native Rust as well.
- **`curl --retry` repeats on HTTP 500.** A runtime error appeared six times in a transcript, which
  looked like a server bug and was the client retrying. Rule: no `--retry` when the expected answer is
  an error.
- **A finding pointed to line 1, column 1.** The string constant inside `assert!` has no usable
  position of its own. Rule: findings use the position of the surrounding statement, never the
  position stored in a constant.
- **Tests ran against binaries built in another folder.** After the project folder was moved,
  `cargo test` reused test binaries built in the old folder. They carry `CARGO_MANIFEST_DIR` and
  `CARGO_TARGET_TMPDIR` of the old path, did not find `README.md` and created the old folder again for
  their temporary files. Rule: after moving a checkout, run `cargo clean` before the tests.
- **Compiler interfaces drift between nightlies.** Several names differed from what earlier versions
  of the compiler had. Rule: read the sources of the pinned commit before writing against them, and
  pin the exact date.
- **A finished feature was missing from every document.** Pages and sites were complete and tested in the working tree, but neither the README nor the changelog mentioned them, and the README still said strings were not supported. It was noticed only while the release was being prepared. Rule: a feature is finished when the changelog and the README describe it, in all six languages, not when its tests pass.
- **The documents quoted numbers of an older interpreter.** The README and the known limits still said 25 to 28 ms until the step limit and 65 to 75 times slower than native, measured before text and tuples made the values larger. The new runs showed 28 ms and 75 to 76 times. Rule: when the interpreter changes, the benchmark is run again before a release, and every number the documents quote is checked against it.

### Known limits

- One entry point per page with at most one parameter, `x: i32`. A page answers only with the value
  `run` returns: no own status codes, headers or cookies, and no forms, because only `GET` is
  accepted.
- No background watcher. A file is checked when a request arrives.
- Only the newest content of each page is cached.
- One thread per connection, no keep-alive, no TLS. A development server for one machine.
- Tested on macOS 27 on Apple Silicon only.
- Installing needs the exact nightly toolchain with `rustc-dev` and `llvm-tools`, about 1.0 GB.
- The interpreter is not optimised. `fib(27)` is 75 to 76 times slower than optimised native Rust.
- All measurements were taken on a machine that was in use. A run on a quiet machine is open.
