== 2027-01-02 12:18:47 commit 189364d7, kernel 7.0.0-56-generic, load 4.83 4.77 5.56 3/832 3296939, some avg10=38.49 avg60=36.73 avg300=39.08 total=6240494050
== cargo build --release
    Finished `release` profile [optimized] target(s) in 27.55s
seconds 27.701885788, not from a clean target directory unless the line above says so
2909872 bytes target/release/rusterpret
b2540bbd5b8d6f3c
== cargo run --release -- serve ./examples/calculator.rs
first start with an empty cache folder through cargo run: 15.331962898 s until the port answered
101 MB in the cache folder
$ curl '/' -> 16 [200]
== ./target/release/rusterpret serve ./examples/calculator.rs
$ curl '/' -> 16 [200]
== cargo install --path . --root from-path
   Installed package `rusterpret v0.1.49 (/srv/az5-runner/.az5-runner/tmp/da9d85efa0b34edeb22d8c5eaec4aa9e/wt49)` (executable `rusterpret`)
warning: be sure to add `/srv/az5-runner/.az5-runner/tmp/da9d85efa0b34edeb22d8c5eaec4aa9e/r049/from-path/bin` to your PATH to be able to run the installed binaries
2909872 bytes /srv/az5-runner/.az5-runner/tmp/da9d85efa0b34edeb22d8c5eaec4aa9e/r049/from-path/bin/rusterpret
b2540bbd5b8d6f3c
$ curl '/' -> 16 [200]
== cargo package --target-dir target/verify
   Verifying rusterpret v0.1.49 (/srv/az5-runner/.az5-runner/tmp/da9d85efa0b34edeb22d8c5eaec4aa9e/wt49)
   Compiling rusterpret v0.1.49 (/srv/az5-runner/.az5-runner/tmp/da9d85efa0b34edeb22d8c5eaec4aa9e/wt49/target/verify/package/rusterpret-0.1.49)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 26.55s
5296645 target/verify/package/rusterpret-0.1.49.crate
367 files in the packaged crate
== outside the checkout: cargo +nightly-2026-11-14 install --path <packaged crate>
   Installed package `rusterpret v0.1.49 (/srv/az5-runner/.az5-runner/tmp/da9d85efa0b34edeb22d8c5eaec4aa9e/r049/crate/rusterpret-0.1.49)` (executable `rusterpret`)
warning: be sure to add `/srv/az5-runner/.az5-runner/tmp/da9d85efa0b34edeb22d8c5eaec4aa9e/r049/from-crate/bin` to your PATH to be able to run the installed binaries
2909872 bytes /srv/az5-runner/.az5-runner/tmp/da9d85efa0b34edeb22d8c5eaec4aa9e/r049/from-crate/bin/rusterpret
b2540bbd5b8d6f3c
== the same install with the stable toolchain
For more information about this error, try `rustc --explain E0463`.
error: could not compile `rusterpret` (bin "rusterpret") due to 12 previous errors
error: failed to compile `rusterpret v0.1.49 (/srv/az5-runner/.az5-runner/tmp/da9d85efa0b34edeb22d8c5eaec4aa9e/r049/crate/rusterpret-0.1.49)`, intermediate artifacts can be found at `/srv/az5-runner/.az5-runner/tmp/da9d85efa0b34edeb22d8c5eaec4aa9e/r049/crate-target-stable`.
To reuse those artifacts with a future compilation, set the environment variable `CARGO_BUILD_BUILD_DIR` to that path.
== the first start of the installed command with an empty cache folder
first start: 15.370595489 s
101 MB
== hello.rs
rusterpret: preparing the standard library for interpretation (once, about 15 seconds) ...
rusterpret 0.1.49 serving hello.rs
$ curl '/' -> 42 [200]
$ curl '/' -> 48 [200]
== examples/calculator.rs, a copy
$ curl '/' -> 16 [200]
$ curl '/' -> 18 [200]
$ curl '/?x=7' -> 14 [200]
$ curl '/?x=-1' -> 0 [200]
$ curl '/' -> Parameter x is missing: `run` takes `x: i32`. Example: /?x=7 [400]
$ curl '/?x=2000000000' -> rusterpret: runtime error in `double`: panicked at calculator.rs:2:5:
attempt to multiply with overflow [500]
== examples/site, a copy
$ curl '/' -> <!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no, viewport-fit=cover, interactive-widget=resizes-content">
  <title>Rusterpret</title>
  <link rel="icon" href="/favicon.svg" type="image/svg+xml">
  <link rel="manifest" href="/manifest.webmanifest">
</head>
<body>
  <h1>Hello from Rust</h1>
  <p>21 doubled is 42.</p>
  <p><a href="/about">About</a> · <a href="/double?x=21">The number alone</a></p>
</body>
</html>
 [200]
$ curl '/about' -> <!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no, viewport-fit=co
  <title>About</title>
  <link rel="icon" href="/favicon.svg" type="image/svg+xml">
  <link rel="manifest" href="/manifest.webmanifest">
</head>
<body>
  <h1>About</h1>
  <p>A plain HTML file next to the Rust pages, delivered as it is.</p>
  <p><a href="/">Home</a> · <a href="/double?x=21">Double of 21</a></p>
</body>
</html>
 [200]
$ curl '/double?x=21' -> 42 [200]
$ curl '/index.rs' -> Not found: /index.rs. Rust sources are never delivered. Pages are addressed without .rs, for examp
$ curl '/' -> <!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no, viewport-fit=cover, interactive-widget=resizes-content">
  <title>Rusterpret</title>
  <link rel="icon" href="/favicon.svg" type="image/svg+xml">
  <link rel="manifest" href="/manifest.webmanifest">
</head>
<body>
  <h1>Hello from Rust</h1>
  <p>50 doubled is 100.</p>
  <p><a href="/about">About</a> · <a href="/double?x=50">The number alone</a></p>
</body>
</html>
 [200]
== examples/vorgaenge, a copy
$ curl '/vorgaenge?status=offen' -> <h1>Vorgänge: offen</h1>
<ul>
  <li><strong>A-101</strong> Angebot prüfen (offen)</li>
  <li><strong>A-103</strong> Termin bestätigen (offen)</li>
</ul>
<p>2 of 3</p>
 [200]
44:            id: "A-103",
            id: "A-103",
            title: "Termin bestätigen",
            status: Status::Done,
        },
$ curl '/vorgaenge?status=offen' -> <h1>Vorgänge: offen</h1>
<ul>
  <li><strong>A-101</strong> Angebot prüfen (offen)</li>
</ul>
<p>1 of 3</p>
 [200]
== examples/ablage, a copy
HTTP/1.1 303 See Other
Location: /vorgaenge?erledigt=A-101
A-101
A-101</strong> Angebot prüfen: erledigt
== a page that starts a thread and joins it
$ curl '/' -> 42 [200]
== a page that sleeps 50 ms
$ curl '/' -> 7 [200]
second request: 0.050444 s
== new in 0.1.49: a link in the folder of a project in the cache is refused
$ curl '/' -> 7 [200]
the folder of the project in the cache: cache-first/0.1.49-2-nightly-2026-11-14-x86_64-unknown-linux-gnu/crates/d8b10fbf6f21f134/
calls
debug
manifests
no-target-specifications
x86_64-unknown-linux-gnu
$ curl '/' -> rusterpret: /srv/az5-runner/.az5-runner/tmp/da9d85efa0b34edeb22d8c5eaec4aa9e/r049/cache-first/0.1.49-2-nightly-2026-11-14-x86_64-unknown-linux-gnu/crates/d8b10fbf6f21f134/calls in the cache folder is not what Rusterpret lays there: it is a link or of another kind, and Rusterpret follows no link in the folder of a project in its cache. Remove it. The dependencies are prepared again wh
 [503]
outside holds: 0 entries
$ curl '/' -> rusterpret: /srv/az5-runner/.az5-runner/tmp/da9d85efa0b34edeb22d8c5eaec4aa9e/r049/cache-first/0.1.49-2-nightly-2026-11-14-x86_64-unknown-linux-gnu/crates/d8b10fbf6f21f134/calls in the cache folder is not what Rusterpret lays there: it is a link or of another kind, and Rusterpret follows no link in the folder of a project in its cache. Remove it. The dependencies are prepared again when Cargo.toml, Cargo.lock or a configuration file of cargo changes, and when the server starts.
 [503]
== end 2027-01-02 12:20:43 load 6.69 5.35 5.68 4/824 3300445
