<p align="center">
  <img src="docs/logo.png" alt="Rusterpret" width="200" height="200">
</p>

# Rusterpret

**English** · [Deutsch](docs/de/README.md) · [Español](docs/es/README.md) · [Français](docs/fr/README.md) · [Türkçe](docs/tr/README.md) · [العربية](docs/ar/README.md)

**Save. Reload. See.** Plain Rust that answers in the browser the moment the file is saved.

Rusterpret is a Rust interpreter with its own HTTP server. You write an ordinary `.rs` file, save it and
open an address. Rusterpret lets the real Rust compiler front end parse, type-check and borrow-check the
file, then runs the result itself and sends the answer back. Change the file, reload, and the new code
answers. The server process never restarts and nothing is built in between. A folder of such files
is a website: pages written in Rust that answer with HTML, next to ordinary files.

## Install

One command:

```console
$ curl -fsSL https://raw.githubusercontent.com/LEVOGNE/rusterpret/main/install.sh | sh
```

That is all. The script sets up everything Rusterpret needs:

- If Rust is not installed yet, it installs it first with the official installer from
  [rustup.rs](https://rustup.rs). That installer adds `~/.cargo/bin` to the PATH of new terminals.
- It fetches the exact Rust toolchain Rusterpret is built on (1.0 to 1.5 GB on disk, once). Any Rust you
  already have stays as it is. On a machine without Rust this toolchain also becomes the default, and
  `rustup default stable` changes that at any time.
- It builds the `rusterpret` command, which takes a few seconds.

The first time `rusterpret` starts, it prepares the standard library for interpretation. That takes
about 15 seconds, once, and needs no network.

On a Mac the script first checks for the Command Line Tools of Xcode, which every Rust program needs
for linking. If they are missing, it stops before downloading anything and names the command that
installs them. On Linux it checks for a C compiler (`cc`) in the same way, because Rust uses it as the
linker. If the script had to install Rust, open a new terminal afterwards so that the `rusterpret`
command is found.

If you prefer to type it yourself, these are the two commands the script runs once Rust is there:

```console
$ rustup toolchain install nightly-2026-11-14 --profile minimal --component rustc-dev --component llvm-tools --component rust-src
$ rustup run nightly-2026-11-14 cargo install rusterpret@0.1.1
```

Rusterpret 0.1.1 is tested on Linux on x86_64. 0.0.1 was tested on macOS on Apple Silicon, and no
version since has been run on a Mac. Windows is not supported yet.

## Your first page

Create a file `hello.rs`:

```rust
pub fn run() -> i32 {
    6 * 7
}
```

Start Rusterpret with it:

```console
$ rusterpret serve hello.rs
rusterpret 0.1.1 serving hello.rs
http://127.0.0.1:8787/
```

Open http://127.0.0.1:8787/ in your browser. It shows `42`.

Now change `6 * 7` to `6 * 8`, save the file and reload the page. It shows `48`. You did not restart
anything and you did not build anything.

## A slightly bigger example

The repository contains `examples/calculator.rs`:

```rust
fn double(x: i32) -> i32 {
    x * 2
}

pub fn run() -> i32 {
    let x = 8;
    if x < 0 { 0 } else { double(x) }
}
```

```console
$ rusterpret serve ./examples/calculator.rs
$ curl http://127.0.0.1:8787/
16
```

Change `let x = 8;` to `let x = 9;`, save, and the next request returns `18`.

### A value from the address

If `run` takes a parameter, the value comes from the address:

```rust
pub fn run(x: i32) -> i32 {
    if x < 0 { 0 } else { double(x) }
}
```

```console
$ curl 'http://127.0.0.1:8787/?x=7'
14
$ curl 'http://127.0.0.1:8787/?x=-1'
0
$ curl http://127.0.0.1:8787/
Parameter x is missing: `run` takes `x: i32`. Example: /?x=7
```

`/run` is a second name for `/`, so `/run?x=7` works as well.

Parameters are found by their names. `run` may take several, of any integer type up to 64 bits, of
`bool` and of `&str`:

```rust
pub fn run(name: &str, times: u8, loud: bool) -> String {
    let text = name.repeat(usize::from(times));
    if loud { text.to_uppercase() } else { text }
}
```

```console
$ curl 'http://127.0.0.1:8787/?name=ho&times=3&loud=true'
HOHOHO
```

## A website from a folder

Give Rusterpret a folder instead of a file, and every `.rs` file in it becomes a page. A page whose
`run` returns text answers with HTML. All other files are delivered as they are.

The repository contains `examples/site/`:

| File | Address | What it is |
| --- | --- | --- |
| `index.rs` | `/` | the start page, written in Rust |
| `double.rs` | `/double?x=21` | a page that returns a number |
| `about.html` | `/about` | a static HTML page |
| `favicon.svg`, `manifest.webmanifest` | `/favicon.svg`, `/manifest.webmanifest` | delivered as they are |

A page can be split into several files. `examples/vorgaenge/` has a page `vorgaenge.rs` that declares
`mod records;` and a module `records.rs` with three records and a function that filters them:

```console
$ rusterpret serve ./examples/vorgaenge
$ curl 'http://127.0.0.1:8787/vorgaenge?status=offen'
<h1>Vorgänge: offen</h1>
<ul>
  <li><strong>A-101</strong> Angebot prüfen (offen)</li>
  <li><strong>A-103</strong> Termin bestätigen (offen)</li>
</ul>
<p>2 of 3</p>
```

Change the status of A-103 in `records.rs`, save, and the next request lists A-101 alone.

The start page builds its HTML with `format!`. `page` is a function of the same file that wraps the
body in a complete HTML document:

```rust
fn double(x: i32) -> i32 {
    x * 2
}

pub fn run() -> String {
    let x = 21;
    let body = format!(
        "  <h1>Hello from Rust</h1>
  <p>{x} doubled is {}.</p>
  <p><a href=\"/about\">About</a> · <a href=\"/double?x={x}\">The number alone</a></p>",
        double(x)
    );
    page("Rusterpret", &body)
}
```

```console
$ rusterpret serve ./examples/site
$ curl 'http://127.0.0.1:8787/double?x=21'
42
```

Open http://127.0.0.1:8787/ in your browser. It shows "21 doubled is 42." Change `let x = 21;`, save
and reload.

### How an address finds its file

| Address | Answered by |
| --- | --- |
| `/` | `index.rs`, otherwise `index.html` |
| `/about` | `about.rs`, otherwise `about.html` |
| `/blog/` | `blog/index.rs`, otherwise `blog/index.html` |
| `/blog`, if `blog` is a folder | redirect (301) to `/blog/` |
| `/favicon.svg` | the file `favicon.svg`, as it is |

- If `about.rs` and `about.html` both exist, the program answers at `/about`. The response names the
  hidden file in `X-Rusterpret-Hidden` and the server log says which file takes precedence. The file
  itself is still delivered at `/about.html`.
- Every page is prepared and cached on its own. `?x=` works on every page whose `run` takes `x`.
- `.rs` files are never delivered as files, not even as `/index.rs`. Files and folders whose names
  start with a dot are not delivered, and neither is anything a symbolic link points to outside the
  folder.
- The content type follows the extension: HTML, CSS, JavaScript, JSON, web manifest, SVG, PNG, JPEG,
  GIF, WebP, AVIF, ICO, WebAssembly, WOFF, PDF, MP4, WebM, MP3, otherwise `application/octet-stream`.
  Files are streamed, not loaded into memory.
- HTML is sent with `Content-Security-Policy: default-src 'self'; frame-ancestors 'none'`: a page may
  load styles, scripts and images from the same server and nothing else. All other answers get
  `default-src 'none'`.

## The idea

Some languages earned their place on the web by being immediate. You put a file on a server, request
it, and it runs. You change a line, reload, and the change is there. Others earned it by asking nothing
of the visitor except a browser. Rust has never felt like that: between saving and seeing there has
always been a build.

Rusterpret is an attempt to give Rust that rhythm and keep the best of both worlds. You keep writing
ordinary Rust. Every request runs code that has passed the real parser, the real type checker and the
real borrow checker. And the distance between an idea and a visible result shrinks to a save and a
reload. A visitor needs nothing but a browser.

This is version 0.1.1. 0.0.1 was the first complete path from a real `.rs` file to an answer in the
browser, for a deliberately tiny part of the language. 0.0.2 made that path correct and reliable.
0.0.3 ran ordinary Rust for the first time: your own data types, modules and the standard library.
0.1.0 was the first version with a proven milestone: its arithmetic was compared with native Rust
on 25,456 edge cases, where nothing differed, and on the compiler's own 70 test files for
arithmetic, of which 66 end like the native programs and four are reported as not supported. Since
0.1.0 a panic unwinds as in native Rust: `catch_unwind` catches it and destructors run. 0.1.1
hardens that version and runs the same Rust. It is still a development tool for one machine, and
the list of what it cannot run yet is further down.

## What 0.1.1 can run

Rusterpret 0.1.1 interprets ordinary Rust. A page is one `.rs` file with the modules it declares.

| Area | Supported in 0.1.1 |
| --- | --- |
| Types | all integer types, `f32`, `f64`, `bool`, `char`, tuples, arrays, slices, `&str`, references, raw pointers, function pointers |
| Your own types | structs, enums with data, unions, `impl` blocks, traits with default methods, associated types and constants, generics, trait objects (`dyn`), operator overloading, `Drop` |
| Expressions | every operator, `as` casts, `match` with ranges, guards and bindings, `if let`, `let else`, closures of all three kinds, `?` |
| Control flow | `if`, `loop`, `while`, `for` over any iterator, `break` and `continue` with labels, early `return`, `async fn` and `.await` with an executor written in the page |
| Panics | `panic!`, `catch_unwind`, `resume_unwind`, `panic_any`, `set_hook` and `take_hook`, destructors during unwinding, `std::thread::panicking()` |
| Standard library | `String`, `Vec`, `VecDeque`, `Option`, `Result`, `Box`, `Rc`, `Arc`, `Cell`, `RefCell`, `BTreeMap`, `HashMap`, `HashSet`, iterators and their adapters, sorting, searching, parsing numbers, the mathematical functions of `f64` and `f32`, `format!` with every option, `println!` (to the log of the server), `Instant` and `SystemTime`, statics, atomics, `Mutex` and `OnceLock` on one thread |
| Unsafe code | raw pointers, `transmute`, unions, `Box::into_raw`. Undefined behaviour is not detected |
| Several files | `mod name;` next to the page, nested module folders (`outer.rs` with `outer/inner.rs`, or `tree/mod.rs`), `include_str!` |
| Entry point | `pub fn run`, with parameters of integer types, `bool` or `&str`, returning an integer, `String` or `&'static str` |
| Results | an integer as plain text, text as HTML |

Results, text and panic messages are compared in the tests with the same files compiled natively.
Every row of this table is covered by such a test.

What a program reaches and Rusterpret cannot run is **reported explicitly** instead of being run
wrongly. The answer is HTTP 501 and names it:

```console
$ curl http://127.0.0.1:8787/
rusterpret: runtime error in `run`: the program reached a call to the foreign function `libc::unix::linux_like::open64`, which is not supported yet
```

Not supported yet: files, directories, the environment, processes and sockets, threads, `async`
closures, crates other than the standard library, foreign functions, inline assembly, SIMD, `f16`,
`f128` and the fast-math intrinsics.

## How it works

1. Rusterpret reads the file of the requested page and keeps a snapshot of its content.
2. The Rust compiler front end runs in a separate analysis process that Rusterpret starts and keeps:
   parsing, type checking, borrow checking. Rusterpret links the compiler as a library
   (`rustc_driver`). No object code is generated.
3. Starting at `run`, the analysis process asks the compiler for the MIR of every function the page
   can reach, with its generic arguments filled in. That includes the functions of the standard
   library, which Rusterpret prepared with their MIR at its first start.
4. The MIR is translated into instructions owned by Rusterpret. They work on bytes: sizes, field
   offsets and the layout of enums are the compiler's own. The analysis process keeps the translated
   functions of the standard library for the next preparation of the same page, and sends the
   instructions and the constants back to the server.
5. Rusterpret's own interpreter executes them inside the server, in one block of memory per request
   with constants, a stack and a heap.
6. The result is sent as the HTTP response: an integer as plain text, text as HTML.

For user code the server never runs `cargo run`, never starts a generated native program and never
uses Miri. The standard library is interpreted like user code. What the interpreter provides itself
(allocation, the message of a panic and the unwinding after it, intrinsics, mathematical functions,
random bytes, standard output, the clock) is listed in the changelog.

### Live reload

On every request Rusterpret reads the file of the page and compares its content with the content it
prepared last for that file.
Only new content is prepared again. The prepared instructions are reused for every following request.
A broken or unsupported file is remembered in the same way, so it is not analysed again on every
request.

Every page is prepared on its own. While one page is being analysed, the prepared pages keep
answering, and requests for the same new content wait for one shared preparation.

A page knows the files it was built from: its modules, the files it includes, and the module files
the compiler looked for and did not find. When one of them changes or appears, the page is prepared
again, and so is every other page that uses it.

Five response headers make this visible:

| Header | Meaning |
| --- | --- |
| `X-Rusterpret-Version` | counter of prepared file contents since the server started |
| `X-Rusterpret-Prepared` | `fresh` if this request prepared the content, `shared` if it waited for the preparation of another request, `reused` otherwise |
| `X-Rusterpret-Error` | the kind of failure: `diagnostic`, `unsupported`, `runtime` or `compiler`. Absent on success |
| `X-Rusterpret-Steps` | executed interpreter steps of this request |
| `X-Rusterpret-Hidden` | the `.html` file that a `.rs` file of the same name hides |

### Answers

| Situation | Status | Body |
| --- | --- | --- |
| Number | 200 | the number as plain text, for example `16` |
| Text | 200 | the text as HTML |
| Other file of a folder | 200 | the file, with the type of its extension |
| Folder without a trailing `/` | 301 | `Location` with the `/` |
| `x` repeated or not an `i32`, or missing although `run` takes it | 400 | what is wrong with `x` |
| No page or file for the address, a `.rs` source, a file or folder whose name starts with a dot | 404 | which files were looked for |
| Other method than `GET` | 405 | `Allow: GET` |
| Request head started but not complete after 5 seconds | 408 | short notice |
| Request head larger than 8 KiB | 431 | short notice |
| File does not compile | 500 | the compiler's diagnostic, unchanged |
| A panic that nothing catches (overflow, index, `unwrap`, `panic!`), or a limit reached | 500 | function, position and the message native Rust would print |
| The program reached something Rusterpret cannot run yet | 501 | what was reached |
| File not readable | 500 | the reason |
| Valid Rust outside the supported part | 501 | position and construct |
| The analysis process failed (compiler panic, abort, killed) | 503 | what happened. The next request starts a new analysis process |
| The analysis took longer than its limit | 503 | the limit and how to change it. The next request starts a new analysis process |

A connection that never sends anything is closed without an answer. Browsers open such connections in
advance.

After a correction the same address works again without a restart. A failure of the analysis process
never ends the server: prepared pages keep answering, and the failed content is analysed again by the
next request.

An analysis may take 30 seconds. If the analysis process has not answered by then, Rusterpret stops it.
The request that waited and every request that waited with it get the same 503, other pages keep
answering, and the next request starts a new analysis. `--analysis-limit` sets another limit. The
measurements behind the 30 seconds are in [`BENCHMARKS.md`](BENCHMARKS.md).

### Runtime errors and limits

Arithmetic is checked exactly as in a debug build of Rust, because the checks are the same code. A
panic that nothing catches ends the request, not the server, after the destructors on its way have
run:

```console
$ curl 'http://127.0.0.1:8787/?x=2000000000'
rusterpret: runtime error in `double`: panicked at hello.rs:2:5:
attempt to multiply with overflow
```

Each request may execute at most 100,000,000 steps, nest at most 1,000 calls, use a stack of 4 MiB
and a heap of 64 MiB. A runaway program is stopped with a clear message and the server stays
available. On the Linux test machine the step limit is reached after about 0.5 seconds.

This budget belongs to the running page and is counted in steps. The limit of an analysis belongs to
the preparation of the page and is measured in time.

## Command line

```
rusterpret [serve] [<folder> | <file.rs>] [--port <port>] [--analysis-limit <seconds>]
```

Without a folder or file the current folder is served.

The server listens on `127.0.0.1` only. The default port is `8787`. With `--port 0` the system picks a
free port and Rusterpret prints it.

`--analysis-limit` is the time one analysis may take, in whole seconds from 1 to 3600. The default is
30.

## Requirements in detail

Rusterpret uses compiler internals, so it needs one exact nightly toolchain with three extra components.
The installer takes care of this. The details:

| Requirement | Value |
| --- | --- |
| Toolchain | `nightly-2026-11-14` (rustc 1.102.0-nightly, commit `5f4effd57`) |
| Components | `rustc-dev` (the compiler as a library), `llvm-tools` (without it linking fails with `ld: library 'LLVM' not found`), `rust-src` (the sources of the standard library, prepared at the first start) |
| Disk space | 1.0 GB for the toolchain on macOS, 1.5 GB on Linux, and 100 MB for the prepared standard library |
| Cache folder | `~/.cache/rusterpret` on Linux, `~/Library/Caches/rusterpret` on macOS, or the folder named in `RUSTERPRET_CACHE` |
| Linker | the system linker: on macOS from the Command Line Tools of Xcode (`xcode-select --install`), on Linux a C compiler `cc` (on Debian and Ubuntu from `build-essential`) |
| Tested platform | 0.0.2 to 0.1.1: Ubuntu 26.04 on x86_64 (`x86_64-unknown-linux-gnu`). 0.0.1: macOS 27 on Apple Silicon (`aarch64-apple-darwin`) |

The built program finds the compiler libraries of that toolchain through an rpath set by `build.rs`,
so the toolchain must stay installed. Your normal Rust toolchain is not changed. A stable toolchain
cannot build Rusterpret and stops with `error[E0463]: can't find crate for rustc_driver`.

## From source

```console
$ git clone https://github.com/LEVOGNE/rusterpret
$ cd rusterpret
$ rustup toolchain install
$ cargo run --release -- serve ./examples/calculator.rs
```

Inside the checkout `rustup toolchain install` reads `rust-toolchain.toml` and installs exactly what
is needed. `cargo install --path .` installs the `rusterpret` command from the checkout.

## What was actually run

Every command in this table was executed on the Linux test machine on the final code of 0.1.1,
before it was published. That machine keeps the port 8787 free for other work, so every `serve` ran
there with `--port` and another port, and every `curl` asked that port:

| Command | Result |
| --- | --- |
| `rustup toolchain install` in the checkout | installs `nightly-2026-11-14` with the components from `rust-toolchain.toml` |
| `cargo build --release` | 3.9 s from a clean target directory, binary of 934,160 bytes |
| `cargo run --release -- serve ./examples/calculator.rs` | serves on `127.0.0.1` and answers `16` |
| `./target/release/rusterpret serve ./examples/calculator.rs` | same, without cargo |
| `cargo install --path . --root <directory>`, then `rusterpret serve ./examples/calculator.rs` | installed command serves on `127.0.0.1` and answers `16` |
| `cargo package`, then outside the checkout `cargo +nightly-2026-11-14 install --path <packaged crate> --root <directory>` | the crate as it is published installs and serves |
| the same install with the stable toolchain | fails as described above |
| the first start of the installed command with an empty cache folder | prepares the standard library in 14.15 to 14.71 s into 100 MB, then serves |
| `rusterpret serve hello.rs`, then `curl http://127.0.0.1:8787/` | `42`, and `48` after changing `6 * 7` to `6 * 8` |
| `curl http://127.0.0.1:8787/` with `examples/calculator.rs` | `16`, and `18` after changing `let x = 8;` to `let x = 9;` |
| `curl 'http://127.0.0.1:8787/?x=7'`, `?x=-1`, without `x` and with `?x=2000000000`, with `run(x: i32)` | `14`, `0`, the sentence about the missing parameter with status 400, and the overflow message with status 500 |
| `curl 'http://127.0.0.1:8787/?name=ho&times=3&loud=true'` with the page that takes three parameters | `HOHOHO` |
| `rusterpret serve ./examples/site`, then `curl` on `/`, `/about`, `/double?x=21` and `/index.rs` | the start page with `21 doubled is 42.`, the static page as HTML, `42`, and status 404 for the source |
| `let x = 21;` changed to `let x = 50;` in `index.rs` | `50 doubled is 100.` on the next request |
| `rusterpret serve ./examples/vorgaenge`, then `curl 'http://127.0.0.1:8787/vorgaenge?status=offen'` | A-101 and A-103, and A-101 alone after changing the status of A-103 in `records.rs` |
| a page that reads a file, one that reads the environment and one that starts a thread | status 501 with the name of the function that was reached |
| opening the address in a browser, editing the file, reloading | not repeated since 0.0.1, because the browser of the test machine may not open local addresses. Last run with 0.0.1 on a Mac |
| `cargo test` | 46 tests passed |
| `uv run --no-project measure.py <results> <program of 0.1.0> <port> benchmarks pause starts written endurance`, which runs `cargo test --release --test acceptance benchmark -- --ignored --nocapture` nine times and the measurement `endurance` three times | the measurements in `BENCHMARKS.md` |
| `uv run --no-project testctl.py full` | format, lint, the fuzz package, tests, deep random run, three minutes of fuzzing and package passed |

The one-line installer and the installation from crates.io can only be run once a version is public.
That check is the last step of every release, and its result is recorded in the changelog. The path
for a machine without Rust is run with an empty home directory, so that nothing on the test machine
is changed.

## Tests and contributing

```console
$ cargo test
```

The tests start the real server, send real HTTP requests and compare the answers with **natively
compiled Rust**: the same `.rs` files that Rusterpret interprets are also compiled into the test program,
and both must agree for fixed inputs, edge values and seeded random inputs. Where native Rust panics
with an overflow, Rusterpret must answer with an overflow error. Pages that return text must agree
character by character.

[`CONTRIBUTING.md`](CONTRIBUTING.md) explains how to set up a checkout, how the tests are organised,
which rules the code follows and how a release is made.

## Documents

- [`CHANGELOG.md`](CHANGELOG.md): what each version contains, the decisions behind it and what was learned
- [`BENCHMARKS.md`](BENCHMARKS.md): all measurements, with method and machine
- [`CONTRIBUTING.md`](CONTRIBUTING.md): development, tests, rules, releases (English only)

This README, the changelog and the benchmarks are maintained in six languages: English, German,
Spanish, French, Turkish and Arabic. The program's own messages and the compiler's diagnostics are
English.

## Known limits of 0.1.1

- One entry point per page. A page answers only with the value `run` returns: no own status codes,
  headers or cookies, and no forms, because only `GET` is accepted.
- A panic has no backtrace. The text of the default panic hook goes to the log of the server, without
  its two notes about backtraces.
- Files, the environment, threads, other crates and foreign functions are not supported yet.
- A `static` starts with its initial value in every request. Nothing a page stores outlives the
  request.
- Undefined behaviour in `unsafe` code is not detected.
- Every `.rs` file of a folder is a page, a module file too. Asked directly, a module answers that
  its entry point is missing.
- A file is checked when a request arrives. There is no background watcher.
- An analysis that is stopped at its limit is not explained. The answer does not say what the
  compiler was doing.
- Only the newest content of each page is kept. Returning to an earlier content prepares it again.
- One thread per connection, no keep-alive. This is a development server for one machine.
- `Instant` is answered from the system time. It goes back when the clock of the machine is set back.
- The first request after an edit takes 10 to 41 ms on the Linux test machine, depending on the
  page. A request that arrives at the moment the server has started takes about 34 ms, and one
  that arrives 0.2 seconds later 26 ms. The numbers are in [`BENCHMARKS.md`](BENCHMARKS.md).
- Installing needs the Rust toolchain manager, 1.0 to 1.5 GB for the pinned toolchain, and 15 seconds
  at the first start.
- Every version prepares a standard library of its own. After an update the folder of the older
  version stays in the cache folder until you delete it.
- The server keeps about 3 MiB of memory for every prepared page. Each of its analysis processes,
  of which there are at most four, takes 30 MiB before its first preparation and 98 to 154 MiB
  afterwards.

## License

Rusterpret is licensed under either of

- Apache License, Version 2.0 ([`LICENSE-APACHE`](LICENSE-APACHE))
- MIT license ([`LICENSE-MIT`](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
Rusterpret by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any
additional terms or conditions.
