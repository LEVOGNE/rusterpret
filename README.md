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
- It fetches the exact Rust toolchain Rusterpret is built on (1.0 to 1.4 GB on disk, once). Any Rust you
  already have stays as it is. On a machine without Rust this toolchain also becomes the default, and
  `rustup default stable` changes that at any time.
- It builds the `rusterpret` command, which takes a few seconds.

On a Mac the script first checks for the Command Line Tools of Xcode, which every Rust program needs
for linking. If they are missing, it stops before downloading anything and names the command that
installs them. On Linux it checks for a C compiler (`cc`) in the same way, because Rust uses it as the
linker. If the script had to install Rust, open a new terminal afterwards so that the `rusterpret`
command is found.

If you prefer to type it yourself, these are the two commands the script runs once Rust is there:

```console
$ rustup toolchain install nightly-2026-11-14 --profile minimal --component rustc-dev --component llvm-tools
$ rustup run nightly-2026-11-14 cargo install rusterpret@0.0.2
```

Rusterpret 0.0.2 is tested on Linux on x86_64. 0.0.1 was tested on macOS on Apple Silicon, and 0.0.2
has not been run on a Mac yet. Windows is not supported yet.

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
rusterpret 0.0.2 serving hello.rs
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

- If `about.rs` and `about.html` both exist, the program answers. The response names the hidden file
  in `X-Rusterpret-Hidden` and the server log says which file takes precedence.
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

This is version 0.0.2. 0.0.1 was the first complete path from a real `.rs` file to an answer in the
browser, for a deliberately tiny part of the language. 0.0.2 makes that path correct and reliable and
adds nothing to the language. It is a foundation to build on in the open, not yet a tool to build on.

## What 0.0.2 can run

Rusterpret 0.0.2 interprets **one source file per page**.

| Area | Supported in 0.0.2 |
| --- | --- |
| Types | `i32`, `bool`, text (`&str`, `String`), tuples of these, references to local variables |
| Items | functions (also nested), `const` items |
| Expressions | literals, constants, local variables (also `mut` and shadowing), `+`, `-`, `*`, `==`, `!=`, `<`, `<=`, `>`, `>=`, `&&`, `\|\|` |
| Text | `String::new`, `String::from`, `push_str`, `as_str`, `clone`, `to_owned`, `to_string` on `i32`, `bool` and text, `+ &str`, `==` and `!=` on text, `format!` with `{}`, `{x}`, `{0}` and `{{ }}` |
| Control flow | `if` / `else`, early `return` |
| Calls | direct calls to non-generic functions of the same file, recursion included |
| Entry point | `pub fn run()` or `pub fn run(x: i32)`, returning `i32`, `String` or `&'static str` |
| Results | an `i32` as plain text, text as HTML |

These also work, because they compile to the same operations, and are covered by tests:
`while`, `loop` with `break`, `match` on `i32` and `bool` (literals, ranges, `_`), functions without a
return value.

Everything else is **reported explicitly** instead of being run wrongly. The answer is HTTP 501 with
the position and the construct, for example:

```console
$ curl http://127.0.0.1:8787/
rusterpret: hello.rs is valid Rust, but it goes beyond what this version can run.

Not supported yet:
  line 3, column 5: division (`/`)

Version 0.0.2 interprets one source file per page with functions, i32, bool, text (`&str` and `String`), tuples, references to local variables, constants, local variables, `+`, `-`, `*`, comparisons, if/else, loops, direct calls, return values and `format!` with `{}`. A page returns `i32` (sent as plain text) or text (sent as HTML).
```

Not supported yet, among others: `/`, `%`, unary `-` and `!`, bit and shift operators, `as`, all other
types (other integers, floats, `char`, arrays, slices), structs, enums, traits, impls, modules,
statics, generics, closures, `for` loops, macros such as `println!` and `assert!`, formatting other
than `{}` (for example `{:?}` or `{:x}`), and calls into the standard library other than the text
functions above. A second source file per page (`mod other;`, `include!`) is refused.

## How it works

1. Rusterpret reads the file of the requested page and keeps a snapshot of its content.
2. The Rust compiler front end runs in a separate analysis process that Rusterpret starts and keeps:
   parsing, type checking, borrow checking. Rusterpret links the compiler as a library
   (`rustc_driver`). No object code is generated.
3. The analysis process asks the compiler for the typed MIR of every function.
4. The MIR is translated into a small representation owned by Rusterpret: assignments, checked
   arithmetic, comparisons, tuples, references, jumps, branches, calls, text operations and returns.
   The analysis process sends it back to the server.
5. Rusterpret's own interpreter executes that representation inside the server: one call frame per
   call, basic blocks, local variables.
6. The result is sent as the HTTP response: a number as plain text, text as HTML.

For user code the server never runs `cargo run`, never starts a generated native program and never
uses Miri. Named constants are evaluated by the compiler front end while the file is prepared.

### Live reload

On every request Rusterpret reads the file of the page and compares its content with the content it
prepared last for that file.
Only new content is prepared again. The prepared instructions are reused for every following request.
A broken or unsupported file is remembered in the same way, so it is not analysed again on every
request.

Every page is prepared on its own. While one page is being analysed, the prepared pages keep
answering, and requests for the same new content wait for one shared preparation.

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
| No page or file for the address, a `.rs` source, a hidden file | 404 | which files were looked for |
| Other method than `GET` | 405 | `Allow: GET` |
| Request head started but not complete after 5 seconds | 408 | short notice |
| Request head larger than 8 KiB | 431 | short notice |
| File does not compile | 500 | the compiler's diagnostic, unchanged |
| Runtime error (`i32` overflow, limit reached) | 500 | function and cause |
| File not readable | 500 | the reason |
| Valid Rust outside the supported part | 501 | position and construct |
| The analysis process failed (compiler panic, abort, killed) | 503 | what happened. The next request starts a new analysis process |

A connection that never sends anything is closed without an answer. Browsers open such connections in
advance.

After a correction the same address works again without a restart. A failure of the analysis process
never ends the server: prepared pages keep answering, and the failed content is analysed again by the
next request.

### Runtime errors and limits

Arithmetic is checked exactly as in a debug build of Rust. An overflow ends the request, not the server:

```console
$ curl 'http://127.0.0.1:8787/?x=2000000000'
rusterpret: runtime error in `double`: i32 overflow: 2000000000 * 2 does not fit in i32
```

Each request may execute at most 10,000,000 steps, nest at most 1,000 calls and hold at most 64 MiB of
text and tuples. A runaway program is stopped with a clear message and the server stays available. The
step limit is reached after 100 to 110 ms on the Linux test machine of 0.0.2 and after about 28 ms on
the Mac of 0.0.1.

## Command line

```
rusterpret [serve] [<folder> | <file.rs>] [--port <port>]
```

Without a folder or file the current folder is served.

The server listens on `127.0.0.1` only. The default port is `8787`. With `--port 0` the system picks a
free port and Rusterpret prints it.

## Requirements in detail

Rusterpret uses compiler internals, so it needs one exact nightly toolchain with two extra components.
The installer takes care of this. The details:

| Requirement | Value |
| --- | --- |
| Toolchain | `nightly-2026-11-14` (rustc 1.102.0-nightly, commit `5f4effd57`) |
| Components | `rustc-dev` (the compiler as a library), `llvm-tools` (without it linking fails with `ld: library 'LLVM' not found`) |
| Disk space | 1.0 GB for the toolchain on macOS, 1.4 GB on Linux |
| Linker | the system linker: on macOS from the Command Line Tools of Xcode (`xcode-select --install`), on Linux a C compiler `cc` (on Debian and Ubuntu from `build-essential`) |
| Tested platform | 0.0.2: Ubuntu 26.04 on x86_64 (`x86_64-unknown-linux-gnu`). 0.0.1: macOS 27 on Apple Silicon (`aarch64-apple-darwin`) |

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

Every command in this table was executed on the Linux test machine before 0.0.2 was published. That
machine keeps the port 8787 free for other work, so every `serve` ran there with `--port` and another
port, and every `curl` asked that port:

| Command | Result |
| --- | --- |
| `rustup toolchain install` in the checkout | installs `nightly-2026-11-14` with the components from `rust-toolchain.toml` |
| `cargo build --release` | 1.9 s from a clean target directory, binary of about 403 KB |
| `cargo run --release -- serve ./examples/calculator.rs` | serves on `127.0.0.1` and answers `16` |
| `./target/release/rusterpret serve ./examples/calculator.rs` | same, without cargo |
| `cargo install --path . --root <directory>`, then `rusterpret serve ./examples/calculator.rs` | installed command serves on `127.0.0.1` and answers `16` |
| `cargo package`, then outside the checkout `cargo +nightly-2026-11-14 install --path <packaged crate> --root <directory>` | the crate as it is published installs and serves |
| the same install with the stable toolchain | fails as described above |
| `rusterpret serve hello.rs`, then `curl http://127.0.0.1:8787/` | `42`, and `48` after changing `6 * 7` to `6 * 8` |
| `curl http://127.0.0.1:8787/` with `examples/calculator.rs` | `16`, and `18` after changing `let x = 8;` to `let x = 9;` |
| `curl 'http://127.0.0.1:8787/?x=7'` and `?x=-1` with `run(x: i32)` | `14` and `0` |
| `rusterpret serve ./examples/site`, then `curl` on `/`, `/about` and `/double?x=21` | the start page with `21 doubled is 42.`, the static page as HTML, `42` |
| `let x = 21;` changed to `let x = 50;` in `index.rs` | `50 doubled is 100.` on the next request |
| opening the address in a browser, editing the file, reloading | not repeated for 0.0.2, because the browser of the test machine may not open local addresses. Last run with 0.0.1 on the Mac |
| `cargo test` | 29 tests passed |
| `cargo test --release --test acceptance benchmark -- --ignored --nocapture` | the measurements in `BENCHMARKS.md` |
| `uv run --no-project testctl.py full` | format, lint, tests, deep random run and package passed |

The one-line installer and the installation from crates.io can only be run once a version is public.
That check is the last step of every release, and its result is recorded in the changelog. The path
for a machine without Rust was run with an empty home directory, so that nothing on the test machine
was changed. Its result is in the changelog as well.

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

## Known limits of 0.0.2

- One entry point per page with at most one parameter, `x: i32`. A page answers only with the value
  `run` returns: no own status codes, headers or cookies, and no forms, because only `GET` is accepted.
- A file is checked when a request arrives. There is no background watcher.
- Only the newest content of each page is kept. Returning to an earlier content prepares it again.
- One thread per connection, no keep-alive. This is a development server for one machine.
- An analysis that never ends is not stopped. The request that started it waits, other pages answer.
- Installing needs the Rust toolchain manager and 1.0 to 1.4 GB for the pinned toolchain.

## License

Rusterpret is licensed under either of

- Apache License, Version 2.0 ([`LICENSE-APACHE`](LICENSE-APACHE))
- MIT license ([`LICENSE-MIT`](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
Rusterpret by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any
additional terms or conditions.
