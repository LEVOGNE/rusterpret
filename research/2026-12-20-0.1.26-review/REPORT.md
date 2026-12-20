# Independent review of the candidate for 0.1.26

Candidate: `origin/dev-0.1.26` at 38c378e (program 881fac0), then the delta cba37fd (program
5d5ea17, `git diff 881fac0 5d5ea17 -- src`, 9 lines in, 9 out). The reviewer wrote none of the code
and changed none of it. Machine: towerserver, Linux x86_64, 32 threads, shared (load 3 to 10).
Compared with: 0.1.25 built from the tag v0.1.25 (9861189), not installed from crates.io.
Every server ran with a cache of its own, a small environment of its own and the ports 29500 to
29503. `SECRET_PROBE=geheim-4711` and `RUSTERPRET_TOKEN=review-token` stood in the environment of
every server.

## Verdict

Release 5d5ea17. Do not release 881fac0: finding 1 stood in it. The delta closes findings 1 and 2,
and every block below was run again on 5d5ea17 where the delta could touch it.

## Findings

1. **Blocking in 881fac0, closed in 5d5ea17. `error.message` still confirmed a guessed path.**
   - Case: a page behind `--api` does `std::fs::read_to_string(format!("{guess}/q.txt")).unwrap()`
     with the real cargo home as the guess (the same with `metadata`, `read_dir`,
     `set_current_dir`, `File::create`, `read_link`, `remove_file`, `rename`, `exists`,
     `canonicalize`, and with the toolchain and the cache).
   - Expected: a guessed path is confirmed nowhere.
   - Found in 881fac0: `body` as the program wrote it, `error.message` (run, MCP, the field `error`
     of the log) with `<cargo-home>/q.txt`. One answer confirmed the guess, without a second
     request. `out/e_guess_one_r26.txt`, script `one.py`.
   - Cause: `Failure::trouble()` gives `Trouble::Unsupported` for `Fault::Outside`,
     `Fault::Unsupported` and `Fault::Hidden`, and `Control::told_of` left only `Trouble::Runtime`
     as written.
   - 0.1.25: body and message both replaced, the old finding 3. No new leak, but promise 3 did not
     hold for this class of error.
   - Delta: `Mistake.ran`. Checked with `e_delta.py`, 12 operations times 8 pairs of a right and a
     wrong guess of the same length (cargo home, toolchain, cache, the folder of a crate, `../home`,
     a link in the served folder to the cargo home, a link to a folder outside with an existing and
     a missing file, `..` to the same): 96 pairs, the answers of `run`, `GET` and MCP are the same
     bytes apart from the guess itself, no placeholder in `run`, `GET`, MCP or the log, and the
     message is part of the body. One pair differs in `X-Rusterpret-Prepared` only (the first
     request of the server). `out/e_delta_r26b.txt`.

2. **Small, closed in 5d5ea17. A crate saw `RUSTC_ICE=0` and was compiled again for it.**
   `option_env!("RUSTC_ICE")` was `Some("0")` in a crate behind the interface (cargo: `None`), and
   such a crate was compiled again at every preparation, because the variable had a value and
   cargo does not have it. `out/f_again_r26_api.txt` (crate `icy`), `out/f_again_r26b_api.txt`:
   `None`, nothing compiled again. That the hook for internal errors is installed in
   `rustc_driver::main` only: `rustc_driver_impl/src/lib.rs:1689` of the pinned toolchain.

3. **Small, open: one mutation stays green.** With `let written = true` in `Snapshot::reached`
   (M2) all 53 tests of the interface pass. The line decides one case only: an absolute path with a
   placeholder inside, such as `/etc/<cargo-home>/vendor/leaf-0.1.0/src/data.rs`. The candidate
   reads the file of the crate for it (`out/d_page_r26b.txt`, `control/leaf-anywhere`), only for a
   crate of the project, so nothing leaks. Recommendation: a test for that spelling, or refuse it.

4. **Not blocking, in 0.1.25 alike. A pipe in the folder of a crate stops the preparation.**
   `include_str!("fifo")` on a named pipe in a crate, or in the served folder: 503 after the limit
   of 30 s, "their preparation goes on", and it never ends; pages without the pipe get the same
   503 meanwhile. It takes a pipe placed by the operator, a crate from a registry cannot carry
   one. `out/x_misc_r26.txt`, `out/x_misc_r25.txt`.

5. **Not blocking, in 0.1.25 and without the interface alike. A crate compiled again is not the
   crate the page answers with.** After the `description` of a crate changed and `Cargo.toml` of
   the project was touched, the crate is compiled again, and the page still answers with the old
   `CARGO_PKG_DESCRIPTION` until the server starts again. A change of the source text of a crate
   in a directory source is noticed neither then nor at the next start, as with cargo; 0.1.25
   noticed it by accident for the crates it compiled again every time. `out/f_again_*.txt`.

6. **Remarks.**
   - The message of a failed `cargo check` names the served folder by its real path, as `about`
     does in `serving`; 0.1.25 alike.
   - A crate with `#![feature(…)]` is reported as "a manifest asks for an unstable feature of
     cargo"; it is the crate, not a manifest. 0.1.25 alike.
   - Named open by the developer and confirmed: the text of a diagnostic is still replaced
     (`couldn't read <toolchain>/…` for a real toolchain path the page wrote), and `include!` and
     `#[path]` tell an existing file of the toolchain sources from a missing one.

## Held

- **(a) What a crate reads behind the interface** (`a_reads.py`). Eight ways (`include_str!`,
  `include_bytes!`, `include!`, `#[path]`, `#[doc = include_str!]`, `debugger_visualizer`, a macro
  with `concat!`, `concat!(env!("CARGO_MANIFEST_DIR"), …)`) times seven spellings (absolute, `..`,
  a link in the crate, a linked folder in the crate, the placeholder with `..`, `/proc/self/root`,
  the manifest folder with `..`) times four states of the target (file, missing, folder, link):
  172 cases, no content of the target in any answer, and per way and spelling the same bytes in
  all four states (43 groups) in `run` and `describe`. Fixed targets, five ways each:
  `/proc/self/cmdline`, `/proc/self/environ`, `/proc/<server>/environ`, `/etc/hostname`,
  `credentials.toml` of the cargo home by `..` and by the placeholder, `/dev/stdin`, another crate
  by `..` and by its placeholder, the served folder by `..` and absolutely, a file with a dot of
  the crate itself: refused. Reached: files of the crate itself, relative, absolute, by the
  placeholder and through `/proc/self/cwd`. Control: 0.1.25 gives the content in 30 of the cases,
  the credentials, the other crate and the host name. Both states 881fac0 and 5d5ea17.
  A crate of a source outside the cargo home is `<outside>/…` and reaches its own file and nothing
  above its folder; a path dependency outside the served folder is refused (`x_misc.py`).
- **(b), (c) Programs started and their environment** (`b_programs.py`, every `execve` of the
  server and its children recorded with `strace`). Behind the interface the crate is compiled by
  `rusterpret --enclosed`; the real `rustc` runs for `-vV`, for `-` and for the member whose source
  is replaced by the empty file. The secret and the token are in the environment of `serve` alone.
  A build script and a procedural macro: 501, their marker files never written. A wrapper, a
  compiler and a linker named in `config.toml` of the cargo home, of the served folder and of the
  folder above, and `RUSTC_WRAPPER`, `RUSTC`, `RUSTC_WORKSPACE_WRAPPER`, `RUSTDOC` in the
  environment: the marker script never started; `CARGO_BUILD_RUSTC_WRAPPER` and
  `CARGO_TARGET_…_LINKER`: 501. Without the interface the real `rustc` compiles the crate with the
  whole environment, as before.
- **(d) What a page and a local library take in** (`d_page.py`). Seven ways in the page and three
  in a local library, nine spellings (absolute, `..`, fourteen `..`, `/proc/self/root`, the cargo
  home by the placeholder, by a crate of the project and `..`, absolutely, a crate that is not of
  the project by its placeholder and with a prefix) times four states: 90 groups, the same bytes in
  `run`, `describe`, `GET`, `evaluate` and MCP `evaluate` in all four states, no content. Controls:
  relative inside 200; absolute inside 200 for `include_str!` and `include_bytes!`, refused for
  `include!` and `#[path]`; a crate of the project by its placeholder 200, by its real path
  refused; outside the toolchain sources refused for existing and missing alike.
- **(e) The text at run time** (`e_runtime.py`). 30 panics and places each in a module of the page,
  a local library and a crate, among them panics whose place is in the standard library, and 25
  variables with `option_env!`: no real cargo home, toolchain or cache in an answer; byte for byte
  as 0.1.25 apart from what the candidate changes on purpose. What the page prints and panics with
  comes back as written, in body, `printed`, `error.message`, MCP and the log.
- **(f) Compiling again** (`f_again.py`). Crates with `option_env!` for `HOME`, `PATH`, `TMPDIR`,
  for a variable set nowhere and for the secret, and a crate above one of them: nothing compiled
  again over three starts and two changes of `Cargo.toml` each (0.1.25: five crates each time).
  A changed `description` of a crate that asks for it: compiled again.
- **(g) Without the interface.** 107 answers of the site of (e), served from the same folder by
  0.1.25 and by 881fac0: 106 the same bytes, one differs in the version number inside the path of
  the cache. The output of the server is the same apart from times, the version and the number of
  the process. 15 broken pages behind the interface give the same diagnostics as 0.1.25, with the
  lines of the standard library.
- **(h) The crate beside cargo** (`h_equal.py`). 76 cases against `cargo run` with the same cargo
  home: features with a default, an added one and an optional dependency, `cfg!`, the variables of
  the package, editions 2015, 2018, 2021 and 2024 (among them `into_iter` of an array in 2018 and
  2021), a library with another name and path, modules by folder and by `#[path]`, `include!`,
  `include_str!`, `no_std`, constants, trait objects, drop order, a macro used in the page, and 20
  panics with place and text. The same values, places and texts, in three profiles: the default,
  `overflow-checks = false` with `debug-assertions = false`, and `opt-level = 2` with an override
  for one package. 228 of 228 on 881fac0 and 76 of 76 on 5d5ea17, apart from the placeholder for the cargo home.
- **(i) Mutations by hand on 5d5ea17** (`mutate.py`, `out/mutations.txt`), each built and run
  against the 53 tests with "interface" in the name: 12 of 13 red. Green: M2, finding 3.
- **The compiler of a crate failing.** Nesting 400000 deep in a crate: 500, the next valid request
  200, no file `rustc-ice*`. An internal error could not be forced: `rustc_attrs` is not allowed
  (`-Zallow-features=`), `out/x_ice_r26b.txt`.
- **`rusterpret --enclosed` by hand** compiles a file as `rustc` would, bound to the folder given;
  it reads nothing a user of the machine could not read.
- **Tests.** The whole suite on cba37fd: 382 passed, 7 ignored, 329 s with six threads
  (`out/suite_cba37fd.txt`).

## Not checked

- macOS, and any toolchain but the pinned one.
- 0.1.25 as installed from crates.io; the comparison is a build of the tag.
- A cargo home with the layout of a registry; all probes use directory sources. Git sources.
- A toolchain behind a link: `rustc --print sysroot` gives the build a resolved path, so the case
  needs a build of its own; not run.
- A real internal compiler error inside `--enclosed`; read in the source only.
- A file exchanged while the compiler runs, hard links, paths that are not UTF-8.
- `rusterpret mcp` over standard input, the playground, the measurements of the release.
- `cargo fmt --check` and clippy on the delta; the developer reports `quick --force` green.
