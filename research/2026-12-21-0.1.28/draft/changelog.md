## 0.1.28 (DATE)

0.1.28 is the stabilisation after the version of speed and memory. It corrects an old fault that made a page answer with the old code of a crate, closes what the review of 0.1.26 found, and gives the tests switches by kind in the place of a list of names kept by hand on the Mac. A page that answered with 0.1.27 answers the same.

### Correctness: a crate compiled again was not the crate the page answered with, in versions as published

From 0.1.15, the first version with crates, to 0.1.27. An analysis process keeps the translated functions of crates between the preparations of a page, under the symbol name of each function. That name carries the name of the crate and what cargo makes of the package, its source, its features and its profile, and nothing of its content. When cargo compiled a crate again under the same package, features and profile, the page went on answering with the functions translated before, until the server started again, without any message: a function with a changed body, a generic function instantiated in the page, an `#[inline]` function, a value read with `env!`, and a crate behind a crate that depends on it.

Shown with 0.1.15, 0.1.16, 0.1.17 and 0.1.27 built from their commits, each answer compared with `cargo run` of the same project (`research/2026-12-21-0.1.28/recompiled/`), with and without the interface the same:

- **Old code:** a crate of a directory source changed in place and compiled again by cargo. cargo compiles such a crate again only when something it tracks changed, such as a variable the crate reads with `env!` (the `description` of its manifest); a change of the source text alone is noticed by cargo neither natively nor in Rusterpret.
- **New code, not affected:** another version of a crate through `Cargo.toml` and `Cargo.lock`; a feature of a crate switched on; `overflow-checks` and `debug-assertions` of the profile switched off. For `opt-level` the page showed no difference either way.
- **Not reachable:** a git dependency, `[patch]` and `paths` are refused with 501 before anything is prepared.
- **A local library** was right since 0.1.17, where it came: it is not kept between preparations.

Now an analysis process remembers for every crate the hash the compiler gives its content, and when a crate it knows has another hash, it drops what it kept for that page and translates again, as it already did at the limit of its size. The seed carries the hashes of the crates of the standard library the same way.

### What the review of 0.1.26 found, closed

- **A named pipe, a socket or a device a page takes in is refused at once with 501,** with the name of the file, where the preparation waited until its limit and held every other page with it. The type is checked at the opened handle, not at the path, so a file swapped for a pipe after its path was checked is refused as well; a file is opened without waiting (`O_NONBLOCK`), which changes nothing for a regular file, because a read of one never waits for a writer. A local library and a member of the workspace are refused the same way, with and without the interface, and a crate behind the interface too. A pipe that only lies beside the sources changes nothing. A folder in the place of a file keeps the diagnostic of the compiler.
- **Known limit:** without the interface cargo itself compiles a crate, and a crate that takes in a named pipe waits there as natively, until `--cargo-limit`, and is answered with 503.
- **A crate with `#![feature(…)]`** is named as the crate that asks for an unstable feature of the compiler, where the message spoke of a manifest and an unstable feature of cargo.
- **The warnings of a page asked once more for everything** are printed once.

### The tests: switches by kind

The run on the Mac had left out 90 tests by a list of names, some for the platform and some by the choice of its starter. The tests that need more than ordinary pages, HTTP and MCP carry their kinds now (17 kinds, 73 tests), and `RUSTERPRET_TEST_SKIP` switches kinds off. Only the tests read it. A test that is switched off, or whose ground is not there, writes a line with its kind; `testctl.py` reports them as skipped by kind and in all, takes no earlier result over to a run with other switches, and starts nothing when the variable names a kind that does not exist.

`measure.py` lays a mark of its measurement into the folder `RUSTERPRET_MEASURE_MARKS` names and waits while the mark of another measurement names a process that still runs, asked for by another project that measures on the same machine.
