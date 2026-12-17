Crates that depend on each other: a matrix beside `cargo run`, 2026-12-17 (Linux, x86_64).

The program is the installed 0.1.20 from crates.io. matrix.py lays every case three times: a twin for
`cargo run --offline`, a served folder without the interface and one with `--api`, each without a
`Cargo.lock`. Per served folder: a first start and two requests (the second must answer as the first), a
second start with the filled cache, then every change of the case in the files of the running server, each
followed by a request and by `cargo run` in the twin. The lockfile the server wrote is compared byte for
byte with the one `cargo run` wrote, after the first request and at the end. Crates "from the registry"
are three small crates of the script in a directory source (probe-inner 0.1.0 and 0.2.0, probe-outer).

34 cases, 67 lines (case 18 sets RUSTFLAGS in the environment and runs without the interface only).
run.txt is the output, rows.json the same as data; `<work>` stands for the folder of the run.

No case answered 200 with another value than `cargo run` printed.

What differs:
- case 12, a library named only under [target.'cfg(windows)'.dependencies]: `cargo run` runs, the server
  answers 500, with and without the interface. cargo metadata does not find the package in the copy of the
  project that cargo works on ("no matching package named `w` found", location searched: the copy).
- case 15, one library named by a relative path in a library and by an absolute path in the page:
  `cargo run` runs; without the interface the server answers 500 ("package collision in the lockfile:
  packages c v0.1.0 (<site>/c) and c v0.1.0 (<site>/c) are different"); with it the absolute path is
  refused with 501, as decided for 0.1.18.
- case 31, a library begins to use another and stops again: every answer is as native, but at the end
  the lockfile of the served folder still names the edge and the package that `cargo run` took out of
  it again. The server writes a lockfile anew when it does not fit; one that holds more than is needed fits.

As native, though it fails: case 4 (cargo refuses one package under two names), case 17 before its repair
and case 20 after its change (a lint denied in a library), case 34 after its last change.
Refused as before: case 23, a build script in the leaf; without the interface the answer names `c 0.1.0`,
with it "a local library", by the rule of 0.1.18 that a refusal behind the interface names no package.

Not looked at: workspaces (0.1.22), build scripts and procedural macros beyond the refusal, `links`, a
foreign target, macOS, more than one change at the same moment, and the order of the initialisation of
statics across crates, which Rust does not have: a static is a constant value, and case 1 and case 24
hold that there is one of it per crate and that destructors of two crates run in the order of the scope.

Afterwards: matrix.py as it stands here has 37 cases; the three added after this run (35 to 37) are an
optional library whose feature is off and then on, a library for macOS with a library of its own beside
one for Linux, and a crate from the registry that comes into a library and goes again. run.txt and
rows.json are the run of the 34 cases with the installed 0.1.20. generate.py wrote the tests `tangle_*`
of tests/acceptance.rs from the catalogue of matrix.py; the tests are the source since then, and three
more cases (38 to 40) were written there by hand. With the code of 0.1.21 cases 12, 31 and 36 answer as
`cargo run` with its lockfile, case 15 is refused with 501 and the reason, and case 4 leaves the lockfile
cargo writes before it fails.
