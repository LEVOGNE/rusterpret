Rusterpret 0.1.23 is about the errors of a page, for a program that drives Rusterpret through the HTTP API or MCP. Until now a panic, a limit and a refusal came as one text. Now the same answer also says as data what happened, where, and through which calls. Before the release an independent review, the coordinator and a check on a Mac found faults, which are closed, and one that is open and named.

- **A new member `error`** in the answers of `run`, `get` and `evaluate`, in `describe` for a page that was refused, and at the line of the request in `log`: `class`, `kind`, `status`, `message`, `function`, `location` with file, line and column, and `trace`, the chain of calls. A new header, `X-Rusterpret-Error-Kind`. The body and the other headers stay as they were.
- **Twenty kinds, each produced by a test:** `panic`, `overflow`, `division`, `index`, `unwrap_none`, `expect_none`, `unwrap_err`, `stack`, `steps`, `memory`, `lock`, `abort`, `exit`, `access`, `unsupported`, `outside`, `hidden`, `response`, `diagnostic`, `compiler`. The kind of a panic is read from the function of the standard library that raised it, not from the text of its message.
- **The message and the place are those of native Rust:** 54 ways to fail or to end, compiled natively and served, agree through the HTTP API, MCP over HTTP and MCP over standard input; a panic in a local library and in a crate of the cargo home agree with `cargo run`.
- **Corrected, in 0.1.15 to 0.1.22 as published:** behind the interface, the text of a runtime error, what a page printed and the log named the whole path of a crate in the cargo home, with the name of the user. They carry `<cargo-home>`, `<toolchain>` and `<cache>` now. **Still open:** a page behind the interface can read that path itself, as the place of a panic it caught or as `file!()` of a crate, and give it out; closing that at the source is the first point of 0.1.24.
- **Corrected:** after a panic that was caught, an abort named the function of the caught panic.
- **Measured** in turn against the installed 0.1.22 (Ryzen 9 3950X, one processor held by another user): a request that answers costs what it cost (the first request after a change of a page of 7 lines 6.5 to 6.7 ms with both). A request that fails carries its error through the interface: 873 bytes beside 496 for an overflow one call deep, 2,468 bytes beside 388 for a recursion to the limit of 1,000 calls, in 0.36 to 0.46 ms beside 0.33 to 0.40 ms. The server with 24 pages holds 82.8 MiB beside 82.3 MiB.
- **The tests decide for themselves what they can run on a platform:** a capability is shown before a test uses it, the processes a server leaves are found without `/proc`, and a part that is not run is written to a file. On the Mac the checking agent still leaves tests out by the rules of his machine.
- **Not yet:** the place of a payload thrown with `panic_any` inside a crate, a member whose name is written in another Unicode form than its folder on APFS, dependencies with a build script or a procedural macro, anything on Windows.

Install or update in one line:

```console
$ curl -fsSL https://raw.githubusercontent.com/LEVOGNE/rusterpret/main/install.sh | sh
```

365 tests, four more that prepare the standard library with an empty cache, and four fuzz targets. Documents in English, German, Spanish, French, Turkish and Arabic. Details in [CHANGELOG.md](CHANGELOG.md), measurements in [BENCHMARKS.md](BENCHMARKS.md).
