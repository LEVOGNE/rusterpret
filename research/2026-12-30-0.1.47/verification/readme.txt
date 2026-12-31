=== rustup toolchain install
info: the active toolchain `nightly-2026-11-14-x86_64-unknown-linux-gnu` has been installed
info: it's active because: overridden by '<tmp>/wt43/rust-toolchain.toml'
info: checking for self-update (current version: 1.29.4)
=== cargo build --release --target-dir target/verify
    Finished `release` profile [optimized] target(s) in 33.60s
2872096 target/verify/release/rusterpret
=== cargo run --release --target-dir target/verify -- serve ./examples/calculator.rs
16
rusterpret: preparing the standard library for interpretation (once, about 15 seconds) ...
rusterpret 0.1.47 serving ./examples/calculator.rs
http://127.0.0.1:29731/
rusterpret: the cache folder holds 34 prepared libraries of other versions, 3480 MB for the libraries alone; `rusterpret cache` lists them with what else they hold, and `rusterpret cache prune` removes those no server uses
prepared ./examples/calculator.rs version 1 in 102 ms (ready, 975 library functions kept, 1 translated, 976 sent)
=== target/verify/release/rusterpret serve ./examples/calculator.rs
16
=== cargo install --path . --root <directory> --target-dir target/verify
   Installed package `rusterpret v0.1.47 (<tmp>/wt43)` (executable `rusterpret`)
16
=== cargo package --target-dir target/verify, then install the packaged crate outside the checkout
    Packaged 362 files, 19.1MiB (4.7MiB compressed)
   Installed package `rusterpret v0.1.47 (<tmp>/r047/crate/rusterpret-0.1.47)` (executable `rusterpret`)
2872096 from-crate
rusterpret 0.1.47
=== the first start of the installed command with an empty cache folder
until the address is printed: 16.898044307 s
16
101M
cargo in-use library lock project ready seed-a3a83b68dd4de8bf 
=== the same install with the stable toolchain
error[E0463]: can't find crate for `rustc_abi`
error[E0463]: can't find crate for `rustc_ast`
exit of stable: 0
=== rusterpret serve hello.rs, 6 * 7 then 6 * 8
42
48
rusterpret 0.1.47 serving <tmp>/r047/hello/hello.rs
=== examples/calculator.rs, let x = 8 then 9
16
18
=== run(x: i32): ?x=7, ?x=-1, without x, ?x=2000000000
200 14
200 -2
400 Parameter x is missing: `run` takes `x: i32`. Example: /?x=7
500 rusterpret: runtime error in `run`: panicked at <tmp>/r047/double/double.rs:2:5:
attempt to multiply with overflow
=== examples/site
200 <h1>Hello from Rust</h1>

200 <h1>About</h1>

200 42
404 
50 doubled is 100.
=== examples/vorgaenge
A-101 A-103 
44:            id: "A-103",
45-            title: "Termin bestätigen",
46-            status: Status::Done,
A-101 
=== examples/ablage
HTTP/1.1 303 See Other
Location: /vorgaenge?erledigt=A-101
A-101

1
=== a page that starts a thread and joins it
200 42
=== sizes
8e15968845bb440e2e67df9b3c0ef9857647fff8e78ff245fa2bc86a2aa3581f
2872096 <tmp>/r047/from-crate/bin/rusterpret
2872096 <tmp>/r047/from-path/bin/rusterpret
2872096 target/verify/release/rusterpret
