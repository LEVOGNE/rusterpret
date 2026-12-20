Rusterpret 0.1.26 closes the first open point of 0.1.24 and 0.1.25: behind the interface for programs (`--api`, `rusterpret mcp`) a crate was compiled by the real compiler, which reads any file the user can read. Nothing changed without the interface. An independent review and a run on a Mac came before the release; the review found one thing in the first candidate, which is closed, and said to release.

- **Behind the interface a crate is compiled inside Rusterpret,** in a process of its own, from the files of its own folder and the sources of the standard library alone. A crate that includes the command line or the environment of the compiler through `/proc`, a file of the cargo home, `/etc/hostname` or another crate does not compile, and no byte of the file reaches an answer or the log. In versions as published, since 0.1.15, a crate written for it gave these out.
- **A crate that includes a file by the path of its manifest compiles again** behind the interface, and a crate that asks `option_env!` for `HOME`, `PATH` or `TMPDIR` is no longer compiled again at every preparation.
- **The text a program writes at run time is no longer replaced** behind the interface, so a guessed path in it is no longer confirmed: a right and a wrong guess come back the same.
- **A change of behaviour on purpose:** behind the interface a page and a local library take in no file by an absolute path. Name a file of the served folder by a relative path and a file of a crate by its placeholder, `<cargo-home>/…`; the refusal says so.
- **Not closed, and said in the README:** the text of a diagnostic of the compiler is still replaced, so a guessed path of the toolchain, of the cargo home or of the cache folder in it is confirmed, and the path of the toolchain can be confirmed with `include!` or `#[path]`. Both need a prepared standard library whose files are named by the placeholder; that is on the roadmap.

The changelog has the whole account, with the findings of the review, the tests, the measurement and what was not checked: https://github.com/LEVOGNE/rusterpret/blob/main/CHANGELOG.md

Install or update:

```console
$ curl -fsSL https://raw.githubusercontent.com/LEVOGNE/rusterpret/main/install.sh | sh
```
