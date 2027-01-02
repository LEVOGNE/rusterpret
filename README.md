<p align="center">
  <img src="docs/logo.png" alt="Rusterpret" width="200" height="200">
</p>

# Rusterpret

**English** · [Deutsch](docs/de/README.md) · [Español](docs/es/README.md) · [Français](docs/fr/README.md) · [Türkçe](docs/tr/README.md) · [العربية](docs/ar/README.md)

<p align="center">
  <img src="docs/demo.gif" alt="Rusterpret playground: the compiler reports a type error in the preview, line 2 is fixed, and the page shows Total: 42" width="900">
</p>

## Use with Codex or Claude Code

An assistant can write a Rust page with Rusterpret, read what the compiler says about it, correct
it and run it, while you watch the result in your browser. [Install Rusterpret](#install) first.
Then open a terminal in an empty folder and start one of the two clients with Rusterpret as its
MCP server for this folder:

```console
$ codex -c 'mcp_servers.rusterpret={command="rusterpret",args=["mcp",".","--port","0"]}'
```

```console
$ claude --mcp-config '{"mcpServers":{"rusterpret":{"command":"rusterpret","args":["mcp",".","--port","0"]}}}'
```

Both commands give the client the server for this session only; `codex mcp add` and
`claude mcp add` would write it into the configuration of the client. The server lives as long as
the session, and it serves the folder to your browser as well, on a free port of `127.0.0.1` that
the system picks. The assistant gets the address from Rusterpret and tells you. Give it this
prompt:

```text
Use the Rusterpret tools to create index.rs with this page:

pub fn run() -> String {
    let total: i32 = "42";
    format!("<h1>Rusterpret</h1><p>Total: {total}</p>")
}

Request / and show me what the compiler says. Then change line 2 to
let total: i32 = 6 * 7;
request / again, and tell me the address where I can see the page in my browser.
```

This ran on 2026-12-04 on a MacBook with Apple M5 Max and macOS 27.0.1, with the code of this
version, in the interactive interface of Codex CLI 0.174.0 and of Claude Code 2.1.336. Each
client wrote `index.rs`, got status 500 with `error[E0308]: mismatched types` at `index.rs:2:22`,
changed line 2, got status 200 and named the address. A browser there showed the diagnostic and
then "Total: 42". The recorder of the run set the port to 29480, because the machine allowed that
run only a fixed range of ports.

Codex asked before every call of a tool that changes files or runs a page, here `write` and `get`
("Allow the rusterpret MCP server to run tool "write"?"), and not before `about`, which only
reads. While the server started, it looked through the folder with its own shell without asking.
Claude Code asks according to the permission mode you set: in its default mode it asked "Do you
want to proceed?" before every call of a tool of Rusterpret, `about` included, and in its
automatic mode it asked nothing.

The first start prepares the standard library, once. With an empty cache folder the tools reached
Codex 14.9 s and Claude Code 12.1 s after the start of the client on that MacBook, and both
clients waited for them. Codex 0.174.0 started the server a second time while it waited, and the second process found
the library the first one had prepared. On Linux the preparation takes about 15 s, and no client
has run there yet. How the clients were run is in
[`research/2026-12-04-clients/`](research/2026-12-04-clients/mac-acceptance.txt).

**Save. Reload. See.** Plain Rust that answers in the browser the moment the file is saved.

Rusterpret is a Rust interpreter with its own HTTP server. You write an ordinary `.rs` file, save it and
open an address. Rusterpret lets the real Rust compiler front end parse, type-check and borrow-check the
file, then runs the result itself and sends the answer back. Change the file, reload, and the new code
answers. The server process never restarts and nothing is built in between. A folder of such files
is a website: pages written in Rust that answer with HTML, next to ordinary files.

What you do by hand, a program can do too: Rusterpret has an MCP server for assistants and an
HTTP API for scripts, see [MCP and API](#mcp-and-api). And `rusterpret playground` puts an editor
and a preview of one page next to each other in the browser, see
[A playground in the browser](#a-playground-in-the-browser).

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
about 15 seconds, once, and needs no network. Since 0.1.29 there are two prepared libraries of
about 101 MB each: one for `rusterpret serve` without the interface and one, whose files name the
toolchain by the placeholder `<toolchain>`, for the interface for programs (`--api`,
`rusterpret mcp`, the playground). A machine that uses both ways keeps both, and the first start in
the second way prepares the second one, again about 15 seconds. The 15 seconds are those of the
Linux machine of the measurements; on a Mac with Apple Silicon three first starts in turn took 7.4,
8.1 and 8.5 seconds with 0.1.42.

On a Mac the script first checks for the Command Line Tools of Xcode, which every Rust program needs
for linking. If they are missing, it stops before downloading anything and names the command that
installs them. On Linux it checks for a C compiler (`cc`) in the same way, because Rust uses it as the
linker. If the script had to install Rust, open a new terminal afterwards so that the `rusterpret`
command is found.

If you prefer to type it yourself, these are the two commands the script runs once Rust is there:

```console
$ rustup toolchain install nightly-2026-11-14 --profile minimal --component rustc-dev --component llvm-tools --component rust-src
$ rustup run nightly-2026-11-14 cargo install rusterpret@0.1.49
```

`rusterpret --version` or `-V` prints the installed version, such as `rusterpret 0.1.49`; up to
0.1.17 it printed the usage instead.

Rusterpret 0.1.49 is tested on Linux on x86_64. Its tests also run with the standard library of
macOS on Apple Silicon, interpreted on Linux. On a MacBook with Apple M5 Max and macOS 27.0.1 the
agent "Rusterpret Debugger" installed 0.1.7 with the installer of this README, taken from the tag
`v0.1.7`, served the first page and its change, and ran the tests: two of them failed. 0.1.8 changes
the server and the test for both, and on the same MacBook the published 0.1.8 installed with the
same installer, served the first page and its change, and passed all 80 tests. The code and the
tests of 0.1.9 passed all 84 tests on the same MacBook after 0.1.9 was published, and the published
0.1.10 passed its installation, its first page and its change, all 88 tests and the storage example
there. The published 0.1.11 passed its installation, its first page and its change, 86 of its 90
tests and the storage example there; the agent left out the four tests that swap a folder while a
call runs, so they have not run on a Mac. Before 0.1.12 was published, its code passed 86 of its 93
tests there as the candidate `714fb6c`, with the seven tests that change a folder while a call or a
read runs left out in the same way. Before 0.1.13 was published, its code passed 94 of its 106 tests
there as the candidate `aa1e014`: the agent left out the same seven tests and three that try to read
outside the served folder or the session of another visitor, and the two tests of a session behind a
virtual machine run on Linux only. The page of the playground was checked there in Chromium 158.
Before 0.1.14 was published, its section for assistants passed its runs and 87 of its 98 tests there
as the candidate `45d925e`, before it was joined with the playground of 0.1.13: the agent left out
the same seven tests, two in which a page tries to get round the border of the served folder, and
two that start the server on a port the system picks, which that machine did not allow. The joined
code of 0.1.14 and the code of 0.1.15 and 0.1.16 ran on Linux only before their publication, because
the machine of the check was not available. After its publication, 0.1.17 installed from crates.io
with `--locked` on the same MacBook, its first change gave 1 and then 3 as `cargo run` does, and 217
of its 226 tests passed there: four failed because they expected the native side of Linux, which
0.1.18 states per platform, and 5 were ignored. After its publication, 0.1.18 installed from
crates.io with `--locked` on a Mac with macOS 27.3 on arm64: 225 of its tests passed there, 3 failed
because they expect the native side of Linux and pass when the Mac is named as the target, 5 were
ignored and 7 left out. After its publication, 0.1.19 installed from crates.io with `--locked` on a
Mac with macOS 27.3 on arm64: its first change was served by the same process, a missing lockfile
was written byte for byte as `cargo run --offline` writes it, and a workspace above the cache folder
left the same standard library in three forms. Of its 259 tests, run there without a target named,
223 passed, 3 failed because they took the native side of Linux and pass when the Mac is named as
the target, 4 were ignored and 29 left out: those that need a named pipe or a redirected source of
cargo, that swap a folder while a call runs, or that read the memory of the server from `/proc`.
After its publication, 0.1.20 installed from crates.io with `--locked` on a Mac with macOS 27.3 on
arm64: its first change was served by the same process, and without the interface a flag, a lint
level and `env!("CARGO_PKG_NAME")` in a page and in a library answered as `cargo run` did there. Of
its 270 tests, run there without a target named, 231 passed, none failed, 3 were ignored and 36 left
out by the rules of the machine of the check, none of them for a property of macOS. Before its
publication, the code of 0.1.21 at the commit `0b3970f` ran on the same Mac: a project with a
library named for Windows and one with a library named for Linux answered as `cargo run`, each with
a lockfile that was missing, out of date and up to date, and the lockfile was byte for byte the one
of cargo. Of the 312 tests of that commit, run there without a target named, 259 passed, none
failed, 3 were ignored and 50 left out by the rules of the machine of the check. After its
publication, 0.1.21 as installed from crates.io ran there too: a page changed under one server
process and answered 200 before and after, of the 315 tests of the tag 262 passed, none failed, 3
were ignored and 50 left out, and a library named for Windows only answered as `cargo run` with its
lockfile byte for byte. After its publication, 0.1.22 as installed from crates.io with `--locked`
ran there too: a page changed under one server process and answered 200 before and after, of the 362
tests of the tag 299 passed, none failed, 13 were ignored and 50 left out by the rules of the
machine of the check, and a workspace with `members = ["crates/*"]` answered as `cargo run` without
the interface. Before its publication, the code of 0.1.23 ran there twice: an overflow and a panic
inside the standard library gave the message and the place of native Rust through the HTTP API and
MCP, and the processes a server leaves were found without `/proc`. `cargo test` without a list kept
by hand did not run there for 0.1.23: the checking agent leaves tests out by the rules of his
machine, 52 of 368 in the first run, and 8 more did not run because he had switched `mkfifo` off.
After its publication, 0.1.23 as installed from crates.io with `--locked` ran there too: a page
changed under one server process and answered 200 before and after, and a value thrown with
`panic_any`, an overflow of `pow` and an abort after a caught panic gave through MCP the kind, the
message and the place of native Rust, the abort with the place of its call, which native Rust does
not print. Of the 372 tests of the tag, run there without a target named, 290 passed in full, 2
passed without the part that reads `/proc` or the peak of memory, 8 reported ok without having run
because `mkfifo` was replaced, none failed, 25 were ignored and 47 left out by the rules of the
machine of the check. Before its publication, the code of 0.1.24 ran there: behind the interface
a crate was compiled by a compiler with an emptied environment and answered as natively, and a
panic inside a crate named `<cargo-home>/vendor/…` in the answer, in the data and in the log, with
the cargo home spelled in two ways. Of its 381 tests 290 passed in full, 1 passed without the peak
of memory, 8 reported ok without having run because `mkfifo` was replaced, none failed, 25 were
ignored and 57 left out by the rules of the machine of the check, among them eight of the ten new
tests of the places. After its publication, 0.1.24 as installed from crates.io with `--locked`
ran there as well: behind the interface a local crate answered `42` from an empty cache and `43`
after a change, as natively, and a panic inside it named `<cargo-home>` in every answer and in the
log. Before its publication, the code of 0.1.25 ran there: pages, modules and a local library
answered as cargo with and without the interface, and a module that is used and not declared
got no hint behind the interface. A file outside the served folder in its states was not tried
there. After its publication, 0.1.25 as installed from crates.io with `--locked` ran there too:
16 comparisons of a page, a module and a local library with `cargo run`, with and without the
interface, agreed. After its publication, 0.1.26 as installed from crates.io ran there as well: a
crate of a directory source that includes a file by the path of its manifest answered as cargo
did behind the interface, and a module named by an absolute path was refused there. What a crate
or a page reads outside its folder was not tried on a Mac. Before its publication, the code of 0.1.27 ran there: 40 answers of pages, modules, a
local library and a crate agreed with cargo with and without the interface, and the tests passed
with none failed. After its publication, 0.1.27 as installed from crates.io with
`--locked` ran there as well: 36 answers agreed with cargo with and without the interface, and the
tests of the tag passed with none failed. Before its publication, the code of 0.1.28 ran there:
a crate compiled again answered as cargo with and without the interface, and a socket in the place
of a module was refused with 501. After its publication, 0.1.28 as installed from crates.io with
`--locked` ran there as well: a page, its change and a change of a local crate answered as cargo
with and without the interface, and the tests of the tag passed with none failed, for the first
time without a list of tests left out by hand. Before its publication, the code of 0.1.29 ran
there: without the interface ten answers were the same bytes as those of 0.1.28 as installed, behind
it the library was named `<toolchain>` also through `/tmp` against `/private/tmp` and through a
second name of the toolchain, and the tests passed with none failed and none left out by hand.
After its publication, 0.1.29 as installed from crates.io with `--locked` ran there as well: a
page and its change in the same process, the second prepared library beside the first after a start
with the interface, and the tests of the tag with none failed and none left out by hand.
0.1.30 to 0.1.35 ran there before their publication and, as installed from crates.io with
`--locked`, after it, and the tests of each tag passed with none failed and none left out by hand.
For 0.1.33 a page that is a target of its package answered with the name `cargo run` gives that
target, in four cases with and without the interface, and a single file kept `rusterpret_source`.
0.0.1 was tested on macOS on Apple Silicon.
Windows is not supported yet.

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
rusterpret 0.1.49 serving hello.rs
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

Parameters are found by their names. `run` may take several, of any integer type up to 128 bits, of
`bool`, of `&str` and of `Option<&str>`, which is `None` when the value is missing:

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
- A file without an extension does not take the address of a program of the same name: if `about.rs`
  and a file `about` both exist, the program answers at `/about`, and the response and the log name
  `about` in the same way. That file has no other address, so a browser does not get it while the
  program is there. The interface for programs still reads it.
- Every page is prepared and cached on its own. `?x=` works on every page whose `run` takes `x`.
- `.rs` files are never delivered as files, not even as `/index.rs`. Files and folders whose names
  start with a dot are not delivered, and neither is anything a symbolic link points to outside the
  folder.
- An address finds a file only in the spelling of its name in the folder: `/About` does not find
  `about.rs`. This is built for a file system that does not tell upper from lower case, as that of
  a Mac, and checked on Linux and with 0.1.8 and 0.1.9 on a Mac.
- The content type follows the extension: HTML, CSS, JavaScript, JSON, web manifest, SVG, PNG, JPEG,
  GIF, WebP, AVIF, ICO, WebAssembly, WOFF, PDF, MP4, WebM, MP3, otherwise `application/octet-stream`.
  Files are streamed, not loaded into memory.
- HTML is sent with `Content-Security-Policy: default-src 'self'; frame-ancestors 'none'`: a page may
  load styles, scripts and images from the same server and nothing else. All other answers get
  `default-src 'none'`.

## Forms

A page can answer a form. Next to `run` it declares `pub fn post`, which the server calls for a
`POST` to the address of the page. Its parameters are read by name from the form, as those of `run`
are read from the address. A function that wants to choose its status and a `Location` returns a
struct with the fields `status: u16`, `location: Option<String>` and `body: String`. The name of
the struct is yours. A parameter of the type `Option<&str>` is `None` when the value is missing.

`examples/formular/vorgang.rs` shows a case with a button "Erledigt". The button sends the number
of the case to the same address, the page answers `303 See Other`, and the browser follows to a
confirmation:

```rust
pub struct Antwort {
    pub status: u16,
    pub location: Option<String>,
    pub body: String,
}

pub fn post(id: &str) -> Antwort {
    if id != VORGANG.id {
        return Antwort::seite(
            400,
            "<h1>Ungültige Vorgangs-ID</h1>\n<p>Das Formular nennt keinen bekannten Vorgang. Erwartet wird zum Beispiel A-101.</p>\n",
        );
    }
    Antwort {
        status: 303,
        location: Some(format!("/vorgang?erledigt={id}")),
        body: String::new(),
    }
}
```

`run(erledigt: Option<&str>)` shows the case with its form when `erledigt` is missing, and the
confirmation for `/vorgang?erledigt=A-101`. `Antwort::seite` wraps a text in an HTML document with
the given status.

```console
$ rusterpret serve ./examples/formular
```

Open http://127.0.0.1:8787/vorgang in your browser and press "Erledigt". The browser shows the
confirmation at `/vorgang?erledigt=A-101`. Reloading it asks for that address again and does not
send the form a second time. Change a text in `vorgang.rs`, save and reload: the server, still
running, shows the new text.

The same with `curl`, which shows the status and the `Location`:

```console
$ curl -i -d id=A-101 http://127.0.0.1:8787/vorgang
HTTP/1.1 303 See Other
Content-Type: text/html; charset=utf-8
Content-Security-Policy: default-src 'self'; frame-ancestors 'none'
Cache-Control: no-store
X-Content-Type-Options: nosniff
Referrer-Policy: no-referrer
Connection: close
Content-Length: 0
Location: /vorgang?erledigt=A-101
X-Rusterpret-Steps: 960
X-Rusterpret-Version: 1
X-Rusterpret-Prepared: reused

$ curl -i -X POST http://127.0.0.1:8787/vorgang
HTTP/1.1 400 Bad Request
...
Form field id is missing: `post` takes `id: &str`.
```

The confirmation says that the form was processed. This page stores nothing, so the case is open
again at the next visit. How a page keeps what it is sent shows the next section,
[Storing data](#storing-data).

A program sends the same form through the interface, with `run` and the fields in `form`. Started
with `--api` and the token `my-secret`, the server answers:

```console
$ curl -H 'Authorization: Bearer my-secret' -H 'Content-Type: application/json' -d '{"page":"/vorgang","form":{"id":"A-101"}}' http://127.0.0.1:8787/.rusterpret/api/run
{"status":303,"content_type":"text/html; charset=utf-8","headers":{"Location":"/vorgang?erledigt=A-101","X-Rusterpret-Steps":"960","X-Rusterpret-Version":"1","X-Rusterpret-Prepared":"fresh"},"body":"","encoding":"utf-8","bytes":0,"truncated":false,"printed":"","printed_bytes":0,"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}}
```

The tool `run` of the MCP server takes the same `form`. The interface does not follow the
`Location`: the program reads it and asks for it with `get`.

What the server does with a form:

- It takes a form only from its own address. `Host` has to be `127.0.0.1:<port>` or
  `localhost:<port>`, an `Origin`, if the browser sends one, has to name that address, and
  `Sec-Fetch-Site: cross-site` or `same-site` is refused. Otherwise the answer is 403, so another
  website open in the same browser cannot send a form to a page.
- It reads `application/x-www-form-urlencoded`, with `+` as a space and `%XX` as a byte of UTF-8.
  Other encodings, such as `multipart/form-data`, are answered with 415.
- It reads at most 64 KiB. A larger `Content-Length` is answered with 413 before the body is read. A
  body that ends before its `Content-Length` is answered with 400, one that stops arriving for 5
  seconds with 408, and `Transfer-Encoding` with 400.
- A field that is missing is answered with 400 and its name, unless the parameter is an
  `Option<&str>`, which is then `None`. A field given twice or one that is not valid
  percent-encoded UTF-8 is answered with 400 and its name, also for an `Option<&str>`.
- A page without `pub fn post`, and a file of the folder, answer a form with 405 and `Allow: GET`. A
  private `fn post` is an ordinary function of the page, not an entry point.
- The status of a page answer is one of 200, 201, 202, 301, 302, 303, 307, 308, 400, 403, 404, 409,
  410, 422, 429, 500 and 503. A `Location` is a path on this server: it starts with a single `/`
  and holds only visible ASCII characters. A status from 300 to 399 needs one. A page that answers
  otherwise gets 500 with the reason.
- The body of a page answer is sent as HTML.

## Storing data

A page keeps data in files, with `std::fs` as in any Rust program. What it writes is there at the
next request and after a restart of the server. `examples/ablage/` marks cases as done and keeps
them in `.daten/erledigt.txt`:

```console
$ cd examples/ablage
$ rusterpret serve
```

Open http://127.0.0.1:8787/vorgaenge, press "Erledigt" next to A-101, stop the server with Ctrl+C,
start it again and reload: A-101 is still done. `vorgaenge.rs` shows the list and takes the form,
`speicher.rs` stores a case. Storing is ordinary Rust:

```rust
pub fn erledigen(&self, id: &str) -> io::Result<bool> {
    fs::create_dir_all(&self.ordner)?;
    let sperre = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(self.ordner.join(Self::SPERRE))?;
    sperre.lock()?;
    let mut ids = self.erledigte()?;
    if ids.iter().any(|vorhanden| vorhanden == id) {
        return Ok(false);
    }
    ids.push(id.to_owned());
    let entwurf = self.ordner.join(Self::ENTWURF);
    let mut datei = File::create(&entwurf)?;
    for vorhanden in &ids {
        writeln!(datei, "{vorhanden}")?;
    }
    datei.sync_all()?;
    fs::rename(&entwurf, self.ordner.join(Self::LISTE))?;
    File::open(&self.ordner)?.sync_all()?;
    Ok(true)
}
```

The lock keeps two requests that store at the same time from both reading the old list: the server
runs every request on a thread of its own. The whole list is written into a new file and renamed
over the old one, so a reader sees the old list or the new one, and a write that fails leaves the old
list as it was. `post` answers `303 See Other` only after this has returned, and the server sends
an answer only when the function has returned, so the browser gets the confirmation after the case
is stored. A form sent twice stores its case once.

The same with `curl`, started in a copy of `examples/ablage`:

```console
$ curl -i -d id=A-101 http://127.0.0.1:8787/vorgaenge
HTTP/1.1 303 See Other
...
Location: /vorgaenge?erledigt=A-101

$ cat .daten/erledigt.txt
A-101
$ chmod 555 .daten
$ curl -i -d id=A-102 http://127.0.0.1:8787/vorgaenge
HTTP/1.1 500 Internal Server Error
...
<h1>Nicht gespeichert</h1>
<p>Vorgang A-102 wurde nicht gespeichert: Permission denied (os error 13). Der bisherige Stand ist unverändert.</p>
<p><a href="/vorgaenge">Zur Liste</a></p>
</html>
```

The 500 comes from the page, which says why; it has no `X-Rusterpret-Error`, which marks the errors
of Rusterpret itself.

What a page can do with files:

- read and write: `fs::read`, `fs::read_to_string`, `fs::write`, `File::open`, `File::create`,
  `File::create_new`, `OpenOptions`, `Read`, `Write` and `Seek`, `BufReader`, `BufWriter`,
  `set_len`, `try_clone`, `fs::copy`
- folders and names: `fs::create_dir`, `fs::create_dir_all`, `fs::remove_file`, `fs::remove_dir`,
  `fs::remove_dir_all`, `fs::rename`, `fs::metadata`, `fs::read_dir` with the name, path, kind and
  metadata of every entry, `fs::canonicalize`, `std::env::current_dir`,
  `std::env::set_current_dir`, `std::path::absolute`
- links, permissions and times: `std::os::unix::fs::symlink`, `fs::read_link`,
  `fs::symlink_metadata`, `fs::hard_link`, `fs::set_permissions`, `File::set_permissions`,
  `File::set_times`, `File::set_modified`
- durability and locks: `sync_all`, `sync_data`, `File::lock`, `lock_shared`, `try_lock`,
  `try_lock_shared`, `unlock`

An error has the code and the text the system gives, as in a native program, and a test compares 35
cases with the same file built by `rustc`, on Linux and on a Mac. The order of the entries of a
folder is the order the system gives, which native Rust does not promise either, so the test
compares the names sorted. A path that ends with a slash follows the rules of each system: macOS
follows a link before the slash, Linux does not. Every file and folder a request opens is closed when
the request ends.

The working folder of a page is the served folder, or the folder of the file when the server serves
one file: `std::env::current_dir` answers it, and `fs::canonicalize` and `std::path::absolute`
give paths below it, as in a native program started in that folder. `std::env::set_current_dir`
changes it to another folder below the served folder for the rest of the request. The next request
starts in the served folder again.

A request that waits for a lock another request or another program holds waits at most 30 seconds.
Then it ends with 500, `X-Rusterpret-Error: runtime` and a message that names the file, and the log
of the server says that it gave up. `--lock-limit` sets another limit, see
[Command line](#command-line). A page that locks a file it already holds through another
`File`, which would wait forever in a native program, is answered with 501 at once.

**A page reaches only the files below the served folder.** A relative path starts at the folder the
server serves, also for a page in a subfolder, or at the folder of the file when the server serves
one file. A path out of it, with `..`, as an absolute path or through a symbolic link, ends the
request with 501 and names the path. It is not answered with an error a program could take for the
answer of the system. That holds for every call above: a link a page creates must lead into the
folder when it is made, a copy, a hard link and a change of permissions take only paths in it, and
reading a link that leads out, with `fs::read_link` or `fs::symlink_metadata`, ends with 501. The
target of a link a page creates may not hold `..` either, also when it leads inside: such a link
would lead elsewhere once a page or the interface moved it or a folder above it, so the request
ends with 501, and so does a hard link a page makes of such a link. A relative target without `..` leads down from the folder of the link, an absolute
one names one place, and neither leads out after a move. A link you lay yourself may hold `..`, and
a link of a page may pass through it. When a move makes such a link lead out, every access through
it is refused like any other path that leads out, by a page, by the interface and by the compiler.
A program outside Rusterpret that works on the folder follows the link as the system does.
`fs::read_dir` lists the names of a folder as the system gives them, a link that leads out among
them. The border also holds while the folders on a path change: every path is
walked from an open descriptor of the served folder, one folder at a time, and used relative to the
open folder that holds its last name, so a folder that is swapped for a link to somewhere else while
a call runs cannot lead the call out. The server reads a file it delivers and the source of a page
in the same way, so a link that a page makes after the server checked an address cannot lead the
answer out either. The server delivers no file whose path has a part that starts with a dot, so data
in a folder such as `.daten` cannot be fetched by a browser.

While the interface for programs is on, a page reaches only the files the interface reaches: the
served file alone when the server serves one file, and otherwise no path with a part that starts
with a dot. Other paths are answered with 501 then, and so is a listing of a folder that holds such
a name, when `fs::read_dir` reaches it, and a link to such a name (see
[What a page can read while the interface is on](#what-a-page-can-read-while-the-interface-is-on)).
`examples/ablage` stores with `rusterpret serve`. A page that is to store through the interface too
keeps its data in a folder without a dot, which the server also delivers to a browser.

## A library from crates.io

A folder with a `Cargo.toml` and a `Cargo.lock` is a project, and its pages may call the libraries
the project depends on. `research/2026-12-04-first-crate/project/` is such a project, the one the
tests of the first external crate use, in a checkout of this repository: its page `index.rs` calls
`strsim` 0.11.1 from crates.io.

```rust
pub fn run() -> i32 {
    match strsim::hamming("café", "cafe") {
        Ok(distance) => distance as i32,
        Err(_) => -1,
    }
}
```

```console
$ cd research/2026-12-04-first-crate/project
$ rusterpret serve
rusterpret: preparing the dependencies of /home/you/rusterpret/research/2026-12-04-first-crate/project with cargo ...
prepared the dependencies of /home/you/rusterpret/research/2026-12-04-first-crate/project in 336 ms (ready: strsim 0.11.1)
rusterpret 0.1.49 serving /home/you/rusterpret/research/2026-12-04-first-crate/project
http://127.0.0.1:8787/
$ curl http://127.0.0.1:8787/
1
```

Change `"cafe"` to `"Kanu"`, save and reload: `3`. `cargo run` of the same project prints `1` and
`3` as well.

**When the server starts on a project, it prepares the dependencies before it prints its address.**
It runs `cargo metadata` and `cargo check` of the toolchain of Rusterpret, against the standard
library it prepared, so that the compiler keeps the MIR of every function of a dependency. Nothing
is linked and no code of a dependency runs: the interpreter runs their MIR as it runs the page's.
Cargo runs offline (`--frozen`) with your cargo home: it uses what your own `cargo build` or
`cargo fetch` downloaded, and **Rusterpret downloads nothing**. When a source is missing, the page
answers 500 with the message of cargo and the advice to run `cargo fetch` in the project once. Since
0.1.20 this preparation takes about a third of the time of 0.1.19, 115 to 118 ms instead of 310 to
315 ms at a later start on a project with one crate, because cargo keeps what the compiler told it;
the tables are in [`BENCHMARKS.md`](BENCHMARKS.md). Since 0.1.19 Rusterpret writes `Cargo.lock`
where `cargo run` would write it: when the file is missing or does not fit `Cargo.toml`, and only
when that needs no network. The log says so and `describe` names the file under
`dependencies.written`. Since 0.1.21 this holds also for a lockfile that names a package nobody
needs any more: it loses that package as `cargo run` takes it out, and a lockfile that cargo would
leave as it is is not touched. Nothing else in the project is written, and what cargo checks stays
in the cache folder, not in the `target` folder of the project.

**A change of a page prepares only the page.** A change of `Cargo.toml`, `Cargo.lock` or a
configuration file of cargo prepares the dependencies again, and the next request waits for that, up
to the limit of an analysis (`--analysis-limit`). At the limit it is answered with 503, and the
preparation goes on for a later request. When cargo fails, the page answers 500 with the message of
cargo, and the server goes on serving; the dependencies are prepared again when one of those files
changes or the server starts. A page in a project is compiled with the edition of its package and
the features its package turns on. The operation `describe` of the interface names the state of the
dependencies and their packages.

**What Rusterpret refuses before `cargo check` runs.** Cargo itself decides what a project asks for:
Rusterpret reads the graph of `cargo metadata` and the plan of `cargo check --unit-graph`, which
lists every unit `cargo check` would build without building one, and never the text of `Cargo.toml`
on its own. It refuses with 501:

- a build script and a procedural macro, and anything else that would be built for your machine to
  run there, because `cargo check` would run it natively;
- a source other than crates.io and your own libraries: a dependency from git or from another
  registry, a path dependency outside the served folder, and a package that `[patch]` or `[replace]`
  takes from a folder, see [Your own libraries](#your-own-libraries);
- a project inside the workspace of a folder above, and a workspace without a package at its root.

Cargo itself refuses every unstable feature that `cargo-features` in a manifest asks for, in every
spelling, because Rusterpret starts it with `-Zallow-features=`: through such a feature a profile
could make the compiler load a library of native code even while it only checks. A feature cargo has
stabilized, such as `edition2024`, it accepts, as natively, and an empty list as well. Since
0.1.44 a project that cargo refuses so is answered with 501 and not with the 500 of a diagnostic,
and the answer names the file. Two things must hold for it: Rusterpret itself finds the place, by
reading the manifests cargo reads for the project (its own, those of its local libraries, the one
`package.workspace` points to or those of the folders above up to the first workspace) for
`cargo-features` and the configuration files for a table `unstable`; and cargo says that the
feature is not in the list of allowed features. A project with such a line whose cargo fails for
another reason keeps its 500 and its message. Since 0.1.45 a crate of a registry whose own manifest
asks for an unstable feature of cargo is read for it as well and named in the answer, "the manifest
of the crate `…`", also where it lies under `registry/src` of the cargo home (until 0.1.44 a 500
with the message of cargo). And since 0.1.45 `rustflags` in a profile, beside
`[unstable] profile-rustflags = true` in a configuration of cargo, which builds natively, is
answered with 501 that names the file; without the unlocking it stays the 500 `cargo run` gives
as well.
`codegen-backend` and `panic = "immediate-abort"` in a profile stay a 500 when a configuration
unlocks them: natively the first needs a real backend of the compiler, and `cargo run` refuses the
second without a standard library built for it. Unstable settings of cargo that could do
the same or change the linker, from a configuration or from the environment, are switched off for
every call. Cargo reads a private copy of exactly the `Cargo.toml` and `Cargo.lock` Rusterpret read,
so a file written while cargo works is not what cargo checks. As a last layer, the linker for build
scripts and procedural macros is a program that does not exist, and a wrapper of rustc from a
configuration is not used.

**Whom this trusts.** Without the interface for programs, Rusterpret prepares the dependencies on
the same trust as your own `cargo build`: with your environment and your configuration of cargo,
which can still set `[patch]`, `[source]`, `paths` and `include` for the preparation.
Without the interface, a name from `[env]` reaches a page or a library that asks for it with `env!`
or `option_env!`, as natively. A name that begins with `RUSTERPRET_` is reserved for
Rusterpret: since 0.1.27 a configuration that sets one under `[env]`, with or without `force`, is
answered with 501 and that name, with and without the interface. Since 0.1.41 the same holds for a variable by which the loader of programs, the C library or a
shell loads code into a program (`LD_*`, `DYLD_*`, `GCONV_PATH`, `GETCONF_DIR`, `BASH_ENV`, `ENV`,
`BASH_FUNC_*`, `SHELLOPTS`, `BASHOPTS`, `PS4`, `IFS`): the
project is answered with 501, with the interface and without. From 0.1.16 to 0.1.40 `LD_PRELOAD`
under `[env]` loaded the library it names into the compiler and into the processes of Rusterpret. While the interface is on, a project is answered with 501 as soon as
a configuration of cargo that holds for it sets `[env]`, whatever the page asks for, and the answer
names no name, no value and no file. While the interface is on, it guards against what a program
that drives it or a page can write, which is the files without a dot in the served folder: they can
write `Cargo.toml`, but no `.cargo` folder, cargo gets no environment but `PATH`, `HOME` and
`TMPDIR`, and a setting of `[unstable]` that is not true or false is refused. The message of cargo
then reaches neither the answer nor the log of the interface, because cargo quotes the files it
reads, also a `Cargo.toml` outside the served folder that a path dependency names; the answer names
the kind of the failure and the file in the cache folder where you find the message. With `--api` or
`rusterpret mcp` the server does not start when the served folder lies inside its cache folder, or
its cache folder inside the served folder below a first name without a dot; below a first name with
a dot, as `.cache` when you serve your home folder, the cache stays out of reach of the interface
and of a page. Nor does it start when the path of its cache folder leads through a folder or a link
in the visible part of the served folder, because a program could then decide where the next start
puts the cache. Set `RUSTERPRET_CACHE` then. A session of the playground prepares no dependencies
and answers a `Cargo.toml` as not supported there. A server that serves one file reads no
`Cargo.toml`. The cache folder belongs to the user who starts the server and does not belong below
the served folder: it holds the prepared standard library and what cargo keeps for a project, among
it the answers of the compiler, and who can write there decides what a page answers. Without the
interface a page writes there with your rights when the folder lies below the served one.

## Your own libraries

An application of several Rust packages names its own libraries with a `path`. A project may do so
for libraries below its folder. `research/2026-12-05-local-library/project/` is such a project: its
`Cargo.toml` names `mylib = { path = "mylib" }`, and its page calls a function of it.

```rust
// mylib/src/lib.rs
pub struct Counter {
    pub start: i32,
}

impl Counter {
    pub fn next(&self) -> i32 {
        self.start + 1
    }
}

pub fn value() -> i32 {
    Counter { start: 0 }.next()
}
```

```rust
// index.rs
pub fn run() -> i32 {
    mylib::value()
}
```

```console
$ cd research/2026-12-05-local-library/project
$ rusterpret serve
$ curl http://127.0.0.1:8787/
1
```

Change `self.start + 1` to `self.start + 2` in `mylib/src/lib.rs`, leave the page as it is, save and
reload: `2`. `cargo run` of the same project prints `1` and `2` as well. The same holds through the
HTTP API, MCP over HTTP and MCP over standard input, when a program writes the file of the library
with `write` and calls `run`.
`describe` names every local library under `libraries` of `dependencies`, with its name, its path,
the arguments it is compiled with and the libraries it uses, and the settings of the page under
`page`.

**A change of a library prepares the library and the page, without cargo.** Cargo plans the local
libraries when the server starts and when `Cargo.toml`, `Cargo.lock` or a configuration file of cargo
changes: the plan of `cargo check --unit-graph` gives the edition of each library, its features, its
profile and its dependencies. The analysis process then compiles the library itself, with the
arguments that `cargo check -v` passes to `rustc` for the same unit, which a test compares. Every
compile gives the library a new name for the compiler, so no translation of an earlier version
runs, also when only the body of a function changed under the same name and signature. Cargo itself
would not tell the two apart: it names a path package by its place, not by its content. Whether the
library is compiled again is decided by the content of the files it reads, so a file whose time
goes back is seen as well. The files a library reads are watched like the files of a page, so a
change of one of its modules, or a module file that was missing and is written, prepares it again
at the next request.

What runs:

- libraries below the folder of the project, named by a relative path in its `Cargo.toml`;
- a library that another local library uses, named by a relative path in the `Cargo.toml` of that
  library;
- their dependencies from crates.io, their features as the project turns them on, their editions
  2021 and 2024, and the profile of the project with its overflow checks.

A test runs a project of two libraries, one of edition 2021 with a feature and `strsim` from
crates.io, one of edition 2024, through the server and through `cargo run`, with the feature on and
off, an overflow and a panic, and compares every answer. In each library the temporary of an
`if let` is dropped as its edition decides.

Since 0.1.18 a library may also be named by an absolute path below the served folder, while the
interface for programs is off. A library that the project names only under `[dev-dependencies]`, or
only under `[build-dependencies]` while the project has no build script, does not act on the page
and is left alone, as `cargo run` leaves it. Since 0.1.21 a library named only for another target,
such as one under `[target.'cfg(windows)'.dependencies]`, is left alone in the same way, where
0.1.19 and 0.1.20 answered 500 for the project. A library named by an absolute path in one manifest
and by a relative path in another is one package since 0.1.36, as cargo takes it; before, it answered 501.

Since 0.1.22 the `Cargo.toml` of the page may name members of a workspace beside its package:
`members`, also by a pattern such as `crates/*`, `exclude`, and what `[workspace.package]`,
`[workspace.dependencies]` and `[workspace.lints]` give the members. A member is a local library
like any other, the lockfile holds every member as `cargo run` writes it, and a member that arrives
below a pattern or goes is followed at the next request. A member nobody uses is not built, and its
build script does not run. While the interface for programs is on, a pattern with a part that begins
with `*`, `?` or a set that holds the dot is refused with 501: the patterns of cargo meet names that
start with a dot, which the interface does not reach, and no answer may tell a program whether such
a name is there. So the usual `members = ["crates/*"]` answers 501 while the interface is on; write
`members = ["crates/[a-z]*"]`, which runs with and without it, or name the members one by one.

What answers 501, not supported yet: a workspace without a package at its root or with `default-members` that leave the page out, `default-members` beside the page of which one has a binary, which `cargo run` cannot choose between either (since 0.1.36 other members beside the page are built as `cargo run` builds them and unite their features with those of the page), a `Cargo.toml` of a local library of more than 16 MiB, a library reached through a link
inside the served folder, a library named by an absolute path while the interface for programs is
on, and, as before, a library with a build script or one that is a procedural macro, because cargo
or the compiler would run their code natively. A path that leads out of the served folder, directly
or through a link, is refused before cargo opens anything there. While the interface for programs is
on, a library below a name with a dot is refused as well, and a refusal names no package of a local
library. A page or a library that asks with `env!` or `option_env!` for a variable cargo sets for a
package, such as `CARGO_PKG_NAME`, gets the value `cargo run` gives it, and without the interface a
name from `[env]` of the configuration of cargo as well; a variable that cargo and the toolchain set
for the build itself, such as `LD_LIBRARY_PATH`, is answered with 501 that names it (the names of
macOS are `DYLD_LIBRARY_PATH` and `DYLD_FALLBACK_LIBRARY_PATH`; the second was run on a Mac with
0.1.42, the first was not). A question for a variable Rusterpret sets or reads for itself,
`RUSTC_ICE` or one of the names `RUSTERPRET_…` the program reads, is answered with 501 that names
it when the analysis process has it, and with `None` when it does not (since 0.1.45; until 0.1.44 a
page got `Some("0")` for `RUSTC_ICE`). Since 0.1.47 the same holds on Linux for `MALLOC_ARENA_MAX`
when Rusterpret set it for the analysis process: the question is 501, where a value you set for the
server is read as natively without the interface. Since 0.1.45 a crate cargo compiles for the
project reads
`RUSTC_WRAPPER`, `RUSTC`, `CARGO_TARGET_DIR`, `CARGO_ENCODED_RUSTFLAGS`, the linker of the target
and their relatives as `cargo run` gives them in the environment of the server, and not the values
Rusterpret gives cargo. For `PATH` and `RUST_RECURSION_COUNT` the measure is `cargo run` with the
cargo of the pinned toolchain started by its path, as Rusterpret starts it, and not through the
proxy of rustup, which puts `$CARGO_HOME/bin` in front of `PATH` and counts the second up by one;
for a crate from a registry `RUST_TARGET_PATH` is an empty folder of Rusterpret's, and a local
library reads it as natively on Linux (see Known limits). Since 0.1.20
ten flags for the compiler are taken as `cargo run` takes them, from `build.rustflags` or
`target.<…>.rustflags` in a configuration of cargo and from `RUSTFLAGS` and its relatives in the
environment of the server: `--cfg`, `--check-cfg`, the lint levels `-A`, `-W`, `-D`, `-F` and
`--force-warn`, `--cap-lints`, `-C overflow-checks` and `-C debug-assertions`. Every other flag is
answered with 501 that names the setting and the flag, as is a `build.target` for another machine,
and while the interface is on every flag in the environment of the server. The levels of `[lints]`
in the `Cargo.toml` of the project or of a library it compiles apply as `cargo run` applies them.
`[patch]` and `[replace]` in a `Cargo.toml` or a configuration of cargo are refused before cargo
opens the place they name.

A library compiled before and taken over brings its warnings at every preparation, in
`diagnostics` and in the log of the server, as `cargo run` shows them every time, and the limits of
the diagnostics hold for the page and its libraries together. Since 0.1.18 a local library can
turn on an unstable feature with `#![feature]`, as a page can and as natively with the pinned
nightly. For a crate from crates.io the compiler answers `E0725`, and since 0.1.44 the page answers
501 and names the crate, whatever the feature is and whatever else that crate reports, and says
nothing about whether it builds natively; an error of another crate beside it keeps the 500.
Before, it was the 500 of a diagnostic.

## The idea

Some languages earned their place on the web by being immediate. You put a file on a server, request
it, and it runs. You change a line, reload, and the change is there. Others earned it by asking nothing
of the visitor except a browser. Rust has never felt like that: between saving and seeing there has
always been a build.

Rusterpret is an attempt to give Rust that rhythm and keep the best of both worlds. You keep writing
ordinary Rust. Every request runs code that has passed the real parser, the real type checker and the
real borrow checker. And the distance between an idea and a visible result shrinks to a save and a
reload. A visitor needs nothing but a browser.

This is version 0.1.49. 0.0.1 was the first complete path from a real `.rs` file to an answer in the
browser, for a deliberately tiny part of the language. 0.0.2 made that path correct and reliable.
0.0.3 ran ordinary Rust for the first time: your own data types, modules and the standard library.
0.1.0 was the first version with a proven milestone: its arithmetic was compared with native Rust on
25,456 edge cases, where nothing differed, and on the compiler's own 70 test files for arithmetic,
of which 66 end like the native programs and four are reported as not supported. Since 0.1.0 a panic
unwinds as in native Rust: `catch_unwind` catches it and destructors run. 0.1.1 hardened that
version. 0.1.2 added an interface for programs: an MCP server and an HTTP API. 0.1.3 corrects the
interpreter where it calls functions, among other things errors that returned wrong results, the
worst of them with a closure used as a function pointer and with a trait object converted to its
second supertrait. It lets a request start and end like a process, and it runs ordinary library
calls that 0.1.2 refused, such as `collect` into a `Result` and a search in a long text. 0.1.4 sends
the translated library functions of a page to the server once instead of with every preparation,
compares 22,400 calls with native Rust, and answers `std::process::exit`, the process number and the
texts of errors of the system. 0.1.5 lets a page answer a form with its own status and a redirect.
0.1.6 lets a page keep data in files below its folder, so that what a form sends is still there
after a restart of the server. 0.1.7 prepares a second platform: it answers what the standard
library of macOS asks of the system, among other things its calls for files, and it measures a fresh
installation step by step. 0.1.8 changes what a check on a Mac found: an address finds a file only
in the spelling its folder holds. 0.1.9 lets a page list a folder, copy a file, ask for its working
folder and for canonical paths, set permissions and make and read links, all below the served
folder, and it ends a wait for a file lock after a limit. 0.1.10 reads every branch that the
standard library takes because Rusterpret prepares it in the form it has for Miri, and corrects the
one a page saw without an error: the line that a panic inside some functions of the library names.
It also keeps every line a page prints, which since 0.1.0 lost a line that began like a note of
the panic hook, and on macOS it gives `remove_dir_all` the native result when a folder is swapped.
0.1.11 uses every path of a page where it was checked, through open folders, so that a folder
swapped for a link while a call runs cannot lead it out of the served folder, which with 0.1.10
let 20 of 22 calls out. It lets a page change its working folder and set the times of a file.
0.1.12 does the same for the operations of the interface for programs, for the files the server
delivers, for the source of a page and for the files a page is compiled from while the interface is
on, so that a page may make and move links again while the interface is on. 0.1.13 adds a
playground: an editor and a preview of one page in the browser, with a session of its own for
every tab, on the machine that runs it. 0.1.14 lets Codex and Claude Code drive it through MCP:
a section at the top of this README shows how, and the repository holds an entry for the MCP
Registry and a plugin for Claude Code. 0.1.15 runs pages that call a library from crates.io: a
folder with a `Cargo.toml` and a `Cargo.lock` is a project, cargo prepares its dependencies without
running any of their code, and the interpreter runs them. 0.1.16 gives an assistant the warnings
and the diagnostics of the compiler as data and the rule of the parameters of a page before its
first page. 0.1.17 runs pages whose project names
libraries of its own with a path: a change of one function of such a library gives the new result
at the next request. It also refuses what a native program runs outside the functions it calls,
such as a function in `.init_array`, assembly, a fixed symbol name or a native library the
toolchain does not name. It is still a development tool for one
machine, and the list of what it cannot run yet is further down.

## What 0.1.49 can run

Rusterpret 0.1.49 interprets ordinary Rust. A page is one `.rs` file with the modules it declares.

| Area | Supported in 0.1.49 |
| --- | --- |
| Types | all integer types, `f32`, `f64`, `bool`, `char`, tuples, arrays, slices, `&str`, references, raw pointers, function pointers made from functions and from closures |
| Your own types | structs, enums with data, unions, `impl` blocks, traits with default methods, associated types and constants, generics, trait objects (`dyn`), operator overloading, `Drop` |
| Expressions | every operator, `as` casts, `match` with ranges, guards and bindings, `if let`, `let else`, closures of all three kinds, `?` |
| Control flow | `if`, `loop`, `while`, `for` over any iterator, `break` and `continue` with labels, early `return`, `async fn` and `.await` with an executor written in the page |
| Panics | `panic!`, `catch_unwind`, `resume_unwind`, `panic_any`, `set_hook` and `take_hook`, destructors during unwinding, `std::thread::panicking()`, `#[track_caller]` and `Location::caller()` |
| Standard library | `String`, `Vec`, `VecDeque`, `Option`, `Result`, `Box`, `Rc`, `Arc`, also of trait objects and slices, `Cell`, `RefCell`, `BTreeMap`, `HashMap`, `HashSet`, iterators and their adapters, `collect` into `Result` and `Option`, sorting, searching, also in long texts, parsing numbers, the mathematical functions of `f64` and `f32`, `format!` with every option, `print!` and `println!` (to the log of the server), `Instant` with a clock of its own that never goes back, `SystemTime`, statics, `thread_local!` with and without destructors, `std::thread::current()`, `std::alloc::System`, a `#[global_allocator]` of the page, of a local library or of a crate from crates.io, atomics, `Mutex` and `OnceLock` on one thread, `std::process::exit` (answered with 500 and the exit code), `std::process::id()`, `is_terminal()`, `io::Error` with the text of an error of the system |
| Threads | on Linux, from 0.1.47: `std::thread::spawn`, `Builder` with a name and a stack size, `scope`, `join`, `park` and `unpark`, `yield_now`, `Mutex` and `RwLock` between threads with poisoning, `Condvar`, `Barrier`, `Once` and `OnceLock`, the channels of `std::sync::mpsc`, atomics and `thread_local!` values of each thread. The threads of a request take turns in the one interpreter, see [Threads](#threads). From 0.1.48 also what waits for a time, with or without threads: `thread::sleep`, `park_timeout`, `recv_timeout`, `Condvar::wait_timeout` and `wait_timeout_while`, up to 10 seconds of waiting in a request, and `available_parallelism`, which answers 1. Not on macOS |
| Files | below the served folder: reading, writing, appending, seeking, copying, creating and removing files and folders, listing folders, renaming, metadata, canonical paths, the working folder and changing it, permissions, the times of a file, symbolic and hard links (a link the page makes, also as a hard link of a link, holds no `..` in its target), `sync_all`, `File::lock` with a limit of the wait, with the errors of the system, see [Storing data](#storing-data). On macOS they were checked on a Mac with the storage example and the tests of 0.1.8 to 0.1.10, and with 86 of the 90 tests of 0.1.11, before and after its publication |
| Unsafe code | raw pointers, `transmute`, unions, `Box::into_raw`, 22 functions of `std::arch::x86_64` for SSE2. Undefined behaviour is not detected |
| Several files | `mod name;` next to the page, nested module folders (`outer.rs` with `outer/inner.rs`, or `tree/mod.rs`), `include_str!` |
| Libraries | the dependencies that a `Cargo.toml` and a `Cargo.lock` in the served folder name, from crates.io and already in the cargo home, without build scripts and procedural macros, see [A library from crates.io](#a-library-from-cratesio), and your own libraries below that folder, see [Your own libraries](#your-own-libraries). Run with `strsim` 0.11.1 and with local libraries of the editions 2021 and 2024. Refused with 501: a local library reached through a link, a workspace with members, `panic = "abort"` in the profile; `[lints]` in a `Cargo.toml`, flags for the compiler, `[patch]` and `[replace]`; `#![feature]` in a crate from crates.io gives `E0725`; the crate `libc`, and with it every crate that uses it, is refused for its build script |
| Entry point | `pub fn run`, with parameters of integer types up to 128 bits, `bool`, `&str` or `Option<&str>`, returning an integer, `String`, `&'static str` or a page answer, a struct with `status`, `location` and `body`. `pub fn post` for a form, with the same rules |
| Results | an integer as plain text, text as HTML, a page answer with its own status and `Location` |

Results, text and panic messages are compared in the tests with the same files compiled natively.
Every row of this table is covered by such a test, in the forms the test programs use. That is
not every form the language has: before 0.1.3 function pointers were tested with functions and
never with closures, and a closure used as a function pointer returned wrong results, as did a
trait object converted to its second supertrait (see the [changelog](CHANGELOG.md)). Since 0.1.4
the calls are compared as a catalogue: 20 kinds of call with 10 lists of arguments and 28 types.

What a program reaches and Rusterpret cannot run is **reported explicitly** instead of being run
wrongly. The answer is HTTP 501 and names it:

```console
$ curl http://127.0.0.1:8787/
rusterpret: runtime error in `run`: the program reached a call to the foreign function `libc::unix::chown`, which is not supported yet
```

Not supported yet: files outside the served folder, the owner
of a file, the environment, processes and sockets, three things on macOS (threads, everything
that waits for a time, which is `sleep`, `park_timeout`, `recv_timeout` and `wait_timeout`, and
`available_parallelism`), `async` closures, crates with a build
script or a procedural macro, workspaces without a package at their root, crates from git or from another registry than
crates.io, foreign functions, inline assembly, vector operations beyond the ones the library uses
for text, `f16`, `f128` and the fast-math intrinsics. Refused when the page is prepared, in the
page, a local library or a crate from crates.io alike: a function that the loader of the system runs
before or after `main` because a static puts it into `.preinit_array`, `.init_array` or
`.fini_array` (on macOS `__mod_init_func` and `__mod_term_func`, run on a Mac with 0.1.42 for a
page and a local library, not for a crate from crates.io), or since 0.1.30 into `.ctors` or
`.dtors`, which only some linkers run, assembly with `global_asm!`, a
naked function and an `asm!` anywhere in the code, because its text is not read, and a function or a
static exported under a fixed symbol name with `#[no_mangle]` or `#[export_name]`, which natively
can take the place of a function of the C library, and a native library named with
`#[link(name = …)]` that no crate of the toolchain names, or one of another kind or with a modifier
than the toolchain uses, whose initializers the loader would run, and an item marked
`#[rustc_std_internal_symbol]` by hand outside `#[global_allocator]`. On macOS `pthread` and `dl`
are taken, as on Linux, and `util` is refused with 501, though cargo links it natively there (run
on a Mac with 0.1.42).

## How it works

1. Rusterpret reads the file of the requested page and keeps a snapshot of its content.
2. The Rust compiler front end runs in a separate analysis process that Rusterpret starts and keeps:
   parsing, type checking, borrow checking. Rusterpret links the compiler as a library
   (`rustc_driver`). No object code is generated.
3. Starting at `run`, and at `post` for a page that takes a form, the analysis process asks the
   compiler for the MIR of every function the page can reach, with its generic arguments filled
   in. That includes the functions of the standard library, which Rusterpret prepared with their
   MIR at its first start.
4. The MIR is translated into instructions owned by Rusterpret. They work on bytes: sizes, field
   offsets and the layout of enums are the compiler's own. The analysis process keeps the translated
   functions of the standard library for the next preparation of the same page, and sends the
   instructions and the constants back to the server. Kept library functions travel once: after
   the first preparation of a page only the ones that were added are sent.
5. Rusterpret's own interpreter executes them inside the server, in one block of memory per request
   with constants, a stack and a heap.
6. The result is sent as the HTTP response: an integer as plain text, text as HTML, a page answer
   with its status, its `Location` and its body as HTML.

For user code the server never runs `cargo run`, never starts a generated native program and never
uses Miri. The standard library is interpreted like user code. What the interpreter provides itself
(allocation, also for the allocator of the C library, the message of a panic and the unwinding
after it, intrinsics, mathematical functions, random bytes, standard output, the clock, the files
below the served folder, and what the runtime of the library does before and after `main`) is
listed in the changelog.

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
again, and so is every other page that uses it. If one of them changes while the page is being
prepared, the request that started the preparation gets its result, and the requests that waited
for it share one new preparation.

Six response headers make this visible:

| Header | Meaning |
| --- | --- |
| `X-Rusterpret-Version` | counter of prepared file contents since the server started |
| `X-Rusterpret-Prepared` | `fresh` if this request prepared the content, `shared` if it waited for the preparation of another request, `reused` otherwise |
| `X-Rusterpret-Error` | the kind of failure: `diagnostic`, `unsupported`, `runtime` or `compiler`. Absent on success |
| `X-Rusterpret-Error-Kind` | what happened, with a failure: `panic`, `overflow`, `index` and the other kinds of the member `error`, see [The operations](#the-operations). Since 0.1.23 |
| `X-Rusterpret-Steps` | executed interpreter steps of this request |
| `X-Rusterpret-Hidden` | the `.html` file that a `.rs` file of the same name hides |

### Answers

| Situation | Status | Body |
| --- | --- | --- |
| Number | 200 | the number as plain text, for example `16` |
| Text | 200 | the text as HTML |
| Page answer | its status | its body as HTML, with `Location` if it has one |
| Other file of a folder | 200 | the file, with the type of its extension |
| Folder without a trailing `/` | 301 | `Location` with the `/` |
| `x` repeated or not an `i32`, or missing although `run` takes it | 400 | what is wrong with `x` |
| No page or file for the address, a `.rs` source, a file or folder whose name starts with a dot | 404 | which files were looked for |
| Other method than `GET` and `POST` | 405 | `Allow: GET, POST` |
| A form for a page without `pub fn post`, or for a file | 405 | `Allow: GET` |
| A form from another host or origin | 403 | short notice |
| A form that is not `application/x-www-form-urlencoded` | 415 | short notice |
| A form larger than 64 KiB | 413 | short notice |
| A form field missing, repeated or not of its type | 400 | what is wrong with the field |
| Request head started but not complete after 5 seconds | 408 | short notice |
| Request head larger than 8 KiB | 431 | short notice |
| File does not compile | 500 | the compiler's diagnostic, unchanged up to 128 KiB as JSON counts it |
| A panic that nothing catches (overflow, index, `unwrap`, `panic!`), or a limit reached | 500 | function, position and the message native Rust would print |
| The program reached something Rusterpret cannot run yet | 501 | what was reached |
| File not readable | 500 | the reason |
| A crate from crates.io turns on `#![feature]`, or a manifest or a configuration the project is built with asks for an unstable feature of cargo and cargo fails (since 0.1.44; a 500 before) | 501 | the crate, or the file that asks |
| A page, a module or a library takes in a named pipe, a socket or a device (since 0.1.28) | 501 | the file. The compiler would wait at it or read it without end |
| Valid Rust outside the supported part | 501 | position and construct |
| The analysis process failed (compiler panic, abort, killed) | 503 | what happened. The next request starts a new analysis process |
| A file of cargo that cargo itself cannot read: a folder in the place of a configuration or of `Cargo.lock`, a syntax error, a file without the right to read it | 500 | the path and cargo's reason, as `cargo run` fails |
| A file of cargo that Rusterpret does not take on purpose: a named pipe or another special file, a file larger than 16 MiB, `paths` in a configuration, a file a configuration takes in with `include` that is a pipe or larger than 16 MiB, more than 64 such files, behind the interface an included file outside the served folder from a configuration in it and an included file in it that is reached through a link or has a second name, a value of a configuration that holds a line break, `resolver.lockfile-path` and `build.build-dir`, a directory source with what is no file | 501 | the file or the setting and the reason |
| A configuration of cargo above the cache folder keeps the standard library from being prepared | 501 | the file or the key and the way out, see [Known limits](#known-limits-of-0149). The next request prepares it again |
| Something in the folder of a project in the cache folder is a link or of another kind than what Rusterpret lays there, or a link or a file stands where the folder of a run belongs (since 0.1.49) | 503 | the path, and that you remove it. Nothing is written, see [Known limits](#known-limits-of-0149) |
| A call of cargo ran longer than `--cargo-limit` | 503 | the limit. The next request prepares again |
| Another process has held the preparation of the standard library for longer than `--cargo-limit` (since 0.1.32) | 503 | the limit. The next request tries again and takes the library the other process prepared |
| The standard library is still being prepared after a start without it, and the request waited `--analysis-limit` (since 0.1.32) | 503 | the limit. The preparation goes on, and the requests share it |
| The preparation took longer than its limit | 503 | the limit, how long the request waited for a free analysis process and how long the analysis ran, or that no analysis process became free, and how to change the limit. A stopped analysis process is replaced for the next request |

A connection that never sends anything is closed without an answer. Browsers open such connections in
advance.

After a correction the same address works again without a restart. A failure of the analysis process
never ends the server: prepared pages keep answering, and the failed content is analysed again by the
next request.

A preparation may take 30 seconds: the wait for a free analysis process, of which at most four run
at the same time, and the analysis together. If the analysis process has not answered by then,
Rusterpret stops it. The request that waited and every request that waited with it get the same
503, which says how long the request waited and how long the analysis ran. Other pages keep
answering, and the next request starts a new analysis. `--analysis-limit` sets another limit. The
measurements behind the 30 seconds are in [`BENCHMARKS.md`](BENCHMARKS.md).

Since 0.1.27 an analysis process answers before the compiler has torn down its session. The next
request that takes that process first waits for the teardown, at most one second; a process that
has not finished by then is stopped, the output of the server names the teardown, and the request
goes to a new analysis process. With an `--analysis-limit` of 1 second, that wait can bring the
request to the 503 of the limit.

Since 0.1.28 a crate that cargo compiles again is translated again: an analysis process notes the
hash the compiler gives each crate and drops what it kept for a page when a crate has another one.
From 0.1.15 to 0.1.27 such a page answered with the old code of the crate until the server started
again. Without the interface a crate that takes in a named pipe waits in cargo, as natively, until
`--cargo-limit`, and gets its 503.

### Runtime errors and limits

Arithmetic is checked exactly as in a debug build of Rust, because the checks are the same code. A
panic that nothing catches ends the request, not the server, after the destructors on its way have
run:

```console
$ curl 'http://127.0.0.1:8787/?x=2000000000'
rusterpret: runtime error in `double`: panicked at hello.rs:2:5:
attempt to multiply with overflow
```

Through the interface the same error comes as data, with its kind, its place and the chain of calls:
the member `error`, see [The operations](#the-operations).

Each request may execute at most 100,000,000 steps, nest at most 1,000 calls, use a stack of 4 MiB
and a heap of 64 MiB. A runaway program is stopped with a clear message and the server stays
available. On the Linux test machine the step limit is reached after about 0.5 seconds.

This budget belongs to the running page and is counted in steps. A wait for a file lock counts no
steps, because the page does no work while it waits, and has a limit of its own in time: 30
seconds, or `--lock-limit`. A wait for a time counts no steps either and has a fixed limit, 10
seconds in one request, see [Threads](#threads). The limit of an analysis belongs to
the preparation of the page and is measured in time.

### Threads

From 0.1.47 a page may start threads on Linux. They are threads of the interpreter, not of the
system: all threads of a request run in the one machine of that request, one at a time. A thread
runs until it waits (for a lock, a `Condvar`, a channel, a `join`, `park`), until it yields
(`yield_now`, `spin_loop`) or until it ends, and then the next one that can run goes on. No thread
is interrupted anywhere else. So two requests for the same page with the same input take the same
way, with the same number of steps, and what a page computes does not depend on a race.

```rust
use std::sync::{Arc, Mutex};
use std::thread;

pub fn run(x: u64) -> u64 {
    let sum = Arc::new(Mutex::new(0));
    let workers: Vec<_> = (1..=4)
        .map(|part| {
            let sum = Arc::clone(&sum);
            thread::spawn(move || *sum.lock().unwrap() += part * x)
        })
        .collect();
    for worker in workers {
        worker.join().unwrap();
    }
    *sum.lock().unwrap()
}
```

The steps of all threads count against the one limit of the request, and so does their memory: the
stack of a started thread has 2 MiB, or what `Builder::stack_size` asks for, and is taken from the
64 MiB of the heap. So with the default stack a request holds 31 threads at a time, and only a
page that asks for smaller stacks reaches the other limit, 256 threads that have not ended. Where
the memory or that number is used up, `spawn` fails as it does on a system at its limit, with
`Os { code: 11, kind: WouldBlock, .. }`. A program that handles this error goes on with fewer
threads, and one that uses `thread::spawn` panics: a page that starts 400 threads which all wait
counts 400 started natively and 31 here. Results are compared with native Rust where the program
fixes them: what a thread returns to `join`, what a lock, a channel or an atomic holds at the end.

Five things differ from a native program, and each is a limit of this version:

1. **A thread that waits without saying so never gets its answer.** A loop like
   `while !flag.load(Ordering::SeqCst) {}` waits for another thread without a system call, without
   `yield_now` and without `spin_loop`. Natively the other thread sets the flag meanwhile. Here it
   never runs, and the request ends at the step limit with 500. It fails; it never computes a
   wrong value. With `std::hint::spin_loop()` or `thread::yield_now()` in the loop it runs as
   natively.
2. **A stack limit can come earlier than natively.** The stack of a thread has the size it has
   natively, but a frame of the interpreter is not the frame of the compiled function. A deep
   recursion in a thread can end with `stack limit of 2 MiB exceeded` where the native thread still
   has room, never the other way round.
3. **When the first thread ends, the others are dropped.** After `run` has returned, started
   threads go on only while the end of the request waits for one of them. A thread nobody joined
   stops where it stood, and what it would have done later does not happen, where natively it
   might have run on. After `exit` in any thread and after an error in the first thread the others
   are dropped at once, and the answer is that exit or that error. The thread that called `exit`
   is closed as natively: its thread-local values are dropped and what stood in the buffer of
   standard output is written. Where the end of a request needs a lock a
   dropped thread holds, the native program hangs, because that thread never releases it. Here a
   request that returned ends as a deadlock, and one that ended with a panic or with `exit` keeps
   that answer.
4. **The order of output written by several threads at once is not compared.** It follows the
   order above and is the same on every run, but it is one of the orders a native program may
   show, not the one it shows.
5. **A started thread does not run before the one that started it waits or yields.** A loop that
   starts 40 threads and drops their handles holds 40 stacks at once and fails at the 32nd with
   `WouldBlock`, where natively each thread ends before the next starts:

   ```rust
   for round in 0..40 {
       drop(thread::spawn(move || round));
   }
   ```

   With a `join`, or a `thread::yield_now()` after each start, all 40 run.

A page whose threads all wait, with none left that could wake another, would hang natively. Here
it ends at once with 500, `X-Rusterpret-Error: runtime` and `X-Rusterpret-Error-Kind: deadlock`:
`every thread of the page waits and none can wake another`. This is on purpose not what the native
program does, which waits forever; `lock` stays the kind of a wait for a file lock that reached its
limit in time.

From 0.1.48 a page waits for a time on Linux, with threads or without: `thread::sleep`,
`park_timeout`, `recv_timeout`, `Condvar::wait_timeout` and `wait_timeout_while`. The time is really
waited, on the clock of the machine. A wait that is woken in time answers as natively, and one that
is not answers as natively when its time has come. Threads that sleep at once wait together: two
threads that each sleep 6 seconds cost the request 6 seconds, not 12, and the machine sleeps only
while no thread can run. A thread that yields (`yield_now`, `spin_loop`) more than 128 times in a
row while no other can run and at least one sleeps makes the machine wait too, until the earliest
time and 1 ms at most, so `while !handle.is_finished() { thread::yield_now() }` beside sleeping
threads answers as natively. This wait counts toward the limit below, and after its first 128 rounds
such a loop makes about 1,000 rounds a second; without a sleeping thread nothing changed. The beat
needs a thread that yields alone: where two or more threads yield beside a sleeper, one of them can
always run, and they spin without a pause until a time has come or the limit of steps ends the
request, as two such threads spin natively. Compared with native Rust is that a page sleeps at least
as long as it asked for, in which order sleeping threads wake, and what a wait with a limit of time
returns. How much longer than asked a wait takes is not compared, and neither is the order where a
time and a wake come at the same moment.

Two things here are on purpose not what the native program does:

- **A request waits for a time 10 seconds at most,** counted over the whole request on the clock of
  the machine. The limit is fixed, like the limit of steps, and no option changes it. The machine
  never sleeps past it: a wait that would pass it ends the request at once, before that wait, with
  500, `X-Rusterpret-Error: runtime` and `X-Rusterpret-Error-Kind: wait`. So
  `thread::sleep(Duration::from_millis(10_000))` returns after 10 seconds, and with `10_001` the
  request ends within milliseconds, where the native program sleeps and goes on. This holds where no
  thread can run. Where a thread yields beside a thread that sleeps past the limit, the beats run up
  to the limit and `wait` comes after 10 seconds: the yielding thread need not wait for the sleeper,
  and a page that returns while a thread it left behind still sleeps answers at once, as natively. A
  wait without a time, for a lock or a channel, does not count; where nobody can end it, it is a
  `deadlock` as before.
- **`std::thread::available_parallelism()` answers 1,** whatever the machine has, because the
  threads of a request take turns in one interpreter. It is compared with a native program bound
  to one processor (`taskset -c 0`).

The server answers other requests while a page sleeps. A client that closes the connection does
not end its request: the page sleeps on to its end or to the limit. In the playground the same
10 seconds hold. The calls of one session run one after the other, so three calls that each sleep
wait for each other, while other sessions and the playground itself answer; `--call-limit` is
watched from outside as before and ends a session whose call takes longer, which below 10 seconds
comes before the limit of the page.

A page that calls the system call `clock_nanosleep` by hand gets 501 for every clock other than
`CLOCK_MONOTONIC` and for other flags, and `futex` with `FUTEX_CLOCK_REALTIME` is 501. On macOS
`available_parallelism` and every wait for a time are answered with 501: `thread::sleep`,
`Condvar::wait_timeout`, and `park_timeout` and `recv_timeout` where they would have to wait. A wait
of no time, and one that need not wait because the thread was unparked or a message is there,
answer as natively. Until 0.1.47 `park_timeout` returned at once there and `recv_timeout` kept a
processor busy until its time or the limit of steps. The refusal of these two was run on a Mac
with 20 ms, 3 s and 15 s. A page that calls the system call `futex` by hand gets
501 for every operation without `FUTEX_PRIVATE_FLAG`, because no futex is shared between processes
here. On macOS the start of a thread is answered with 501 `the start of a thread`, as before 0.1.47.

From 0.1.48 threads and waits for a time are also run in a crate from crates.io and under
`--analysis-memory`. Not checked yet: Linux on aarch64, macOS, and `thread::sleep_until`, which
is unstable.

## MCP and API

Everything you do by hand with Rusterpret, a program can do too: list the pages, read and write the
sources, run a page with values, read the compiler's warnings and diagnostics as data and read
what the server logged.
There are two ways in, and both offer the same eleven operations:

- an MCP server for assistants that speak the Model Context Protocol,
- an HTTP API with JSON for scripts and editors.

### The operations

| Operation | What it does | Changes files |
| --- | --- | --- |
| `about` | version, toolchain, what is served, where a browser reaches the site, the limits of a request, how many pages are held prepared | no |
| `pages` | every file of the folder with the address that answers for it, if one does | no |
| `describe` | prepares a page as a request would: the parameters of `run` with their Rust types, what it returns, the parameters of `post` for a page that takes a form, the files it was built from, and the warnings of the compiler or its diagnostic | no |
| `run` | runs a page with named values, exactly as a `GET` request with these parameters does, or with `form` sends these fields as a form with `POST`, which `pub fn post` of the page answers | through the page it runs |
| `get` | answers any address as a browser gets it, pages and files alike | through the page it runs |
| `evaluate` | analyses and runs a source text with `pub fn run` without writing a file, or with `form` its `pub fn post` | through the page it runs |
| `read` | the content of a file, Rust sources included | no |
| `write` | creates or replaces a file, from text or from base64, and the folders on the way to it | yes |
| `move` | moves or renames a file or a folder. Nothing is replaced: the new path must be free | yes |
| `remove` | deletes one file or one empty folder | yes |
| `log` | lines of the server log: preparations, requests and what pages printed, and with a request that failed its `error` | no |

`run`, `get` and `evaluate` return what a browser gets: `status`, `content_type`, `headers` and
`body`, and in `printed` what the page wrote to standard output and standard error. A page that
does not compile is not a failed operation. It is an answer with status 500 and the diagnostic in
`body`, as in the browser.

An answer that comes from a page also carries `diagnostics`: what the compiler reported about the
source that ran, the warnings of a page it accepted, and the errors and warnings of one it did not.
Each entry has `level`, `code` (the lint, such as `unused_variables`, or the code of the error,
such as `E0308`), `message`, `file`, `line`, `column`, `end_line`, `end_column` and the compiler's
`notes` as text. `version` names the prepared state they belong to, the counter that
`X-Rusterpret-Version` and `describe` carry, so that a warning about source that has been replaced
is never taken for current. A request that finds the page prepared gets the same entries without a
second analysis. `describe` carries the same, and `evaluate` carries them without a version. At
most 1,000 entries come, with at most 128 KiB together as they are written in JSON, escapes
included, and a message or a note longer than 4,096 bytes of JSON is cut and ends with the number
of bytes left out; `truncated` says when entries were left out, and `omitted` how many. The entries come in the order the compiler reported them;
between different functions that order can change from one preparation to the next, as it does
with `rustc` itself, so do not rely on it. A file inside the served folder is named by its path
there, a file outside with a placeholder, `<toolchain>` for the standard library, and no field
holds a line of source. For an error inside a macro of another crate the entries name the place
inside the macro, as `rustc --error-format=json` does, and the text names the place where the macro
is called. The text in `body` and in the browser is the compiler's text, unchanged, up to 128 KiB
as JSON counts it: a longer text is cut, and its last line says how many bytes were left out. So an
answer with both stays below 1 MiB, also through MCP, which writes the result twice. The limit of
1,048,576 bytes of a body counts the bytes as they are, as it has since 0.1.2.

Since 0.1.23 an answer that is no answer of the page itself also carries `error`: why, as data.
`class` is the value of `X-Rusterpret-Error`. `kind` says what happened: `panic`, `overflow`,
`division`, `index`, `unwrap_none`, `expect_none` and `unwrap_err` for a panic; `stack`, `steps`,
`memory` and `lock` for a limit of a request; from 0.1.47 `deadlock` for a page whose threads
all wait; from 0.1.48 `wait` for a request that would have waited for a time longer than 10
seconds; `abort`, `exit` and `access` for an end;
`unsupported`, `outside` and `hidden` for what a page cannot do here; `response` for a status or a
location an answer cannot carry; and `diagnostic`, `unsupported` and `compiler` for a page that was
not run. The kind of a panic is read from the function of the standard library that raised it, not
from the text of its message; a way this version does not know is `panic`, and a client that meets a
kind it does not know may treat it as `panic`. `message` is the message without its place,
`location` has `file`, `line` and `column`, for a panic the place native Rust names, and `function`
is the function the body blames. `trace` is the chain of calls, the innermost first: a function of
the page or of a local library with the place where it stood, a function of the standard library or
of a dependency with its name only. `version` is the prepared state, as in `diagnostics`. For the
page of [A value from the address](#a-value-from-the-address) and `x=2000000000`:

```json
{"version":1,"class":"runtime","kind":"overflow","status":500,"message":"attempt to multiply with overflow","function":"double","location":{"file":"hello.rs","line":2,"column":5},"trace":[{"function":"double","file":"hello.rs","line":2,"column":5},{"function":"run","file":"hello.rs","line":6,"column":27}],"truncated":false,"omitted":0}
```

`describe` carries the same member for a page that was refused, `evaluate` carries it without a
version, and `log` carries it at the line of the request, so a program that reads the log gets the
error of a request a browser made. A message has at most 4,096 bytes of JSON and is cut as in
`diagnostics`, the name of a function at most 256 bytes, and `trace` at most 32 calls: of a longer
chain the innermost 24 and the outermost 8, with `truncated` and with `omitted` for the calls left
out between them. A file outside the served folder is named with a placeholder, as in `diagnostics`.
For a page that was refused, `message` is the text of the body and nothing more. The body and the
other headers are what they were in 0.1.22. An error of the interpreter itself carries no `error`;
its status, its header and its body say it. The kind follows the way the standard library took, not
the intent in the source: `map[key]` with a key that is missing is `expect_none`, because the
library calls `expect` there. While the interface is on, the body of a runtime error, `printed` and
the log name a file outside the served folder by the same placeholders, since 0.1.23; before, they
named the whole path of a crate in the cargo home. Since 0.1.24 the program itself holds the
placeholder: the place of a panic a page caught, `file!()` of a crate and the folder of its manifest
are `<cargo-home>/…`, `<toolchain>/…` or `<outside>/…` already as values, in whatever form a page
gives them out, and the text of a diagnostic of the compiler names them so as well; see
[What a page can read while the interface is on](#what-a-page-can-read-while-the-interface-is-on). An operation that
is refused itself, such as `read` of a path outside the folder, answers as before with an HTTP
status of its own and an object `error` of `kind` and `message`: that is the answer of the operation
and no member of a result.

The instructions of the MCP server, the prompt `new-page` and the descriptions of `describe` and
`run` say which types the parameters of `pub fn run` and `pub fn post` may have, in the words of
the answer 501 that refuses another type, so an assistant learns the rule before its first page.

A page is ordinary Rust and can write, move and delete files in the served folder, so `run`, `get`
and `evaluate`, which run pages, can change files too. MCP marks them, like `write`, `move` and
`remove`, as tools that can change something (`readOnlyHint` false, `destructiveHint` true), and
`GET /.rusterpret/api` lists them with `runs_pages`. A page reaches no other computer: a socket and
the lookup of a name end the request with 501, because the interpreter does not run these calls. So
every tool says `openWorldHint` false.

A file is named by its path inside the served folder, for example `blog/post.rs`. Refused are a
path that leaves the folder, a name that starts with a dot, and a link that leads outside or to
such a name. When Rusterpret serves one file instead of a folder, only this file can be read and
written. `pages` and `describe` name files the way `read` takes them. `pages` does not enter a
folder that is a link. Of a link, `remove` deletes the link and never what it leads to, and
`move` moves no links. Every operation walks its path from an open descriptor of the served folder
and uses the last name relative to the open folder that holds it, as the calls of a page do, so a
folder swapped for a link between the check of a path and its use cannot lead an operation out.

One answer carries at most 1,048,576 bytes of a body, of a file and of what a page printed. A
longer body is cut and `truncated` says so, a longer file is refused by `read`, and `printed_bytes`
says how much a page printed in all. `write` takes as much as `read` returns. Text comes as text.
Content that is not UTF-8, or that holds control characters other than tab, line feed and
carriage return, comes in base64, and `encoding` says which of the two it is. `write` takes both
in the same way, so a picture can be read from one place and written to another.

`pages` lists at most 5,000 files and says in `truncated` when there are more. `log` returns the
newest 200 lines of the last 2,000 the server keeps, or with `after` the lines that follow a line
number. The kept lines hold 512 KiB of text at most, so there are fewer of them when the lines
are long. A line of more than 1,024 bytes is cut there and ends with its whole length.

### MCP for an assistant

```console
$ rusterpret mcp ./site
```

This speaks MCP over standard input and standard output. That is how an MCP client starts a local
server, so the line above is the command you give your client. Most clients take it in this form:

```json
{
  "mcpServers": {
    "rusterpret": {
      "command": "rusterpret",
      "args": ["mcp", "/path/to/site"]
    }
  }
}
```

For Claude Code the same is one command. It follows that client's own help and was not run for
this version:

```console
$ claude mcp add rusterpret -- rusterpret mcp /path/to/site
```

The repository is also a marketplace for Claude Code. Its plugin starts `rusterpret mcp` over the
folder Claude Code works in, with a port the system picks:

```console
$ claude plugin marketplace add LEVOGNE/rusterpret
$ claude plugin install rusterpret@rusterpret
```

The plugin holds no program, so `rusterpret` has to be on the `PATH`. On 2026-12-04 Claude Code
2.1.336 on the MacBook installed it with these two commands, with a checkout of this version in
place of `LEVOGNE/rusterpret`. Installed with `--scope local` for one folder, it listed its 11
tools in `/mcp` and made a page through it. Installed from GitHub it was not yet. The page answered 501 first, because its parameter was an
`Option<String>`, and the assistant corrected it to `Option<&str>` from the message.

In this mode nothing listens on a port and there is no token: only the program that started
Rusterpret can talk to it. The log goes to standard error.

With a port the assistant and you look at the same site. The assistant works over MCP, and you open
the pages in the browser. `about` tells the assistant the address:

```console
$ rusterpret mcp ./site --port 8787
```

What the MCP server offers:

| Part of MCP | What Rusterpret offers |
| --- | --- |
| Tools | the eleven operations. Each has an input schema and an output schema. A result comes as `structuredContent` and as the same JSON in a text block |
| Resources | every file of the served folder under its `file://` address, and one template for a file by its path |
| Prompts | `new-page`, `fix-page` and `explain-page`: three instructions that lead an assistant through the tools |
| Protocol revisions | `2026-07-28` without a handshake, and `2025-11-25`, `2025-06-18`, `2025-03-26` and `2024-11-05` with `initialize`. Up to 16 messages in one JSON array, which the revision `2025-03-26` allows, are answered in one array |
| Transports | standard input and output, and with `--api` and the token HTTP at `/.rusterpret/mcp`: one JSON answer for each request, and status 202 without a body for a message that asks for none |

An operation that is refused, for example a path outside the folder, is a tool result with
`isError` and the reason. An unknown tool and a malformed request are protocol errors.

Rusterpret does not send notifications. A client learns of a changed file when it asks again.
Sampling, elicitation, completion and tasks are not there.

The official MCP Registry ties an entry to a crate by a line in the README of that crate. This is
the line for Rusterpret:

`mcp-name: io.github.LEVOGNE/rusterpret`

Rusterpret is also listed in the [Glama MCP directory](https://glama.ai/mcp/servers/LEVOGNE/rusterpret). There you can browse its tools, check its quality score and try it with the [MCP Inspector](https://glama.ai/mcp/inspector) before installing it.

### The HTTP API

The API is off until you switch it on:

```console
$ RUSTERPRET_TOKEN=my-secret rusterpret serve ./site --api
rusterpret 0.1.49 serving /home/you/site
http://127.0.0.1:8787/
api http://127.0.0.1:8787/.rusterpret/api and mcp http://127.0.0.1:8787/.rusterpret/mcp, token from RUSTERPRET_TOKEN
```

Without `RUSTERPRET_TOKEN` Rusterpret makes a new token at every start, 16 bytes from the random
source of the system, and prints it in that line.

An operation that writes, moves or removes no file itself takes `GET` with a query or `POST` with
a JSON object, `run`, `get` and `evaluate` included. An operation that changes files itself takes
`POST` only:

```console
$ curl -H 'Authorization: Bearer my-secret' 'http://127.0.0.1:8787/.rusterpret/api/describe?page=/double'
{"page":"/double","kind":"program","file":"double.rs","version":1,"prepared":"fresh","sources":[],"dependencies":{"state":"none","packages":[],"libraries":[],"page":[]},"state":"ready","parameters":[{"name":"x","type":"i32","example":"7"}],"returns":"integer","content_type":"text/plain; charset=utf-8","library_functions":{"kept":975,"translated":1},"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}}
$ curl -H 'Authorization: Bearer my-secret' -H 'Content-Type: application/json' \
       -d '{"page":"/double","arguments":{"x":21}}' http://127.0.0.1:8787/.rusterpret/api/run
{"status":200,"content_type":"text/plain; charset=utf-8","headers":{"X-Rusterpret-Steps":"443","X-Rusterpret-Version":"1","X-Rusterpret-Prepared":"reused"},"body":"42","encoding":"utf-8","bytes":2,"truncated":false,"printed":"","printed_bytes":0,"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}}
$ curl -H 'Authorization: Bearer my-secret' -H 'Content-Type: application/json' \
       -d '{"file":"triple.rs","content":"pub fn run(x: i32) -> i32 {\n    x * 3\n}\n"}' \
       http://127.0.0.1:8787/.rusterpret/api/write
{"file":"triple.rs","bytes":40,"created":true}
$ curl 'http://127.0.0.1:8787/triple?x=14'
42
```

`GET /.rusterpret/api` lists the operations with their schemas.

| Situation | Status | Body |
| --- | --- | --- |
| The operation was carried out | 200 | its result as JSON |
| An argument is missing or wrong, or the operation needs `POST` | 400 | `{"error":{"kind":"invalid","message":…}}` |
| No token or a wrong one | 401 | kind `unauthorized` |
| A path the server may not touch, or a request from another origin | 403 | kind `denied` |
| No such file or operation | 404 | kind `missing` |
| Another method than `GET` and `POST` | 405 | kind `invalid` |
| A body of more than 4 MiB, in a request that carries the token | 413 | short notice |
| A `POST` body that is not declared as `application/json` | 415 | kind `invalid` |
| The file system refused | 500 | kind `failed` |

### Who can reach it

The server listens on `127.0.0.1` only, with and without `--api`. The interface answers a request
only when it carries the token, is addressed to `127.0.0.1` or `localhost` with the port of the
server, and names no other origin. A web page that is open in your browser can therefore not call it, although it runs on the
same computer.

While the interface is on, with `--api` or with `rusterpret mcp --port`, the server answers a page
and a file as well only when the request is addressed to `127.0.0.1` or `localhost` with the port of
the server. A request that names another host in its header `Host` gets 403 and the name it asked
for. This is meant for a web page whose own name was made to lead to `127.0.0.1`: its requests still
carry that name. No browser was run against it. `--host <name>` adds a name, written exactly as the
request writes the header `Host`, for example `--host dev.example:8787`. The interface itself still
answers `127.0.0.1` and `localhost` only. Without the interface, `rusterpret serve` answers every
name as before, so that a tunnel or a proxy in front of your own site keeps working.

Whoever has the token can write and delete files inside the served folder, and nothing outside it.
Rusterpret prints a token it made itself into its log, so keep that log to yourself, or set
`RUSTERPRET_TOKEN`.

### What a page can read while the interface is on

A page is Rust source, and Rust source can take in other files and the environment while it is
compiled: `include_str!("../notes.txt")`, `#[path = "/somewhere/else.rs"]`, `option_env!("HOME")`.
For pages you write yourself that is ordinary Rust. A program that writes pages for you could use
it to read what you never showed it. So while the interface is on, with `--api` or with
`rusterpret mcp`:

- a page is compiled only from files the interface itself can read: files inside the served
  folder whose names do not start with a dot, and when one file is served, that file alone, so
  serve the folder when a page has modules. For any other file the compiler reports that it could
  not read it, also when a link inside the folder leads there, and the diagnostic ends with the
  files that were not read, as the page wrote them. The sources of the standard library stay
  readable, because diagnostics quote them,
- since 0.1.25 the compiler reads no file itself that it was refused. For `include!` and
  `#[path]` it gets a source text with `compile_error!` instead, the same whether the file
  exists, is missing, is a folder or is no text; the diagnostic names that file at line 1. Until
  0.1.24 the parser of the compiler read a refused file once more by itself and quoted a line of
  it when it was no UTF-8, and it resolved a relative path from the folder the server was started
  in, where it named files of that folder in a hint. The analysis works in an empty folder of the
  cache now, so the hint "use `mod x`" for a module that is used and not declared no longer
  appears while the interface is on, and the place of a diagnostic is formed from its name, never
  by following a link,
- the analysis of a single file runs with an empty environment, so `option_env!` finds nothing and
  `env!` does not compile. In a project it runs with the variables cargo gives the package, such as
  `CARGO_PKG_NAME`, and nothing else of the environment: a configuration of cargo that sets `[env]`
  refuses the project with 501,
- while the interface is on, a project is compiled and run in an empty environment, and the measure
  is `cargo run` in an empty environment, not in the one of the server. A variable cargo itself sets
  for the unit is handed on as natively or, where it is not, refused with 501 and its name. A
  setting of cargo in the environment of the server refuses the project with 501 without a name,
  whatever the page asks for. Every other variable of the server, such as `HOME`, is absent, and the
  answer is the same whether the server has it or not, so no page can learn which names you have
  set,
- a running page reaches with `std::fs` only the same files: the served file alone when one file
  is served, and otherwise no path with a part that starts with a dot. Another path ends the request
  with 501, as a path outside the folder does, and so does a listing that reaches such a name, and a
  link to such a name. A page moves links as natively, because every path the server, the
  interface and the compiler check is used where it was checked, and it makes them as natively,
  except that a target with `..` ends the request with 501.
- in a project with a `Cargo.toml`, cargo reads the manifests the project names, and a path
  dependency or `package.workspace` can name a folder outside the served folder. No answer and no
  line of the log shows a line of such a file or the name of its package. The kind of the failure
  still tells a program whether a path it chose holds a `Cargo.toml` that cargo can read, one it
  cannot read, or none; this stays, see [A library from crates.io](#a-library-from-cratesio).
- in a workspace, `members = ["crates/*"]` answers 501 while the interface is on, and so does every
  pattern with a part that begins with `*`, `?` or a set that holds the dot. Such a pattern meets
  names that start with a dot, as it does in cargo, and its answer would tell a program whether a
  file like `.env` is there. Write `members = ["crates/[a-z]*"]`, which runs with and without the
  interface, or name the members one by one; see [Your own libraries](#your-own-libraries).
- since 0.1.24 a program learns no place outside the served folder from its own values. The place
  of a panic inside the standard library is `<toolchain>/lib/rustlib/src/rust/library/…`, and a
  crate is compiled so that `file!()`, every place of a panic in it and `env!("CARGO_MANIFEST_DIR")`
  begin with `<cargo-home>/` for a crate below the cargo home and are `<outside>/` and the name of
  its folder for a crate of a source elsewhere. The answer is the same bytes wherever the cargo
  home lies. The text of a diagnostic names these places by the same placeholders, with the lines
  of source it quoted before; in 0.1.16 to 0.1.23 that text held the path of the toolchain and of
  the cargo home, while the data beside it held the placeholders,
- since 0.1.24 `option_env!` and `env!` in the code of a crate find none of the variables of the
  server: of the environment the compiler of a crate gets `CARGO_PKG_…`, `CARGO_CRATE_NAME`,
  `CARGO_PRIMARY_PACKAGE` and the two paths of its manifest as placeholders. Until 0.1.23 a crate
  read `PATH`, `HOME`, `TMPDIR` and the paths cargo and Rusterpret set, with `option_env!`. A crate
  that includes a file by `concat!(env!("CARGO_MANIFEST_DIR"), "/…")` did not compile behind the
  interface in 0.1.24 and 0.1.25; since 0.1.26 it does, because the compiler finds the file behind
  the placeholder,
- since 0.1.26 a crate is compiled inside Rusterpret while the interface is on, from the files of
  its own folder alone: the folder of its manifest, by a walk that follows no link out of it, and
  the sources of the standard library. A crate that includes another file, by an absolute path or
  with `..`, does not compile, the page answers 500, and no byte of that file reaches an answer or
  the log. Until 0.1.25 the real compiler compiled a crate with your rights, and a crate written
  for it could include every file you can read, also the environment of the server through
  `/proc`. A crate that includes a file outside its folder in good faith stops compiling behind
  the interface; without the interface it compiles as with cargo,
- since 0.1.26 a page and a local library take in no file by an absolute path while the interface
  is on. Name a file of the served folder by a relative path and a file of a crate by its
  placeholder, `<cargo-home>/…` or `<outside>/…`; the refusal says so. Only `include_str!` and
  `include_bytes!` of a file of the served folder still take its absolute path. Until 0.1.25 a
  module named by an absolute path let the compiler look beside it, through a link you laid, for
  files outside the served folder, and a real path into a crate told a right guess from a wrong
  one,
- since 0.1.26 what a page prints and the text of a runtime error come back as the program wrote
  them. In 0.1.23 to 0.1.25 a path of the cargo home, of the toolchain or of the cache folder in
  that text was replaced by its placeholder, which confirmed a guess,
- **the path of the served folder is not hidden.** A program behind the interface knows where the
  folder lies: `env!("CARGO_MANIFEST_DIR")` of the page, `std::env::current_dir()`,
  `std::fs::canonicalize` and `std::path::absolute` give its absolute path, and so does a message
  about the project,
- since 0.1.31 **no text is replaced behind the interface.** A path of the cargo home, of the cache
  folder or of the toolchain that a program wrote itself, into a `compile_error!`, on a line the
  compiler quotes, into a flag for the compiler or as the name of a file, comes back as it was
  written, right or wrong, and a file outside the served folder that a page named itself is
  `<outside>` in the data. The placeholders `<cargo-home>/…`, `<cache>/…`, `<copy>/…` and
  `<toolchain>/…` stand only where the compiler or Rusterpret names a path of its own: a crate is
  compiled so that the compiler prints `<cargo-home>/…` itself, and a message of Rusterpret names
  a path where it writes it. Until 0.1.30 the text of a diagnostic was replaced for the cargo
  home and the cache folder, which confirmed a right guess; until 0.1.28 also for the toolchain.
  Since 0.1.29 the standard library behind the interface is prepared so that its files are named
  `<toolchain>/…`, and the compiler prints that itself. A page reaches the sources of the standard library
  by that placeholder, as the compiler does, and `include!`, `#[path]`, `include_str!` and
  `include_bytes!` with the real path of the toolchain are refused as every absolute path is, so a
  right guess is answered as a wrong one. Until 0.1.28 `include!` or `#[path]` with a guessed path
  into those sources compiled only when the guess was right,
- **the number of the server's process is known to a program,** as natively:
  `std::process::id()` gives it, and the text of a panic nobody caught names the thread.

Without the interface nothing changes: `rusterpret serve` compiles what you wrote, with the files
and the environment you gave it, and a running page reaches every file below the folder, also one
whose name starts with a dot. A running page reaches the environment in no mode, because the
interpreter does not run that call yet.

## A playground in the browser

`rusterpret playground` serves an editor and a preview: `index.rs` on the left, what the page
answers on the right. **Save** writes the file and loads the preview again, and a page that does
not compile shows the compiler's diagnostic in place of the preview. The browser only shows this.
The compiler front end and the interpreter work on the machine that runs the command, as they do
for `serve`.

```console
$ rusterpret playground
rusterpret 0.1.49 playground, at most 8 sessions, each ends after 600 s without use, after 3600 s at the latest and when a call to it takes longer than 120 s, kept in /tmp/rusterpret-playground-8787
http://127.0.0.1:8787/
previews at http://127.0.0.1:41873/.rusterpret/preview/
isolation: none. Every session is a process of this user, so this is for development only
```

Every tab that opens the address gets a session of its own: a folder with a fresh `index.rs`, and
a Rusterpret that serves this folder and nothing else. The page a session starts with is a list of
three cases, each with a button:

- Press "Erledigt" next to a case. The page stores that in a file of its session.
- Change `const KNOPF: &str = "Erledigt";` to another label and save. The buttons carry the new
  label, and the case you closed is still closed. The session went on, only its page is new.
- Open the address in a second tab. It starts with the untouched page and sees nothing of the
  first one.
- **Reset** ends the session and starts a fresh one.

A session ends by itself after 600 seconds without use, after 3,600 seconds at the latest, and
when one call to it takes longer than 120 seconds, and its folder is deleted with it. The
playground holds 8 sessions at a time and tells a ninth visitor to come back later. A session takes
about 128 MiB of memory in its two processes after its first preview, so 8 sessions take about
1 GiB; the numbers are in [`BENCHMARKS.md`](BENCHMARKS.md).

The previews come from a second port, so for the browser the page you edit has another origin than
the editor around it, and every answer of a preview carries a `Content-Security-Policy` with
`sandbox`. A page lives below `/.rusterpret/preview/<key>/` there and not at `/`, so it links to
its own addresses relatively, as the example does with `<form method="post">`. A `Location` that a
page answers with is passed on with that prefix.

A program reaches a session as it reaches a server with `--api`: the same eleven operations below
`/.rusterpret/api/`, and MCP at `/.rusterpret/mcp`, with the session as the token:

```console
$ curl -X POST http://127.0.0.1:8787/.rusterpret/playground/session
{"session":"6aff…","preview":"http://127.0.0.1:41873/.rusterpret/preview/838c…/","file":"index.rs","idle_seconds":600,"isolation":"none"}
$ curl -H 'Authorization: Bearer 6aff…' 'http://127.0.0.1:8787/.rusterpret/api/describe?page=/'
{"page":"/","kind":"program","file":"index.rs","version":1,"prepared":"fresh","sources":[],"dependencies":{"state":"none","packages":[],"libraries":[],"page":[]},"form":{"parameters":[{"name":"id","type":"&str","example":"text"}],"returns":"response"},"state":"ready","parameters":[],"returns":"response","content_type":"text/html; charset=utf-8","library_functions":{"kept":975,"translated":250},"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}}
$ curl -s -o /dev/null -w '%{http_code} %{redirect_url}\n' -d id=A-102 http://127.0.0.1:41873/.rusterpret/preview/838c…/
303 http://127.0.0.1:41873/.rusterpret/preview/838c…/
$ curl -s http://127.0.0.1:41873/.rusterpret/preview/838c…/ | grep A-102
  <li><strong>A-102</strong> Rechnung senden: erledigt</li>
```

The session and the key of a preview are 32 hexadecimal digits each and are shortened here.

### What keeps a session apart, and what does not

Read this before you show a playground to anybody else.

In 0.1.49 **the operating system keeps nothing apart**. Every session is a process of the user who
started the playground, with the rights of that user. What holds a page inside its session is
Rusterpret itself, with the checks of [the
interface](#what-a-page-can-read-while-the-interface-is-on): a page is compiled only from the files
of its folder and with an empty environment, and a running page reaches the files below its folder
and neither the environment nor a socket nor another process. A test writes eleven such attempts
into the page of one visitor, among them a file outside at compile time and at run time, the source
of the neighbouring session, a link that leads out, an outgoing connection, a loop and an allocation
without an end, and checks that none of them gets anything from outside and that the neighbour and
the file outside are untouched.

These checks were made for a program that writes pages for you. They are no border against a
stranger. An error in the interpreter or in the compiler would be an error with the rights of your
user, and while the run of a page is bounded in steps and memory, its analysis is bounded only in
time. So the playground listens on `127.0.0.1` only, answers only requests that are addressed to
`127.0.0.1` or `localhost` with its port or to a name given with `--host`, and **there is no public
playground and no link to one**.

A second border is written and has never run. With `--machine`, `--kernel` and `--image` every
session is a virtual machine of its own, started by Firecracker without a network device, with a
read-only image of the runtime and with its folder in memory. The Linux test machine cannot start
virtual machines, so only the start was checked, against a stand-in for Firecracker. Whether the
machine boots, what it costs and whether it holds is open, see
[Known limits](#known-limits-of-0149).

## Command line

```
rusterpret [serve] [<folder> | <file.rs>] [--port <port>] [--analysis-limit <seconds>] [--analysis-memory <MiB>] [--cargo-limit <seconds>] [--lock-limit <seconds>] [--api [--host <name>]]
rusterpret mcp [<folder> | <file.rs>] [--port <port> [--api] [--host <name>]] [--analysis-limit <seconds>] [--analysis-memory <MiB>] [--cargo-limit <seconds>] [--lock-limit <seconds>]
rusterpret playground [--port <port>] [--preview-port <port> | --one-address] [--sessions <number>] [--idle <seconds>] [--lifetime <seconds>] [--call-limit <seconds>] [--host <name>] [--machine <program> --kernel <file> --image <file> [--memory <MiB>] [--processors <number>]]
rusterpret cache [prune [--all] [--dry-run]]
```

Without a folder or file the current folder is served. Since 0.1.35 the folder or file may stand
before, between or after the options: `rusterpret serve --api ./site --port 0` serves `./site`.

An option and its value may also be one argument with `=` between them: `--port=8787` means
`--port 8787`. An option without a value takes none this way either, so `--api=true` ends with the
usage and exit code 2.

`serve` answers browsers. The server listens on `127.0.0.1` only. The default port is `8787`. With
`--port 0` the system picks a free port and Rusterpret prints it.

`mcp` answers an MCP client over standard input and standard output and listens on no port. With
`--port` it serves the site to a browser as well.

`--api` switches on the HTTP API and MCP over HTTP below `/.rusterpret/`, see
[MCP and API](#mcp-and-api).

`--host` adds a name under which the server answers while the interface is on, see
[Who can reach it](#who-can-reach-it).

`--analysis-limit` is the time one preparation may take, the wait for a free analysis process
included, in whole seconds from 1 to 3600. The default is 30. Since 0.1.32 it is also the longest
a request waits for the standard library when a server that started without it prepares it.

`--analysis-memory` (since 0.1.41) is the most address space one analysis process of a page gets,
in MiB from 1024 to 1048576. Without it there is no such limit, as before: source that makes the
compiler build something huge takes what the system gives until the limit of time. With it the
analysis process is started through `/bin/sh` with `ulimit -v`; the number is checked as a number
and handed over as an argument, never as text of the shell. Source the limit stops is answered as
the compiler answers it, with its diagnostic where it has one ("tried to allocate more memory than
available to compiler") and otherwise with 503 and the sentence that the analysis process ended
and may have reached its limit; the next request is served by a new process. If the system
refuses the limit, the server does not start (exit 2). `about` of the interface shows it as
`analysis_memory_mib`. Three things it does not do: it bounds address space, which is more than
the memory in use, so a limit below about 2048 can stop an ordinary analysis; it guards against one
analysis that grows huge and not against the memory an analysis process keeps over many
preparations, which on Linux stood between 37 and 113 MiB for a page of 196 lines and depends on
the arenas of the memory allocator (see [`BENCHMARKS.md`](BENCHMARKS.md), 0.1.44). Since 0.1.47
the server starts its analysis process on Linux with `MALLOC_ARENA_MAX=2` when that variable is
not set in its own environment, and one analysis process then held at most 56.9 MiB of anonymous
memory over 100,000 preparations where it held up to 124.0 MiB without (measured with 0.1.46 and
the variable set by hand, see [`BENCHMARKS.md`](BENCHMARKS.md), 0.1.47); a value you set for the
server yourself reaches the analysis process unchanged, and Rusterpret then sets nothing;
and on macOS, which has no limit of address space to set, the option is taken and bounds
nothing, which the start says in a line and `about` of the interface as
`analysis_memory_enforced` (run on a Mac for 0.1.42, see the changelog). In 0.1.41 that was promised and not so: on macOS the server ended at
its start with exit 2 when the option was given (corrected in 0.1.42).

Since 0.1.46 the same limit bounds cargo and every compiler cargo starts, for the dependencies of
a project and for the preparation of the standard library; before, those had a limit of time and
none of memory. The value reaches the shell that starts cargo as an argument as well. Every call of
cargo that fails under the option ends its answer with the sentence "It may have reached its limit
of N MiB of address space (`--analysis-memory`).", after the message of cargo, and the interface
carries the number as `memory_limit_mib` in `error`. The sentence says "may" because nothing tells
a compiler that met the limit from one that failed for another reason: it stands after every
failure of cargo under the option, also after an ordinary error in a crate. The kind of the answer
does not change by it, so a project that builds natively can get 500 with a diagnostic of the
compiler under the option, where 503 would be more exact. Without the option no answer changes.
On the test machine, with 32 processors, the standard library was prepared with 2304 MiB and not
with 2176, where the compiler could not start its threads; a crate was checked with 512 MiB and
not with 448. Below 2304 the start says in a line that the preparation of the standard library may
fail, unless it is prepared already, and the server starts all the same. The number was measured on
that one machine and depends on the number of processors. This changes an update from 0.1.45, where
the option did not bound cargo: a server started with a value below 2304 and an empty cache folder
prepared the standard library there and answered 200, and 0.1.46 answers 503 until the library has
been prepared once with a higher limit or without one. Run with 1024 after the publication, the
compiler ended with "memory allocation of 22020112 bytes failed", and the same cache folder answered
200 after a start with 4096. A preparation the limit stopped leaves
nothing a later start takes for prepared: the next start with a higher limit or without one
prepares the standard library and answers. Build scripts and procedural macros are refused before
cargo runs, so the limit does not meet them; it would as soon as they ran.

`--cargo-limit` is the time one call of cargo may take, for the dependencies of a project and for
the standard library, in whole seconds from 1 to 3600. The default is 600. After it the call is
ended, the requests that waited are answered with 503, and the next request prepares again. Since
0.1.32 it is also the longest a start or a request waits for another process that prepares the
standard library in the same cache folder.

`--lock-limit` is the time a request waits for a file lock, in whole seconds from 1 to 3600. The
default is 30.

`playground` serves the editor of [A playground in the browser](#a-playground-in-the-browser) at
`--port` and takes no folder: every session gets one of its own below the temporary folder of the
system, and the folders of an earlier playground at the same port are deleted at the start.

`--preview-port` is the port the previews come from. Without it the system picks a free one and
Rusterpret prints it. `--one-address` serves the previews at the port of the editor instead, for
a place that offers one port only. Then only the sandbox of the browser keeps a preview apart from
the editor, and the log says so.

`--sessions` is the number of sessions at a time, from 1 to 1000. The default is 8. `--idle` is
the time after which a session ends that was not used, `--lifetime` the time after which it ends
in any case, and `--call-limit` the time one call to a session may take before the session is
ended, each in whole seconds from 1 to 86400. The defaults are 600, 3600 and 120.

`--host` names one more address the playground answers to, for example `play.example:8080` behind
a proxy that passes the name on. It can be given several times. The playground still listens on
`127.0.0.1` only.

`--machine`, `--kernel` and `--image` start every session in a virtual machine: the Firecracker
program, the kernel of the guest and the image with the runtime, on Linux with KVM. `--memory` is
the memory of one machine in MiB from 128 to 65536, by default 1024, and `--processors` its number
of processors from 1 to 32, by default 1. These options have never started a real machine, see
[What keeps a session apart, and what does not](#what-keeps-a-session-apart-and-what-does-not).

`cache` lists the prepared standard libraries in the cache folder, each about 100 MB as above, with the
version that made it and whether it is in use. Every version prepares its own and leaves the
others; since 0.1.35 the start of a server names how many there are and how much their libraries
take, without what else such a folder holds, which `cache` adds up.
`cache prune` removes the folders of other versions that no server uses and no start prepares:

```console
$ rusterpret cache prune --dry-run
would remove 0.1.33-2-nightly-2026-11-14-x86_64-unknown-linux-gnu (106 MB)
kept 0.1.34-2-nightly-2026-11-14-x86_64-unknown-linux-gnu: another process holds its file in-use: a server of that version, or another prune
kept 0.1.49-2-nightly-2026-11-14-x86_64-unknown-linux-gnu: this version
would free 106 MB
```

It counts sizes in millions of bytes, so a library shows as 106 MB there. Since 0.1.48 a folder that
is kept is named without its size: `cache prune` adds up only what it removes or would remove, and
`cache` adds up all. `cache prune` touches only folders of
the cache folder whose name and files are those Rusterpret makes,
follows no link, and leaves the library of the version that runs it. Since 0.1.35 every server and
every analysis process holds a shared lock on the file `in-use` of the library it uses, and a start
that prepares one holds `lock`; `prune` removes a folder only when it gets both for itself at once,
and keeps it when the file system does not lock. A server of a version before 0.1.35 holds no such
lock, so its folder is kept and listed with that reason. `--all` removes it as well; a server of
that version that still runs then takes no change of a page until it is restarted. `--dry-run`
shows what would be removed and removes nothing. A folder it removes is first renamed to a hidden
name and then removed, so a second `prune` at the same time finds it gone; such a hidden folder
that a `prune` left when it ended hard is listed by `cache` and removed by the next `prune`. Since
0.1.48 a line `removing` names a folder before it is added up and removed, because both can take
long on a disk that has not read the folder lately; the size stands in the line `removed`. A
`prune` that is interrupted there leaves such a hidden folder. Since
0.1.37 a `prune` holds a lock of its own while it works, and a hidden folder another `prune` is
removing at that moment is left to it; 0.1.35 and 0.1.36 could take it and count it twice. `RUSTERPRET_CACHE` names
the folder it works in: a folder there whose name and files follow the scheme is taken for one of
Rusterpret, so name no folder that holds anything else. The interface for programs has no such operation:
a program removes nothing in the cache folder of the user who runs the server.

A server of 0.1.35 or later whose library is removed while it runs prepares it again at the next
change of a page, which then takes about 15 seconds once; a page that did not change answers as
before.

## Requirements in detail

Rusterpret uses compiler internals, so it needs one exact nightly toolchain with three extra components.
The installer takes care of this. The details:

| Requirement | Value |
| --- | --- |
| Toolchain | `nightly-2026-11-14` (rustc 1.102.0-nightly, commit `5f4effd57`) |
| Components | `rustc-dev` (the compiler as a library), `llvm-tools` (without it linking fails with `ld: library 'LLVM' not found`), `rust-src` (the sources of the standard library, prepared at the first start) |
| Disk space | 1.0 GB for the toolchain on macOS, 1.5 GB on Linux, and 100 MB for the prepared standard library, 200 MB when both the server without the interface and the interface for programs are used (since 0.1.29) |
| Cache folder | `~/.cache/rusterpret` on Linux, `~/Library/Caches/rusterpret` on macOS, or the folder named in `RUSTERPRET_CACHE` |
| Linker | the system linker: on macOS from the Command Line Tools of Xcode (`xcode-select --install`), on Linux a C compiler `cc` (on Debian and Ubuntu from `build-essential`) |
| Tested platform | 0.0.2 to 0.1.49: Ubuntu 26.04 on x86_64 (`x86_64-unknown-linux-gnu`). Since 0.1.7 the tests also run there with the standard library of `aarch64-apple-darwin`, interpreted on Linux. 0.1.7 to 0.1.11, the code of 0.1.12 and of 0.1.13 before their publication, and the section for assistants of 0.1.14 before it was joined with the playground: checked by hand on macOS 27.0.1 on Apple M5 Max (`aarch64-apple-darwin`). 0.0.1: macOS 27 on Apple Silicon |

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

The commands of this table ran on the Linux test machine for 0.1.34 on the code of `b995b12`, before
it was published (`research/2026-12-22-0.1.34/readme-table/`); the rows of the build, the
installation, the package and the first start ran on `9980ad0`, whose program is the same, and the
last four rows with `testctl.py full` on `7a8e228` and with the measurement of the version. For
0.1.35 the rows of the build, the installation, the package and the first start ran again on the
code of its tag, and `testctl.py full` on `169a037`; the other rows were not run again for it, and
the commands of `rusterpret cache` are shown in [Command line](#command-line). For 0.1.40, whose
release build is one unit, the rows of the build, the installation, the package and the first start
ran again on `c674ffa8`, the first start in 14.9 s. For 0.1.46 the rows of the build, the
installation, the package, the first start, `hello.rs`, `examples/calculator.rs`, the page with
`run(x: i32)`, `examples/site`, `examples/vorgaenge` and the first form of `examples/ablage` ran
again on `eef2dcd1`, the first start in 14.6 s. For 0.1.47 the same rows ran again on `c394852e`,
the first start in 16.9 s on a machine under the load of another user, and with them a page that
starts a thread and joins it, which answers `42`. For 0.1.48 the same rows ran again on `22dcf2f1`,
the first start in 17.3 s under the same load, and with them a page that sleeps 50 ms, which
answered after 78 ms. For 0.1.49 the same rows ran again on `189364d7`, the first start in 15.3 s
while a check of the machine pressed the disk, and with them a link laid at `calls` in the folder
of a project in the cache, which was refused with 503. Up to 0.1.33 this sentence named each new version,
while the changelog records the last run of these commands for 0.1.22. That machine keeps the port
8787 free for other work, so every `serve` and every `mcp` with a port ran there with another port,
and every `curl` asked that port:

| Command | Result |
| --- | --- |
| `rustup toolchain install` in the checkout | installs `nightly-2026-11-14` with the components from `rust-toolchain.toml` |
| `cargo build --release` | 23.5 s from a clean target directory, measured for 0.1.40, whose release build is one unit; 16.9 s for 0.1.39, cut into 16 units; binary of 2,705,688 bytes |
| `cargo run --release -- serve ./examples/calculator.rs` | serves on `127.0.0.1` and answers `16` |
| `./target/release/rusterpret serve ./examples/calculator.rs` | same, without cargo |
| `cargo install --path . --root <directory>`, then `rusterpret serve ./examples/calculator.rs` | installed command serves on `127.0.0.1` and answers `16` |
| `cargo package`, then outside the checkout `cargo +nightly-2026-11-14 install --path <packaged crate> --root <directory>` | the crate as it is published installs and serves |
| the same install with the stable toolchain | fails as described above |
| the first start of the installed command with an empty cache folder | prepares the standard library into 101 MB, then serves: in 14.8 to 19.2 s in the measurement of 0.1.24, and for 0.1.35 in 31.8 s once while the system checked its files and then in 14.7 and 15.2 s, beside 14.8 and 15.1 s with 0.1.34 in turn |
| `rusterpret serve hello.rs`, then `curl http://127.0.0.1:8787/` | `42`, and `48` after changing `6 * 7` to `6 * 8` |
| `curl http://127.0.0.1:8787/` with `examples/calculator.rs` | `16`, and `18` after changing `let x = 8;` to `let x = 9;` |
| `curl 'http://127.0.0.1:8787/?x=7'`, `?x=-1`, without `x` and with `?x=2000000000`, with `run(x: i32)` | `14`, `0`, the sentence about the missing parameter with status 400, and the overflow message with status 500 |
| `curl 'http://127.0.0.1:8787/?name=ho&times=3&loud=true'` with the page that takes three parameters | `HOHOHO` |
| `rusterpret serve ./examples/site`, then `curl` on `/`, `/about`, `/double?x=21` and `/index.rs` | the start page with `21 doubled is 42.`, the static page as HTML, `42`, and status 404 for the source |
| `let x = 21;` changed to `let x = 50;` in `index.rs` | `50 doubled is 100.` on the next request |
| `rusterpret serve ./examples/vorgaenge`, then `curl 'http://127.0.0.1:8787/vorgaenge?status=offen'` | A-101 and A-103, and A-101 alone after changing the status of A-103 in `records.rs` |
| `rusterpret serve ./examples/formular`, then `curl -i http://127.0.0.1:8787/vorgang` | 200 and the form with the button "Erledigt" |
| `curl -i -d id=A-101 http://127.0.0.1:8787/vorgang`, then `curl -i` on the `Location` twice | `303 See Other` with `Location: /vorgang?erledigt=A-101`, then the confirmation twice, and the log shows one `POST` |
| `curl -i -d id=B-7`, `curl -i -X POST` and `curl -i -H 'Origin: http://example.com' -d id=A-101` on the same address | 400 with the page's message, 400 with `Form field id is missing`, and 403 |
| a text changed in `vorgang.rs` while the server runs | the next request shows the new text |
| `rusterpret serve ./examples/formular --api` with `RUSTERPRET_TOKEN=my-secret`, then the `curl` line of the section "Forms" that sends the form through the HTTP API | the answer shown there, with status 303 and the `Location` |
| `rusterpret serve` in a copy of `examples/ablage`, then `curl -i -d id=A-101 http://127.0.0.1:8787/vorgaenge`, then `GET /vorgaenge` | `303 See Other` with `Location: /vorgaenge?erledigt=A-101`, `.daten/erledigt.txt` holds `A-101`, and the list shows A-101 as done |
| the same server stopped with Ctrl+C and started again, then `GET /vorgaenge` | A-101 is still done |
| `chmod 555 .daten`, then `curl -i -d id=A-102` on the same address, then `GET /vorgaenge` | 500 with `Nicht gespeichert` and `Permission denied (os error 13)`, then the list as before |
| a page that changes the owner of a file and one that reads the environment | status 501 with the name of the function that was reached |
| a page that copies a file, lists its folder and asks for its working folder | the number of copied bytes, the sorted names of the folder and the served folder as the working folder |
| a page that changes its working folder, reads a file there and sets its time of modification | `true`, the content of the file and the time it set |
| a page that reads `../outside.txt` | status 501 and `which lies outside the served folder` |
| a folder with `about.rs` and a file `about`, then `curl -i http://127.0.0.1:8787/about` | the program answers, with `X-Rusterpret-Hidden: about` |
| `rusterpret serve` in `research/2026-12-04-first-crate/project`, with `strsim` in the cargo home, then `curl http://127.0.0.1:8787/` | prepares the dependencies with cargo in 235 to 653 ms in four starts at a load of 0.5 to 1.4 before it prints its address, then `1`, and `3` after `index-two.rs` was copied over `index.rs`, without a restart; `cargo run` in the same project prints `1` and `3` |
| the same project with `--api`, with `RUSTERPRET_CACHE` set to its folder `cache/rusterpret`, then to `.cache/rusterpret` | the first ends with exit code 2 and names the cache folder inside the served folder; the second serves `1`, and `read` of a file below `.cache` answers 403 |
| `rusterpret serve` in a copy of `research/2026-12-05-local-library/project`, then `curl http://127.0.0.1:8787/`, then `self.start + 1` changed to `self.start + 2` in `mylib/src/lib.rs` | `1`, and `2` at the next request, with the page untouched and without a restart; `cargo run` in the same project prints `1` and `2` |
| `RUSTERPRET_TOKEN=my-secret rusterpret serve <copy of examples/site> --api`, then the four `curl` lines of the section "The HTTP API" | the answers shown there: the description of `/double`, `42` for `x=21`, the new file `triple.rs`, and `42` from `/triple?x=14` |
| the first of these `curl` lines without the token, and with the token and `Origin: http://example.com` | status 401, and status 403 |
| with `--api`, a page that makes a symbolic link to a file of the folder and moves it | `Ok(())` for both, and the file read through the moved link |
| with `--api`, a page that makes a link with the target `x/../about.html` | 501 with the sentence about `..` in the target of a link, and no link was made |
| with `--api`, `describe` and `run` through the HTTP API and `GET` of a page with an unused variable | both carry in `diagnostics` the warning `unused_variables` at line 2, column 9, of the preparation with version 1, and `run` the body `42`; `GET` answers `42` alone |
| `rusterpret mcp <copy of examples/site>`, asked by the official TypeScript client for MCP | eleven tools, three prompts, the files of the folder as resources, and `42` from the tool `run` for `/double` with `x=21` |
| `rusterpret mcp <copy of examples/site> --port 8787`, then `curl 'http://127.0.0.1:8787/double?x=21'` while the client is connected | `42`, and the tool `about` names that address |
| `rusterpret mcp <copy of examples/site> --port 0`, asked over standard input | the tool `about` names a port the system picked; `/double?x=21` answers `42` with `Host` `127.0.0.1:<port>` and `localhost:<port>`, and 403 with `Host: rebound.example`; `tools/list` gives `run`, `get` and `evaluate` `readOnlyHint` false |
| the same with `--port <port> --host rebound.example` | `42` with `Host: rebound.example`, 403 with `Host: other.example` |
| `rusterpret serve <copy of examples/site> --api`, then `GET /about.html` with `Host: rebound.example` | 403, and 200 with the address of the server; without `--api` 200 under any name; `--host` without `--api` ends with the usage and exit code 2 |
| `claude plugin validate ./claude-plugin` and `claude plugin validate .` with Claude Code 2.1.332 | `✔ Validation passed` for both, and "These checks found nothing to report" for the plugin |
| `mcp-publisher validate server.json` of the MCP Registry, version 1.8.33 | `server.json is valid` |
| the command line of the entry for the MCP Registry, asked over standard input: `rusterpret mcp <copy of examples/site> --port 0`, and `rusterpret mcp . --port=0` in that folder | both times `about` names the folder and an address with a port the system picked, and `/double?x=21` answers `42`; `rusterpret serve <copy of examples/site> --api=true` ends with the usage and exit code 2 |
| the two commands of the section "Use with Codex or Claude Code" | not on the Linux test machine, where neither client has a login. They ran on a MacBook, as that section says |
| opening the address in a browser, editing the file, reloading | not repeated since 0.0.1, because the browser of the test machine may not open local addresses. Last run with 0.0.1 on a Mac |
| `rusterpret playground`, then the four `curl` lines of the section "A playground in the browser" | the answers shown there: a session with its preview, the description of its page, `303` with the address of the preview, and A-102 as done |
| in that session `read` and `write` through the API, with `"Erledigt"` changed to `"Abhaken"`, then `GET` of the preview | two buttons "Abhaken", none "Erledigt", and A-102 still done |
| a second `POST` to `/.rusterpret/playground/session`, then `GET` of its preview | three buttons "Erledigt" and no case done |
| `POST /.rusterpret/playground/reset` with the first session | the old preview answers 404 and the old session 401, and the new preview shows three buttons "Erledigt" and no case done |
| a page with a type error written into a session, then `GET` of the preview | 500 with `X-Rusterpret-Error: diagnostic` and `error[E0308]: mismatched types` |
| `GET /` and `GET /about` at the port of the previews, and a preview asked for at the port of the editor | 404 each |
| `POST` to `/.rusterpret/playground/session` with `Origin: http://example.com`, and with `Host: example.com` | 403 each |
| `rusterpret playground --sessions 1`, then two sessions | the second answers 503 with the kind `busy` |
| `rusterpret playground --idle 2`, a session, and its preview at once and after 3.5 seconds | 200, then 404 |
| `rusterpret playground --one-address`, a session and its preview | the preview is the relative address `.rusterpret/preview/<key>/`, and its answer carries `Content-Security-Policy: sandbox allow-forms allow-scripts; default-src 'self'; frame-ancestors 'self'` |
| `node tests/playground/page.mjs`, which runs the script of the page against two real playgrounds and a stand-in for the document | 40 checks passed |
| the page of the playground in a browser | not on the Linux test machine, which has no browser for it. The checking agent opened it in Chromium 158 on macOS 27.0.1 on the code of 0.1.13, commit `aa1e014`: 19 checks of a visitor and 2 of the browser's history passed. The files of the page did not change after 0.1.13 |
| a session in a virtual machine (`--machine`, `--kernel`, `--image`) | not run. The Linux test machine has no access to `/dev/kvm`. A test starts the playground with a stand-in for Firecracker and checks the plan of the machine and the way to its socket |
| `cargo test` | 435 tests passed, 8 ignored: the benchmark, the endurance run, the five tests of the cold start and a helper the tests start as a process of their own |
| `RUSTERPRET_TARGET=aarch64-apple-darwin cargo test`, which runs every test with the standard library of macOS on Apple Silicon, interpreted on Linux | every test passed except two that are left out on purpose: one compares vector code of x86_64, and one compares the arguments of a local library with `cargo check -v` for that target, for which the toolchain of the host has no standard library |
| `uv run --no-project measure.py <results> <program of 0.1.33> <port> benchmarks crates`, which runs `cargo test --release --test acceptance benchmark -- --ignored --nocapture` six times; every phase of it last ran for 0.1.30 | the measurements in `BENCHMARKS.md` |
| `RUSTERPRET_REFERENCE=<folder with the TypeScript SDK for MCP> uv run --no-project testctl.py full` | format, lint, the fuzz package, tests, the check with the reference client, deep random run, three minutes of fuzzing for each of the four targets, the cold start and package passed |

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

The interface for programs is tested in the same way. The same calls go through the HTTP API,
through MCP over HTTP and through MCP over standard input and must return the same, and every
result is checked against the schema its tool announces.

[`CONTRIBUTING.md`](CONTRIBUTING.md) explains how to set up a checkout, how the tests are organised,
which rules the code follows and how a release is made.

## Documents

- [`CHANGELOG.md`](CHANGELOG.md): what each version contains, the decisions behind it and what was learned
- [`BENCHMARKS.md`](BENCHMARKS.md): all measurements, with method and machine
- [`CONTRIBUTING.md`](CONTRIBUTING.md): development, tests, rules, releases (English only)

This README, the changelog and the benchmarks are maintained in six languages: English, German,
Spanish, French, Turkish and Arabic. The program's own messages and the compiler's diagnostics are
English.

## Known limits of 0.1.49

- **From 0.1.49: a link in the folder of a project in the cache folder is refused, and three things
  stay open.** Before its first access a preparation checks that `crates/<project>` in the cache
  folder and `calls`, `manifests`, `shared` and `no-target-specifications` in it are folders, and
  `message-of-cargo.txt` a file, where they exist, and that no entry directly in `crates/<project>`
  or directly in its `shared` is a link. The folder of each run, `calls/<number>-<run>` and the
  copies in `manifests`, is made anew and never through what stands under its name: a folder left
  there is removed first, and a link or a file ends the request. Anything of this ends the request
  with 503 and the path, and nothing is written. Up to 0.1.48 Rusterpret followed such a link: it
  wrote and removed its own files behind it, and through a link under the name of a run it wrote the
  snapshot of the configuration of cargo, which can hold a token. Only who can write into your
  cache folder can lay one. What stays open: the window between the check and the use, so a link
  laid after the check, while cargo runs, is not noticed; folders that cargo makes deeper in the
  build folder are not checked; and a link above `crates/<project>` stays allowed, because a cache
  folder reached through a link is an ordinary case.
- **From 0.1.48: requests that wait for a time are bounded by the system only.** The server has no
  number of requests that may wait at once: 300 requests that each slept 5 seconds brought it to
  301 threads and 80 MiB, of which 74 MiB stayed afterwards (one run on Linux under other load).
  A request whose client has closed the connection is not ended; it waits on to its time or to
  the limit of 10 seconds. Together a client with short connections can leave many waiting
  requests behind. This is not worse than a request that computes to the limit of steps, but
  cheaper to cause. Do not serve pages that sleep to clients you do not trust.
- **On macOS `fs::copy` is made by the system itself since 0.1.43, through a folder of its own,** so
  that the extended attributes, the flags and the resource fork of a file come along as natively.
  What follows from the way it is built: a page on macOS cannot use a name that begins with
  `.rusterpret-copy-`, in any case of its letters (501). If the server is killed in the middle of a
  copy, a folder of that name stays in the folder of the target; a page sees it in a listing and
  cannot name or remove it, `fs::remove_dir_all` of the folder above ends with 501, and you remove
  it by hand, because Rusterpret never does. Do not let two servers of different versions serve the
  same folder on macOS: a server of 0.1.42 or older does not keep its pages out of that folder. The
  interpreter does not compare the owner of the folder it made; it checks that the folder is the one
  it opened and is empty. Where the file system names no file by its identity or takes no hard link,
  a copy is answered with 501. That no page reaches the folder of a copy under any name was run on
  Linux with the standard library of macOS interpreted, and not on macOS; a copy from one volume to
  another was run on a Mac after the publication and gives what the native copy gives. A path over
  more than 32 symbolic links, or of 1,024 bytes and more, ends on macOS as natively since 0.1.43
  (run on a Mac).
- While the interface is on, a crate is compiled from the files of its own folder alone, so a
  crate that includes a file outside it does not compile there, and a page or a local library
  takes in a file by a relative path or by the placeholder of a crate, not by an absolute path. A
  cargo home that lies inside the served folder is refused as a folder of the project; a toolchain
  inside it was not tried with the interface.
  A program behind the interface knows the path of the served folder and the number of the
  server's process; and the hint "use `mod x`" of the compiler
  does not appear there, see
  [What a page can read while the interface is on](#what-a-page-can-read-while-the-interface-is-on).
- An argument that is not valid UTF-8, such as a folder named in other bytes, is refused at the
  start with exit code 2 (since 0.1.34; before, it was left out and the folder of the start
  served). A server started inside such a folder without naming it serves it.
- Two entry points per page, `run` for `GET` and `post` for a form. A page chooses its status and a
  `Location`, no other headers and no cookies. A form is read as `application/x-www-form-urlencoded`
  of at most 64 KiB, without files.
- A panic has no backtrace. The text of the default panic hook goes to the log of the server, without
  its note about backtraces.
- A link a page makes may not hold `..` in its target, also when the target lies inside the
  folder, and neither may a hard link a page makes of a link: the request ends with 501, where
  native Rust makes the link. A relative target without
  `..` and an absolute one stay inside after any move. A link you lay yourself may hold `..`, and
  every access through it is checked.
- In a diagnostic Rusterpret names types with their whole path, `std::string::String` where
  `rustc` writes `String`, and a long type in full, where `rustc` writes it to a file. The text of
  the diagnostics of one preparation ends after 128 KiB, as JSON counts it, with a line that says
  how much was left out.
- A parameter of `run` or `post` of type `&mut str` ends the request with 501. Integers of 128 bits
  are parameters since 0.1.35.
- The cache folder keeps the libraries of earlier versions until `rusterpret cache prune` removes
  them; nothing removes them by itself.
- The page of a project and its local libraries are compiled by Rusterpret, not by cargo, with the
  settings cargo gives them in its own calls of the compiler. Of the flags for the compiler ten are
  taken, see [Your own libraries](#your-own-libraries); a project that sets another one is answered
  with 501 that names it, and so is every flag in the environment of the server while the interface
  is on.
- A page reaches only the files below the served folder, and while the interface for programs is
  on, only those the interface reaches. Every path is used through open folders, by the calls of a
  page, by the operations of the interface, by the delivery of a file and by the compiler while the
  interface is on, so a folder swapped for a link between the check of a path and its use cannot
  lead it out. A file whose path changed in that moment is not delivered (404). On a file system
  that cannot name a file relative to an open folder (no `/proc/self/fd` and no `/.vol`), a change
  of permissions, a folder with a mode, links and a path through a link end with 501, and the
  interface does not read or write through a link there. A folder that another program moves out
  of the served folder while a page works in it stays usable for that request by names below it,
  as natively, but a page cannot go up out of it. The owner of a file cannot be changed yet. File
  access on macOS has been checked on a Mac with the storage example and the tests of 0.1.8 to
  0.1.11; the tests that swap a folder while a call runs have not run on a Mac.
- A request that waits for a file lock tries again every 1 to 16 ms, so it may take up to 16 ms
  longer than a native program to get a lock that was released, and its wait does not show in
  `/proc/locks`. After 30 seconds, or `--lock-limit`, it ends with an error.
- The environment and foreign functions are not supported yet, and standard input is not
  either. From 0.1.47 threads run on Linux, one at a time and with the five limits listed under
  [Threads](#threads); on macOS the start of a thread is answered with 501. The changelog of 0.1.3 lists what else
  its review found unsupported, and the one of 0.1.4 which of these work now.
- In a few places a page shows something else than the same file built as a native program:
  `std::any::type_name` and `module_path!` name the crate of a page `rusterpret_source`, unless
  the page is the file of a target of its package (since 0.1.33): `src/lib.rs`, `src/main.rs`, a
  file below `src/bin` or a file a `[[bin]]` or `[lib]` names has the name cargo gives that
  target. Rusterpret compiles every page as the root of a crate of its own, so a page that is
  natively a module of the library, such as `src/foo.rs` behind `mod foo;`, is still
  `rusterpret_source` where the native program says `my_pack::foo`, and so is a file below
  `examples`, `tests` or `benches` or in a folder deeper below `src/bin` that cargo finds by
  itself. When two targets share one file, the page has the name of the library, or else of the
  target the manifest names first. A panic
  inside the library always names the file in the folder of the toolchain, on x86_64 a `HashMap`
  with a fixed hasher is walked in another order from 100 entries on and a `HashSet` of 1 to 7
  elements has a capacity of 7 instead of 14 (Rust promises neither; the library is prepared with
  `--cfg miri`, under which the table takes a narrower group), `Backtrace::force_capture()` captures nothing, and `is_x86_feature_detected!` and `is_aarch64_feature_detected!` report only the
  features the target enables at compile time. The changelogs of 0.1.3 and 0.1.10 have the list.
- A `static` starts with its initial value in every request. What a page keeps beyond a request,
  it writes into a file.
- Undefined behaviour in `unsafe` code is not detected.
- Every `.rs` file of a folder is a page, a module file too. Asked directly, a module answers that
  its entry point is missing.
- A file is checked when a request arrives. There is no background watcher.
- An analysis that is stopped at its limit is not explained. The answer does not say what the
  compiler was doing.
- Only the newest content of each page is kept. Returning to an earlier content prepares it again.
- One thread per connection, no keep-alive. This is a development server for one machine.
- When the interpreter stops a page itself, at a limit or at something it cannot run, the output
  that still stood in the buffer of standard output is written to the log since 0.1.41; up to 0.1.40
  it was lost after the last line feed. Since 0.1.45 also when the page is stopped while the
  standard library writes into that buffer or takes the lock of standard output. When the page was
  stopped while the buffer went out, it is left out and the message says so, so that no byte is
  written twice. The output stays shorter than natively, where no limit stops the program. Unless
  the page was stopped inside a write, the closing of the standard library runs after the stop as
  well, with an allowance of 1,000,000 steps. A global allocator of the page can run in it when the
  buffer is freed, and what it does there happens: it can write a file in the served folder or print
  a second message. The answer stays the one of the stop.
- A page can open as many files at once as the native program under the same soft limit, and at
  most 1,021: above a soft limit of 1,024 the native program goes on to its limit (4,093 under
  4,096) and the page stops at 1,021. For the descriptors it holds itself, the server raises the
  soft limit of its own process by 64 at the start, within the hard limit, so a request that
  arrives while a page holds all its files is answered as usual (measured on Linux under the soft
  limits 64, 256, 1,024, 4,096 and 16,384). The analysis processes and cargo inherit that limit,
  the soft limit of the start plus 64. Where the hard limit leaves the server fewer than 64, it
  says so in a line at the start, and a page then meets the limit of the server first, earlier
  than the native program. Pages that run at the same time share the supply of the process.
- The MCP server sends no notifications. A client learns of a changed file when it asks again.
  It was checked with the official TypeScript client for MCP, and on a Mac with Codex CLI 0.174.0
  and Claude Code 2.1.336 (0.1.14); no assistant has driven it on Linux.
- The interface cannot start or stop a server. It gives a page a body only as a form, with `run`
  and `evaluate`, as a browser does.
- The playground keeps its sessions apart with the checks of the interface and with nothing of
  the operating system. It is for your own machine, and it listens on `127.0.0.1` only. A virtual
  machine for every session is written: the options, the first process of the guest and a script
  that builds the image. None of it has run in a machine, because the Linux test machine has no
  access to `/dev/kvm`: not the boot, not the limits and not one attack against it. The test of the
  eleven attempts to get out of a session ran on Linux only. A playground that is killed leaves the
  folders of its sessions behind until the next one starts at that port. `about` tells a session
  the path of its folder on the machine, and so do `current_dir`, `canonicalize` and
  `path::absolute` to a page of that session.
- The page of the playground was opened in one browser, Chromium 158 on macOS. Firefox and Safari
  have not shown it. The editor is a plain text field for the one file `index.rs`, without
  highlighting and without completion, and a file of more than 1 MiB is not taken. The page in
  the preview is the example as it is, without styles of its own.
- A page in a preview lives below `/.rusterpret/preview/<key>/`. A link or a form that names an
  address from the root, like `href="/about"`, leaves the preview and gets 404.
- The first request after an edit takes 6 to 38 ms on the Linux test machine, depending on the
  page. A request that arrives at the moment the server has started takes about 36 ms, and one
  that arrives 0.2 seconds later 28 ms. The numbers are in [`BENCHMARKS.md`](BENCHMARKS.md).
- A project may depend only on crates from crates.io and on its own libraries below its folder,
  without a build script and without a procedural macro. A crate from crates.io may not turn on
  `#![feature]`, because Rusterpret starts cargo with `-Zallow-features=`; the answer is 501 since
  0.1.44 and names the crate. A local library reached
  through a link, a crate from git or from another registry and a workspace without a package at its root are refused, and while the interface is on also `members = ["crates/*"]`, where `crates/[a-z]*` runs. Cargo runs offline: what is not in the cargo home is fetched with
  `cargo fetch`, by you. A preparation that failed is kept until `Cargo.toml`, `Cargo.lock` or a
  configuration file of cargo changes or the server starts. A server that serves one file reads no
  `Cargo.toml`. With the interface on, the server does not start when the cache folder lies inside
  the served folder below a first name without a dot, as `~/Library/Caches/rusterpret` on macOS does
  when the home folder itself is served (run on a Mac with 0.1.42, with a home folder made for the check); `RUSTERPRET_CACHE` names another folder then. What cargo
  checked stays in the cache folder, in a folder for each project.
- Since 0.1.20 a page and a local library get from cargo's own calls of the compiler what cargo
  gives a package natively: the levels of `[lints]` in `Cargo.toml`, ten flags for the compiler from
  a configuration of cargo and from the environment, and the environment cargo sets for a package,
  such as `CARGO_PKG_NAME`. A name of `[env]` of its configuration reaches the code without the
  interface; while it is on, a configuration that sets `[env]` refuses the project with 501. A flag
  outside the ten refuses the project with 501 and its name.
- When `Cargo.lock` is missing or does not fit `Cargo.toml`, for example after the version of a
  local library changed, Rusterpret writes it as `cargo run` does, without the network. When the
  lockfile needs a package that is not in the cargo home, it answers 500, names
  `cargo generate-lockfile` and writes nothing. A session of the playground never writes one.
  What keeps cargo inside the served folder is checked before the file is written; a project that
  is refused afterwards for something Rusterpret cannot run yet keeps the written lockfile, as
  `cargo run` writes it there too. A `Cargo.lock` that is a link is not written through and not
  replaced (501, where cargo writes through it), and one without the right to write is left as it
  is (500, as natively). Rusterpret holds no lock of the package while it writes: an editor that
  saves `Cargo.lock` in the same instant can lose its change.
- A package of the project with another `overflow-checks` than the page, set with
  `[profile.dev.package.<name>]` or `[profile.release.package.<name>]`, runs since 0.1.38: each
  function follows the crate whose code runs it, as in the program cargo builds, compared with
  `cargo run`. Since 0.1.39 this also holds where two crates of different settings export the same
  function: Rusterpret asks cargo for the names the crates have in the program of `cargo run` and
  takes the copy rustc takes. Still answered with 501: different overflow checks beside different
  opt-levels; such a project analysed for another target; two versions of one crate, or two crates
  of one name, among the packages; a function that a crate of the standard library and a crate of
  the project both export with different settings; and a case in which cargo does not name every
  crate of that program. Giving every package the setting of the page always runs. Such a project
  pays for that question: about 113 ms more for every preparation of the dependencies, at a start
  and after a change of `Cargo.toml`, measured for 0.1.39 with one dependency (`BENCHMARKS.md`); a
  change of a page pays nothing. From 0.1.36 to
  0.1.37 every such project was answered with 501, and before 0.1.36 the functions of the standard
  library were checked in every page.
- Since 0.1.36 `include` in a configuration of cargo is taken as cargo takes it, also nested and with
  `optional`: Rusterpret follows the files before cargo runs, watches them, and every rule for a
  configuration holds in them as well. Refused with 501 are an included file that is a named pipe or
  larger than 16 MiB, more than 64 included files, and, while the interface for programs is on, an
  included file outside the served folder from a configuration in it and an included file in it
  that is reached through a link or has a second name. In 0.1.36 every `include` in or into the
  served folder was refused behind the interface; since 0.1.37 the snapshot below lets it in. A
  cycle of includes ends with 500, as cargo ends.
- Since 0.1.37 cargo reads the configuration of a project once: Rusterpret takes what
  `cargo config get` gives into a snapshot, checks the snapshot, and runs every later call of
  cargo with it in an empty folder of its own, so a configuration changed after the check reaches
  no call. Four things follow. A value of the configuration that holds a line break is answered
  with 501, because the snapshot cannot tell it apart; 0.1.36 answered as `cargo run`. A
  configuration of cargo above the cache folder that is not above
  the project is answered with 501, because cargo would take it there; set `RUSTERPRET_CACHE` to
  another folder. A list such as `build.rustflags` that both a configuration and the environment
  of the server set is answered with 501, where cargo joins the two. And the configuration of the
  cargo home is still read by cargo itself at every call.
- On a file system that does not tell upper and lower case or the two Unicode forms of a letter
  apart (APFS), a member or a local library whose name is written in another form than its folder
  is taken since 0.1.36, as cargo takes it; before, it answered 501.
- While the interface for programs is on, a name that begins with a dot is hidden from it, and
  since 0.1.36 also a name whose dot stands behind white space, an ignorable character, a format
  character or a combining mark, or is a dot of another width. On a file system that takes
  several spellings for one name (APFS on macOS), `.Cargo/config.toml` is the configuration of
  cargo itself. There
  the protection of the configuration of cargo behind the interface is shown by this rule of
  names alone and not by a run: the test of the 23 spellings ran on Linux, where the
  spellings are different names, and was not run on a Mac.
- Since 0.1.37 `include` in the served folder is taken behind the interface, and a file of the
  configuration swapped for a link before cargo reads it is refused. The test of that swap
  (`behind_the_interface_an_included_file_swapped_for_a_link_before_cargo_reads_it_is_refused`)
  ran on Linux and was not run on macOS: the checking agent on the Mac declined it.
  The same holds for the test of an included file that starts to include a file outside in
  that window (`behind_the_interface_an_included_file_that_starts_to_include_outside_before_cargo_reads_it_is_refused`).
- Since 0.1.36 `resolver.lockfile-path` and `build.build-dir` in a configuration of cargo, and
  `CARGO_RESOLVER_LOCKFILE_PATH` and `CARGO_BUILD_BUILD_DIR` in the environment of the server, are
  answered with 501, and every call of cargo gets the lockfile and the build folder Rusterpret gives
  it. Before, cargo read and wrote a lockfile or a build folder where such a setting named it, also
  outside the served folder and also while the interface for programs was on. The flags for the
  compiler that Rusterpret checked reach cargo as `CARGO_ENCODED_RUSTFLAGS`, so a configuration
  changed after the check does not bring other flags, and the wrapper of Rusterpret starts no
  program other than the compiler of its toolchain. A configuration file or a
  `Cargo.lock` that is a named pipe or larger than 16 MiB is answered with 501 as well, and so is a
  directory source whose packages hold what is no file. Since 0.1.22 the `Cargo.toml` of a local
  library of more than 16 MiB is answered with 501 too; 0.1.19 to 0.1.21 read it and did not see
  a change in it.
- The standard library is prepared with cargo in the cache folder, and cargo reads every
  `.cargo/config.toml` in a folder above it, also `~/.cargo/config.toml` when the cache is at its
  usual place. Since 0.1.19 what such a configuration sets does not reach the library: a wrapper
  and a linker named there do not run, and a profile, flags, a target folder and a source that
  replaces crates.io are overruled, as are the variables of the environment of the server. What cannot be overruled refuses the preparation with 501, the
  file or the key and the reason: `[env]`, `paths`, `[patch]`, `include`, a linker in a table
  `target.'cfg(..)'`, an override of a package in `[profile.release]`, a table Rusterpret does not
  know, and a file that is a folder, a pipe, larger than 16 MiB or not valid TOML. The server
  listens all the same and prepares the library at the next request after the file is repaired;
  the playground ends at its start with the reason. To keep such a setting, set `RUSTERPRET_CACHE`
  to a folder with no configuration of cargo in a folder above it. A `Cargo.toml` above the cache
  has no say either: the helper project of the preparation is a workspace of its own, and a
  project whose copy in the cache a workspace above would take as a member is answered with 501.
- `[patch]` and `[replace]` are found by the heads of the tables and the keys of the `Cargo.toml`,
  in every spelling, not by a search for the word: a dependency that is itself named `patch`,
  `replace` or `lints` runs. A `Cargo.toml` whose form Rusterpret cannot follow is refused.
- A crate reads `PATH` and `RUST_RECURSION_COUNT` as the cargo of the pinned toolchain started by
  its path gives them, which is the measure since 0.1.47 and compared so, and not as `cargo run`
  through the proxy of rustup does, which puts `$CARGO_HOME/bin` in front of `PATH` and counts up
  by one. A crate from a registry reads `RUST_TARGET_PATH` as an empty folder of Rusterpret's
  where `cargo run` reads nothing, because the compiler reads the same name itself to look for the
  description of a target, and without it would look in the copy of the project; a local library
  reads it as natively, run on Linux. Linux and macOS alike; the comparison of the whole
  environment with `cargo run` runs only on Linux, because it reads `/proc`.
- A project whose `Cargo.toml` names its workspace with `package.workspace` is answered with 501,
  "a project that belongs to a workspace named so is not supported yet", also where natively it
  runs.
- On macOS natively compiled Rust in the release profile answers `sin` and `cos` of one value up to
  1 ULP apart from the same functions asked alone, because the compiler joins them into Apple's
  `__sincos_stret`. Rusterpret answers as the debug build and as the functions asked alone.
- `panic = "abort"` in a profile is answered with 501. The page takes `overflow-checks` and
  `debug-assertions` from the profile of its package, as a local library does.
- Installing needs the Rust toolchain manager, 1.0 to 1.5 GB for the pinned toolchain, and 15 seconds
  at the first start.
- Every version prepares a standard library of its own. After an update the folder of the older
  version stays in the cache folder until you delete it.
- The server keeps about 1.3 MiB of memory for every prepared page (3 MiB until 0.1.26). Each of its analysis processes,
  of which there are at most four, takes 30 MiB before its first preparation and 98 to 140 MiB
  afterwards.
- The server sends no signal to its analysis processes when it ends. Each of them ends when it
  reads the end of its pipe. From 0.1.49 the server hands its process number to each of them, and
  one that starts when its server is already gone ends before it takes its seed: 0.015 s after its
  start in the median of 11 starts with the release build, where 0.1.48 took 0.021 s, and 0.014 s
  in the place of 0.627 s with the development build, which reads its 98.8 MB once at its start
  (one run on Linux under other load; an order of magnitude, not a measurement of the version).
  What stays: a process whose server dies while it takes its seed ends only after that, and a
  process that a living server started needs the time of its start before it sees that its server
  is gone; nothing shortens the time the system needs to load the program. Under 700 loops that
  only compute, at a load of 230 to 725, such a process was gone 36.41 s after its server in one of
  7 runs with the development build, and none was left after 0.56 to 1.70 s in the other 6. Not
  run on macOS.

## License

Rusterpret is licensed under either of

- Apache License, Version 2.0 ([`LICENSE-APACHE`](LICENSE-APACHE))
- MIT license ([`LICENSE-MIT`](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
Rusterpret by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any
additional terms or conditions.
