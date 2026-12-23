# Changelog

**English** · [Deutsch](docs/de/CHANGELOG.md) · [Español](docs/es/CHANGELOG.md) · [Français](docs/fr/CHANGELOG.md) · [Türkçe](docs/tr/CHANGELOG.md) · [العربية](docs/ar/CHANGELOG.md)

The development memory of Rusterpret. It records what each version contains and also why it is built
the way it is: decisions with their reasons, security measures, mistakes made on the way and what was
learned from them. Newest version first. Dates are `YYYY-MM-DD`.

Measurements belong in [`BENCHMARKS.md`](BENCHMARKS.md).

---

## 0.1.36 (2026-12-23)

0.1.36 is about fidelity to cargo and about the calls of cargo themselves. A review of every key of the configuration of cargo against what Rusterpret overrules found two settings with which cargo read and wrote outside the served folder, also behind the interface for programs; they are refused and overruled now. A page that answered with 0.1.35 answers the same, but where 0.1.35 answered 500 for the arithmetic of the standard library without overflow checks, or 501 for a configuration that takes in other files.

### Security: the keys of the configuration of cargo

A helper of the developing thread held every key of the configuration reference of the pinned cargo against the overrides of Rusterpret, read in the source of cargo and shown with native probes and with the real server (`research/2026-12-23-cargo-keys/`). The network stays closed in all five calls of cargo. Found and changed:

- **`resolver.lockfile-path` and `build.build-dir`** made cargo read and write a lockfile or a build folder where they named it, also outside the served folder and also while the interface for programs was on; nothing had to be exchanged for that. This exists since 0.1.17, when Rusterpret began to call cargo in the served folder, with the toolchain that takes both keys; it was shown on 0.1.35 and not checked on every version in between. Both keys are refused with 501 now, and every call of cargo but `config get` gets the build folder and the lockfile Rusterpret gives it with `--config`.
- **The flags for the compiler** that Rusterpret checked go to cargo as `CARGO_ENCODED_RUSTFLAGS`, so a configuration changed between the check and the next call of cargo brings no other flags. They are chosen as cargo chooses them, read in `target_info.rs` of the pinned cargo: `target.<triple>` and every `target.'cfg(..)'` that holds, joined, the tables of `cfg` in the order of their keys, `build.rustflags` only where that gives nothing, and the `cfg` evaluated with the flags of the first round. A comparison with `cargo run` in twelve forms holds it. Without the interface the old way stays where the server itself has flags in its environment, which cargo prefers to every file.
- **The wrapper of Rusterpret starts no program in the place of the compiler** but the compiler of its toolchain, compared by the canonical path, and starts that path; before, a workspace wrapper named in a configuration exchanged after the check ran when cargo asked the compiler for its targets.
- **`unstable.advanced-env`** is switched off; it ended cargo with a stack overflow.
- **Behind the interface a configuration of the served folder reached through a link or with a second name is refused.** A second helper tried every way a program behind the interface has to write what cargo reads (`research/2026-12-23-api-writes/`): `.cargo` and everything below it stay closed to the interface, to MCP and to pages, but a link or a hard link the operator laid to a configuration made it writable under its other name.
- **A name hidden from the interface is every name that begins with a dot, also behind characters a file system may leave out of a comparison** (zero width and other ignorable characters, combining marks, white space) **and with a dot of another width.** One rule (`Dot::leads`) holds for the interface, for MCP, for pages, for the delivery of files and for the patterns of members; a test writes, moves and reads sixteen spellings of `.cargo` behind the interface. On a file system that takes spellings for one, `.Cargo/config.toml` is the configuration of cargo itself: there the rule is all that stands before it. A change of behaviour: a name such as ` .notes` or one with a combining mark before its dot was visible up to 0.1.35 and is hidden now, behind the interface and, as every name with a dot, for the delivery of files also without it (404). A name that does not begin with a dot after such characters is as before.
- **The paths Rusterpret gives cargo with `--config` are quoted as TOML takes them.** The override of the lockfile of this version, and since 0.1.19 the folder of the sources for the preparation of the standard library, were quoted in the form of Rust, which writes a combining letter as an escape TOML refuses: a served folder with such a letter in its path would have answered 500. Found on the Mac of the check, before the publication.
- Open, as the first item of 0.1.37: a variable under `[env]` written into a configuration between the check and the next call of cargo reaches the processes cargo starts in that one run. Without a link of the operator such a file is out of reach of a program behind the interface.

### `include` in a configuration of cargo

`include` is stable in the pinned cargo, so it is taken as cargo takes it now, as a list, as tables, with `optional` and nested: Rusterpret follows the included files before cargo runs, watches them, and every rule for a configuration holds in them, shown for thirteen rules in three placements. A pipe or a file over 16 MiB, more than 64 included files and, behind the interface, every `include` of a configuration in the served folder or into it are refused with 501; a cycle ends with 500, as cargo ends.

### Fidelity to cargo

- **A local library named by an absolute and by a relative path** is one package, as cargo takes it; 0.1.35 answered 501. The copies for cargo name it by its place in the copy (C9).
- **A local library with a workspace of its own** was no refusal of Rusterpret: it answers as `cargo run`, also when it names members, and inside the workspace of the page both end with the error of cargo (C9).
- **`default-members` beside the page** are built as `cargo run` builds them, and their features unite with those of the page, for resolver 1, 2 and 3; 0.1.35 answered 501. A default member with a binary stays 501, because `cargo run` cannot choose then (C2).
- **Overflow checks in the standard library:** functions that take the overflow checks of the crate that calls them (`Iterator::sum`, `product`, `pow`, `abs`, `next_power_of_two`, `next_multiple_of`) were always checked in the interpreter, since 0.0.3. A page with `overflow-checks = false`, `debug-assertions = false`, `opt-level = 1` or `-C overflow-checks=off` answered 500 where `cargo run` wraps: `[i32::MAX, 1].iter().sum::<i32>()` is `-2147483648` and `3u8.pow(6)` is `217`. They follow the setting of the page now (C8). A package with other overflow checks than the page is refused with 501 until the setting is taken per function in 0.1.37.
- **A name in another form of a letter or in another case** on a file system that takes the two for one (APFS) is taken where the file system gives the same folder (C4). It has not run on a Mac yet; until it has, the README keeps the 501.

### Not supported yet in 0.1.36

- What 0.1.35 lists, but the two forms of a local library, default members beside the page, and `include`.
- New: a package with other overflow checks than the page, `resolver.lockfile-path` and `build.build-dir`, behind the interface `include` in or into the served folder and a configuration of the served folder with a second name.

### Tests

@TESTS@

### Measured

@MEASURED@

### Verification of 0.1.36

@FULL@

@REVIEW@

@MAC@

### Mistakes and what they taught in 0.1.36

- **The first way to choose the flags of the tables of targets was written from memory and was wrong twice:** an empty list at `target.<triple>` did not fall back to `build.rustflags`, and the `cfg` of the tables were evaluated without the flags of the first round. Reading `target_info.rs` of the pinned cargo found both before a test did. A rule of cargo that Rusterpret rebuilds is read in the source of the pinned cargo, as the interfaces of the compiler are.
- **`build.rustc-workspace-wrapper=""` on every call looked like the simple override,** but cargo then keeps no `.rustc_info.json` and asks the compiler anew at every call; a test of 0.1.20 turned red. The check moved into the wrapper, which compares the compiler by its canonical path.
- **A race test kept green under a mutation that should have turned it red,** because the exchanged configuration also moved the lockfile, so cargo ended at `--frozen` before it built anything. One exchange per test, and a mutation for each, showed what each test holds.

## 0.1.35 (2026-12-23)

0.1.35 is about the use of Rusterpret by people and by programs: a command that frees the cache folder, options in any order, integers of 128 bits as parameters, the findings of a 501 as data, and a server that survives the removal of its library. A page that answered with 0.1.34 answers the same.

### The cache folder: `rusterpret cache` and `rusterpret cache prune`

Every version prepares a standard library of about 100 MB (106 million bytes) in the cache folder and leaves those of other versions; since 0.1.29 up to two per version. Rusterpret removed none of them (C1 of the inventory). Now:

- **`rusterpret cache`** lists the folders Rusterpret made there, with version, size and state: this version, no server uses it, another process holds its file `in-use` (a server of that version, or another prune), another process holds its lock (a start that prepares it, or another prune), or a version before 0.1.35, whose servers do not show that they run. Listing writes nothing.
- **`rusterpret cache prune`** removes the folders of other versions that no server uses and no start prepares, one line per folder and the sum at the end; `--dry-run` shows the same and removes nothing. It touches only folders of the cache folder whose name follows the scheme Rusterpret gives them and which hold its file `ready` or `lock`, follows no link, and never touches the folder of the version that runs it.
- **How a folder in use is known:** since 0.1.35 every server, every analysis process and the playground hold a shared lock on the file `in-use` of the library they use, and a start that prepares one holds `lock` as before. `prune` removes a folder only when it gets both for itself at once, holds them while it removes it, and keeps it when the file system does not lock. A server of a version before 0.1.35 holds no such lock, so its folder is kept and listed with that reason; `--all` removes it as well, and a server of that version that still runs then takes no change of a page until it is restarted. Help and output say so.
- **How it removes a folder:** it opens `lock` and `in-use` without following a link and without waiting, takes only regular files, and creates either file where it is missing so that it holds both; then it renames the folder to a hidden name that follows no scheme and removes that. A second `prune` at the same time finds the folder gone. `--dry-run` opens the files that are there and creates none. The review found that a missing file counted as free, so prunes at once removed folders without holding a lock and each said it removed them (F10), and that a named pipe or a link to one in the place of either file kept `cache` and `prune` waiting for good (F11); the Mac found that `--dry-run` created the two files in a folder that had none. A prune that ends hard between the renaming and the removal leaves the hidden folder behind; `cache` lists it as left by a prune that was interrupted, and `prune` removes it under the same rules, keeping one whose locks another process holds.
- **Not behind the interface:** the interface for programs has no such operation. A program removes nothing in the cache folder of the user who runs the server.
- **After the address** a server names, in one line without a path, how many libraries of other versions there are and how many MB their folders `library` take, when there are any; the address comes first, as with 0.1.34. The line is counted before the server takes its first connection; a connection that comes meanwhile waits in the queue of the system. The rest of such a folder, among it the dependencies of projects, can hold tens of thousands of files; adding it up took one second at every start in the first measurement, so only `cache` adds it up.
- **A known effect:** `cache` and `prune` take the two locks of a folder for an instant; a start that meets that instant waits 50 ms and says once that it waits for another process.

### Correctness: a library removed under a running server (H7)

With 0.1.34 as installed, a server whose library was removed while it ran answered an unchanged page as before and every change of a page with 500 `can't find crate for std` until it was restarted; `prune --all` would have caused that for a server of an earlier version. A server of 0.1.35 looks for the file `ready` of its library when an analysis ends with a diagnostic or a failure, and only then; when it is gone, the analysis processes are replaced, the dependencies and the library are prepared again and the page is analysed once more. The next change takes about 15 seconds once and answers as native Rust; behind the interface without a path.

### Leftovers of ended analysis processes (C19)

Every analysis process holds a lock on `locals/<process>.lock` beside its folder, taken under another name and renamed once it is held, so it is never free in sight. A new analysis process removes the folders and locks of processes whose lock is free; a folder whose lock is held, or that has no lock of its own, stays. The empty folders of a refused start stay as before.

### Options in any order (C12)

The folder or file may stand before, between or after the options: `rusterpret serve --api ./site --port 0` and `rusterpret mcp --analysis-limit 30 ./site` serve `./site`, where 0.1.34 printed the usage and ended with exit code 2. Two folders, `--api=true` and an option without its value still end so.

### Integers of 128 bits as parameters (C13)

`run` and `post` take `i128` and `u128` as parameters, read from the address, a form and the arguments of the interface, as a number or as text, as `parse` of native Rust reads them: the test compares 400 pairs of values at and beyond the limits. Until 0.1.34 such a page answered 501. The rule of the entry point now says "integer types up to 128 bits".

### The findings of a 501 as data (C14)

When the analysis finds what this version cannot run, the answer of `run`, `get`, `evaluate` and `describe` carries the list of the body under `Not supported yet` in `error.findings` as well: each with `message` and, where the body names one, `line` and `column`. Every member of `error` that was there stays as it was, with the same kinds, and `message` is still the text of the body; a client of 0.1.23 reads the answer as before. The file of a finding is not named, as the body does not name it.

### One spelling of a refused file (C6)

A file that is a named pipe, a socket or a device and that a page takes in by a path with `..`, such as `sub/../pipe`, is named once and plainly in the refusal, `pipe`, where it was named `sub/../pipe` and, for `include_str!`, `sub/../pipe, pipe`.

### Not supported yet in 0.1.35

- What 0.1.34 lists, but parameters of 128-bit integer types.

### Tests

- The suite has 451 tests where 0.1.34 had 443: 442 run in `quick`, and nine are ignored there, one more than before, the cold start of a library removed under a running server. New, eight tests: options in any order (C12); parameters of 128 bits in 400 pairs of values beside `parse` of native Rust (C13); the findings of a 501 as data (C14); `cache` and `prune` with a link out, a folder of another name, held locks, the running version, early versions, `--dry-run` that changes nothing, a lock that is a named pipe or a link to one, four prunes at once, and the folders a prune left (C1); a running server and its analysis processes holding the library, the line after the address, links in an old folder not counted (C1, C19); two servers on one cache (C19); a remnant of the own process number and one a rename would overwrite (C1); and the cold start of H7. The guard of the tests that write a path themselves now also reads the crates and the folders of the tests, and two tests with a limit of 20 seconds prepare the library before their clock starts.
- Mutations, each built and run against its test: the second analysis of H7 taken out, the sweep of `locals` without its lock, the rule for early versions turned round, both holders of `in-use` taken out, the locks opened waiting and following links (F11), `--dry-run` that creates the files, and the folders a prune left never removed, each turn a test red. Two stay green: one of the two holders of `in-use` taken out, because the other holds the same folder, and `prune` without creating a missing lock file (F10), because since the renaming a second prune finds the folder gone either way.

### Measured

**Not the full measurement of the release:** the system's daily check of its files (`aide`) loaded the disk from 03:33 for hours. What stands, as the coordinator decided, is the phase `benchmarks` and `crates` of `measure.py` against 0.1.34 as installed, from 02:57 to 03:23 on `6dbfb71`, whose way of a request is the one of the tag, and the start in turn with 0.1.34 on the code of the tag (`BENCHMARKS.md`, `research/2026-12-23-0.1.35/`). The full measurement follows after the publication.

- **The median of every request overlaps with 0.1.34** but three, on ways that did not change: the request after an edit of the program of 196 lines lies higher, 35.805 to 37.762 ms beside 35.316 to 35.776 ms, and fib(27) interpreted and the form for a case that is stored already lie lower.
- **The start is as fast as with 0.1.34,** 7.51 to 7.61 ms beside 7.49 to 7.63 ms until the address in three states of the cache folder, once the line about other versions comes after the address.

### Verification of 0.1.35

`testctl.py full` passed on `169a037`, on an isolated copy. Executed: format and lint of the program, of the fuzz package and of the guest, the 441 tests with 9 ignored, the page of the playground, the reference client with the TypeScript SDK 1.32.2 over both transports, from the folder `/srv/az5-runner/tools/rusterpret-reference` that the scheduled runs use as well, the tests with the standard library of `aarch64-apple-darwin`, of which two are left out as before, the deep random run with the seed 1798004459 over 20,000 rounds, 181 s of fuzzing for each of the four targets, in each nothing found in the budget, the cold start with the new test of H7, and the package. Taken over from an earlier run: nothing. Skipped: two parts of two tests of the kind `case-folding`, and Miri and Loom, which have nothing to check. Incomplete: nothing. The two runs before, on `04cb681` and `914b3d6`, found the two tests whose limit of 20 seconds included the preparation of the library on a cold cache and then the test of the documents; both are corrected. After `169a037` came the renaming of a remnant aside and three tests; `testctl.py quick` passed on the code of the tag with 442 tests and 9 ignored. The commands of the README of the build, the installation from the checkout and from the packaged crate, the first start with an empty cache folder and the failing installation with the stable toolchain ran on the code of the tag (`research/2026-12-23-0.1.35/cargo.txt`); the first start took 31.8 seconds once while the system checked its files, and 14.7 and 15.2 seconds in turn with 0.1.34, which took 14.8 and 15.1 seconds. The other commands of the README were not run again for 0.1.35.

An agent of the team that did not write the code checked the candidate `04cb681` and four deltas (branch `review-0.1.35`, `research/2026-12-23-0.1.35-review/`) and said to release `169a037`. On `04cb681` it found F10 and F11 above, both corrected and checked in `4051a77`: three runs of four prunes over 30 folders removed each once, and a lock that is a named pipe or a link to one is kept at once. It tried names, links and locks against `prune`: of 23 forms of a name only those of the scheme are taken, a link as an entry or inside a folder is not followed, a cache folder that is a link is worked on where it leads, `ready` as a link is no marker, a held `in-use` or `lock` keeps a folder, and doubled or unknown options remove nothing; with `RUSTERPRET_CACHE` on a folder of the user a folder `1.0.0-1-backup` that holds a file `lock` is removed, which follows from the rules and the README names. H7 healed with and without the interface after 16 to 17 seconds, C13 read the limits as native Rust, and its mutations of `prune` and of the locks were red but the heal of H7, which only the ignored cold start holds. On `048300a` `--dry-run` left every mode, size, time and inode the same; on `914b3d6` it found that a remnant without lock files was counted removed by several prunes at once, corrected after its check by renaming a remnant aside before it is removed, as a folder is; on `169a037` the line came after the address and `in-use` was held while the library was prepared. Its suites had 441 passed and 9 ignored on `04cb681` and `4051a77`; later 440 with one failure each, the test of the documents until `cb5487e`, and on `169a037` a test with a limit of one second that included the first preparation of a page under a load of about 20, green alone six times on both commits and corrected after its check by preparing the page first. Not run by it: a file system without locks, and macOS, which the agent of the Mac checked. After its verdict twelve lines of the program changed, the renaming of a remnant aside, which the coordinator read, with its two tests.

On a Mac with Apple Silicon (macOS 27.3) the agent "Rusterpret Debugger" ran the candidate and each delta (`research/2026-12-23-0.1.35/mac-04cb6813/`, `mac-4051a772/`, `mac-048300ae/`, `mac-914b3d64/`, `mac-cb5487e8/`, `mac-169a0373/`). On `04cb681`: on APFS `prune` kept a folder whose `in-use` or `lock` another process held, removed it once both were free although it held the two files open and locked inside it, and touched no link, no folder of another name and no early version without `--all`; `cache` created no file; H7 answered `43` 7.5 seconds after a change with and without the interface; C12, C13, C14 and C19 passed, and the guard passed with the real home folder and with a home and a temporary folder named elsewhere, while no checkout outside the home folder could be made there. On `4051a772` four prunes at once removed each of 20 folders once and a lock that is a named pipe or a link to one ended `cache` and `prune` in about 30 ms; there it found that `--dry-run` created the two files, changed in `048300a`, where the folder stayed the same in its names, bytes, SHA-256 and times. On `914b3d6` the folders a prune left were listed and removed, a held one and a link stayed; of 450 tests 308 passed in full and 11 in part, 100 were left out by their kinds, 30 are ignored there, and 1 failed, the test of the documents, whose translated READMEs still showed the old message in a block of code; changed in `cb5487e`, where it passed. On `169a037` the address came before the line about other versions, and the test of the order of the output passed. All 832 listeners of the run on `914b3d6` stayed inside the range given to that machine.

### Publication of 0.1.35

Published on 2026-12-23: the commit `d3b43ca` with the tag `v0.1.35` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.35 on crates.io. Everything was pushed and published from the Linux machine, each step of the procedure as a command of its own: `main` and the tag were pushed and read back from the server before the crate was published, and what `git status --short` listed was read before the commit. The entry of the MCP Registry is the coordinator's step.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-23-0.1.35/publication/`), while the system's check of its files still ran. Single runs, no measurement:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.35 from crates.io into an empty directory (`--root`) in 23.8 seconds, the build 20.2 seconds. The first start of the installed command took 15.5 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after an edit.
- An update: the same line, run for a directory that held `rusterpret` 0.1.34, replaced it with 0.1.35 in 16.4 seconds. Before, 0.1.34 served `hello.rs` with `42`; after it, the first start prepared the standard library of 0.1.35 and printed its address after 15.0 seconds, and 0.1.35 served `42`. The folder of 0.1.34 stayed in the cache folder next to the new one, with 101 MB each.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup, the toolchain with the sources of the standard library (1.5 GB) and `rusterpret` 0.1.35 in 39.4 seconds, the build 16.6 seconds. A new bash in that home directory found `rusterpret`, whose first start took 15.9 seconds; it served `42` and `48` after an edit.
- A fresh clone of the repository, at `d3b43ca` with the tag `v0.1.35`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 442 passed and 9 ignored, in 251.3 seconds.
- What is new in this version, with the installed command: in the cache folder of the update `rusterpret cache` listed the library of 0.1.34 as one of a version before 0.1.35 and that of 0.1.35 as this version; `cache prune --dry-run` and `cache prune` kept both, and `cache prune --all` removed the one of 0.1.34, said that a server of that version would take no change until it is restarted, and freed 106 MB. `rusterpret serve --api <folder> --port 0`, the folder before the options, served a page with a parameter `x: u128` that answers `x * 2`: 2^126 gave 2^127, and 2^127 gave 500 with `attempt to multiply with overflow`, as native Rust.
- The installed programs have 2,796,608 bytes after the one-line installer and 2,800,896 bytes in the empty home directory, the build in the checkout 2,795,872; no cause is claimed.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

- Added after the publication: on a Mac with Apple Silicon (macOS 27.3) the agent "Rusterpret Debugger" checked the published 0.1.35, installed from crates.io with `--locked` into a fresh cargo home, whose package is the tag `d3b43ca` (`research/2026-12-23-0.1.35/mac-published/`). `rusterpret serve --api <folder> --port 0` served the folder named before the options, and a page and its change answered `35` and `36` in the same process. `cache`, `cache prune --dry-run` and `cache prune --all --dry-run` left names, bytes and times the same, and `cache prune --all` removed the folder of 0.1.34 alone and kept that of 0.1.35. Without a list of tests by hand and with `RUSTERPRET_TEST_SKIP` alone: of the 451 tests of the tag 310 passed in full, 11 with a part left out, 100 were left out by their kinds, 30 were ignored, and none failed; all 834 listeners stayed inside the range given to that machine.

### Mistakes and what they taught in 0.1.35

- **A proof that depended on where the checkout lies.** The first night of the scheduled `nightly` run, on the published 0.1.34, found the guard of the tests that write a path themselves red: two of its eleven tests got no proof that a path came back. A test counted as having written such a path only when the path it wrote lay below the home folder or the temporary folder, and every run before had its checkout there; the scheduled run had not. The tests write the path of `tests/crates` and of their own folders below `target/tmp`; both are now places the guard reads every answer behind the interface for, and the guard passes with a home folder and a temporary folder elsewhere. A guard is run once in an environment unlike the one it was written in.

- **A suspicion read and not run.** The coordinator read that the count of the sizes followed links and could loop; `DirEntry::metadata` follows no link on Unix, and the old line passed the test with a cycle of links. The count now asks the kind of the entry, and the test stays. A suspicion about a call of the standard library is run before it is called a finding.
- **A cost measured on a fresh folder.** The line at the start added up the folders of other versions; on a fresh cache folder that is about 70 files and less than a millisecond, which was measured, but a folder that served projects holds their dependencies, and in the cache folder of the tests 30,000 to 40,000 files cost one second at every start. The first measurement showed it, 1,002 to 1,005 ms beside 6.9 to 7.0 ms until the port is open. The line now adds up the libraries alone. A cost is measured on a folder that has been used.
- **An analysis process that made what it did not need.** It took its lock in `locals` and joined `in-use` at its start, with `create_dir_all`, so a process that started while its server ended made the folder of the library again under a `rm -rf` of it; the phase `starts` of `measure.py` met it. It now joins `in-use` only when the server made it and takes its lock only when it makes its own folder, with `create_dir`.
- **A line in the way of the address.** With the line about other versions before the address, a start printed its address 0.45 to 1.0 ms later than 0.1.34 in 60 starts each in turn, though the port was open as early; the coordinator asked for the line after the address, and the start is as fast as with 0.1.34 in all three states of the cache folder that were measured.
- **A lock that held nothing.** The plan of C1 said "folders without a held lock", but no server held a lock while it ran; `lock` was held only while a library was prepared. The probe with 0.1.34 showed it before anything was built on it, and with it H7.

## 0.1.34 (2026-12-23)

0.1.34 closes the last wrong result of the inventory proposed for 0.1.x, W9, and one that a new check found, W11, and turns proofs that were only read into tests. A page that answered with 0.1.33 answers the same.

### Correctness: a folder named in bytes that are not UTF-8 is refused (W11)

`rusterpret serve` and `rusterpret mcp` dropped every argument that is not valid UTF-8 without a word. A folder named so was therefore left out, and the server served the folder it was started in, with and without the interface: a border wider than the one asked for. The line has been in the code since 0.0.1. Now such an argument ends the start with exit code 2 and the message that it is not valid UTF-8. Found while trying paths that are not UTF-8 for P8.

### Correctness: a note of the compiler into the library behind the interface (W9)

Behind the interface a note of a diagnostic that points into the standard library, such as `method defined here` for `Some(1).unwrap(2)`, lost its quoted line and named `option.rs:613:0` instead of `option.rs:1013:18` when the served folder held a file `<toolchain>/lib/rustlib/src/rust/library/core/src/option.rs`. The inventory had read it the other way round, as a line of the served folder quoted as one of the library; run once with 0.1.33, no line of the served folder was quoted, but the compiler took that file, found that it did not fit, and dropped the quote. A value never changed.

The session of a page now maps `/<placeholder>` to `<placeholder>` behind the interface. The compiler maps the name of a source it reads from the metadata of a crate back by that rule, so it asks for `/<toolchain>/…`, which only the real file of the library answers, while a module, a `#[path]` or an `include_str!` of the page keeps its relative path and its own folder named like the placeholder, as natively (F5 of 0.1.29). The same holds for `<cargo-home>`. A project that sets `--remap-path-prefix` itself is refused with 501 as before, and a page that names `/<toolchain>/…` reads the sources of the library and nothing else, as with 0.1.33 (`research/2026-12-22-0.1.34/w9/`). Without the interface nothing changes.

### Behaviour changed on purpose

- Behind the interface a diagnostic about a module that a page takes in by `/<toolchain>/…`, an absolute path with the placeholder, names its file `<toolchain>/…` where it named `/<toolchain>/…`; the rule of W9 does that, and the review found it. What such a path reads is unchanged.

### Proofs that were read and are now tests

Of the inventory in `CONTRIBUTING.md`:

- **P5:** a crate in the layout of the registry of crates.io in the cargo home, which the test lays without a network: the index cache, the archive and the unpacked source. The page answers as natively, and a note into the crate names `<cargo-home>/registry/src/index.crates.io-1949cf8c6b5b557f/…` behind the interface.
- **P10:** a socket in the place of the configuration, the lockfile, the manifest and the configuration in the cargo home is refused with 501 and the server answers again once it is gone; a lockfile that cannot be read is named and neither taken for a missing one nor replaced. The protection of a lockfile cargo leaves as it is has had a test since 0.1.21; the inventory had missed it.
- **P12:** a folder before a pattern for members that is a link out of the served folder is refused before its names are listed; without that check a change behind the link prepares the project again.
- **P20:** a page that calls `std::env::set_var` is refused with 501 and the server keeps its own environment.
- **P27:** a crate behind the interface answers through `rusterpret mcp` over standard input with its placeholder, and a session of the playground refuses a `Cargo.toml`.
- **P2:** a name of Rusterpret written under `[env]` while cargo waits to check reaches no process cargo starts. The second layer behind the 501 stays as a precaution without a test that turns red without it, because the 501 and the copy of the project stand before it.
- **P7, in part:** a cargo home inside the served folder is refused as a folder of the project.
- **P17:** the commands of the table "What was actually run" in the README ran on this code (`research/2026-12-22-0.1.34/readme-table/`): of 63 rows 45 gave what the table says, 16 are those of the release, of macOS, of a browser and of `full`, and two held a number of an earlier version, `"kept":973` where every version since at least 0.1.32 answers `975`; the time of preparing the first crate is now the one measured. Up to 0.1.33 the sentence above the table named each new version while the changelog records the last run of these commands for 0.1.22.

Read and not run, with the reason in the inventory: a `cargo config get` that hangs (P15), a toolchain inside the served folder (P7), a file exchanged while the compiler runs, hard links in the folder of a crate and a toolchain behind a link on Linux (P8).

### Not supported yet in 0.1.34

- What 0.1.33 lists.

### Tests

- The suite has 443 tests where 0.1.33 had 433: 435 run in `quick`, and eight are ignored there as before. New, ten tests: the note into the library and into a crate beside a folder of the served folder named like the file (W9); a folder named in bytes that are not UTF-8 (W11), which ends a server that starts anyway after 30 seconds; and one each for P2, P5, P7, P10 (two), P12, P20 and P27.
- Mutations, each built and run against its test: the remap of the session taken out (W9), the old reading of the arguments (W11), the check of a folder before a pattern taken out (P12) and the protection of a lockfile cargo leaves as it is taken out (P10, red in the test of 0.1.21) turn a test red. The second layer behind the reserved names (O5 of 0.1.27) stays green, as P2 says.

### Measured

On the Linux machine, the phases `benchmarks` and `crates` of `measure.py` against 0.1.33 as installed from crates.io, on 2026-12-22 from 23:02 to 23:19, on the build of `5571a8c` (`BENCHMARKS.md`, `research/2026-12-22-0.1.34/`); all 9 waits for a quiet machine reached their threshold.

- **The median of every request is as with 0.1.33,** the request on a reused version lower: 0.147 to 0.167 ms beside 0.167 to 0.184 ms. One p95 lies outside, the request after an edit of 59 lines: 10.676 to 11.305 ms beside 8.862 to 10.640 ms, with the same median.
- **Two of the eleven example programs took a few percent longer,** `collections.rs` and `integers.rs`. Six programs built the same way, compared in turn, show that it follows the build: the code of 0.1.33 with only the number 0.1.34 lies where 0.1.34 lies, and 0.1.34 without its change behind the interface lies where 0.1.33 as built from its tag begins. It is M5 of the inventory.

### Verification of 0.1.34

`testctl.py full` passed on `7a8e228`, on an isolated copy. Executed: format and lint of the program, of the fuzz package and of the guest, the 435 tests with 8 ignored, the page of the playground, the reference client with the TypeScript SDK 1.32.2 over both transports, the tests with the standard library of `aarch64-apple-darwin`, of which two are left out as before, the deep random run with the seed 1797979501 over 20,000 rounds, 181 s of fuzzing for each of the four targets, in each nothing found in the budget, the cold start, and the package. Taken over from an earlier run: nothing. Skipped: two parts of two tests of the kind `case-folding` in the tests and in those with the standard library of macOS, because the file system of this machine tells upper and lower case apart; and Miri and Loom, which have nothing to check. Incomplete: nothing. No schedule is set up in the record of the tests. The program is the one of `5571a8c`: the commits after it change documents and records. The commands of the README ran on `b995b12`, whose program differs from it by the number alone, and those of the build, the installation from the checkout and from the packaged crate, the first start with an empty cache folder (14.9 s, 101 MB) and the failing installation with the stable toolchain on `9980ad0` (`research/2026-12-22-0.1.34/readme-table/cargo.txt`); the installed program has 2,717,992 bytes, as the build in the checkout.

An agent of the team that did not write the code checked the candidate `531ff53`, whose program is the one of `5571a8c`, beside 0.1.33 (branch `review-0.1.34`, `research/2026-12-23-0.1.34-review/`). It found nothing in W9 and W11 and said to release once the test of the documents is green on the commit of the tag. For W9: 54 pages answered without the interface as with 0.1.33, in the answers and in the output of the server; behind it one differed, the diagnostic named above. What a page reads by `/<toolchain>/…` is what 0.1.33 read, the other placeholders as absolute paths are refused in both, and a right name is answered as a wrong one. A folder of the page named `<toolchain>` says the same in `file!()`, a panic and a diagnostic in both versions, and 109 pages of a project with a crate and a local library behind the interface answered as with 0.1.33. For W11: an argument that is not UTF-8 after `serve`, as a port, alone, after `mcp` and for an analysis process ends with exit code 2, where 0.1.33 served the folder of the start and started `mcp`. A cache folder named so answers 503 in both versions, because cargo refuses it; an analysis process started with it now ends with the message where it worked without the argument. Ten requests in a row to such a server (`research/2026-12-22-0.1.34/w11/ten.txt`) were each answered with 503 in 15 to 35 ms with 0.1.33 and with 0.1.34, with and without the interface; the output of the server holds the message of the analysis process once, from the start, and one attempt to prepare the library per request as before, and the server kept running. A server started inside a folder named so, without naming it, serves it in both versions. The mutations of the remap taken out and of the two old readings of the arguments were red; the remap also without the interface stayed green, it would change only a path that begins with `/<toolchain>`. Its suite on `531ff53` had 434 passed, 8 ignored and 1 failed, the test of the documents, which waited for the translations. Not run by it: two rules of the remap that match at once, a project with its own `--remap-path-prefix` (the developer's run gave 501), and crates shown as `<outside>`; the new tests of the proofs ran in its suite and were not attacked one by one; of the documents it confirmed `"kept":975` alone. After its check two tests changed for the Mac, `f512660`, and the program did not.

On a Mac with Apple Silicon (macOS 27.3) the agent "Rusterpret Debugger" ran the candidate twice (`research/2026-12-22-0.1.34/mac-5571a8c7/`, `mac-f5126605/`). On `5571a8c`: behind the interface the diagnostic of `Some(1).unwrap(2)` was the same 861 bytes with and without a file of 4,000 lines at `<toolchain>/lib/rustlib/src/rust/library/core/src/option.rs` in the served folder, with `method defined here` at `option.rs:1013:18` and its quoted line; a module below a folder of the page named `<toolchain>` answered `34`, as the native program; and an argument with the byte `FF` ended the start with exit code 2 and the message, with and without the interface, before anything was bound. Two tests did not fit that machine: APFS refuses to create a folder named so (`EILSEQ`), which the test of W11 tried, and the test of `set_var` carried no kind; both are changed in `f512660`, the program is not. On `f512660`: the test of W11 passed without creating the folder, the test of `set_var` was left out by its kind, and of the 443 tests 303 passed in full and 10 in part, 100 were left out by their kinds, 29 are ignored there, and 1 failed, the test of the documents, which waited for the two paragraphs above and this one. A second failure came from a switch of the checker's own starter and passed without it. All 823 listeners stayed inside the range given to that machine. Of the ten new tests five passed there in full in that suite; those of the link out of the served folder, of `[env]` written while cargo waits, of `set_var` and of the socket were left out by their kinds, and so was the one of the lockfile that cannot be read, which had passed alone on `5571a8c` with its kind switched on for it.

### Publication of 0.1.34

Published on 2026-12-23: the commit `3bf24a8` with the tag `v0.1.34` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.34 on crates.io. Everything was pushed and published from the Linux machine, each step of the procedure as a command of its own: `main` and the tag were pushed and read back from the server before the crate was published, and what `git status --short` listed was read before the commit. That reading stopped a first commit: it would have deleted the second check of the published 0.1.33 on a Mac, which reached `main` after the branch of 0.1.34 had left it; `main` was merged into the branch, and `testctl.py quick` passed on the merged state `3530046`, with 435 tests and 8 ignored, whose tree is the one of the tag. The entry of the MCP Registry is the coordinator's step.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-22-0.1.34/publication/`). Single runs, no measurement:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.34 from crates.io into an empty directory (`--root`) in 16.0 seconds, the build 15.2 seconds. The first start of the installed command took 15.2 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after an edit.
- An update: the same line, run for a directory that held `rusterpret` 0.1.33, replaced it with 0.1.34 in 17.0 seconds. Before, 0.1.33 served `hello.rs` with `42`; after it, the first start prepared the standard library of 0.1.34 and printed its address after 15.0 seconds, and 0.1.34 served `42`. The folder of 0.1.33 stayed in the cache folder next to the new one, with 101 MB each.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup, the toolchain with the sources of the standard library (1.5 GB) and `rusterpret` 0.1.34 in 70.5 seconds, the build 20.4 seconds, where the same step took 35.5 seconds for 0.1.33; the machine was loaded before that run, and a second run on a quiet machine took 36.7 seconds, the build 16.9 seconds (`bare-quiet.txt`). A new bash in that home directory found `rusterpret`, whose first start took 15.7 seconds and 14.7 seconds in the second run; it served `42` and `48` after an edit in both.
- A fresh clone of the repository, at `3bf24a8` with the tag `v0.1.34`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 435 passed and 8 ignored, in 214.5 seconds.
- What is new in this version, with the installed command: behind the interface the diagnostic of `Some(1).unwrap(2)` was the same 791 bytes without and with a file of 4,000 lines at `<toolchain>/lib/rustlib/src/rust/library/core/src/option.rs` in the served folder, with the note at `option.rs:1013:18` and its quoted line; and a folder named with the byte `FF` as an argument ended the start with exit code 2, the message and nothing on the standard output, with and without the interface.
- The installed programs have 2,718,136 bytes after the one-line installer and 2,722,136 and 2,722,272 bytes in the two runs with an empty home directory, the build in the checkout 2,717,992 (`research/2026-12-22-0.1.34/readme-table/cargo.txt`); no cause is claimed.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

- Added after the publication: on a Mac with Apple Silicon (macOS 27.3) the agent "Rusterpret Debugger" checked the published 0.1.34, installed from crates.io with `--locked` into a fresh cargo home, whose package is the tag `3bf24a8` (`research/2026-12-22-0.1.34/mac-published/`). A page and its change answered `34` and `35` in the same process. Behind the interface the diagnostic of `Some(1).unwrap(2)` was the same 861 bytes with and without a file of the served folder named like `option.rs` of the library, with the note at `option.rs:1013:18` and its quoted line, and an argument that is not UTF-8 ended the start with exit code 2 and the message, with and without the interface, and bound nothing. Without a list of tests by hand and with `RUSTERPRET_TEST_SKIP` alone: of the 443 tests of the tag 304 passed in full, 10 with a part left out, 100 were left out by their kinds, 29 were ignored, and none failed; all 824 listeners stayed inside the range given to that machine.

### Mistakes and what they taught in 0.1.34

- **A sentence that moved with the number.** The sentence above the table "What was actually run" in the README named each new version as the code its commands ran on, while they had last run for 0.1.22; the verification of 0.1.33 said so itself, and the sentence said the opposite. Two numbers of the table were out of date. A sentence that states a run now names the commit it ran on and where its output lies.
- **A protection counted as untested.** The inventory listed the protection of a lockfile cargo leaves as it is as without a test; the mutation of 0.1.19 is red in a test of 0.1.21. Before a test is written for a row of the inventory, the mutation runs against the suite of today.
- **Read again where a run was asked for.** The developer told the coordinator that no analysis process ever gets an argument that is not UTF-8, from a run that cut the output of the server short; the run of the review showed one that does, with a cache folder named so. The answer was the same, the statement was not. A statement about what never happens is made from the whole output of a run, or it says what was not looked at.
- **An argument dropped instead of refused.** `filter_map` over the arguments turned a name that is not UTF-8 into nothing, and the default folder took its place. Input that cannot be read is refused, never skipped.

## 0.1.33 (2026-12-22)

0.1.33 closes a silent difference from the native program that stood in the known limits since 0.1.3: a page of a project named its crate `rusterpret_source` where `cargo run` names the target. A page that is no target of a package answers as with 0.1.32.

### Correctness: a page that is a target of its package has the name cargo gives it

`std::any::type_name`, `module_path!` and every text made from them, also the text of a panic, named the crate of a page `rusterpret_source`. Now a page that is the file of a target of its package is compiled under the name cargo gives that target, with `-` written `_`:

- **A target `cargo metadata` names,** the library, a `[[bin]]` with a `path`, and the targets of a local library or a member of the workspace: the name of that target.
- **A target cargo finds by itself in the package of the served folder:** `src/main.rs` has the name of the package, `src/bin/x.rs` and `src/bin/x/main.rs` the name `x`. Rusterpret follows the rule of cargo here itself, because the copy of the project that cargo sees holds no source files it could find; the test compares each kind with `cargo run --bin`. When the manifest names `autobins`, no such name is given.
- **Two targets that share one file** (found on the Mac): natively each run has the name of the target that was asked for, and a page is asked for by its file. It has the name of the library when one of them is the library, because Rusterpret compiles a page as a library, or else of the target the manifest names first; `cargo metadata` lists them sorted by name, which the first candidate followed.
- **Every other page,** a single file, a folder without a `Cargo.toml`, and a file that is no target, is `rusterpret_source` as before.

Rusterpret compiles every page as a library and as the root of a crate of its own, also where the file is natively a program or a module.

### Behaviour changed on purpose

- A file below `src/bin` whose name is no name of a crate, such as `a.b.rs`, `a b.rs` or `a=b.rs`, answered 200 and now answers 500 with the diagnostic of the compiler, `invalid character '.' in crate name`, as `cargo run` fails for that target. A name the compiler takes, also `1x`, `ä`, `std`, `self` and `fn`, which is shown as `r#fn`, answers as natively.

### The price, and what stays open

- **The first request of a start** of a page with a name of its own takes 2 to 4 ms more, once: generic functions of the library that a page instantiates are kept under a key with the name of the crate, and the seed is built under `rusterpret_source`, so 104 instead of 61 functions of the library were translated for the measured page. The request after an edit is as fast as before. A seed for every name was not built.
- **A page that is natively a module of the library,** such as `src/foo.rs` behind `mod foo;`, is still `rusterpret_source` where the native program says `my_pack::foo`, and so are files below `examples`, `tests` and `benches` and in folders deeper below `src/bin` that cargo finds by itself.
- What the inventory in `CONTRIBUTING.md` lists.

### Not supported yet in 0.1.33

- What 0.1.32 lists.

### Tests

- The suite has 433 tests where 0.1.32 had 432: 425 run in `quick`, and eight are ignored there as before. New, one test: a package `my-pack` with `src/lib.rs`, `src/main.rs`, `src/bin/x-y.rs`, `src/bin/deep/main.rs` and a `[[bin]]` named `named-bin` with a path of its own; `type_name` of a type and of an `Option` of it, `module_path!` and a panic with the name in its text, each beside `cargo run --bin`, with and without the interface, two rounds over all pages in turn in one server, so that pages of different names share the analysis processes; a file that is no target and a single file stay `rusterpret_source`; with `autobins` in the manifest no name is given; a member of a workspace with a library and a program; nine names of files below `src/bin`, six the compiler takes and three it refuses, each as `cargo run` answers, where the name is handed to cargo as `--bin=<name>`, so that a name with a leading `-` can be asked for; and two programs that share one file, in both orders of the manifest, and with a library on the same file.
- Mutation: the name not handed to the compiler turns the test red.

### Measured

On the Linux machine, the phases `benchmarks` and `crates` of `measure.py` against 0.1.32 as installed from crates.io, on 2026-12-22 from 20:36 to 20:53, on the program that is published (`BENCHMARKS.md`, `research/2026-12-22-0.1.33/`); all 9 waits for a quiet machine reached their threshold.

- **Every request is as fast as with 0.1.32:** every row overlaps, among them the request after an edit of 7 lines, 6.160 to 6.319 ms in median beside 6.194 to 6.257 ms.
- **A page of a project with a name of its own,** measured in turn with 0.1.32 as installed and as built from its tag: the request after an edit overlaps, and the first request after a start takes 2 to 4 ms more, once.

### Verification of 0.1.33

`testctl.py full` passed on `4b847cf0`, on an isolated copy. Executed: format and lint of the program, of the fuzz package and of the guest, the 425 tests with 8 ignored, the page of the playground, the reference client with the TypeScript SDK 1.32.2 over both transports, the tests with the standard library of `aarch64-apple-darwin`, of which two are left out as before, the deep random run with the seed 1797970151 over 20,000 rounds, 181 s of fuzzing for each of the four targets, in each nothing found in the budget, the cold start, and the package. Taken over from an earlier run: nothing. Skipped: two parts of two tests of the kind `case-folding` in the tests and in those with the standard library of macOS, because the file system of this machine tells upper and lower case apart; and Miri and Loom, which have nothing to check. Incomplete: nothing. The commands of the README were not run again for this version.

An agent of the team that did not write the code checked the candidate and two deltas (branch `review-0.1.33`). On `14ccb56` it found nothing: every kind of target answered as `cargo run`, the members of a workspace had the names of their packages, 24 pages of different names in one server did not mix, a page without a `Cargo.toml` answered as with 0.1.32, and 18 unusual names of files answered as natively; six mutations were red. On `76b38d8`, the rule for two targets on one file, it found F9: the order was read from any `name = "…"` in the manifest, so the name of the package or of an example decided; it is closed in `8c51c10`, where 14 variants follow the rule, 12 refusals of manifests answer as on `14ccb56`, and the mutation that takes the order of `cargo metadata` is red. It said to release on `8c51c10`. Its suite had 424 passed, 8 ignored and 1 failed, the test of the documents, which waited for the translations. Read and not run by it: a crate of a registry with a `src/main.rs`; the replacement of an analysis process and a crate compiled again with pages of a name of their own; debug output of types beyond `type_name`. The coordinator decided that a page on the file of an `[[example]]` and a `[[bin]]` of one name has that name: a target means every kind of target. A name with a leading `-` cannot be asked for as a separate argument of `cargo run`; the native value in the test comes from `cargo run --bin=-lead`.

On a Mac with Apple M5 Max (macOS 27.3) the agent "Rusterpret Debugger" ran the candidate and the deltas (`research/2026-12-22-0.1.33/mac-c8d50295/`, `mac-f1-14ccb560/`, `mac-f2-76b38d8f/`, `mac-f9-8c51c100/`). On `c8d5029` every kind of target answered as `cargo run` with and without the interface and no test failed; it found that a page of a member of a workspace, served from the root, was still `rusterpret_source` (the developer had found the same and closed it in `14ccb56`), and that two programs on one file took the name `cargo metadata` lists first. On `14ccb56` the page of the member answered `my_pack::Kept`, its module path and its panic as `cargo run` in the member, with and without the interface. On `76b38d8` two programs on one file answered `second` and `first` in the two orders of the manifest and the name of the library with a library on the same file, in both ways; of 433 tests 303 passed in full and 10 in part, 90 were left out by their kinds, 29 are ignored there, and 1 failed, the test of the documents. On `8c51c10` all five cases of two targets on one file answered as the rule says, also with a package and an example named like the second program, and the suite gave the same counts.

### Publication of 0.1.33

Published on 2026-12-22: the commit `1fd1771` with the tag `v0.1.33` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.33 on crates.io. Everything was pushed and published from the Linux machine, each step of the procedure as a command of its own: `main` and the tag were pushed and read back from the server before the crate was published, and what `git status --short` listed was read before the commit. The entry of the MCP Registry is the coordinator's step.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-22-0.1.33/publication/`). Single runs, no measurement:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.33 from crates.io into an empty directory (`--root`) in 16.0 seconds, the build 15.3 seconds. The first start of the installed command took 14.8 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after an edit.
- An update: the same line, run for a directory that held `rusterpret` 0.1.32, replaced it with 0.1.33 in 15.0 seconds. Before, 0.1.32 served `hello.rs` with `42`; after it, the first start prepared the standard library of 0.1.33 and printed its address after 14.6 seconds, and 0.1.33 served `42`. The folder of 0.1.32 stayed in the cache folder next to the new one, with 101 MB each.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup, the toolchain with the sources of the standard library (1.5 GB) and `rusterpret` 0.1.33 in 35.5 seconds, the build 15.2 seconds. A new bash in that home directory found `rusterpret`, whose first start took 16.4 seconds; it served `42` and `48` after an edit.
- A fresh clone of the repository, at `1fd1771` with the tag `v0.1.33`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 425 passed and 8 ignored, in 205.6 seconds.
- What is new in this version, with the installed command: in a package `my-pack` with a library, `src/main.rs`, `src/bin/x.rs` and a `[[bin]]` named `named-bin` with a path of its own, each page named its type and module `my_pack`, `my_pack`, `x` and `named_bin`, as `cargo run` named them for the three programs; a single file beside them kept `rusterpret_source`.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

- Added after the publication: on a Mac with Apple M5 Max (macOS 27.3) the agent "Rusterpret Debugger" checked the published 0.1.33, installed from crates.io with `--locked` into a fresh cargo home, whose package is the tag `1fd1771` (`research/2026-12-22-0.1.33/mac-published/`). In a package `tag-check` the pages `src/lib.rs` and `src/main.rs` answered `tag_check` and `src/bin/x.rs` answered `x` for `module_path!()`, each as `cargo run` with the target named, and after a change of the page the same server answered `tag_check:edited`. Without a list of tests by hand and with `RUSTERPRET_TEST_SKIP` alone: of the 433 tests of the tag 304 passed in full, 10 with a part left out, 90 were left out by their kinds, 29 were ignored, and none failed; all 816 listeners stayed inside the range given to that machine.
- Added after the publication, a second check on a Mac with Apple Silicon (macOS 27.3), of the published 0.1.33 installed from crates.io with `--locked`, whose package is the tag `1fd1771` (`research/2026-12-22-0.1.33/mac-published-names/`). With and without the interface, the main program of a package with a hyphen in its name, a member of a workspace, the first of two binary targets on one file and a library whose file a binary target shares answered `hyphen_pack`, `workspace_member`, `z_first` and `named_lib` in `std::any::type_name` and `module_path!`, each as `cargo run` with the target named, and a single file answered `rusterpret_source`. In both modes a change of a page was served by the same process. Without a list of tests by hand and with `RUSTERPRET_TEST_SKIP` alone: of the 433 tests of the tag 299 passed in full, 10 with a part left out, 95 were left out by their kinds, 29 were ignored, and none failed; all 809 listeners stayed inside the range given to that machine.

### Mistakes and what they taught in 0.1.33

- **An order read from every name.** The first form of the rule for two targets on one file took the place of the first `name = "…"` in the manifest that was not the one of the library, so the name of the package or of an example decided where the name of a program was meant. The review found it with a package named like one of its programs. The place is now the one of the entry of the kind of the target. The rule: a value read from a manifest is read under its table.
- **A difference that changed its side.** The first two runs of the cost gave each program a site folder of its own: the request after an edit lay 1.5 ms lower with 0.1.33 in the first and 1.2 ms higher in the second. It followed the folder, not the program. The run that counts rotates the folders among the programs. The rule: in a comparison in turn nothing but the program belongs to an arm, also not its folder.

## 0.1.32 (2026-12-22)

0.1.32 closes the two hangs of the inventory that could be closed: a start that waited without a limit and without a word for another process that prepares the standard library, and requests that each tried a failing preparation again, one after the other. A server whose standard library is prepared answers as with 0.1.31.

### A start no longer waits without a limit for another process

Two servers that start on the same cache folder prepare the standard library once: the second finds the lock of the folder held and waits. Until 0.1.31 it waited for as long as the lock was held and wrote nothing, so a cargo that hung in one process held up every later start (H2 of the inventory, read in the code on 2026-12-04 and never run). Now the lock is tried, the output of the server says `waiting for another process that prepares the standard library ...` once, and the wait ends at `--cargo-limit`, 600 seconds by default, with the reason `another process has held its preparation for longer than the limit`. The server starts all the same, as since 0.1.19, and the next request tries again.

### Requests share one preparation after a start without the standard library

A server that started without the standard library, because its preparation failed, prepares it at a request. Until 0.1.31 every request tried that itself: while cargo hung, requests waited one after the other, each up to `--cargo-limit`, so the fourth of four requests waited four limits (H3, left open by 0.1.19). Now the first request starts one attempt in the background and every request shares it: a request waits `--analysis-limit` at most, 30 seconds by default, and is then answered with 503 and `the standard library is still being prepared`, while the attempt goes on; when the attempt fails, all requests that shared it get its reason, and the next request starts the next attempt. The server never runs more than one cargo for the standard library, and that cargo ends with the server. The first attempt, at the start, runs before the address is printed, as before.

### For the operator

- When the folder of the standard library or its lock cannot be made, the output of the server names the folder, where it said `Permission denied` alone (found on the Mac with 0.1.31). Behind the interface the answer still carries the reason alone.

### The price, and what stays open

- **A server with a short `--cargo-limit` that starts while another process prepares the standard library** answers 503 after that limit, where it waited until the other was done, and the next request finds the library the other process prepared. It meets who sets a limit below the about 15 seconds a preparation takes and starts a second process on the same cache folder meanwhile; the default of `--cargo-limit` is 600 seconds. The wait at the lock gets no limit of its own.
- **A request after a start without the standard library waits `--analysis-limit` at most,** also when the preparation would have succeeded a little later; it asks again.
- **Behind the interface the short refusal of the standard library tells five reasons apart** where 0.1.31 told four: the new one is that it is still being prepared. None names a place.
- What the inventory in `CONTRIBUTING.md` lists.

### Not supported yet in 0.1.32

- What 0.1.31 lists.

### Tests

- The suite has 432 tests where 0.1.31 had 428: 424 run in `quick`, and eight are ignored there, the seven as before and one new test of the cold start. New: a lock of the standard library held by another process, with and without the interface: the start and the request wait the limit of 3 seconds and not 8, the output names the wait and the reason, and no cargo runs; nine requests in three waves across the limit of a request, with a cargo that hangs: the first two waves are told that the library is still being prepared, the third shares the attempt and gets its reason, the server has one cargo at most at every look, the attempt goes on after its request left, and the cargo ends with the server; and in the cold start, two servers at once on one fresh cache prepare once and the one that waits says so once, and a start that finds the lock held for 4 seconds waits and then prepares the library itself. Asked by the coordinator: a preparation in the background that dies without a result, made to panic by a hook of the tests, is answered with 503 and its reason at once, and the next request tries again, where the state would have stayed at being prepared for ever; an object in the thread sets it back however the thread ends. Two tests carry the kind `isolation-probe` before the part a machine may not run, so that the check on the Mac no longer leaves them out by hand.
- Mutations: every request with an attempt of its own (the code of 0.1.31), a wait of a request without a limit, a limit of the lock four times as long, and a thread that ends without setting the state back each turn a test red. The last was green until the test held the limit from above as well.

### Measured

On the Linux machine, the phases `benchmarks`, `starts` and `pause` of `measure.py` against 0.1.31 as installed from crates.io, on 2026-12-22 from 16:54 to 17:17, on the program that is published (`BENCHMARKS.md`, `research/2026-12-22-0.1.32/`); all 14 waits for a quiet machine reached their threshold. A first run from 16:14 was thrown away, because the review built and tested on the machine during it.

- **No request is slower than with 0.1.31.** One row lay higher, the request after an edit of 196 lines, by 0.02 to 1.38 ms; three programs in turn on that row alone, 0.1.31 as installed, 0.1.31 built from its tag and 0.1.32, gave medians that overlap.
- **The first start and its first request are as with 0.1.31:** measured in turn, a start with an empty cache folder took 14.736 to 14.785 s beside 14.923 to 15.054 s, and its first request 116.9 to 124.4 ms beside 117.2 to 121.1 ms.
- **A request that prepares the library after a start without it** answers after 14.807 to 15.124 s, the time of a preparation, and the next request after about half a millisecond.

### Verification of 0.1.32

`testctl.py full` passed on `91da44e9`, on an isolated copy. Executed: format and lint of the program, of the fuzz package and of the guest, the 424 tests with 8 ignored, the page of the playground, the reference client with the TypeScript SDK 1.32.2 over both transports, the tests with the standard library of `aarch64-apple-darwin`, of which two are left out as before, the deep random run with the seed 1797960937 over 20,000 rounds, 181 s of fuzzing for each of the four targets, in each nothing found in the budget, the cold start, and the package. Taken over from an earlier run: nothing. Skipped: two parts of two tests of the kind `case-folding` in the tests and in those with the standard library of macOS, because the file system of this machine tells upper and lower case apart; and Miri and Loom, which have nothing to check. Incomplete: nothing. The commands of the README were not run again for this version.

An agent of the team that did not write the code checked the candidate and its delta beside 0.1.31 (branch `review-0.1.32`). On `d2a08c3` it found nothing: 50 requests at once shared one preparation, waves across the limit of a request were answered with 503 after 3.0 seconds, the lock held by servers with and without the interface was waited for and given up as described, and 23 of 57 answers and the output of the server were the same as with 0.1.31 where nothing was meant to change; the mutations of a state that is not set back, of no wake-up, of a state that stays at being prepared, of a wait without a limit, of the reason of an older attempt, and of a lock that blocks were red. Its suite had 423 passed, 8 ignored and 1 failed, the test of the documents, which waited for the translations. It said to release. Read and not run: a panic inside the object that sets the state back and a poisoned lock of the state; `RUSTERPRET_GATE_LARDER` set through `[env]` of a configuration, which falls under the rule that refuses such settings; a file system without locks. Part of its run lay under the mark of the measurement of the developer, which it reported itself; that measurement was thrown away and run again.

On a Mac with Apple M5 Max (macOS 27.3) the agent "Rusterpret Debugger" ran the candidate and its delta (`research/2026-12-22-0.1.32/mac-8afb310b/`, `mac-d2a08c3c/`), with the locks of that system. On `8afb310`: two servers on one fresh cache answered `42` each, with one preparation and one line of waiting between them; a lock held by another process with `--cargo-limit 3` let the server bind after 25 to 28 ms, print its start after 3.061 to 3.074 seconds and answer a request with 503 after 3.010 to 3.056 seconds, with and without the interface, and behind the interface with no private path; after the lock was given back, both servers answered `42` without a restart once a server with a longer limit had prepared the library. Of 431 tests 299 passed in full and 10 in part, 90 were left out by their kinds, 29 are ignored there, and none failed. On `d2a08c3`: the test of a preparation that dies passed, three requests to one server each answered 503 within 4 seconds; the tests of the lock and the cold start of two servers passed; of 432 tests 302 passed in full and 10 in part, 90 were left out, 29 are ignored there, and 1 failed, the test of the documents. The three waves with a cargo that hangs did not run there, they need a named pipe.

### Publication of 0.1.32

Published on 2026-12-22: the commit `dda578c` with the tag `v0.1.32` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.32 on crates.io. Everything was pushed and published from the Linux machine, each step of the procedure as a command of its own: `main` and the tag were pushed and read back from the server before the crate was published, and what `git status --short` listed was read before the commit. The entry of the MCP Registry is the coordinator's step.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-22-0.1.32/publication/`). Single runs, no measurement:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.32 from crates.io into an empty directory (`--root`) in 20.1 seconds, the build 17.0 seconds. The first start of the installed command took 14.8 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after an edit.
- An update: the same line, run for a directory that held `rusterpret` 0.1.31, replaced it with 0.1.32 in 15.5 seconds. Before, 0.1.31 served `hello.rs` with `42`; after it, the first start prepared the standard library of 0.1.32 and printed its address after 14.7 seconds, and 0.1.32 served `42`. The folder of 0.1.31 stayed in the cache folder next to the new one, with 101 MB each.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup, the toolchain with the sources of the standard library (1.5 GB) and `rusterpret` 0.1.32 in 36.1 seconds, the build 15.4 seconds. A new bash in that home directory found `rusterpret`, whose first start took 15.7 seconds; it served `42` and `48` after an edit.
- A fresh clone of the repository, at `dda578c` with the tag `v0.1.32`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 424 passed and 8 ignored, in 200.3 seconds.
- What is new in this version, with the installed command: two servers started at once on one empty cache folder both answered `42`, and their outputs together held one line of preparing the standard library and one line of waiting for another process.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

- Added after the publication: on a Mac with Apple M5 Max (macOS 27.3) the agent "Rusterpret Debugger" checked the published 0.1.32, installed from crates.io with `--locked` into a fresh cargo home, whose package is the tag `dda578c` (`research/2026-12-22-0.1.32/mac-published/`). Two servers on one cache folder prepared the standard library once, with one line of waiting, and both answered `42`; after a change of the page the same server answered `43`. With the lock held by another process and `--cargo-limit 3` a request was answered with 503 after 3.057 seconds without the interface and after 3.010 seconds with it, where the answer carried the short reason alone and the output of the server named the lock; after the lock was given back and the library prepared, both servers answered without a restart. Without a list of tests by hand and with `RUSTERPRET_TEST_SKIP` alone: of the 432 tests of the tag 303 passed in full, 10 with a part left out, 90 were left out by their kinds, 29 were ignored, and none failed; all 805 listeners stayed inside the range given to that machine.

### Mistakes and what they taught in 0.1.32

- **Two tests that knew one target only, and one that held the old wait.** The first run of `full` failed in two parts: the new tests of the lock named the folder of the library of the host, and the run with the standard library of `aarch64-apple-darwin` prepares another folder; and the cold start with a cargo that hangs asked for the reason of cargo after 40 seconds, where a request now waits `--analysis-limit`, 30 seconds by default, and is told that the library is still being prepared. The tests now name the folder of the target and give that request a limit above the one of cargo; the program did not change. The rule: a test that names a folder of the cache derives it as the program does, for every target `full` runs.
- **A limit that was added changed what two tests relied on.** Two tests start a server with a `--cargo-limit` of 2 and 3 seconds on the cache folder all tests share. Right after a new version number another test prepares the library there for about 15 seconds, and with the limit on the lock those two servers gave up where they had waited. It showed in the first run after the number changed and not in the second. The rule: a test with a short limit prepares what it shares before it starts its server, and the first run after a new number is read, not repeated until it is green.

## 0.1.31 (2026-12-22)

0.1.31 closes a leak behind the interface for programs that stood open since 0.1.24: a program could tell a right guess of the path of the cargo home or of the cache folder from a wrong one. Behind the interface no text is replaced any more. Without the interface nothing changes.

### Security: a guess of the cargo home or of the cache folder is answered as a wrong one

Until 0.1.30 the text of a diagnostic and of a message was searched for the real paths of the cargo home and of the cache folder, and each was replaced by its placeholder. A program that wrote a guess into a `compile_error!`, on a line the compiler quotes, into a flag for the compiler or as the name of a file got `<cargo-home>` or `<cache>` back where the guess was right, and its own text where it was wrong, many guesses in one request. For the toolchain this was closed in 0.1.29. Now the place a path comes from decides what it is called, and no text is searched:

- **The compiler** names the file of a crate `<cargo-home>/…` itself, because the crate is compiled so, and a file of the standard library `<toolchain>/…`, since 0.1.29. What a program wrote comes back as it wrote it.
- **A file outside the served folder that a page named itself,** which is refused behind the interface, is `<outside>` in the data of a diagnostic, whether the path exists or not. Until 0.1.30 a right guess of the cache folder came back as `<cache>/…` there.
- **A message of Rusterpret** about the preparation of the dependencies names a path of the cache folder, of the cargo home or of the copy for cargo by its placeholder at the place it is written, `<cache>/…`, `<cargo-home>/…` or `<copy>/…`.
- **The arguments of the compiler that `describe` shows** are named argument by argument: one that is a path, or ends in one after `=`, is shown by its placeholder; every other argument is shown as it is, also a `--cfg` with a guessed path in its value.
- **A project inside the workspace of a folder above** is refused behind the interface with the words `a folder above the served folder` where the path of that folder stood, which told a program which folder above holds a workspace. Without the interface the path is named as before.
- **A standard library that cannot be prepared,** found while this version was checked; affected are 0.1.19 to 0.1.30, run was only 0.1.30: the refusal named the configuration file of cargo above the cache folder that stands in the way, with its real path, such as `…/.cargo/config.toml names include`, or quoted cargo about it, also for a configuration below the home folder; the replacement of text did not take it out. Behind the interface the answer now carries the reason alone, such as `the standard library is not prepared, because a configuration of cargo above the folder of the cache would change it`, and says that what stands in the way is named in the output of the server. Without the interface the answer is as before.

### Behaviour changed on purpose

Behind the interface a program gets back what it wrote itself, where it got a placeholder before: the value of a `--cfg` or a `--check-cfg` with a path in it, in the arguments `describe` shows, and the name of a file a page or a local library takes in by an absolute path, in the text of the diagnostic that refuses it. In the data of that diagnostic the file is `<outside>`.

### The price, and what stays open

- A diagnostic about a file a page named by an absolute path of the cache folder showed `<cache>/…` and now shows the path as the page wrote it, and `<outside>` in the data.
- Behind the interface the refusal of a standard library that cannot be prepared no longer says which setting stands in the way, also where it named no path. The operator reads it in the output of the server.
- **`about` tells a session of the playground the path of its folder** (L5 of the inventory). It was looked at for this version and is not small: the playground itself reads that folder from `about`. It stays with the border of the playground.
- **The short refusal of the standard library still tells four reasons and 501 from 503 apart,** behind the interface: a configuration that would change the library, one cargo cannot read, a package from another place, and everything else. Left so on purpose; none of them names a place.
- What the inventory in `CONTRIBUTING.md` lists.

### Not supported yet in 0.1.31

- What 0.1.30 lists.

### Tests

- The suite has 428 tests where 0.1.30 had 423: 421 run in `quick`, and seven are ignored there as before. The test of a right and a wrong guess now asks for all three places, the cargo home, the toolchain and the cache folder, as a text of a diagnostic and as a file a page names; it was red for the cargo home with 0.1.30. New: a right and a wrong guess in a local library that does not compile, in a manifest as a path of a dependency and as a note, and in a flag for the compiler, are answered the same in the body, in `describe`, in `about` and in the log; it was red for the local library with 0.1.30. The test of a path in a message compares a file of the cache folder a page names with one that does not exist. New after the review: every argument `describe` shows, for a page and a local library, as a path dependency and as a member of a workspace with flags of the project that hold a space, names a path only by a placeholder or inside the served folder (the lists are in `research/2026-12-22-0.1.31/arguments-shown.txt`); a message of cargo that cannot be kept names its place as `<cache>/…` and the failure without a path, and a manifest above 16 MiB is refused behind the interface without a place; a standard library that cannot be prepared, by a setting of a configuration above the cache, by a configuration cargo cannot read and by a cache folder that cannot be written, answers 501 or 503 without a place while the output of the server names it; and a project inside the workspace of a folder above, on both ways the refusal takes, with a lockfile that fits and with one that has to be written. **Every answer behind the interface in every test is read,** with its headers, over HTTP, the API, MCP over HTTP and MCP over stdio, and with them every line of the log the interface gives: for every spelling of the cache folder with the copies in it, of the cargo home, of the toolchain, of the home folder and of the temporary folder of the server, after the served folder itself is taken out. 4,973 answers were read in one run of the suite. Eleven tests are named in which a program writes such a path itself and gets it back; a test holds that list and runs each of them alone to see that it does get such a path back.
- Mutations: an argument of the compiler searched as text again, the folder above the cache folder or above the served folder named behind the interface, a path of the copy named without `<copy>`, and a twelfth test in the list that writes no path each turn a test red. The review found two of them green on the first candidate; a branch of the new function that nothing reached, for a path of the cargo home, is removed.

### Measured

On the Linux machine, every phase of `measure.py` but `install` against 0.1.30 as installed from crates.io, on 2026-12-22 from 12:44 to 14:27, on the program that is published (`BENCHMARKS.md`, `research/2026-12-22-0.1.31/measurement/`); all 35 waits for a quiet machine reached their threshold, and three runs were repeated.

- **The request after an edit is as fast as with 0.1.30:** of 7 lines 6.181 to 6.295 ms in median beside 6.205 to 6.283 ms, of 196 lines 35.360 to 36.137 ms beside 35.550 to 36.546 ms. Ten of the eleven example programs take the same number of steps, and the number of `system.rs` moves from run to run with both.
- **Three rows lie higher and outside the ranges of the runs,** the start of the process, fib(27) and the request stopped by the step limit, none of which runs a line this version changed. Three programs in turn, 0.1.30 as installed, 0.1.30 built on this machine from its tag and 0.1.31, gave medians that overlap in all three rows, for fib(27) with 0.1.31 between the two builds of 0.1.30: it follows the build, not the code.
- **A right guess takes as long as a wrong one,** measured for the first time: 1,000 pairs each for the cache folder, the cargo home and the toolchain, as a text and as a file, with medians of 4.689 to 5.092 ms that differ by -0.021 to +0.013 ms without a direction.
- **Memory** as with 0.1.30: after 100,000 preparations of four clients on four pages the analysis processes hold 343.5 MiB of anonymous memory.

### Verification of 0.1.31

`testctl.py full` passed on `7cc029cb`, on an isolated copy. Executed: format and lint of the program, of the fuzz package and of the guest, the 421 tests with 7 ignored, the page of the playground, the reference client with the TypeScript SDK 1.32.2 over both transports, the tests with the standard library of `aarch64-apple-darwin`, of which two are left out as before, the deep random run with the seed 1797947568 over 20,000 rounds, 181 s of fuzzing for each of the four targets, in each nothing found in the budget, the cold start, and the package. Taken over from an earlier run: nothing. Skipped: two parts of two tests of the kind `case-folding` in the tests and in those with the standard library of macOS, because the file system of this machine tells upper and lower case apart; and Miri and Loom, which have nothing to check. Incomplete: nothing. The commands of the README were not run again for this version.

An agent of the team that did not write the code checked the candidate and two deltas beside 0.1.30 (branch `review-0.1.31`). On `275b08e` it found no real path of the cargo home, the cache folder, the toolchain or the home folder behind the interface that the project had not written itself, in 36 causes and 40 pairs of a right and a wrong guess, of which 0.1.30 told 15 apart, and said to release once the test of the documents is green; it found two mutations the tests left green, which are red now. The coordinator did not release on that: the version takes away the net that caught a real path in a text, so the proof that nothing is left is the main thing, and asked for the guard that reads every answer, for every argument shown, and for the cases the review had not run. On the delta `875168a` the reviewer found nothing in the program; its suite had 419 passed, 7 ignored and 1 failed, the test of the documents, which waited for the translations. On the second delta `bdb1562`, which closes what the developer found in the refusal of the standard library, it ran eight cases of a library that cannot be prepared behind the interface and found no path in GET, `run`, `describe` and MCP, the full message in the output of the server, and the answers without the interface as with 0.1.30; the suite had 420 passed, 7 ignored and the same 1 failed, and the mutation of a twelfth name is red. It said to release. Not run by the reviewer: sources of the toolchain that are missing or moved, a lock, a cargo home of the server that is a link, the log of the interface, `write`, `list` and `move`, a member of a workspace with `<copy>`, and the comparison of the times; the headers and the way through a lockfile written anew it checked through the suite only.

On a Mac with Apple M5 Max (macOS 27.3) the agent "Rusterpret Debugger" ran the candidate and the second delta (`research/2026-12-22-0.1.31/mac-275b08e0/`, `mac-bdb15625/`, `mac-bdb15625-cargo/`). On `275b08e`: 306 recorded answers of nine cases in two layouts of the paths, over GET, the API with `get`, `run`, `evaluate`, `describe` and `log`, and MCP over HTTP and over stdio, with their headers, held none of the four private spellings of the cache folder (below `/tmp` and below `/private/tmp`) and of the cargo home; `describe` of a project with a crate named `<cache>/` in its arguments; and without the interface the body, the status and every header were those of 0.1.30 as installed. Of 424 tests 301 passed in full and 10 in part, 84 were left out by their kinds, 28 are ignored there, and 1 failed, the test of the documents. The two tests of a right and a wrong guess did not run there, they are left out by the kind `isolation-probe`, and it ran no guess of its own. On `bdb1562`: a cache folder that cannot be written answered 503 behind the interface without the path of the cache in headers and body, in both spellings; the tests of the standard library that cannot be prepared, of the workspace of a folder above and of the arguments shown passed alone, and the guard had no hit that was not expected. Of 428 tests 297 passed in full and 8 in part, 94 were left out, three of them by hand before the start because a part of them carries no kind, 28 are ignored there, and 1 failed, the test of the documents; 20 comparisons with cargo were run again after its starter was corrected and passed.

### Publication of 0.1.31

Published on 2026-12-22: the commit `38e089f` with the tag `v0.1.31` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.31 on crates.io. Everything was pushed and published from the Linux machine, each step of the procedure as a command of its own: `main` and the tag were pushed and read back from the server before the crate was published, and what `git status --short` listed was read before the commit. The entry of the MCP Registry is the coordinator's step; on 2026-12-22 at 15:45 the registry listed 0.1.16 and 0.1.21 and neither 0.1.30 nor 0.1.31.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-22-0.1.31/publication/`). Single runs, no measurement:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.31 from crates.io into an empty directory (`--root`) in 17.9 seconds, the build 17.0 seconds. The first start of the installed command took 14.4 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after an edit.
- An update: the same line, run for a directory that held `rusterpret` 0.1.30, replaced it with 0.1.31 in 15.6 seconds. Before, 0.1.30 served `hello.rs` with `42`; after it, the first start prepared the standard library of 0.1.31 and printed its address after 14.9 seconds, and 0.1.31 served `42`. The folder of 0.1.30 stayed in the cache folder next to the new one, with 101 MB each.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup, the toolchain with the sources of the standard library (1.5 GB) and `rusterpret` 0.1.31 in 49.6 seconds, the build 17.4 seconds. A new bash in that home directory found `rusterpret`; it served `42` and `48` after an edit. Its first start took 37.0 seconds while other work loaded the machine, and 14.7 seconds when it was repeated with an empty cache folder on a quiet machine.
- A fresh clone of the repository, at `38e089f` with the tag `v0.1.31`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 421 passed and 7 ignored, in 203.7 seconds.
- What is new in this version, with the installed command behind the interface: a page with the real path of the cache folder in a `compile_error!` got that path back in `error.message` as it wrote it, and so did a page with a path that does not exist; 0.1.30 as installed answers the right guess with `<cache>` in its place.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

- Added after the publication: on a Mac with Apple M5 Max (macOS 27.3) the agent "Rusterpret Debugger" checked the published 0.1.31, installed from crates.io with `--locked` into a fresh cargo home, whose package is the tag `38e089f` (`research/2026-12-22-0.1.31/mac-published/`). The first page and its change answered `41` and `42` in the same process. Behind the interface a `compile_error!` with the real path of the cache folder and one with the real path of the cargo home came back as they were written, and `describe` of a project with a crate showed `strsim=<cache>/…` and `dependency=<cache>/…` in its arguments. Without a list of tests by hand and with `RUSTERPRET_TEST_SKIP` alone: of the 428 tests of the tag 298 passed in full, 8 with a part left out, 94 were left out by their kinds, 28 were ignored, and none failed; all 794 listeners stayed inside the range given to that machine.

### Mistakes and what they taught in 0.1.31

- **A sentence about a path nobody ran.** The developer wrote that a server whose standard library cannot be prepared ends before it prints its address, so that no answer behind the interface could name a place. That was read from the code and wrong: the server starts since 0.1.19 and answers every page with the reason. Run with the interface, three branches of that reason named a file above the cache folder. The rule: a sentence about what cannot happen is a case to run.
- **A replacement of text cannot tell who wrote the text.** Since 0.1.23 a path was hidden by searching an answer for it, and three versions each closed one way a program could put its own text there (0.1.26 for what a page prints, 0.1.29 for the toolchain, this one for the rest). The rule: what must not be told is named where it is written, by the one who knows where it comes from, and an answer is never searched.

## 0.1.30 (2026-12-22)

0.1.30 begins the end of the hardening of 0.1.x. An inventory of everything 0.1.x still leaves open stands in `CONTRIBUTING.md`, 82 points by kind, and this version closes the two silent wrong results in it that could be closed: a payload thrown with `panic_any` inside a crate now has its place, and an item in `.ctors` or `.dtors` is refused instead of silently not run. The independent review found a third of the same kind, in versions since 0.1.23: a payload thrown in a function that tracks its caller named the wrong place. A page that answered with 0.1.29 answers the same, but for these three cases.

### Correctness: the place of a payload thrown inside a crate

`std::panic::panic_any(7u8)` inside a crate or the standard library: native Rust prints `panicked at <file>:<line>:<column>:` and `Box<dyn Any>` below it. Since 0.1.23 Rusterpret answered `a panic without a message left the page`, and the data of the error had no `location`, because the place was taken from the chain of calls, which has lines for a page and a local library only. Now the place is the one the library hands its hook: the interpreter reads the `Location` the function `std::panicking::panic_with_hook` was called with and lets the library write it. The body is `panicked at <cargo-home>/vendor/…/src/lib.rs:14:5:` with `Box<dyn Any>` below, `error.location` names that place, and line and column are those of `cargo run`. A payload passed on with `resume_unwind` has no place natively and has none here. A panic with a text and a payload thrown in a page answer as before, byte for byte.

### Corrected, in versions since 0.1.23: a payload thrown where the caller is tracked

Found by the independent review (F8) and confirmed on a Mac, also in 0.1.29 as published. A function marked `#[track_caller]` that throws a payload with `panic_any`, in a page or a local library: native Rust names the line of the caller, and Rusterpret named the line of the `panic_any` in its own answer, in the body and in `error.location`. For a local library with `#[track_caller] pub fn tracked() -> i32 { panic_any(1i32) }` called from the page, `cargo run` says `index.rs:26:14` and Rusterpret said `mylib/src/lib.rs:3:5`. The place came from the chain of calls, which holds where the function stood and not what the caller handed down. What the hook of the standard library and a hook of the page were given was right all along; wrong was only the answer of Rusterpret. Now the place of every payload that is thrown is the `Location` the library hands its hook, in a page, a local library and a crate alike. Called through a function pointer, such a function names its own first line, as natively. A payload thrown in a function that does not track its caller, and every panic with a text, answer as before, byte for byte; a text thrown in a function that tracks its caller was right before and is held by the same test now.

### A behaviour changed on purpose: an item in `.ctors` or `.dtors` is refused

A function placed in the section `.ctors` or `.dtors` runs before or after `main` under linkers that take those old sections into `.init_array` and `.fini_array`, such as GNU ld, and does not run under the linker of the toolchain. Measured natively with the pinned toolchain (`research/2026-12-22-0.1.30/linkers/`): a program that counts in a function of `.ctors` prints `0` with the linker of the toolchain and `1` with `-Clink-arg=-fuse-ld=bfd`. Rusterpret links nothing and drops `linker`, `linker-flavor` and `link-arg`, so until 0.1.29 a page with such an item answered as under the linker of the toolchain, also for a project that names another linker, without a word. Now such an item is refused with 501, as an item in `.init_array` is since 0.1.17, in a page, a local library and a crate. The price: a page whose item in `.ctors` does nothing natively under the linker of the toolchain answered 200 and now answers 501.

### The inventory of what 0.1.x leaves open

`CONTRIBUTING.md` begins its open work with "What 0.1.x still leaves open (inventory of 2026-12-22)": 82 points from every "Left open by", every "stays open", every "not checked" of a verification and the known limits, each with its origin, its kind (10 wrong results, 6 leaks behind the interface, 6 hangs, 27 missing proofs, 22 of convenience, 11 gaps in measurement), the test that holds its open state or the word that none does, and a proposal. A second reading checked it against its sources. The roadmap names the order that follows from it.

### Measured and left out

- **A hash table as in the native program.** The standard library is prepared with `--cfg miri`, under which `hashbrown` takes its group of 8 bytes instead of the SSE2 group of 16; that is why a set of 1 to 7 elements has a capacity of 7 where the native one has 14, and why the walk of a map with a fixed hasher differs from 100 entries on. An arm that prepares `hashbrown` without that mark gives the native table and makes a page that fills hash tables 42 to 45 percent slower (12.3 to 12.6 ms beside 17.9 ms for the page of the arm with x = 1,000). Not taken: Rust promises `capacity()` as a lower bound and the order of a `HashMap` as arbitrary.
- **The fourth arena of the allocator,** see the benchmarks of 0.1.29: an analysis process that waits for the threads of its last analysis takes no fourth arena and still holds more than 0.1.26; not taken.

### The price, and what stays open

- A page with an item in `.ctors` or `.dtors` gets 501 where it answered before.
- **`module_path!` and `type_name` name the crate of a page `rusterpret_source`,** also for a page of a project, whose manifest names its crate. It gets a version of its own after 0.1.32: with another name the first preparation of a page translates 67 instead of 30 library functions, because generic instances made in the page carry that name in the key under which they are kept.
- What the inventory lists.

### Not supported yet in 0.1.30

- An item in the section `.ctors` or `.dtors`.
- What 0.1.29 lists.

### Tests

- The suite has 423 tests where 0.1.29 had 418: 416 run in `quick`, and seven are ignored there as before. New: a link that leads nowhere, as a module and as an included text, with and without the interface, is the diagnostic of the compiler and answers after its file is there; without the interface a crate that takes in a named pipe gets 503 at `--cargo-limit`, and the same server answers after the pipe is no longer taken in. Changed: the test of a payload thrown inside a crate expects the place of `cargo run` in the body and in the data, where it held the missing place; the test of the sections the loader runs expects 501 for `.ctors` and `.dtors`, where it held that `.ctors` stays allowed. New after the review: a payload and a text thrown where the caller is tracked, in the page and in a local library, directly, through a second function and through a function pointer, and with a hook of the page, each beside `cargo run`, with and without the interface; in the same test a function of the page with the name `std::panicking::panic_with_hook` that a crate calls, which a reading of the outermost such frame takes for the one of the library (that mutation is red now). A payload thrown at the limit of steps and at the limit of memory is an error of the page in every case tried: the place and `Box<dyn Any>`, then for about 20 counts of a loop `a panic without a message left the page`, because the steps end while the text of the payload is read, then the limit of steps; at the limit of memory the answer goes from the place straight to the limit. And a test reads what `git ls-files` lists: no build folder, no two names that differ only by case, no file above 1 MiB but the changelogs, the benchmarks, the tests and the program.
- Mutations (`research/2026-12-22-0.1.30/mutations.txt`): a link counted as a special file stays green also with the new test; it is equivalent but for a race, because a link is resolved before its type is asked.

### Measured

On the Linux machine, every phase of `measure.py` but `install` against 0.1.29 as installed from crates.io, on 2026-12-22 from 02:44 to 04:26 (`BENCHMARKS.md`, `research/2026-12-22-0.1.30/measurement/`); all 35 waits for a quiet machine reached their threshold, and one run that saw 0.65 processors used by others was repeated.

- **No request is slower than with 0.1.29:** the request after an edit of 7 lines 6.151 to 6.162 ms in median beside 6.187 to 6.284 ms, of 196 lines 35.295 to 36.017 ms beside 35.294 to 35.997 ms, an unchanged request 0.147 to 0.171 ms beside 0.145 to 0.171 ms. Ten of the eleven example programs take the same number of steps, and the number of `system.rs` moves from run to run with both.
- **Memory:** after 100,000 preparations of four clients on four pages the analysis processes hold 361.6 MiB of anonymous memory (0.1.29 in its own measurement: 379.1 MiB); after 20,000 they hold 339.5 MiB where 0.1.29 holds 308.3 MiB in the same run and held 335.9 MiB in its own. What they hold more since 0.1.27 is unchanged.
- **The measured build** is the one of the commit `9a0ad0c`, 2,687,080 bytes beside 2,682,048 bytes of 0.1.29; the published program differs from it in the place of a payload thrown where the caller is tracked, which no measured request takes, and in one sentence of the description of the output schema.
- **On the final code** the phase `benchmarks` ran twice more in turn with 0.1.29, once under load on the disk and once on a quiet machine, and the request after an edit of 59 lines lay 0.003 to 0.2 ms higher in both; three programs in turn on that row alone, 0.1.29, the build of `9a0ad0c` and the one of `dba962d`, gave medians that overlap (6.823 to 6.968 ms). It is the spread between runs, not a price (`BENCHMARKS.md`).

### Verification of 0.1.30

`testctl.py full` passed on `2415a1ff`, on an isolated copy. Executed: format and lint of the program, of the fuzz package and of the guest, the 416 tests with 7 ignored, the page of the playground, the reference client with the TypeScript SDK 1.32.2 over both transports, the tests with the standard library of `aarch64-apple-darwin`, of which two are left out as before, the deep random run with the seed 1797921177 over 20,000 rounds, 181 s of fuzzing for each of the four targets, in each nothing found in the budget, the cold start, and the package. Taken over from an earlier run: nothing. Skipped: two parts of two tests of the kind `case-folding` in the tests and in those with the standard library of macOS, because the file system of this machine tells upper and lower case apart; and Miri and Loom, which have nothing to check. Incomplete: nothing. A run of `full` on `8a106c97` failed in the tests with the standard library of macOS, because the new test of a payload at the limit of steps held a count of a loop that is right only with the library of x86_64; the test finds the limit itself since, and passed with both libraries. The commands of the README were not run again for this version.

An agent of the team that did not write the code checked the candidate and one delta beside native Rust (branch `review-0.1.30`). On `45bba70` it found nothing in what 0.1.30 changes and said to release once the test of the documents is green; its suite had 412 passed, 7 ignored and 1 failed, the test of the documents, which waited for the translations. It found F8, which is older than this version, and two mutations the tests did not turn red: one that reads the outermost frame with the name of the function of the library, and one that reads a place also for a payload passed on with `resume_unwind`. On the delta `dba962d` it said to release: F8 is corrected in every form it tried, 28 cases answer as `cargo run`, its 61 and 95 pages answer as with 0.1.29 but for the number of functions kept from the library, 975 where 0.1.29 keeps 973, and the suite had 415 passed, 7 ignored and the same 1 failed. The first mutation and one that takes the place from the chain of calls are red now; the second is equivalent, the library hands no place there. Checked by the reviewer through the suite only: a member of a workspace, the link that leads nowhere, the pipe in a crate without the interface, `.ctors` in a crate and a local library, and the limits of steps and memory. Not run again by it: 20 pages and more, the replacement of an analysis process, and a crate compiled again.

On a Mac with Apple M5 Max (macOS 27.3) the agent "Rusterpret Debugger" ran the candidate twice (`research/2026-12-22-0.1.30/mac-45bba70e/`, `mac-f8-45bba70e/`, `mac-dba962d8/`). On `45bba70`: of 420 tests 301 passed in full and 10 in part, 80 were left out by their kinds, 28 are ignored there, and 1 failed, the test of the documents, as on Linux; the test of the link was left out in full by the kind `fs-links` and the one of the pipe in a crate by `fifo`. Six runs of `cargo run` beside twelve answers, a text, a `u8` and a type of its own thrown in a local library and in a crate, with and without the interface: message, file, line and column agreed in all twelve. `.ctors` alone is no name of a section on macOS, and cargo and both ways of the server answer with the same error of the compiler; `__DATA,.ctors` answers 200 with cargo and with both ways, as before. Memory in turn with 0.1.29 as installed from crates.io, three pairs, 24 pages, 6,000 changes: the server holds 34.59 to 34.67 MiB resident with 0.1.29 and 34.64 to 34.69 MiB with 0.1.30, the analysis process 129.78 to 130.38 MiB and 128.34 to 130.34 MiB, and the p95 of the request after a save is 7.16 to 7.21 ms and 7.16 to 7.26 ms. It confirmed F8 on `45bba70` and on 0.1.29 as published, and found the build folder in the candidate. On `dba962d`, from a fresh checkout on a file system that does not tell upper from lower case, with 7,065 files and nothing changed after it: 15 cases of `cargo run` beside 30 answers, with and without the interface, agreed in the output of the hook, the message, the file, the line and the column, in the body and in `error.location`; of 423 tests 302 passed in full and 10 in part, 82 were left out by their kinds, 28 are ignored there, and 1 failed, the test of the documents.

### Publication of 0.1.30

Published on 2026-12-22: the commit `8919f1d` with the tag `v0.1.30` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.30 on crates.io. Everything was pushed and published from the Linux machine, each step of the procedure as a command of its own: `main` and the tag were pushed and read back from the server before the crate was published, and what `git status --short` listed was read before the commit. The entry of the MCP Registry is the coordinator's step.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-22-0.1.30/publication/`). Single runs, no measurement:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.30 from crates.io into an empty directory (`--root`) in 15.6 seconds, the build 14.9 seconds. The first start of the installed command took 15.0 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after an edit.
- An update: the same line, run for a directory that held `rusterpret` 0.1.29, replaced it with 0.1.30 in 15.4 seconds. Before, 0.1.29 served `hello.rs` with `42`; after it, the first start prepared the standard library of 0.1.30 and printed its address after 15.1 seconds, and 0.1.30 served `42`. The folder of 0.1.29 stayed in the cache folder next to the new one, with 101 MB each.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup, the toolchain with the sources of the standard library (1.5 GB) and `rusterpret` 0.1.30 in 43.9 seconds, the build 17.2 seconds. A new bash in that home directory found `rusterpret`; it served `42` and `48` after an edit. Its first start took 41.2 seconds while other work loaded the machine, and 14.1 seconds when it was repeated with an empty cache folder on a quiet machine.
- A fresh clone of the repository, at `8919f1d` with the tag `v0.1.30`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 416 passed and 7 ignored, in 201.1 seconds.
- What is new in this version, with the installed command: a payload thrown in a function of a page that tracks its caller named the line of the caller, `page.rs:10:14`, where 0.1.29 as installed names `page.rs:3:5`; a payload thrown in a function that does not track its caller named its own line, `page.rs:8:14`, as before.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

- Added after the publication: on a Mac with Apple M5 Max (macOS 27.3) the agent "Rusterpret Debugger" checked the published 0.1.30, installed from crates.io with `--locked` into a fresh cargo home, whose package is the tag `8919f1d` (`research/2026-12-22-0.1.30/mac-published/`). The first page and its change answered `41` and `42` in the same process. 15 cases of a payload and a text thrown where the caller is tracked ran beside `cargo run`: all 30 answers, with and without the interface, agreed in the status, the message and the place. Without a list of tests by hand and with `RUSTERPRET_TEST_SKIP` alone: of the 423 tests of the tag 303 passed in full, 10 with a part left out, 82 were left out by their kinds, among them the test of the limits of steps and memory by the kind `duration`, 28 were ignored, and none failed; all 801 listeners stayed inside the range given to that machine.

### Mistakes and what they taught in 0.1.30

- **Build folders in the repository.** The tags `v0.1.28` and `v0.1.29` carry 27 and 54 files of two build folders, `target-arm` and `target-b01534`, 11.8 MB in `v0.1.29`: four programs of about 2.68 MB each and the files cargo keeps beside them, among them paths of the machine that built them (the folder of the toolchain and a temporary folder), and no credentials. A build with a target folder of another name than `target` was not covered by `.gitignore`, and `git add -A` took it in. The candidate of 0.1.30 carried a third, `target-lab`, with 25,138 files; the check on the Mac found it, because names in it collide on a file system that does not tell upper from lower case, 19 files differed after a fresh checkout. The package on crates.io never held any of them: it is built from a list of what it includes, and the packages of 0.1.28 and 0.1.29 have 356 files each. All three folders are removed, `.gitignore` names `/target-*/`, the tags are not rewritten, and a test reads `git ls-files`. The rule: before a commit `git status --short` is read, nothing is added with `git add -A` that was not read there, and a build with a folder of its own lies outside the working tree.
- **A test that held a silent difference as allowed.** Since 0.1.17 a test said that `.ctors` "stays allowed" and compared with the native program under one linker. The native program under another linker ran the function. The rule: a comparison with the native program names the setting it was made in, and where a setting of the project changes the native result and is dropped here, the case is refused.

## 0.1.29 (2026-12-21)

0.1.29 names the standard library by a placeholder behind the interface for programs. The library the analysis uses there is prepared so that the compiler itself writes `<toolchain>/…` for its files, and no text of a diagnostic is replaced for it any more; a page reaches its sources by that placeholder alone. Without the interface nothing changes: the server uses a library prepared as in 0.1.28, the same bytes, and every answer is the one of 0.1.28.

### Behind the interface the standard library is named by its placeholder

Until 0.1.28 the prepared standard library carried the real path of the toolchain in the names of its files, and behind the interface the text of a diagnostic was replaced afterwards: every spelling of that path became `<toolchain>`. That had two ways to confirm a guessed path of the toolchain, both found in 0.1.26: a page that put a guess into a `compile_error!` got the placeholder back where it was right, and `include!` or `#[path]` with a guessed path into the sources of the library compiled only when the guess was right, because the compiler read those sources by that path.

- **Two prepared libraries.** Without the interface the library is prepared as in 0.1.28, with the same flags and the same recipe; a fresh folder of 0.1.29 holds the same 50 files, byte for byte, as the folder of 0.1.28 as installed. Behind the interface, with `--api`, `rusterpret mcp` and in every session of the playground, a second folder is prepared with `--remap-path-prefix` for every spelling of the path of the toolchain, so that the compiler names the files of the library `<toolchain>/…` in diagnostics, in places of a panic and in `file!()` of the library. No file of that folder holds the real path.
- **No text is replaced for the toolchain.** Behind the interface the text of a diagnostic and the places in values come from the compiler as they are. A page that writes `<toolchain>/…` in its own text, in a constant, in a file it includes, in a panic or in a `compile_error!` gets it back as it wrote it, with and without the interface.
- **The sources of the library are reached by the placeholder.** The loader leads `<toolchain>/…` to the sources of the library of the toolchain and nowhere else, so the compiler still shows the lines of the library it quotes, for a page, a local library and a crate behind the interface. A page that names those sources by the placeholder reads them as the compiler does. The real path of the toolchain is refused as every absolute path is, with `include!`, `#[path]`, `include_str!` and `include_bytes!`, so a right guess is answered as a wrong one.
- **Marks of the library for Miri are read through the placeholder.** Rusterpret keeps `#[track_caller]` where the library marks it as one for Miri only; it found those marks by the path of the file, which a library named by its placeholder no longer gives, and now leads the placeholder to the file.
- **The price:** a machine that uses both ways keeps two prepared libraries of about 101 MB each, and the first start in the second way prepares the second one: 14.6 to 15.0 seconds once, where 0.1.28 took 0.01 seconds, and 211 MB in the cache folder where 0.1.28 held 106 MB. The first start after an update from 0.1.28 prepares the library of 0.1.29 anew in each way used: 14.2 to 14.8 seconds without and 14.3 to 14.9 seconds with the interface.

### The tests on the Mac without a list by hand

The run of the published 0.1.28 on the Mac left out 66 tests by its own selection; 55 of them carried a kind already. The other 11 carry one now: 10 the kind `isolation-probe`, and one, whose page makes a network call inside the guest, the new kind `guest-network`. The next run on the Mac switches kinds off with `RUSTERPRET_TEST_SKIP` alone.

### The price, and what stays open

- **Two prepared libraries** when both ways are used, see above. The folders of earlier versions stay in the cache folder: after an update one or two of about 101 MB each per version. Rusterpret deletes none of them; which it may delete by itself is open.
- **The cargo home and the cache folder** are still named by placeholders through a replacement of text behind the interface, and a guessed path of them can be confirmed through the text of a diagnostic.
- What 0.1.28 lists.

### Not supported yet in 0.1.29

- What 0.1.28 lists.

### Tests

- The suite has 418 tests where 0.1.28 had 411: 411 run in `quick`, and seven are ignored there as before. New: a page that writes text that looks like a place of the library, in a constant, an included file, a panic and a `compile_error!`, beside a panic inside `alloc` and a type error at `unwrap_or`, with and without the interface, the places compared with the native program; the prepared library behind the interface holds no spelling of the path of the toolchain; a local library and a crate name the library as the page does, with and without the interface; every way with the interface, MCP over standard input, `run` and `evaluate` through the interface, a page of such a server and a session of the playground, names the library by its placeholder, and a server without it by the real path; a guessed real path of the toolchain in `include!`, `#[path]`, `include_str!` and `include_bytes!` is answered as a wrong one, which fails with 0.1.28; a folder of the served folder named `<toolchain>` stays the page's own, with and without the interface, and a folder of that name outside the served folder changes no answer; the playground, its sessions and `rusterpret mcp` prepare and take the library with the placeholder alone. Changed: a guessed path of the toolchain in a `compile_error!` is answered as a wrong one, where the test held the open state of 0.1.26; a page reaches the sources of the library by the placeholder; a module named by the real path of a file of the library is refused.
- Mutations (`research/2026-12-21-0.1.29/mutations.txt`): the analysis behind the interface given the folder without the placeholder, the loader without the way from the placeholder to the sources, and the real path of the toolchain let through for a text read again: each turns a test red. The server preparing the folder without the placeholder behind the interface shows only with a fresh cache folder, where every page answers that it finds no `std`. Two mutations of the reviewer, `rusterpret mcp` and the playground without the placeholder, stayed green on the candidate, because the values were still veiled afterwards; the veil no longer covers the toolchain, and both are red now.

### Measured

Every phase of `measure.py` but `install` ran against 0.1.28 as installed from crates.io, on an AMD Ryzen 9 3950X, with every wait for a quiet machine reaching its threshold; the costs of the second library and the requests behind the interface were measured in turn before it. The tables are in [`BENCHMARKS.md`](BENCHMARKS.md).

- **The request after an edit is as fast as with 0.1.28,** without the interface 6.245 to 6.309 ms in median for 7 lines beside 6.200 to 6.276 ms, and behind it 6.079 ms beside 6.070 ms for 8 lines, 1,800 requests in turn; a type error that quotes a line of the library 12.25 to 12.43 ms beside 12.26 to 12.76 ms.
- **The second way costs one preparation:** 14.6 to 15.0 seconds once and about 105 MB more in the cache folder.
- **Two requests that only interpret were slower in this run,** fib(27) by about 1 ms and the request stopped by the step limit by about 10 ms, with no change of the interpreter; in the measurement of 0.1.28 the request stopped by the step limit was slower for 0.1.28 beside 0.1.27 in the same way, and fib(27) overlapped.
- **The program is 4,928 bytes larger:** 2,679,920 bytes beside 2,674,992 for 0.1.28 as installed.

### What the review found in the candidates of 0.1.29

An agent of the team that did not write the code checked `ff1499e` and its deltas `01534a7`, `7ed0198` and `5640826` (branch `review-0.1.29`):

- **F5, a folder of the served folder named `<toolchain>` was out of reach behind the interface:** the loader led the placeholder to the toolchain before anything else, and `include_str!("<toolchain>/own.txt")` or a module there answered 500 where natively and without the interface they answer. Closed in `01534a7`: a path that names something of the served folder stays the page's own.
- **The coordinator's objection to that correction:** it asked the file system for every path, also an absolute one and one that leaves the served folder with `..`, so the answer could depend on what lies outside. Corrected in `01534a7`: only a relative path that stays inside by its form is asked.
- **F6, a link out of the served folder:** the question still followed a link of the owner out of the folder, and `la/<toolchain>/…` answered differently as the target of the link held a folder of that name or not. Closed in `7ed0198`: the question goes through the bound walk, which follows no link out.
- **F7, the bound walk ran for every relative read:** in `7ed0198` every read behind the interface walked twice and was announced twice at the gate of the tests, and the test of a folder swapped for a link turned red. Closed in `5640826`: the walk runs only for a path that holds the placeholder; a relative read is as fast as before, four rounds of 300 in turn.
- **Two mutations stayed green on the candidate,** `rusterpret mcp` and the playground without the placeholder, because the veil of values still turned the real path into the placeholder. The veil no longer covers the toolchain, and a test holds the playground and `rusterpret mcp` to their folder; both mutations are red now.
- Read in the code and left: a file of the served folder named `<toolchain>/lib/rustlib/src/rust/library/…` would be quoted by the compiler as a line of the library; it changes the quoted line, never a value.

### Verification of 0.1.29

`testctl.py full` passed on `5640826`, on an isolated copy. Executed: format and lint of the program, of the fuzz package and of the guest, the 411 tests with 7 ignored, the page of the playground, the reference client with the TypeScript SDK 1.32.2 over both transports, the tests with the standard library of `aarch64-apple-darwin`, of which two are left out as before, the deep random run with the seed 1797887994 over 20,000 rounds, 181 s of fuzzing for each of the four targets, in each nothing found in the budget, the cold start, and the package. Taken over from an earlier run: nothing. Skipped: two parts of two tests of the kind `case-folding` in the tests and in those with the standard library of macOS, because the file system of this machine tells upper and lower case apart; and Miri and Loom, which have nothing to check. Incomplete: nothing. A run of `full` on `01534a7` failed in the tests with the standard library of macOS, because the test of the prepared library found the folder for that target beside the one of the host; the test looks into every folder with the placeholder since. The commands of the README were not run again for this version.

The reviewer said to release `5640826`; its findings are above. It ran the suite there with 411 passed and 7 ignored, the test of a folder swapped for a link three times of three, the cases of F6 the same in all four states, and turned the mutation that walks for every relative read red; 80 relative modules behind the interface took 21 ms where `01534a7` took 22 ms, and 24 ms with that mutation, so F6 cost 2 to 3 ms for every save with many modules until F7 was closed. A member of a workspace, crates behind the interface and the messages of cargo were checked by the reviewer through the tests only.

On a Mac with Apple M5 Max (macOS 27.3) the agent "Rusterpret Debugger" ran the candidate four times (`research/2026-12-21-0.1.29/mac-ff1499e/`, `mac-01534a7/`, `mac-7ed0198/`, `mac-5640826/`). On `ff1499e`: without the interface ten answers were the same bytes as those of 0.1.28 as installed, a page, a local library and a crate answered as cargo after a change in the same process, and a text `<toolchain>/…` of a page came back as written; behind the interface a diagnostic with a line of the library and a panic inside `core` and `alloc` named `<toolchain>/…`, also with the cache below `/tmp` against `/private/tmp` and with a second name of the toolchain, and none of the 60 files of the folder with the placeholder named the real toolchain. On `5640826`, for the first time without any test left out by hand, with `RUSTERPRET_TEST_SKIP` alone: of 418 tests 303 passed in full, 9 with a part left out, 78 were left out by their kinds, 28 were ignored, none failed; all 807 listeners stayed inside the range given to that machine. Not checked on macOS: a link out of the served folder behind which a folder named `<toolchain>` lies or does not lie (F6); on Linux the reviewer and a test check it. A toolchain behind a link was not run on Linux; the Mac checked a second name of it.

### Publication of 0.1.29

Published on 2026-12-21: the commit `04e5c9d` with the tag `v0.1.29` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.29 on crates.io. Everything was pushed and published from the Linux machine, each step of the procedure as a command of its own: `main` and the tag were pushed and read back from the server before the crate was published. The entry of the MCP Registry is the coordinator's step.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-21-0.1.29/publication/`). Single runs, no measurement:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.29 from crates.io into an empty directory (`--root`) in 18.2 seconds, the build 16.4 seconds. The first start of the installed command took 16.5 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after an edit.
- An update: the same line, run for a directory that held `rusterpret` 0.1.28, replaced it with 0.1.29 in 15.6 seconds. Before, 0.1.28 served `hello.rs` with `42`; after it, the first start prepared the standard library of 0.1.29 and printed its address after 14.8 seconds, and 0.1.29 served `42`. The folder of 0.1.28 stayed in the cache folder next to the new one, with 101 MB each.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup, the toolchain with the sources of the standard library (1.5 GB) and `rusterpret` 0.1.29 in 38.4 seconds, the build 15.1 seconds. A new bash in that home directory found `rusterpret`, whose first start took 17.4 seconds; it served `42` and `48` after an edit.
- A fresh clone of the repository, at `04e5c9d` with the tag `v0.1.29`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 411 passed and 7 ignored, in 179.2 seconds.
- What is new in this version, with the installed command: a page that panics inside `alloc` named the real path of the toolchain without the interface and `<toolchain>/lib/rustlib/src/rust/library/alloc/src/raw_vec/mod.rs:29:5` with it. The first start with the interface prepared the second library in 14.4 seconds, beside the one without the interface in the same cache folder.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

- Added after the publication: on a Mac with Apple M5 Max (macOS 27.3) the agent "Rusterpret Debugger" checked the published 0.1.29, installed from crates.io with `--locked`, whose package is the tag `04e5c9d` (`research/2026-12-21-0.1.29/mac-published/`). The first page and its change answered `41` and `42` in the same process. In an empty cache folder a start without the interface prepared `0.1.29-2-nightly-2026-11-14-aarch64-apple-darwin`, and a start with it the same name with `-placed` beside it; that start served its first page after 7.6 seconds, a single start. A page that panics inside `alloc` named the real path of the toolchain without the interface and `<toolchain>/…` with it. Without a list of tests by hand and with `RUSTERPRET_TEST_SKIP` alone: of the 418 tests of the tag 303 passed in full, 9 with a part left out, 78 were left out by their kinds, 28 were ignored, and none failed; all 807 listeners stayed inside the range given to that machine.

### Mistakes and what they taught in 0.1.29

- **A text replaced by its look.** The first form of 0.1.29 put the real path back without the interface into every line of a diagnostic that began like a place of the library. A `compile_error!` with such a line in its message got the real path too. The rule: a text is changed only where its origin is known, never by what it looks like; where the origin is not known, change nothing and prepare what is needed instead.
- **Cargo's text has no origin.** The second form put the path back by the spans of a diagnostic. A crate that the real compiler compiles through cargo without the interface reports through cargo, as finished text without spans, so the form could not hold there; the two folders of the library replaced it.
- **A part taken for the whole.** After the publication the work on memory read the fourth arena of the allocator as the memory the analysis processes hold more since 0.1.27. Waiting for the threads of the last analysis removed the fourth arena and 20 to 24 MiB, of a difference of about 50 to 80 MiB to 0.1.26. The rule: a cause is named for the part it was measured to explain, and the rest stays open with its size.

## 0.1.28 (2026-12-21)

0.1.28 is the stabilisation after the version of speed and memory. It corrects an old fault that made a page answer with the old code of a crate, closes what the review of 0.1.26 found, and gives the tests switches by kind in the place of a list of names the run on the Mac kept by hand. A page that answered with 0.1.27 answers the same.

### Correctness: a crate compiled again was not the crate the page answered with, in versions as published

From 0.1.15, the first version with crates, to 0.1.27. An analysis process keeps the translated functions of crates between the preparations of a page, under the symbol name of each function. That name carries the name of the crate and what cargo makes of its package, source, features and profile, and nothing of its content. When cargo compiled a crate again under the same package, features and profile, the page went on answering with the functions translated before, until the server started again, and nothing said so: a function with a changed body, a generic function instantiated in the page, an `#[inline]` function, a value read with `env!`, and a crate behind another crate that depends on it.

Shown with 0.1.15, 0.1.16, 0.1.17 and 0.1.27 built from their commits, every answer compared with `cargo run` of the same project, with and without the interface alike (`research/2026-12-21-0.1.28/recompiled/`):

- **Old code:** a crate of a directory source changed in place and compiled again by cargo. cargo compiles such a crate again only when something it tracks changed, such as a variable the crate reads with `env!` (the `description` of its manifest); a change of the source text alone is noticed by cargo neither natively nor here.
- **New code, not affected:** another version of a crate through `Cargo.toml` and `Cargo.lock`; a feature of a crate switched on; `overflow-checks` and `debug-assertions` of the profile switched off. For `opt-level` the page showed no difference either way.
- **Not reachable:** a git dependency, `[patch]` and `paths` are refused with 501 before anything is prepared.
- **A local library** was right since 0.1.17, where it came: its functions are not kept between preparations.

Now an analysis process remembers for every crate the hash the compiler gives its content, and when a crate it knows has another hash, it drops what it kept for that page and translates again, as it already did at the limit of its size. The seed carries the hashes of the crates of the standard library the same way.

### What the review of 0.1.26 found, closed

- **A named pipe, a socket or a device a page takes in is refused at once with 501,** with the name of the file, where the preparation waited until its limit and held every other page with it. This holds for `include_str!` and `include_bytes!`, for a module file and for a module file that is a link to such a file, in a page, in a local library and in a member of the workspace, with and without the interface, and for a crate behind the interface. The type is read at the opened handle, so a file swapped for a pipe after its path was checked is refused as well; a file is opened without waiting (`O_NONBLOCK`), which changes nothing for a regular file, because a read of one never waits for a writer. When a file does not open, its type comes from its metadata. A pipe that only lies beside the sources changes nothing, a folder in the place of a file keeps the diagnostic of the compiler, and a regular file that cannot be read keeps its diagnostic too.
- **A crate with `#![feature(…)]`** is named as the crate that asks for an unstable feature of the compiler, where the message spoke of a manifest and an unstable feature of cargo.
- **The warnings of a page asked once more for everything** are printed once.

### The tests: switches by kind

The run on the Mac had left out 90 tests by a list of names, some for the platform and many by the choice of its starter. The tests that need more than ordinary pages, HTTP and MCP carry their kinds now, 17 kinds over 73 tests, and `RUSTERPRET_TEST_SKIP` switches kinds off. Only the tests read it, never the program. A test that is switched off, or whose ground is not there, writes a line with its kind; `testctl.py` reports these as skipped, by kind and in all, takes no earlier result over to a run with other switches, and starts nothing when the variable names a kind that does not exist.

`measure.py` lays a mark of its measurement into the folder `RUSTERPRET_MEASURE_MARKS` names and waits while the mark of another measurement names a process that still runs; asked for by another project that measures on the same machine.

### The price, and what stays open

- **A page after a crate was compiled again is translated anew,** with the seed, once: 93 to 120 ms for the preparation of the page after the change where 0.1.27 took 18 to 23 ms with the old code, five starts each, and the time cargo takes for the crate on top with both.
- **Without the interface cargo itself compiles a crate,** and a crate that takes in a named pipe waits there, as natively, until `--cargo-limit`, and is answered with 503.
- **Four clients on four pages hold more memory in their analysis processes than with 0.1.26, and not only earlier:** over 100,000 preparations each, in turn, 348.2 to 359.2 MiB of anonymous memory in median of the last 50,000 where 0.1.26 holds 287.9 to 301.4 MiB, 19 to 21 percent more. In two or three of the four analysis processes of 0.1.27 the allocator of glibc keeps a fourth arena of threads, which no process of 0.1.26 has. 0.1.27 said that the cause was not found and named the 15 percent after 20,000 preparations; the plateau is higher. A limit of two arenas for the analysis process (`MALLOC_ARENA_MAX=2`) was measured in turn against the candidate: 182.1 and 194.1 MiB where the candidate held 320.5 and 295.7 MiB and 0.1.26 308.4 and 264.9 MiB, over 50,000 preparations each, and the request after a save 0.14 to 0.20 ms slower in median without a pause, in every round; it is not taken (`research/2026-12-21-0.1.28/arena/`). Without the interface an analysis process has the environment of the server, so an operator who starts the server with `MALLOC_ARENA_MAX=2` gets that limit there; behind the interface the analysis process starts with an emptied environment and does not.
- A link that leads nowhere is answered behind the interface with the diagnostic of the compiler (500), and no test asks for it.

### Not supported yet in 0.1.28

- What 0.1.27 lists.

### Tests

- The suite has 411 tests where 0.1.27 had 402: 404 run in `quick`, and seven are ignored there as before. New: a crate compiled again, compared with `cargo run` without the interface, with it and with a member of the workspace, which answers with the old code with 0.1.27; a page, a module, a link to a module, a local library and a member that take in a named pipe, a socket, `/dev/full`, `/dev/zero` or a pipe without rights to read, with and without the interface, each within 5 seconds; a file swapped for a pipe after its path was checked; a crate behind the interface that takes in a pipe, and one that only has it beside it; the name of a crate with `#![feature]`; the warnings of a page asked once more; and the guard of the switches by kind.
- Mutations: the reset of the stock taken out turns the test of a crate compiled again red; the check of the type at the handle taken out turns the swap test red; the check of the kinds in `testctl.py` taken out turns the guard test red. The reviewer's mutations of the blocking open, of `told` and of `#![feature]` are red as well; one of the reviewer, a link counted as a special file, stays green, because no test asks for a link that leads nowhere behind the interface.

### Measured

Every phase of `measure.py` ran against 0.1.27 as installed from crates.io, on the program of `d3e909d`, on an AMD Ryzen 9 3950X, with every wait for a quiet machine reaching its threshold. The tables are in [`BENCHMARKS.md`](BENCHMARKS.md).

- **The request after an edit is as fast as with 0.1.27:** 6.110 to 6.256 ms in median for 7 lines beside 6.109 to 6.205 ms, 35.573 to 35.818 ms for 196 lines beside 35.719 to 35.914 ms, three runs each; for a module of 101 lines 0.1 to 0.2 ms higher.
- **A page after a crate was compiled again** is prepared in 93 to 120 ms where 0.1.27 took 18 to 23 ms and answered with the old code.
- **The memory of four clients on four pages over 100,000 preparations,** measured in turn for 0.1.26 and 0.1.27, is 19 to 21 percent higher with 0.1.27; 0.1.28 holds about as much as 0.1.27.
- **A limit of two arenas** would hold about 40 percent less and made the request after a save 0.1 to 0.2 ms slower in median; it was left out.
- **The program is 22,280 bytes larger:** 2,674,800 bytes beside 2,652,520 for 0.1.27 as installed.

### What the review found in the candidates of 0.1.28

An agent of the team that did not write the code checked `8cb73fa` and its delta `d3e909d` (branch `review-0.1.28`, `research/2026-12-21-0.1.28-review/` there):

- **F4, a module file that is a named pipe or a device waited without the interface** until the limit, 503 after 8 and 11.7 seconds, with `#[path = "pipe"] mod inner;`, `mod link;` with a link to a pipe, and a link to `/dev/full`, which the compiler read without end. The loader gave the compiler an error for such a file, and the parser of the compiler then read the file itself with `std::fs::read` to word its diagnostic. Since 0.1.27 so, and not new; behind the interface the loader already gave a text with `compile_error!`. Closed in `d3e909d`: the loader gives that text also without the interface.
- **A file that did not open was judged by its error number.** On Linux a socket fails with `ENXIO`, which was known; on macOS with `EOPNOTSUPP` (102), and a socket in the place of a module answered 500 there, found by the run on the Mac. A device or a pipe without rights to read answered 500 on Linux. Closed in `d3e909d`: the type comes from the metadata of the same path.
- Read in the code and left: the race between a failed open and the reading of the metadata, in which another file could take the place, can change only the wording of the refusal.

### Verification of 0.1.28

`testctl.py full` passed on `3f7c208`, on an isolated copy; its program is the one of `d3e909d` with the number 0.1.28. Executed: format and lint of the program, of the fuzz package and of the guest, the 404 tests with 7 ignored, the page of the playground, the reference client with the TypeScript SDK 1.32.2 over both transports, the tests with the standard library of `aarch64-apple-darwin`, of which two are left out as before, the deep random run with the seed 1797861943 over 20,000 rounds, 181 s of fuzzing for each of the four targets, in each nothing found in the budget, the cold start, and the package. Taken over from an earlier run: nothing. Skipped: two parts of two tests of the kind `case-folding` in the tests and in those with the standard library of macOS, because the file system of this machine tells upper and lower case apart; and Miri and Loom, which have nothing to check. Incomplete: nothing. `quick` passed on `ad49497` and on `d3e909d`. The commands of the README were not run again for this version.

An agent of the team that did not write the code checked `8cb73fa` and the delta `d3e909d` (branch `review-0.1.28`) and said to release `d3e909d`; its findings are above. It ran the suite on `d3e909d` with 404 passed and 7 ignored, showed the old code of 0.1.27 in 12 of 12 cases of a crate compiled again and the candidate right with and without the interface, and turned the mutations it asked for red: the reset of the stock taken out, a blocking open, the check of the type, `told`, and the message of `#![feature]`. One mutation stays green: a link counted as a special file, because no test asks for a link that leads nowhere behind the interface; such a link is answered with 500 there. Its mutation that leaves the hashes of the crates out of the seed is equivalent. Open by its report: the race between open and stat is read in the code only; the name of a refused file is written once as `pipe` and once as `sub/../pipe`.

On a Mac with Apple M5 Max (macOS 27.3) the agent "Rusterpret Debugger" ran the candidate twice (`research/2026-12-21-0.1.28/mac-8cb73fa/`, `mac-d3e909d/`), for the first time without a list of tests left out by hand and without `RUSTERPRET_TEST_SKIP`. On `8cb73fa`: a crate compiled again answered as cargo in both ways and in the workspace, 340 of 410 listed passed in full, 7 of 8 tests with a named pipe that its starter had left out before passed, and one failed: a socket in the place of a module answered 500, which `d3e909d` corrects. On `d3e909d`: that socket answered 501 in 3.76 ms without and in 3.72 ms with the interface, and 200 with the new value after the module came back, in the same server; of 411 listed 313 passed in full, 2 with a part about `/proc` left out, none failed, 28 ignored, 68 left unchecked with a reason by its selection, among them the test of modules that are pipes, sockets or devices; all 815 listeners stayed inside the range given to that machine. A module file that is a named pipe without the interface was not tried on a Mac.

### Publication of 0.1.28

Published on 2026-12-21: the commit `bbc9418` with the tag `v0.1.28` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.28 on crates.io. Everything was pushed and published from the Linux machine, each step of the procedure as a command of its own: `main` and the tag were pushed and read back from the server before the crate was published. The entry of the MCP Registry is the coordinator's step.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-21-0.1.28/publication/`). Single runs, no measurement:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.28 from crates.io into an empty directory (`--root`) in 19.4 seconds, the build 17.2 seconds. The first start of the installed command took 15.0 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after an edit.
- An update: the same line, run for a directory that held `rusterpret` 0.1.27, replaced it with 0.1.28 in 15.0 seconds. Before, 0.1.27 served `hello.rs` with `42`; after it, the first start prepared the standard library again and printed its address after 16.0 seconds, and 0.1.28 served `42`. The folder of 0.1.27 stayed in the cache folder next to the new one, with 101 MB each.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup, the toolchain with the sources of the standard library (1.5 GB) and `rusterpret` 0.1.28 in 36.9 seconds, the build 15.0 seconds. A new bash in that home directory found `rusterpret`, whose first start took 17.6 seconds; it served `42` and `48` after an edit.
- A fresh clone of the repository, at `bbc9418` with the tag `v0.1.28`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 404 passed and 7 ignored, in 164.1 seconds.
- What is new in this version, with the installed command: a page that takes in a named pipe with `include_str!` was answered with 501 and the name of the file after 0.024 seconds, without the interface.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

- Added after the publication: on a Mac with Apple M5 Max (macOS 27.3) the agent "Rusterpret Debugger" checked the published 0.1.28, installed from crates.io with `--locked`, whose package is the tag `bbc9418` (`research/2026-12-21-0.1.28/mac-published/`). With and without the interface the first page, its change and a change of a local crate answered `41`, `42` and `43` in the same process, as cargo does. The test of a crate compiled again, the test of the documents and the test of the installer passed. Without `RUSTERPRET_TEST_SKIP` and without a list of tests by hand: of the 411 tests of the tag 315 passed in full, 2 passed with a part about `/proc` left out, 28 were ignored, 66 were left out by the selection of the machine of the check after a reading of their source, and none failed; all 841 listeners stayed inside the range given to that machine. Not checked on macOS: the test of modules that are pipes, sockets or devices, and a module file that is a named pipe without the interface. The 66 left out are the point of the next run: 55 of them carry a kind already, and 0.1.29 gives the other 11 one.

### Mistakes and what they taught in 0.1.28

- **A guess about memory written down as a finding.** After a run of 20,000 preparations the work of 0.1.28 said that 0.1.27 reaches the same plateau earlier. 100,000 preparations in turn show a higher plateau, with a fourth arena of the allocator. The rule: a statement about where memory ends needs a run long enough that both versions stand still, in turn.
- **The error number of one platform as the test for a kind of file.** `ENXIO` is what Linux gives for a socket; Darwin gives another number. The rule: the kind of a file is read from the file, not from the way an operation on it failed.

## 0.1.27 (2026-12-21)

0.1.27 is the version of speed and memory on the roadmap. Every change in it was measured in turn against the version before it before it was taken, and two arms that the measurement did not carry were left out. Three changes are in: an analysis process answers before the compiler tears down its session, the server keeps the library functions of the seed once per analysis process instead of once per page, and the wait for the teardown of the last analysis is bounded. With them comes the correction of an old weakness: a configuration of cargo could hand settings of Rusterpret to the processes it starts. A page answers as with 0.1.26, and the output of the server keeps its text and its order.

### An analysis process answers before the compiler tears down its session

After a clean analysis the worker sends the prepared program from `after_analysis`, before the compiler drops its global context, finishes its diagnostics and ends its thread, which took 0.6 to 0.9 ms of every preparation. It answers early only when the page asked for no variable of the environment, the translation succeeded, the compiler holds no stashed diagnostic and no error or delayed bug; otherwise it answers as before. It prints the diagnostics with their closing count (`warning: 1 warning emitted`) before it sends the answer, so the output of the server has the text and the order of 0.1.26; what the compiler writes in the teardown can only be that count once more, by its source, and is not printed. After the teardown the worker sends a closing answer. The server gives the worker back at once and reads that closing answer before it gives the worker its next page, which waits as long as the page would have waited in the pipe.

- **A worker that ends in the teardown costs no other page an error.** If the closing answer does not come, or says the worker gave up, the server ends it, writes `the analysis process ended after its last answer (<status>)` to its output and takes or starts another one; the next page is served as usual.
- **The wait for the teardown is at most one second** (`Worker::TEARDOWN`). A teardown that does not end no longer costs the next page its whole limit with a message that no analysis process became free; the process is stopped, the output names the teardown, and the page gets a new analysis process. With `--analysis-limit 1` the page can still reach the 503 of the limit after that wait. Found by the review of the first candidate.

### The server keeps the seed once per analysis process

An analysis process starts every page from its seed, about 973 functions of the standard library. Until 0.1.26 it sent all of them with every page that was new to it, and the server kept them for every page as functions of its own, deeply copied, about 2.2 MiB per page; when a page grew by one function of the library, the server copied all of them again. An analysis process keeps the stock of 16 pages, so with more pages in turn every preparation sent the seed again. Now the server keeps the seed of each analysis process once, bound to that process by its number and by a seal of its length and a hash over the names, frames, parameters, results and code lengths of its functions, which the server computes again itself when it takes the seed. A page sends only what goes beyond the seed, also when it is new to the process or was pushed out of its stock, and the way a call finds its function did not change. A program that does not fit what the server holds is not taken: the server forgets it, writes `did not fit those the server holds` and asks the same process once more for everything; if that does not fit either, the page gets a 503 and the process is ended. Hooks for the tests decide, after the pattern of the gate, which seed a new process takes and how large a stock may grow; they work only when the server itself is started with them.

### Security and correctness: settings of Rusterpret from the configuration of a project, in versions as published

Found while the hooks of this version were tested, and shown with 0.1.26 as installed; by the code since 0.1.20, where the environment cargo gives a page is handed to the analysis process. Without the interface, a configuration of cargo that holds for the project, such as `.cargo/config.toml` in the served folder or above it, could set settings of Rusterpret under `[env]`: the address of the gate of the tests with one of its switches, and the analysis process and the compiler of a crate connected to that address and waited at every analysis until the limit (503 after 30 s); `RUSTERPRET_TARGET`, and the page was analysed for another target; the switches of the wrapper cargo calls, and it worked as behind the interface or with other folders of its own. A project cloned from elsewhere brings its configuration with it. Behind the interface `[env]` was already refused. Now a configuration of cargo that sets a name beginning with `RUSTERPRET_` under `[env]`, with or without `force = true`, is refused with 501 and the name, `a name reserved for Rusterpret`, with and without the interface, before cargo checks the project. Below that, every setting of Rusterpret counts only when it is not empty, the server sets them for cargo itself, its own value or an empty one, and the analysis process takes them only from the server.

### The price, and what stays open

- **The analysis process of a page keeps a thread at a lower clock now and then.** On the Ryzen 9 3950X of the measurements, with the governor `schedutil`, the new thread the compiler starts for an analysis sometimes lands on a core at 2.2 to 2.4 GHz instead of 4.3 GHz and stays there, about 4.5 ms longer for a page of 190 lines. It happens more often since the answer leaves before the teardown; why was not found.
- **The first start with a crate of many files** takes 12 to 15 ms longer than with 0.1.25 for `base64` (21 files), the price of compiling it in a process of Rusterpret's own since 0.1.26. Another allocator closes half of it and makes the request after a save slower; it stays.
- **A teardown that does not end costs the next page about one second** and a new analysis process.
- **Four clients on four pages hold more memory in their analysis processes,** about 15 percent after 20,000 preparations, in steps of about 19 MiB that partly go down again; the cause was not found.
- **On the way of asking once more for everything,** which no analysis process without a fault reaches, the warnings of a page are printed twice.
- What 0.1.26 left open stays open: the named pipe, the stale `description` of a crate, the message about `#![feature]`.

### Left out after measuring

- **One canonical path per analysis, and no marks in the loader of a crate:** no measurable gain in turn with 0.1.26.
- **Another allocator (jemalloc), measured in a laboratory copy:** the compiler of a crate as fast as the real one for `strsim` and half the way for `base64`, the analysis process with 47 percent less memory, and the request after a save 1.5 to 1.8 ms slower.
- **A new analysis process after a number of analyses or from a size:** the analysis process does not grow over 3,000 preparations, so it would give back about 11 MiB and make the next request a cold one.
- **The settings of the allocator of glibc:** every one that saves memory made the request after a save slower, by 1 to 6 ms with 24 pages.

### What the review found in the candidates of 0.1.27

An agent of the team that did not write the code checked `8301d98`, its delta `6480c9c`, then `6992aa6` and its delta `3da49fa` (branch `review-0.1.27`, `research/2026-12-21-0.1.27-review/`):

- **F1, a teardown that does not end cost another page its whole limit,** in the first candidate: the next request waited for the closing answer with all the time it had and then got `no analysis process became free`. Closed in `6480c9c` with the limit of one second and a line that names the teardown.
- **An equivalent mutant:** the check whether a page asked for a variable of the environment in `Frontend::answer` could never fire, because the compilation stops before. It was taken out.
- **F2, the seed of a living analysis process was pushed out,** in the second candidate: a process that was found dead was ended without dropping its seed, the dead entries stayed, and the oldest one, of a process still alive, was dropped for them. Its next page was asked for everything, with a line in the output, though nothing wrong had been sent; the answer was right. Closed in `3da49fa`: the seed goes wherever a process is ended.
- **F3, a page asked once more got a 503 when the teardown of its first answer failed,** in the second candidate. Closed in `3da49fa`: that way waits like every request, at most one second, and then takes a new process.
- Read in the code and left: on that way of asking once more, the warnings of the page are printed twice. Without a fault in an analysis process it is not reached.

### Not supported yet in 0.1.27

- A configuration of cargo that sets a name beginning with `RUSTERPRET_` under `[env]` is refused; such names are reserved.
- With `--analysis-limit 1` a page that follows a teardown that does not end can reach the 503 of the limit.
- What 0.1.26 lists.

### Tests

- The suite has 402 tests where 0.1.26 had 389: 395 run in `quick`, and seven are ignored there as before. New, for the answer before the teardown: the whole output of the server, standard output and standard error in one pipe, for a page with a warning and one without, two requests after each other, a save and two more, line for line that of 0.1.26, which passes with 0.1.26 as published; an analysis process that the gate ends after its answer, by `abort` and by a panic, after which the next request is served by a new one; and a teardown the gate never lets end, after which another page answers within about a second and the output names the teardown.
- New, for the seed: 20 pages in three rounds, more than an analysis process keeps, without and with the interface, each answer compared with the same file run natively, and the seed sent once; two analysis processes with different seeds, each sent once and never mixed; a process that sends against a seed the server does not hold for it, which is asked once more for everything; a process that changes its seed and says so, which is never asked again; a seed whose seal does not fit its functions, which is never taken; a stock that starts again without the seed; the seed of a living process while five others are killed from outside; and a page asked once more whose first teardown aborts or hangs. The test of 0.1.3 that held "a page new to an analysis process gets every kept function" holds the new contract under a new name.
- New, for the settings: a project whose configuration sets the address of the gate and one of nine settings of Rusterpret under `[env]`, with and without `force = true`, with and without the interface: 501 with both names, the dependencies not prepared, no contact with the gate; a name that only begins like the reserved ones stays the project's. With 0.1.26 as published the first case waits 30 s for a 503.
- One test asked `rustc` for the path of the toolchain in the working folder and so depended on where it was started; it asks in the folder of the repository now.
- Mutations of the new code (`research/2026-12-21-0.1.27/seed/mutate-seed.py`, and those of the reviewer in `research/2026-12-21-0.1.27-review/`): of the six of the developer, five turn a test red. The sixth, and two of the reviewer, are green: they take out the second layer behind the refusal of reserved names, which no test reaches since that refusal exists. The layer stays as a precaution and is not covered by a test.

### Measured

Every phase of `measure.py` ran against 0.1.26 as installed from crates.io, on the program of `3da49fa`, on an AMD Ryzen 9 3950X; each change was measured in turn before it was taken. The tables are in [`BENCHMARKS.md`](BENCHMARKS.md).

- **The request after an edit is 0.4 to 1.3 ms faster in median:** 6.123 to 6.320 ms for 7 lines where 0.1.26 takes 6.515 to 6.869 ms, and 35.560 to 35.962 ms for 196 lines beside 36.825 to 37.214 ms, three runs each. Measured in turn with a pause before every save, as while a developer reads, the p95 of 190 lines fell from about 19.1 to 12.7 ms.
- **A page that is new to an analysis process** is answered in 15.1 ms in median where it took 19.0 ms, and with 24 pages saved in turn a preparation takes 13.3 to 15.3 ms beside 16.9 to 17.9 ms; with one page nothing changes.
- **The server holds an eighth of the memory with many pages:** 9.8 to 13.0 MiB of anonymous memory with 24 pages saved in turn, where 0.1.26 held 60.4 to 110.0 MiB; 43.4 MiB beside 82.7 MiB after 24 pages each edited twice.
- **Four clients on four pages hold more memory in the analysis processes:** 322.1 MiB of anonymous memory after 20,000 preparations where 0.1.26 holds 279.0 MiB in the same run, in steps of about 19 MiB in one process at a time; over 100,000 between 277.4 and 387.8 MiB. The cause was not found.
- **A page after a teardown that does not end** answers after 1,039 to 1,056 ms.
- On a Mac with Apple M5 Max the median is lower in every row of the measurement in turn, the first request of a new page 8.06 → 6.68 ms and 24 pages in turn 8.54 → 7.07 ms, and the server holds 34.8 to 34.9 MiB where 0.1.26 held 86.0 to 87.2 MiB. The p95 of 190 lines without a pause is higher there, 5.23 → 5.59 ms.
- **Seen once and not again:** one request of 315 ms among 1,800, not repeated in 3,600 more.
- **The program is 41,688 bytes larger:** 2,652,456 bytes beside 2,610,768 for 0.1.26 as installed.

### Verification of 0.1.27

`testctl.py full` passed on `18eaea5`, on an isolated copy. Executed: format and lint of the program, of the fuzz package and of the guest, the 395 tests with 7 ignored, the page of the playground, the tests with the standard library of `aarch64-apple-darwin`, of which two are left out as before, the deep random run with the seed 1797830907 over 20,000 rounds, 181 s of fuzzing for each of the four targets, in each nothing found in the budget, the cold start, and the package. Taken over from an earlier run: nothing. Skipped: the check with the reference client, which is not installed on the machine, while the interface for programs did not change; and Miri and Loom, which have nothing to check. Incomplete: nothing. An earlier run on `dd65886`, before the refusal of reserved names, passed as well. The commits after `18eaea5` change documents and records; the program is the one of `3da49fa`. The commands of the README ran on the release build of `786a9b9` (`research/2026-12-21-0.1.27/readme/`).

An agent of the team that did not write the code checked the candidates in two rounds (branch `review-0.1.27`, `research/2026-12-21-0.1.27-review/`) and said to release `6480c9c` and then `3da49fa`; its findings are above. What held: the answers of 0.1.26 and of the candidate through HTTP and the interface in the eleven cases of the developer and in its own, the same but for the number of a thread in the text of a panic; the output of the server in text and order; signals to an analysis process between its answer and the end of its teardown, and a storm of 360 requests with an abort after every answer; in round 2, 485 answers in six arms, among them stocks limited to 0, 150,000, 300,000 and 500,000 bytes, without a difference from 0.1.26; and the refusal of reserved names in every variant it tried. It ran the suite on `3da49fa` with 395 passed and 7 ignored. Open by its report, in its words: "No measurement of time or memory. cargo config get failing or slow was not tried. The second layer behind the 501 (M5, O5, O6) has no test. In the Mixed way the warnings of a page are printed twice (read, not run; the developer names it in the changelog). The Mac is the debugger's." After that report the developer tried `cargo config get` failing (`research/2026-12-21-0.1.27/seed/config/`): Rusterpret starts the cargo of the pinned toolchain by its path, so a stand-in in the `PATH` never runs, and a configuration file that cargo cannot read ends in a 500 with nothing prepared; a cargo that hangs there was not run. The second layer behind the refusal of reserved names is not covered by a test.

One observation of the reviewer was explained afterwards: a test failed in every one of its mutant builds, also where the mutation could not touch it. The test asked `rustc` for the toolchain in the working folder, and the mutants were started outside the repository, where `rustc` is another toolchain; the unchanged build fails the same way from there. The key of the file an analysis process keeps its seed in is a hash over the bytes of the program, so two programs of one version number never share that file: three programs that all call themselves 0.1.26 wrote three files at one cache (`research/2026-12-21-0.1.27/seed/key.txt`).

On a Mac with Apple M5 Max (macOS 27.3) the agent "Rusterpret Debugger" ran three checks (`research/2026-12-21-0.1.27/mac-6480c9c/`, `mac-6992aa6/`, `mac-3da49fa/`). On `6480c9c`: the two tests of the early answer, 56 answers as cargo and 0.1.26 gave them, a module file that was missing and then created answered 500 and then 200 in the same process, and the suite with 271 passed in full of 392 listed. On `6992aa6`: 40 answers as cargo, the nine new tests one by one, and the measurement in turn against 0.1.26 as installed from crates.io, which is in the benchmarks; its run of the suite does not count as an acceptance, because the starter that keeps the ports of the tests inside the range given to that machine was lost on the way through `/bin/bash`, and two helpers listened outside the range. On `3da49fa`: the suite again, with every one of 780 listeners inside the range: 402 listed, 281 passed in full, 1 passed with a part left out, 2 reported ok with their body left out because `mkfifo` was replaced, 28 ignored, 90 left out by the rules of the machine of the check, none failed; and the two tests of the delta passed. The final state changes one oracle of a test after `3da49fa` and was not run on a Mac.

### Publication of 0.1.27

Published on 2026-12-21: the commit `355c065` with the tag `v0.1.27` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.27 on crates.io. Everything was pushed and published from the Linux machine, each step of the procedure as a command of its own: `main` and the tag were pushed and read back from the server before the crate was published. The tree of the release commit is the one of `c20f006`, on which `quick` ran in full before the tag, with 395 tests passed and 7 ignored; `full` ran on `18eaea5`, which differs from it in documents only.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-21-0.1.27/publication/`). The daily check of AIDE read the disk during all of it, so the times are single runs and no measurement:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.27 from crates.io into an empty directory (`--root`) in 17.1 seconds, the build 15.4 seconds, at a load of 5.6 when it began. The first start of the installed command took 15.2 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. The installed command has 2,652,520 bytes, 64 more than the build in the checkout; that was not looked into.
- An update: the same line, run for a directory that held `rusterpret` 0.1.26, replaced it with 0.1.27 in 15.8 seconds, the build 15.0 seconds. Before, 0.1.26 served `hello.rs` with `42`; after it, the first start prepared the standard library again and printed its address after 15.6 seconds, and 0.1.27 served `42`. The folder of 0.1.26 stayed in the cache folder next to the new one, with 101 MB each.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup, then the toolchain with the sources of the standard library (1.5 GB), then `rusterpret` 0.1.27, in 76.3 seconds in total, the build 28.5 seconds. A new bash in that home directory found `rusterpret`, whose first start took 52.2 seconds, where the same step took 18.0 seconds for 0.1.26; the toolchain had just been written to the disk that AIDE was reading, and the cause was not looked into. `hello.rs` answered `42`, then `48`. The command installed there has 2,656,616 bytes.
- A fresh clone of the repository, at `355c065` with the tag `v0.1.27`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 395 passed and 7 ignored, in 189.0 seconds.
- What is new in this version, with the installed command: a project whose configuration of cargo sets `RUSTERPRET_TARGET` under `[env]`, and one that sets `RUSTERPRET_GATE_STOCK` with `force = true`, were answered with 501 and the reserved name without the interface; one that sets a name of its own was answered with 200. With `--api` all three got the 501 for `[env]` that holds there since before. Twenty pages new to the analysis process were prepared one after another, and only the first sent the library functions of the seed: 1,002 functions, and 29 for each of the others.
- Added after the publication: the area `mcp-client`, skipped in `full` because `RUSTERPRET_REFERENCE` was not set for that run, ran on 2026-12-21 at 07:28 against the published 0.1.27 with the TypeScript SDK 1.32.2: 36 checks over each of the two transports, all passed (`research/2026-12-21-0.1.27/publication/mcp-client.txt`). The SDK had not gone anywhere: earlier runs named a folder of another thread in that variable, and this run did not set it.
- Added after the publication: the installation on a machine without Rust ran again on 2026-12-21 at 09:12, after AIDE had ended, with no other process above 16 percent of a processor and a load of 4.0 falling from the run before (`publication/bare-quiet.txt`). It took 40.6 seconds, the build 15.9 seconds, and the first start 18.2 seconds, as for 0.1.26 (18.0 seconds); the 52.2 seconds above belong to the disk that AIDE was reading. The command installed there has 2,656,792 bytes.
- Added after the publication: on a Mac with Apple M5 Max (macOS 27.3) the agent "Rusterpret Debugger" checked the published 0.1.27, installed from crates.io with `--locked`, whose package is the tag `355c065` (`research/2026-12-21-0.1.27/mac-published/`). With every listener of the tests inside the range given to that machine: of the 402 tests of the tag 281 passed in full, among them the 13 new ones one by one and the test of the documents, 1 passed with a part left out, 2 reported ok with their body left out because `mkfifo` was replaced, 28 were ignored and 90 left out by the rules of the machine of the check, none failed. 36 answers agreed with cargo with and without the interface, a page answered `20` and then `31` after a change in the same process, a missing module file gave E0583 and the next request after it was created answered, and the warnings came complete and in their order.
- The MCP Registry is the coordinator's step: on 2026-12-21 at 07:30 0.1.27 was not entered there, and it is recorded when it is.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

### Mistakes and what they taught in 0.1.27

- **Ten starts carry no statement about outliers.** The benchmarks of 0.1.26 said of three slow preparations after a change of `Cargo.toml` that 0.1.25 "has no such start among its ten". Measured in turn, both versions have them; they are the machine. The rule: a difference between two versions is stated only from a measurement in turn.
- **A test that never set off what it tests.** The first form of the test for F3 marked the failure as done at the first event of the gate, so the abort was never sent, and the test passed on the code with the fault. The run against the program before the correction showed it. The rule: a new test for a fault runs once against the program that has the fault, and has to fail there with the fault's own message.
- **A layer nobody could see was kept until a test showed it.** Two checks of the seed stayed green under mutation because another check stood behind each. Each got a hook that switches the other layer off and a test of its own.

## 0.1.26 (2026-12-20)

0.1.26 closes what 0.1.24 and 0.1.25 named as their first open point: behind the interface a crate was compiled by the real compiler, which reads any file the user can read. Now Rusterpret compiles a crate itself there, in a process of its own, from the files of the folder of that crate alone. With it go three smaller things behind the interface: a crate is no longer compiled again at every preparation, the text a program writes at run time is no longer replaced, and a page takes in no file by an absolute path. Without the interface nothing changed: there a page answers byte for byte as with 0.1.25, and a crate is compiled by the real compiler as cargo does it.

### Behind the interface a crate is compiled inside Rusterpret

- **The wrapper no longer becomes the compiler.** For a crate, a unit that is no member of the project, the wrapper cargo calls starts Rusterpret itself once more, with the emptied environment of 0.1.24 and no variable more, and that process runs the compiler it holds with cargo's arguments and a loader bound to the folder of the crate. The loader gives out the files below that folder, by a walk that follows no link out of it, and the sources of the standard library; for every other file the compiler gets the refusal of 0.1.25. What the compiler writes, the metadata and the notes for cargo, it writes where cargo told it, as before.
- **A crate that includes a file by the path of its manifest compiles again:** `include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/data.txt"))`. The crate holds a placeholder for that path since 0.1.24, and the loader now finds the file behind it, also where the compiler has put the folder of the including file before the placeholder. For a page and a local library this lifts the limit 0.1.24 named: a file below the served folder reaches a crate behind its placeholder as a file in it does.
- **A crate that asks for a variable it never gets is not compiled again.** With `option_env!("HOME")`, `PATH`, `TMPDIR` or `CARGO_HOME` in a crate, 0.1.24 and 0.1.25 compiled that crate and every crate above it at every preparation behind the interface, because the compiler noted for cargo that the variable was not set, and cargo has it. The compiler inside Rusterpret takes such a note out when the variable is none of those it is given (`CARGO_PKG_…`, `CARGO_CRATE_NAME`, `CARGO_PRIMARY_PACKAGE` and the two paths of the manifest); a note with a value, and a note for one of those names, stays, so a crate whose `description` changed is compiled again when it asks for `CARGO_PKG_DESCRIPTION`. The page answers with the old value until the server starts again, with and without the interface and in 0.1.25 alike; that is open work.

### Security and correctness: what a crate read behind the interface, in versions as published

Found by the independent review of 0.1.24 and shown there with 0.1.23 and 0.1.24 as installed; so since 0.1.15, and shown again with 0.1.25 as installed by the tests of this version. Behind the interface a crate of the cargo home or of a configured source included, with `include_str!` or `include_bytes!` and an absolute path or `..`, the command line of the compiler with the real paths, the environment of the server through `/proc` with its secrets and the token of the interface, a file of credentials in the cargo home and `/etc/hostname`, and the page gave the value to whoever asked. It took a crate written for it; no way was known by which a program behind the interface brings one into the source. Now each of these does not compile, the page answers 500, and no byte of the file is in an answer or in the log; the answer is the same whether the file is there or not.

### Behind the interface the text of a program at run time is no longer replaced

Since 0.1.23 the replacement of paths ran over what a page printed and over the text of a runtime error, and a page that printed a guessed path of the cargo home, of the toolchain or of the cache folder got the placeholder back where the guess was right. Since 0.1.24 no value of a program holds such a path, so that replacement hid nothing and only confirmed a guess. Now what a page prints, the text of a runtime error and its `error.message` come back as the program wrote them, also for an access to a file that is refused, where the message names the path: a right guess and a wrong one give the same bytes through `run`, a `GET` and the log. The 60 cases of the inventory of 0.1.24 still hold no real path behind the interface, and their 64 lines are byte for byte those of 0.1.25.

### Behind the interface a page takes in no file by an absolute path

A change of behaviour on purpose, for a page and a local library while the interface is on. Each of these ran in 0.1.18 to 0.1.25 and is refused now, with a text that names the way out; the test of each is turned round:

- **A module or an `include!` by the absolute path of a file of the served folder,** `#[path = "/…/site/helper/part.rs"]`. Name it by a relative path. This closes the point 0.1.25 left open: the compiler looks for an undeclared module beside a file by the name the file has, and beside a file named absolutely it followed a link of the owner out of the served folder, through a link to a folder and `..` to any name two folders above its target. A file named relatively it looks for from the empty folder of 0.1.25 and finds nothing.
- **A file of a crate by its real path,** with `include!`, `#[path]`, `include_str!` or `include_bytes!`, also in a local library. Name it by its placeholder, `<cargo-home>/…` or `<outside>/…`, which reaches the crates the project uses. A page that tried a real path of the cargo home learned from the answer whether the guess was right; now a right and a wrong path get the same refusal.
- **A file outside the served folder by an absolute path,** and `include_str!` or `include_bytes!` of a source of the standard library by its real path, get this refusal as well, the same for a file that exists and one that does not.
- `include_str!` and `include_bytes!` by the absolute path of a file of the served folder run as before.

The refusal is decided from the path as written, before any look at the file system.

### The price, and what stays open

- **The text of a diagnostic is still replaced, so a guessed path in it is confirmed.** A page that puts a guessed path of the toolchain, of the cargo home or of the cache folder into a `compile_error!`, or on a line the compiler quotes beside an error, gets the placeholder back where the guess was right. The text has to be replaced, because the prepared standard library carries the real path of the toolchain as the names of its files and the compiler prints them. A test holds the open state.
- **The path of the toolchain can be confirmed with `include!` or `#[path]`** by a guessed absolute path into the sources of the standard library, which the compiler itself reads by that path when a diagnostic quotes them. Both points have one root, and one way to close them: a prepared standard library whose files are named by the placeholder, with the real path put back where the interface is off. That rebuilds how the library is prepared and needs a measurement of its own; it is on the roadmap after speed and memory.
- **The number of the server's process is known to a program,** as natively: `std::process::id()` gives it, and the text of a panic nobody caught names the thread. It is not changed. Since a crate no longer reads `/proc`, nothing behind the interface is known to read a file by it.
- **The message of cargo about a crate that does not compile stays on the machine of the server,** as before; it names the real path of a file the crate asked for.
- **A crate from a source that is no folder of files as written,** from git, and a build script or a procedural macro, stay refused as before.
- The path of the served folder is not hidden, as 0.1.24 said.

### What the review found in the candidates of 0.1.26

An agent of the team that did not write the code checked `881fac0` and then the difference up to `5d5ea17` (branch `review-0.1.26`, `research/2026-12-20-0.1.26-review/`), and said to release the second and not the first:

- **The message of an error still confirmed a guessed path,** in the first candidate: a page that read `<guess>/q.txt` at run time, with the real cargo home as the guess, got its own text in the body and `<cargo-home>/q.txt` in `error.message`, in one answer. The first form told a runtime error by its class, and a refused access to a file has another class. Closed in `5d5ea17`, where the origin decides; the reviewer then ran 96 pairs of a right and a wrong guess over 12 operations and found the same bytes apart from the guess.
- **A crate read `RUSTC_ICE`,** which the first candidate gave its compiler, and was compiled again for it at every preparation. The variable is gone; the file it was to prevent is written by a hook this way into the compiler does not install.
- **A mutation stayed green in the 53 tests of the interface:** an absolute path with a placeholder inside it, such as `/etc/<cargo-home>/vendor/…`, reaches the file of the crate, and no test said so. One does now.
- Not from this version, and so in 0.1.25: a named pipe in the folder of a crate or in the served folder stops the preparation of the dependencies for good; after the `description` of a crate changed, the page answers with the old one until the server starts again; a crate with `#![feature]` is reported as a manifest that asks for an unstable feature of cargo. They are open work.

### Not supported yet in 0.1.26

- Behind the interface a page and a local library take in a file by a relative path or by the placeholder of a crate, not by an absolute path.
- Behind the interface a guessed path of the toolchain, of the cargo home or of the cache folder is confirmed by the text of a diagnostic, and the path of the toolchain by `include!` or `#[path]`.
- What 0.1.25 lists, without its first point.

### Tests

- The suite has 389 tests where 0.1.25 had 385: 382 run in `quick`, and seven are ignored there as before. New: a crate behind the interface that includes what lies outside its folder, ten cases (the command line and the environment of the compiler through `/proc`, by two spellings, a file of the cargo home with `..` and behind the placeholder, `/etc/hostname`, a crate that is no dependency by its path and behind the placeholder, a link in the crate that leads out, and a file that is no text for the parser), each with the file there and not there, with the whole answer of a `GET`, of `describe` and of `run` and the log compared; a crate that includes a file of its own folder in three ways, with and without the interface, beside `cargo run`; a crate that asks for `HOME`, `PATH` and `TMPDIR` under a crate that depends on it, not compiled again over two changes of the manifest of the page, with what the compiler notes for cargo read; and a right and a wrong guess of the cargo home, of the toolchain and of the cache folder in what a page prints, in a panic, in its answer and in the path of a file it reads, asks about or creates, and of the path of a crate in `include_str!`, `include_bytes!` and `include!`.
- Turned round, because the behaviour changed on purpose: the crate that includes a file by the path of its manifest, which compiles now; the module named by the absolute path of the served folder, the local library that includes a file of a crate by its absolute path, the page that includes one so, and `include_bytes!` of a source of the standard library, which are refused now; and in the test of 0.1.25 the module named by an absolute path beside a link, which held the open state and holds the closed one, with the case through a link to a folder and `..` added.
- The test of the border of a crate is ignored outside Linux, like the two of 0.1.25.
- The test that failed once under load in 0.1.25 waits for the dependencies before it asks; with a gate held for 3 s the old form failed as it had, the new one passes.
- Mutations of the new code, each built and run against eleven tests (`research/2026-12-20-0.1.26/mutations.txt`): ten, nine red. The green one, the compiler of a crate moved into the empty folder or not, changes nothing a case can reach, and its code was taken out.
- The inventory of 0.1.24 ran again (`research/2026-12-20-0.1.26/inventory.txt`): behind the interface no line holds the cargo home, the toolchain or the cache folder, and all 64 lines are the same bytes as with 0.1.25, though the text of a run is no longer replaced; without the interface 61 of 62 lines are the same, and the one that differs holds the number of a process. A probe of 13 more values at run time, among them the folder of the manifest and `file!()` of a page, of a local library and of a crate, three panics inside the standard library, `current_dir`, `current_exe` and `temp_dir`, holds none either (`research/2026-12-20-0.1.26/probes/`).

### Measured

Measured with `measure.py` in the two phases that reach the analysis behind the interface and with two scripts for a project with a crate, on an AMD Ryzen 9 3950X; the tables are in [`BENCHMARKS.md`](BENCHMARKS.md). The benchmark and the other phases did not run.

- **A crate compiled by Rusterpret itself costs about what the real compiler cost:** the same within the spread for one crate, 12 to 15 ms more at both ends for a larger one. Behind the interface, with nothing of the project compiled, the preparation of the dependencies of a project with `strsim` 0.11.1 takes 246 to 257 ms where 0.1.25 as installed takes 237 to 266 ms, and with `base64` 0.22.1, 6,967 lines, 264 to 288 ms beside 252 to 273 ms; five starts per program in turn. After a change of `Cargo.toml` it takes 98 to 105 ms in twelve of fifteen cases in each project, as with 0.1.25 (98 to 107 ms); three in a row in one start of each project took 135, 432 and 172 ms and 130, 163 and 133 ms, and what disturbed them was not found.
- **A crate that asks for `HOME` no longer costs its check at every start:** 99 to 114 ms at the seven starts after the first behind the interface, where 0.1.25 takes 195 to 416 ms; without the interface 101 to 102 ms beside 99 to 103 ms. One pass.
- **Through the interface** 0.1.26 was measured alone, three runs, as 0.1.25 was, three and a half hours after it; no comparison in turn. The request after a save through the HTTP API takes 7.237 to 7.622 ms for a page of 8 lines where the pass of 0.1.25 had 7.078 to 7.168 ms, and 37.044 to 37.541 ms for 196 lines where it had 36.717 to 37.361 ms; the lowest median of every way is higher by 0.16 to 0.65 ms. Whether that is the program was not measured; it is a subject of 0.1.27.
- **Memory with 24 pages, in turn with 0.1.25:** the server holds 82.7 MiB with both after the second edit of every page, the analysis process 133.8 MiB beside 137.4 MiB.
- **The program is 14,944 bytes larger** than 0.1.25 as installed: 2,610,600 bytes beside 2,595,656.
- Nothing of 0.1.26 was measured on a Mac.

### Verification of 0.1.26

`testctl.py full` passed on `f12c34e`, on an isolated copy, with the reference client (`research/2026-12-20-0.1.26/full-f12c34e.txt`). Executed, all seventeen areas: format and lint of the program, of the fuzz package and of the guest, the 382 tests with 7 ignored, the page of the playground, the check with the TypeScript SDK 1.32.2, the tests with the standard library of `aarch64-apple-darwin`, of which two are left out as before, the deep random run with the seed 1797802453 over 20,000 rounds, 181 s of fuzzing for each of the four targets, in each nothing found in the budget, the cold start with 4 tests in 530 s, and the package. Taken over from an earlier run: nothing. Skipped: Miri and Loom, which have nothing to check. Incomplete: nothing. No schedule is set up. A first run on `c1611cb` failed in one test only, the one of the documents, in two areas, because the second round of the translations came after that commit (`full-c1611cb.txt`); the run above is the one on the state with them. The commands of the README ran on the release build of `611725d` (`research/2026-12-20-0.1.26/readme/`). The program is the one of `5d5ea17` in all of this: the commits after it change tests, documents and records.

An agent of the team that did not write the code checked `881fac0` and then the difference up to `5d5ea17` (branch `review-0.1.26`, `research/2026-12-20-0.1.26-review/`) and said to release `5d5ea17`; its findings are above. What held, behind the interface: 172 cases of what a crate reads, eight ways times seven spellings times four states of the target, without content and with the same bytes in every state, and the fixed targets, among them `/proc/self/environ`, `/proc/<server>/environ`, `/etc/hostname`, `credentials.toml` and another crate, refused, while 0.1.25 gave the content in 30 of the cases; every program the server and its children start, recorded with `strace`, with the secret and the token in the environment of the server alone; 90 groups of what a page and a local library take in, with the same bytes in every state; 30 panics and places and 25 variables at run time without a real path; no crate compiled again for a variable over three starts and two changes; 76 cases of a crate beside `cargo run` in three profiles; without the interface 106 of 107 answers byte for byte those of 0.1.25, the other one differing in the number of the version inside the path of the cache. Of its 13 mutations on `5d5ea17` twelve turned a test red; the thirteenth has a test now. It ran the whole suite on `cba37fd`, with 382 passed and 7 ignored. Not checked by that agent: macOS and any toolchain but the pinned one; 0.1.25 as installed from crates.io, because it compared with a build of the tag; a cargo home with the layout of a registry, and sources from git, as all its probes use directory sources; a toolchain behind a link; a real internal error of the compiler inside Rusterpret, read in the source only; a file exchanged while the compiler runs, hard links, paths that are not UTF-8; `rusterpret mcp` over standard input, the playground and the measurements.

On a Mac with Apple Silicon (macOS 27.3) the agent "Rusterpret Debugger" ran the first candidate `38c378e` (`research/2026-12-20-0.1.26/mac/`), defensively: a crate of a directory source that includes a file by the path of its manifest answered `42` as cargo did, first compiled from an empty cache and then reused; a panic inside it was named `<cargo-home>/vendor/macprobe-0.1.0/src/lib.rs:2:15` over HTTP and the interface, with the text of native Rust; a page, a module, a module by a relative `#[path]` and a local library answered `42` and `43` after a change in the same process, with and without the interface; and a module named by an absolute path was refused behind the interface and ran without it, as intended. Of the 389 tests 278 passed in full, 1 passed without the peak of memory, 2 reported ok with their body left out, 28 were ignored and 79 were left out by the rules of the machine of the check; one failed, the test of the documents, because the translations were not yet on that commit. Not run on a Mac: the delta of `5d5ea17`, a file outside the served folder or a crate in its states, and the tests of the border, which are ignored there.

Added after the publication: the same agent then checked the published 0.1.26 on that Mac, installed from crates.io with `--locked`, whose package is the tag `7470c3c` and so holds the delta of `5d5ea17` (`research/2026-12-20-0.1.26/mac-published/`). Nine pairs of an answer before and after a change agreed with `cargo run`, with the interface `42` and `43` in the same process. A crate of a directory source that includes a file by the path of its manifest answered as cargo did, and a panic inside it was named `<cargo-home>/vendor/macprobe-0.1.0/src/lib.rs:2:15` as natively, with status 500 for a `GET` and inside the answer of the interface. A page, a module, a module by a relative `#[path]` and a local library passed with and without the interface, and a module named by an absolute path was refused with it and ran without it. Of the 389 tests of the tag 279 passed in full, 1 passed without the part that reads `/proc`, 2 reported ok with their body left out because `mkfifo` was replaced, none failed, 28 were ignored and 79 were left out by the rules of the machine of the check; the test of the documents passed. Still not checked on a Mac: what a crate or a page reads beyond this defensive scope.

### Publication of 0.1.26

Published on 2026-12-20: the commit `7470c3c` with the tag `v0.1.26` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.26 on crates.io. Everything was pushed and published from the Linux machine, each step of the procedure as a command of its own: the tag and `main` were pushed and read back from the server before the crate was published.

Before the tag, `quick` ran on the final state with nothing taken over: format and lint passed and the 382 tests passed with 7 ignored, in 285 s at a load of 12 while other agents built, which left 6 s of the budget of 300 s for the page of the playground, and that area was cut off. A second run took the passed areas over and ran the page of the playground alone; it passed in 7.8 s.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-20-0.1.26/publication/`), while other agents built on the machine:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.26 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 16.4 seconds, the build 14.8 seconds, at a load of 1.8 when it began. The first start of the installed command took 15.1 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. The installed command has 2,610,768 bytes, 168 more than the build in the checkout; that was not looked into.
- What is new in this version, with the installed command, in a project with a crate of a directory source. With `--api`: a crate that includes a file by the path of its manifest answered 200 with the file; a crate that includes `credentials.toml` of the cargo home with `..`, and one that includes `/proc/self/environ`, answered 500, and neither the line of that file nor a secret in the environment of the server was in the answer or in the output of the server. The same three without `--api`: 200 each, with the file of the crate, with the line of the cargo home and with the secret of the server, as the real compiler compiles them. And with `--api` a page that printed and answered the right path of the cargo home got it back as it wrote it, as it did a wrong one.
- An update: the same line, run for a directory that held `rusterpret` 0.1.25, replaced it with 0.1.26 in 15.5 seconds, the build 14.2 seconds, at a load of 22.8. The first start after it prepared the standard library again and printed its address after 15.0 seconds, and it served `hello.rs` with `42`. The folder of 0.1.25 stayed in the cache folder next to the new one, with 101 MB and 101 MB. The command it installed has 2,610,768 bytes.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.26. 38.2 seconds in total, 14.9 seconds for the build, at a load of 12.3. A new bash in that home directory found `rusterpret`, whose first start took 18.0 seconds, and `hello.rs` answered `42`, then `48`. The command installed there has 2,614,896 bytes, 4,128 more than the one installed into an empty directory; that was not looked into.
- A fresh clone of the repository, at `7470c3c` with the tag `v0.1.26`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 382 passed and 7 ignored, in 166.2 seconds. It ran once.
- The coordinator read the published state: the tag is the head of `main`, the crate is 0.1.26, `server.json` names 0.1.26 at the top and in the package, and the README holds `mcp-name: io.github.LEVOGNE/rusterpret`. The MCP Registry is not updated: on 2026-12-20 at 23:30 it listed 0.1.16 and 0.1.21, and 0.1.22 to 0.1.26 are not entered there. The entry is the coordinator's step and is recorded when it is there.
- Nothing of the published 0.1.26 had run on a Mac when this was written; the check that followed is at the end of "Verification of 0.1.26".

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

### Mistakes and what they taught in 0.1.26

- **A refusal had two wordings, and the wording told the state.** The first form of the rule for absolute paths answered a path into the folder of a crate with one text and every other path outside with another, so the text told a right guess from a wrong one. The test that compares a right and a wrong guess found it the first time it ran. The rule: a refusal that depends on where a path leads is decided from the path as written, and has one text for every path of its kind.
- **A change that nothing can observe was built and taken out again.** The compiler for a crate was first moved into the empty folder of 0.1.25, as the analysis of a page is. cargo names every file of a crate by its absolute path, so the compiler looks for nothing from its working folder there, and the mutation without the move stayed green. The move was removed.
- **A page that kept its answer was read as a crate that was not compiled again.** The test of the crate that is not compiled again was to hold as well that a changed variable the crate gets compiles it again. The developer changed the `description` of a crate, saw the page answer with the old one, with and without the interface, and wrote that cargo does not compile such a crate again. The reviewer looked at the files: the crate is compiled again, and the page keeps the crate it had until the server starts again. The test holds what the compiler notes for cargo; the stale answer is open work. The rule: what a test did not look at is not concluded from what it saw.

## 0.1.25 (2026-12-20)

0.1.25 closes a way that a page behind the interface opens by itself, without a crate: when the loader refused a file a page names with `include!` or `#[path]`, the parser of the compiler read that file once more on its own and quoted a line of it in the diagnostic. It was found in the source of the compiler while the work for the crates began, which were set for this number; the crates, enclosed in a compiler inside Rusterpret, move to 0.1.26, speed and memory to 0.1.27. Without the interface nothing changed: there a page answers byte for byte as with 0.1.24.

### Security and correctness: what the compiler read behind the interface by itself, in versions as published

Shown with 0.1.16, 0.1.20 and 0.1.24 as installed (`research/2026-12-20-0.1.25/probes/`); by the code so since 0.1.2, when the loader that refuses a file came, not run with older versions.

- **A line of a file outside the served folder.** A page that names a file outside by its absolute path, `include!("/…/file")` or `#[path = "/…/file"] mod x;`, got the refusal of the loader, and then the parser read the file itself (`std::fs::read` after every error of the loader) and, when the file was no UTF-8, quoted its line up to the first byte that is not, with the number of the line and the column, in the body, in `describe`, in `run` and in `evaluate`. One line for each such file, and with it whether such a file exists. Not in the log.
- **The folder the server was started in.** The parser and a hint of the compiler resolve a relative path from the folder the analysis process works in, and that was the folder the server was started in. A server started with `rusterpret serve site --api` from the folder above showed, for `include!("outside/bad.rs")`, the line of that file of the folder above, and for `include!("outside/names/statemenx.rs")` the hint "you might have meant to open `outside/names/statement.rs`", the names of the files of a folder that was not served. Whoever started the server in the served folder itself met this for that folder alone.
- **A link the owner laid in the served folder.** A module that is used and not declared gets the hint "use `mod x`" when the compiler finds `x.rs` beside the file. From the served folder that found a link that leads out, so the hint told whether its target exists. Shown with 0.1.24, started in the served folder.
- **The place of a diagnostic in the data.** Since 0.1.16 `diagnostics` and `error.location` name the file of a diagnostic, and it was resolved with `canonicalize`, which follows a link. A file inside the served folder named through a link to a folder outside, as in `#[path = "a/dl/../../present.rs"]`, was placed as `present.rs` or as `<outside>`, depending on what lay outside. Found by the independent review, shown with 0.1.24.

Now, behind the interface:

- the loader never answers the parser with an error. For a file it does not give out it gives a source text, `compile_error! { "rusterpret: …" }`, the same whether the file exists, is missing, is a folder or is no text, so the parser never reads by itself. `include_str!` and `include_bytes!` have no such second reading and answer as before;
- the analysis works in an empty folder of the cache, `apart` beside `locals`, so the compiler finds nothing by a relative path. A folder that cannot be made, entered or is not empty ends the preparation with 503 and its reason, which names no path, and the next request tries again;
- the place of a diagnostic is formed from its name alone, never by following a link;
- the closing line of a refusal, "It was not shown: …", names the path as the page wrote it, not the place it resolves to.

For a crate the parser reads as before, because the real compiler still compiles a crate; see "The price, and what stays open".

### The price, and what stays open

- **A diagnostic about a refused file names that file, line 1, column 1,** with the line of the `compile_error!`, where it named the line of the page before. A file of the served folder that is no UTF-8 is named with the byte where it breaks, without the line the compiler would quote: natively, and without the interface, the compiler quotes it.
- **The hint "use `mod x`" no longer appears behind the interface** for a module that is used and not declared. Without the interface it appears as with cargo.
- **A module named by an absolute path tells whether a file exists beside it.** When a page names a module by the absolute path of a file of the served folder, `#[path = "/…/site/blog/part.rs"]`, and that file uses `linked::x()` without declaring it, the compiler looks for `linked.rs` and `linked/mod.rs` beside it itself. Through a link the owner laid that leads out, the hint tells whether its target exists; through a link to a folder and `..`, `#[path = "/…/site/a/dl/../../x/part.rs"]`, it tells whether `<two folders above the target of the link>/x/<name>.rs` exists, for any name the page writes. No content and no name of a file. So in 0.1.24 as well. A test holds the open state; it is set for 0.1.26, with the guessed path of 0.1.24, as one subject: source text by an absolute path behind the interface.
- **A crate is still trusted.** Everything that 0.1.24 says under this name holds: a crate of the cargo home or of a configured source is compiled by the real compiler with the rights of the user, and it can include any file that user can read. To compile it inside Rusterpret is 0.1.26.
- `rusterpret serve --api <folder>` prints the usage and ends with 2; the folder comes first, as the usage line says. So in 0.1.24, and no document shows the other order.

### What the review found in the candidates of 0.1.25

An agent of the team that did not write the code checked `7ae7a8c` (branch `review-0.1.25`, `research/2026-12-20-0.1.25-review/`) and said not to release while one finding was open:

- **The file of a diagnostic told whether a path outside exists,** new with the candidate: the text of the refusal was the same in every state, but `diagnostics.items[].file` and `error.location.file` were `"l.rs"` while the target of a link of the owner was missing and `"<outside>"` once it existed, and through a link to a folder and `..` this asked for any path beside the ancestors of the target. The cause was `canonicalize` of the place, which the replacement text made reachable; the narrower form above was so in 0.1.24. The tests compared the body only, which is why they did not see it. Closed in `60769f1`; the tests now compare the whole answer.
- **The open point is wider than the developer had written:** one bit for each link with a fitting name was the developer's word; with a link to a folder it is a file of any name, as written above.
- A test failed alone in a fresh working tree, because it asked for the folder of the cache before another test had made it; so in 0.1.24. It makes the folder now.

The coordinator, who read the difference, rejected two lines of the first candidate before the review: the change of folder dropped its error, and its condition was dead. The second candidate changed folder to the served folder, and its own probe of a link there turned the decision to the empty folder.

### Not supported yet in 0.1.25

- Behind the interface a crate is compiled by the real compiler, which reads any file the user can read.
- Behind the interface the hint "use `mod x`" for a module that is not declared does not appear.
- What 0.1.24 lists.

### Tests

- The suite has 385 tests where 0.1.24 had 382: 378 run in `quick`, and seven are ignored there as before. New: what the compiler reads by itself behind the interface, with 26 cases, each with the file outside in four states (missing, a valid file, a file that is no UTF-8 with a secret word, a folder), compared over the whole answer through `evaluate`, MCP, a `GET`, `describe`, `run` and the log; started from the folder above and in the served folder; links of a file and of a folder that lead out; the same for a local library; and the empty folder of the analysis, refused with a file in it. The test of a path in a message reads the new place.
- The two tests of the border are ignored outside Linux, like the fifteen of 0.1.23.
- Mutations of the new code, each built and run against the new tests: ten, nine red (`research/2026-12-20-0.1.25/mutations.txt`): no replacement text; no change of folder, in two forms; the folder not checked for emptiness; the change into the served folder instead of the empty one; the error of the change dropped; the closing line with the resolved path; the place resolved with `canonicalize`, for a page and, found by the reviewer, for a local library that does not compile. Green: the refusal named together with the error of the system, which changes nothing a case reaches, because outside the text is one in every state either way. The reviewer built eight more on `7ae7a8c`, all red, and three on `60769f1`, of which the one for the local library stayed green until its case was in the test.
- The inventory of 0.1.24, 60 cases that ask for a place or a variable and two diagnostics, ran again on the candidate (`research/2026-12-20-0.1.25/inventory.txt`): behind the interface no line holds the cargo home, the toolchain or the cache folder, as with 0.1.24; without the interface 61 of 62 lines are the same bytes as with 0.1.24, and the one that differs holds the number of a process.

### Measured

Measured with `measure.py` in the two phases that reach the analysis behind the interface, on an AMD Ryzen 9 3950X; the tables are in [`BENCHMARKS.md`](BENCHMARKS.md). The benchmark and the other phases did not run, because nothing else changed.

- **Through the interface,** where the new code runs, 0.1.25 was measured alone, three runs, as 0.1.24 was; the two passes are three hours apart and no comparison in turn. The request after a save of a page of 8 lines through the HTTP API takes 7.078 to 7.168 ms where the pass of 0.1.24 had 7.005 to 7.103 ms, of 196 lines 36.717 to 37.361 ms where it had 36.090 to 36.628 ms, and over standard input 36.230 to 36.432 ms where it had 37.389 to 39.914 ms. What a preparation does more is one change of folder and one look into an empty folder; whether the differences come from it was not measured.
- **Memory with 24 pages, in turn with 0.1.24:** the server holds 82.7 MiB with both after the second edit of every page, the analysis process 136.3 MiB beside 134.4 MiB. The phase ran at a load of 5.8 to 6.4.
- **The program is 3,320 bytes larger:** 2,595,336 bytes beside 2,592,016.
- Nothing of 0.1.25 was measured on a Mac.

### Verification of 0.1.25

`testctl.py full` passed on `1898f95`, on an isolated copy, with the reference client (`research/2026-12-20-0.1.25/full-1898f95.txt`). Executed, all seventeen areas: format and lint of the program, of the fuzz package and of the guest, the 378 tests with 7 ignored, the page of the playground, the check with the TypeScript SDK 1.32.2, the tests with the standard library of `aarch64-apple-darwin`, of which two are left out as before, the deep random run with the seed 1797787563 over 20,000 rounds, 181 s of fuzzing for each of the four targets, in each nothing found in the budget, the cold start with 4 tests in 560 s, and the package. Taken over from an earlier run: nothing. Skipped: Miri and Loom, which have nothing to check. Incomplete: nothing. No schedule is set up. The commands of the README ran on the release build of `55f4e1f` (`research/2026-12-20-0.1.25/readme/`). The program is the one of `60769f1` in all of this: the commits after it change tests, documents and records.

Before that run, `quick` failed once on the second candidate, at a load of 22 while other agents built: `the_folder_of_the_local_libraries_of_a_stopped_analysis_process_is_removed`, a test without the interface, waited for an analysis that cargo had not reached after 4.1 s (`research/2026-12-20-0.1.25/red/`). Alone it passed three times, `quick` passed after it, and so did `full`; the test is to be hardened, see `CONTRIBUTING.md`. After `full` only documents changed; `quick` passed on the final state with 378 tests.

An agent of the team that did not write the code checked the candidates (branch `review-0.1.25`, `research/2026-12-20-0.1.25-review/`): `7ae7a8c` with the verdict not to release while its one finding was open, then the difference up to `60769f1` with the verdict to release. What held on `7ae7a8c`, behind the interface, apart from that finding: 25 forms of taking in a file, from `include!` as an expression, an item, a type and a pattern over `include_str!`, `include_bytes!`, `#[path]`, `#[doc = include_str!]`, a macro that makes the `include!` and `debugger_visualizer` to `global_asm!`, with five spellings of a path outside and eight states of the file, gave the same bytes through `evaluate`, a `GET`, `describe` and MCP, and no secret word in an answer or the log; the same with the server started from the folder above, in the folder itself, by an absolute path and with a link as the served folder; 19 special cases in each start; 13 cases of a local library; `rusterpret mcp` over standard input; a session of the playground; the empty folder of the analysis without rights, as a file, as a link and with a file in it, each answered with 503 and no path and with 200 once the cause was gone; and without the interface 1,771 answers byte for byte those of 0.1.24. Of its eight mutations all turned a test red, and of three more on `60769f1` two; the third has a test now. Not checked by that agent: macOS, the whole suite, `full` and the measurements, crates behind the interface, a file put into the empty folder between its check and its use, which only the owner can do, the headers of the answers without the interface other than the status, and the virtual machine of the playground.

On a Mac with Apple Silicon (macOS 27.3) the agent "Rusterpret Debugger" ran three candidates, `b359673`, `7ae7a8c` and `60769f1` (`research/2026-12-20-0.1.25/mac/`). On each, a page, a module, a module named by `#[path]` inside the project and a local library answered with and without the interface as `cargo run` did, 16 comparisons, and `41` became `52` after a change in the same server process. On `7ae7a8c` also: two servers with the interface at one cache did not disturb each other, a server started from the folder above with a relative path answered, and a module that is used and not declared got the hint of cargo without the interface and none with it. On `60769f1`: the place of a panic and of a diagnostic in `error.location` and `diagnostics` was `index.rs` with the line and column of native Rust, and a page that is a link to a file of the same folder answered as natively. Of the 385 tests on `60769f1`, all run anew, 288 passed in full, 1 passed without the peak of memory, 6 reported ok with their body left out because `mkfifo` was replaced, none failed, 27 were ignored and 63 were left out by the rules of the machine of the check. Not run on a Mac: a file outside the served folder in its states, a link that leads out, the two tests of the border, which are ignored there, and the test of the empty folder of the analysis, which was left out.

### Publication of 0.1.25

Published on 2026-12-20: the commit `9861189` with the tag `v0.1.25` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.25 on crates.io. Everything was pushed and published from the Linux machine, each step of the procedure as a command of its own: the tag and `main` were pushed and read back from the server before the crate was published.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-20-0.1.25/publication/`), while other agents built on the machine:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.25 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 16.9 seconds, the build 14.9 seconds, at a load of 4.3 when it began. The first start of the installed command took 14.6 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. The installed command has 2,595,656 bytes, 320 more than the build in the checkout; that was not looked into.
- What is new in this version, with the installed command, a server started in the folder above the served one. With `--api`: `include!` of a file outside that is no UTF-8, by its absolute path, answered with the one text of the refusal and the file at line 1; `include!` by a path that exists from the folder the server was started in, and beside a file with a similar name there, answered that the file cannot be read, with no line and no name of a file; a module that is used and not declared and lies in that folder got no hint; and the page answered `1` again afterwards. The same server without `--api` quoted the line of the file, named `outside/names/statement.rs` and gave the hint "use `mod hidden`", as the compiler does for cargo.
- An update: the same line, run for a directory that held `rusterpret` 0.1.24, replaced it with 0.1.25 in 15.9 seconds, the build 14.5 seconds, at a load of 24.0. The first start after it prepared the standard library again and printed its address after 15.3 seconds, and it served `hello.rs` with `42`. The folder of 0.1.24 stayed in the cache folder next to the new one, with 101 MB and 101 MB. The command it installed has 2,595,656 bytes.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.25. 48.7 seconds in total, 19.3 seconds for the build, at a load of 13.9. A new bash in that home directory found `rusterpret`, whose first start took 17.1 seconds, and `hello.rs` answered `42`, then `48`. The command installed there has 2,599,600 bytes, 3,944 more than the one installed into an empty directory; that was not looked into.
- A fresh clone of the repository, at `9861189` with the tag `v0.1.25`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 378 passed and 7 ignored, in 191.1 seconds. It ran once.
- The coordinator read the page of the crate on crates.io: the README it renders for 0.1.25 holds `mcp-name: io.github.LEVOGNE/rusterpret` once. When this was written the MCP Registry listed 0.1.21 as the newest version; 0.1.22 to 0.1.25 are not entered there. The entry is the coordinator's step and is recorded when it is there.
- The report of the independent review, which the release commit did not hold, is in the repository since the commit after it (`research/2026-12-20-0.1.25-review/`).
- Nothing of the published 0.1.25 has run on a Mac when this was written.
- Afterwards, on a Mac with Apple Silicon (macOS 27.3), the agent "Rusterpret Debugger" installed 0.1.25 from crates.io with `--locked`; the package is the tag `9861189`. A page, a module, a module named by `#[path]` inside the project and a local library answered with and without the interface as `cargo run` did, 16 comparisons, and `41` became `52` after a change in the same server process, eight times. A panic named `index.rs:2:5` as cargo does, and an undeclared module `index.rs:1:21`, also in `error.location` and in `diagnostics`. Of the 385 tests of the tag 288 passed in full, 1 passed without the peak of memory, 6 reported ok with their body left out because `mkfifo` was replaced, none failed, 27 were ignored and 63 were left out by the rules of the machine of the check. Not checked there: a path outside the served folder.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

### Mistakes and what they taught in 0.1.25

- **A test compared one part of the answer and missed the part that changed.** The test of the refused file compared the body of the answer in four states of the file; the data beside it, `diagnostics` and `error.location`, held the place, and the place told the state. The reviewer compared the whole answer. The rule: a test that holds "the same in every state" compares everything a client reads, through every way.
- **A first probe stood where the case is not.** The first probe of the parser started the server with an absolute path and saw no hint that named a file; the same probe started from the folder above showed the names. A probe of a path is run from every folder the server can be started in.
- **A fix moved the reach and did not end it.** The second candidate let the analysis work in the served folder, which a question of the coordinator then showed to follow a link of the owner. A change of the folder the compiler resolves from is checked against links as well, not only against the folder it leaves.

## 0.1.24 (2026-12-20)

0.1.24 closes what 0.1.23 left open as its first point: behind the interface, a program could read the path of the cargo home and of the toolchain, which hold the name of the user. Now the program itself holds a placeholder where such a path stood, and `option_env!` in a crate finds nothing of the environment of the server. This holds for a page, for the local libraries and for the crates as they are; a crate written to read more can still do so, see "The price, and what stays open". Nothing changed without the interface: there a page answers byte for byte as with 0.1.23 and as `cargo run`. Speed and memory, which the plan of 2026-12-15 named for this number, move to 0.1.26, because a way that is open in published versions does not wait, and 0.1.25 is set for the crates, see below.

### Behind the interface a program holds no place outside the served folder

- **The place of a panic inside the standard library is `<toolchain>/lib/rustlib/src/rust/library/…`** already as a value of the program: a page that catches the panic with a hook of its own and reads `Location::file()` gets the placeholder, and so does every form it gives it out in. The analysis writes the placeholder when it translates the place.
- **A crate is compiled so that its places hold the placeholder.** `file!()`, the place of a panic in the crate, also in a generic function, `Location::caller()`, a constant and a static built from them begin with `<cargo-home>/` for a crate below the cargo home, in both spellings of that folder, the given one and the one behind a link. A crate of a source elsewhere is named `<outside>/` and the name of its folder. The answer is the same bytes wherever the cargo home lies, which a test holds with two homes whose names differ in length.
- **The folder of cargo and the file of the kept library functions are one per mode.** A server with the interface and one without it at the same cache do not read each other's results, also at the same time; the first start after a change of the mode compiles the crates of the project once more.
- **A diagnostic keeps its lines of source.** The compiler asks for the source of a crate by the name it now has, and the analysis finds the file behind `<cargo-home>` and `<outside>`, for the folders of the crates the project uses and for nothing else.

### Security and correctness: what a crate and a diagnostic gave out behind the interface, in versions as published

- **A crate read variables of the server at compile time, with `option_env!`.** Behind the interface a page gets no variable of the server since 0.1.15, but the compiler ran for a crate with the environment cargo ran in: `option_env!("HOME")`, `PATH`, `TMPDIR` and the paths cargo and Rusterpret set, such as `CARGO_HOME` and the cache folder, were values of the program. Shown with 0.1.23 as installed (`research/2026-12-20-0.1.24/inventory/`); from 0.1.15 on by the code, not run. No other variable came through `option_env!`: a server started with a secret in a variable of its own and with `RUSTERPRET_TOKEN` gave a crate `None` for both, then and now. A secret was readable only if it stood in one of those values. Now the compiler of a crate gets `CARGO_PKG_…`, `CARGO_CRATE_NAME`, `CARGO_PRIMARY_PACKAGE` and the two paths of the manifest as placeholders, and nothing else; the variables by which Rusterpret routes the call are gone from it as well.
- **The text of a diagnostic named the path of the toolchain and of the cargo home,** in `report` of `describe`, in the body of `run` and `evaluate` and in the answer to a browser, while the data beside it, `diagnostics`, held the placeholders. That was meant so in 0.1.16, to keep the text of 0.1.15. A program could read the path with a type error made on purpose. Shown with 0.1.16, 0.1.20 and 0.1.23, each as installed (`research/2026-12-20-0.1.24/text.txt`). Now, while the interface is on, the text goes through the replacement of 0.1.23 and names `<toolchain>`, `<cargo-home>` and `<cache>`; the text and the data name the same file, line and column. Without the interface the text is the compiler's, byte for byte. This is a change of behaviour on purpose: a program that read a real path out of that text finds the placeholder.
- **The path of a crate as a value,** the point 0.1.23 named as open: closed as described above. The test that held the open state is turned round.

### The price, and what stays open

- **A crate is trusted, and this version does not change that.** Found by the independent review on the candidate, and so in every version since 0.1.15: a crate of the cargo home or of a configured source is compiled by the real compiler, with the rights of the user who runs the server, and nothing bounds the files that compiler reads. A crate written for it includes, with `include_str!` or `include_bytes!` and an absolute path or `..`, a file of the cargo home, `/etc/hostname`, and through `/proc` the command line of the compiler, with the real paths, and the environment of the server, with its secrets and the token of the interface; the value reaches whoever asks the page. The number of the server's process does not have to be guessed for that: the text of a panic nobody caught names it, as natively. The emptied environment of this version closes `option_env!` and nothing more. What is enclosed behind the interface is the page and the local libraries. No way is known by which a program behind the interface brings a crate of its own into the source; the review looked for one. Giving the interface to a program you do not trust means trusting every crate in your source. To compile a crate inside Rusterpret, with a loader that reaches its folder alone, is 0.1.25, a version for that alone.
- **A crate that includes a file by the path of its manifest does not compile behind the interface:** `include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/data.txt"))` looks for the file below the placeholder. The page answers 500, and the message of cargo, on the machine of the server, names the file. Without the interface it runs as with `cargo run`. A test holds both.
- **The path of the served folder is not hidden** from a program behind the interface: `env!("CARGO_MANIFEST_DIR")` of the page, `current_dir`, `canonicalize` and `path::absolute` give it. Decided, and said in the README.
- **A guessed path can be confirmed.** The compiler may read the folders of the crates a project uses and the sources of the standard library also by their real path, so a page that includes a file there by a guessed absolute path compiles only when the guess is right. It reaches no content outside those folders. The replacement itself confirms a guess too, found by the independent review: a page that prints a guessed path of the cargo home, of the toolchain or of the cache folder, or puts it into a `compile_error!`, gets the placeholder back where the guess was right and its own text where it was wrong, many guesses in one request. In what a page printed, in the log and in the data of a diagnostic that is so since 0.1.23; in the text of a diagnostic it is new, where the real path stood before. Both were so before 0.1.24 or are weaker than what stood there, and they are open points after it; `CONTRIBUTING.md` says what closing it takes and what it would break.
- **A crate that asks for `HOME`, `PATH`, `TMPDIR` or `CARGO_HOME` is compiled again at every preparation of the dependencies** behind the interface, and so is every crate that depends on it, because cargo has the variable and the compiler was not given it. With three small crates that do not depend on each other a preparation takes 139 to 150 ms with and without that (`research/2026-12-20-0.1.24/recompiled.txt`); the independent review, with tiny crates that depend on the one that asks, saw 200 ms where it is 140 ms otherwise, in three of three runs. For a crate deep in a tree it is the whole tree above it. To be lifted in 0.1.25.

### What the review found in the candidate of 0.1.24

On the state `50f6ad9`, whose program is the one that is published. The reviewer wrote none of the code, laid 42 sources of a place in a crate, a page and a local library beside nine spellings of the cargo home, and said to release. Three findings, none of them an obstacle, all of them now in the documents, and a mutation that stayed green:

- **A crate reads any file,** the first point under "The price, and what stays open". Through `run` the reviewer got the command line of the compiler, the environment of the server with a secret and the token, a file of the cargo home and `/etc/hostname`, each with status 200, and the same with 0.1.23. No way was found for a program behind the interface to bring a crate of its own into the source: a directory source inside the served folder, a path dependency to a folder outside and a file with a dot through the interface were refused.
- **The crate compiled again takes every crate above it along,** which the developer had seen for the one crate only.
- **The replacement confirms a guess,** see above.
- **A mutation stayed green in the whole suite:** without the line that names the served folder among the places, no test failed. The line is reached by a module a page includes by the absolute path of a file of the served folder; a test holds it now.

### Not supported yet in 0.1.24

- A toolchain or a cargo home that lies inside the served folder was not tried with the interface.
- Behind the interface a crate that asks `option_env!` for `HOME`, `PATH`, `TMPDIR` or `CARGO_HOME`, and every crate that depends on it, is compiled again at every preparation of the dependencies.
- A placeholder in a path a page writes itself is resolved only in a file in the folder of the page; below it `<outside>` is the name of a folder.
- What 0.1.23 lists.

### Tests

- The suite has 382 tests where 0.1.23 had 372: 375 run in `quick`, and seven are ignored there as before. New are the places and the variables a crate can read, 19 cases through `run` with two cargo homes, in four spellings in the body, in what the page printed and in the log; the same project without the interface beside `cargo run` and beside a server with the interface at the same cache; a source of crates outside the cargo home; a cargo home named through a link; the one file of kept functions per mode; a place in the standard library for a page with an allocator of its own and after the kept functions of a page went beyond their limit; the text of a diagnostic through the browser's way, `describe`, `evaluate`, the log and a local library; a placeholder in nine paths a page or a local library writes itself; a module a page names by the absolute path of the served folder; and the crate that includes a file by the path of its manifest. Three tests of 0.1.16 that asked for the real path in the text of a diagnostic now ask for the placeholder.
- Two new crates for the tests: `rusterpret-test-places`, which gives out every place and variable, and `rusterpret-test-carried`, which includes a file by the path of its manifest.
- 25 mutations of the new code were built (`research/2026-12-20-0.1.24/mutations.txt`): 22 turn their tests red. Three stay green, each for a reason that is written down in `CONTRIBUTING.md`: a placeholder for a file nobody knows, which nothing reaches; the order of the placeholders, which matters only with a toolchain inside the served folder; and the wrapper leaving a member alone, which changes nothing. Two more were green at first and are red since their tests were sharpened: one folder of cargo for both modes, which the test did not see because its crate was compiled again anyway, and the kept functions dropped at their limit, which the test did not reach.
- The inventory of 0.1.23 was run again on the candidate (`research/2026-12-20-0.1.24/inventory/`): 60 cases that ask for a place or a variable in every way found, and two diagnostics. Behind the interface 0.1.23 as installed holds the cargo home in 12 lines of its answers, the toolchain in 6 and the cache folder in 1; the candidate holds none of them, raw, in hexadecimal, backwards or with another sign between the parts. Without the interface 61 of 62 lines are the same bytes with both programs; the one that differs holds the number of a process in the name of a folder.

### Measured

Measured against 0.1.23 as installed from crates.io, with both programs in turn, on an AMD Ryzen 9 3950X while a process of another user held one processor; the tables are in [`BENCHMARKS.md`](BENCHMARKS.md).

- **Without the interface a request costs what it cost.** The first request after a change of a page of 7 lines takes 6.484 to 6.771 ms beside 6.550 to 6.671 ms with 0.1.23, of 196 lines 37.075 to 39.309 ms beside 36.644 to 38.472 ms, an unchanged request of the smallest page 0.153 to 0.203 ms beside 0.164 to 0.203 ms. No line of the benchmark is slower beyond the spread of its runs.
- **Eight lines are faster and were not looked into:** the diagnostic of a type error 10.365 to 10.398 ms beside 10.459 to 10.558 ms, `fib(27)` 31.268 to 31.491 ms beside 31.796 to 32.547 ms, a request stopped by the step limit 483.3 to 484.5 ms beside 490.6 to 497.6 ms, and of the ordinary pages `collections.rs` 0.987 to 1.007 ms beside 1.024 to 1.040 ms, `abstractions.rs` 0.365 to 0.378 ms beside 0.384 to 0.417 ms, `details.rs` 0.788 to 0.817 ms beside 0.827 to 0.839 ms, `math.rs` 3.117 to 3.214 ms beside 3.221 to 3.346 ms and `integers.rs` 8.373 to 8.431 ms beside 8.646 to 8.713 ms. Nothing in this version was written for speed.
- **Through the interface,** where the new code runs, 0.1.24 was measured alone; the table of 0.1.23 comes from its own pass, so the two are no comparison in turn. The first request after a change of a page of 8 lines through the HTTP API takes 7.005 to 7.103 ms where the pass of 0.1.23 had 7.043 to 7.117 ms, of 196 lines 36.090 to 36.628 ms where it had 36.424 to 36.673 ms.
- **A crate that is compiled again costs its check at every start.** With a crate of 1,311 lines above one that asks for `HOME`, the preparation of the dependencies takes 197 to 213 ms at each of seven starts behind the interface, and 100 to 108 ms without it; 0.1.23 takes 99 to 103 ms in both modes. One pass.
- **The first start after a change of the mode compiles the crates once more:** 279 ms for the preparation of that project where 0.1.23, which has one folder of cargo for both modes, takes 101 ms.
- **Memory with 24 pages:** the server holds 82.7 MiB beside 82.8 MiB after the second edit of every page, the analysis process 135.4 MiB beside 138.2 MiB.
- **The program is 2.5 percent larger:** 2,592,016 bytes beside 2,528,600.
- Nothing of 0.1.24 was measured on a Mac.

### Verification of 0.1.24

`testctl.py full` passed on `fceca18`, on an isolated copy, with the reference client. Executed, all seventeen areas: format and lint of the program, of the fuzz package and of the guest, the 375 tests with 7 ignored, the page of the playground, the check with the TypeScript SDK 1.32.2, the tests with the standard library of `aarch64-apple-darwin`, of which two are left out as before, the deep random run with the seed 1797776577 over 20,000 rounds, 181 s of fuzzing for each of the four targets, in each nothing found in the budget, the cold start with 4 tests in 552 s, and the package. Taken over from an earlier run: nothing. Skipped: Miri and Loom, which have nothing to check. Incomplete: nothing. No schedule is set up. The commands of the README ran on the release build of `d25421b`. The program is the one of `d25421b` in all of this: the commits after it change documents and records.

After that run only documents changed; `quick` passed on the final state with 375 tests.

An agent of the team that did not write the code checked the candidate `50f6ad9` beside 0.1.23 (branch `review-0.1.24`, `research/2026-12-20-0.1.24-review/`) and said to release. What held: 42 sources of a place in a crate, a page and a local library, with nine spellings of the cargo home, gave no real cargo home, toolchain, cache folder or secret in the answers, in what a page printed, in `describe`, in the log or in the output of the server, raw, in hexadecimal, backwards or escaped; 30 cases of a path behind a placeholder reached the files of a crate the project uses and nothing else, and a file outside got the same refusal whether it exists or not; without the interface 41 cases were byte for byte those of 0.1.23 but for the number of a process and the name of the program; and the ways it tried to bring a crate of its own into the source were refused. Of its eleven mutations nine turned a test red; of the two that stayed green one has a test now, and the other changes nothing a case reaches. Its three findings are above. It ran the whole suite on `50f6ad9`, with 374 passed and 7 ignored, and read the difference up to `e5fca67`. Not checked by that agent: macOS, a cargo home with the layout of the registry of crates.io, a toolchain or a cargo home inside the served folder, paths that are not UTF-8, `rusterpret mcp` over standard input, the playground, crates from git, and time as a way to tell a right guess from a wrong one. The layout of the registry was then run once by the developer, with `adler2` 2.0.1 from the real cargo home of the machine: the diagnostic names `<cargo-home>/registry/src/…/adler2-2.0.1/src/lib.rs` with its line of source, and no answer holds the real path (`research/2026-12-20-0.1.24/registry.txt`).

On a Mac with Apple Silicon (macOS 27.3, APFS) the agent "Rusterpret Debugger" ran `50f6ad9` (`research/2026-12-20-0.1.24/mac-50f6ad9/`). Behind the interface a crate of a directory source was compiled by the compiler with the emptied environment, without `PATH` and without `DYLD_…`, from an empty cache, and the page answered `42` as the native program did, first prepared and then reused. A panic inside that crate was `index` at `<cargo-home>/vendor/rusterpret-test-faulty-0.1.0/src/lib.rs:2:5` in the answer, in the data, in the log and in the output of the server, with the cargo home of the server named through `/tmp` and the source through `/private/tmp`; neither spelling stood anywhere. Of 381 tests 290 passed in full, 1 passed without the peak of memory, 8 reported ok with their whole body left out because the agent had replaced `mkfifo`, none failed, 25 were ignored and 57 were left out by the rules of the machine of the check. Among those left out are eight of the ten new tests of the places, because their pages read a place or a path on purpose; the test of the text of a diagnostic and the one of the crate that includes a file by the path of its manifest ran and passed. Not run on a Mac: the confirmation of a guessed path, and the test added after that state.

### Publication of 0.1.24

Published on 2026-12-20: the commit `79e0bb7` with the tag `v0.1.24` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.24 on crates.io. Everything was pushed and published from the Linux machine, each step of the procedure as a command of its own: the tag and `main` were pushed and read back from the server before the crate was published.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-20-0.1.24/publication/`), while other agents built on the machine:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.24 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 20.7 seconds, the build 16.9 seconds, at a load of 9.8 when it began. The first start of the installed command took 15.4 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. The installed command has 2,592,232 bytes, 216 more than the build in the checkout; that was not looked into.
- What is new in this version, with the installed command. With `--api`, a page with a type error whose note points into the standard library named `<toolchain>/lib/rustlib/src/rust/library/alloc/src/vec/mod.rs:965:12` in `report` of `describe`, in the body of `run` and in the answer to a browser; the same page without `--api` named the real path of the toolchain. A project that uses `adler2` 2.0.1 from the registry folder of the cargo home of the machine, with `--api`: the diagnostic of a wrong call named `<cargo-home>/registry/src/index.crates.io-1949cf8c6b5b557f/adler2-2.0.1/src/lib.rs:170:8`, the corrected page answered 200 with `38600999`, and no line of the log held the real cargo home.
- An update: the same line, run for a directory that held `rusterpret` 0.1.23, replaced it with 0.1.24 in 15.3 seconds, the build 14.7 seconds. The first start after it prepared the standard library again and printed its address after 15.0 seconds, and it served `hello.rs` with `42`. The folder of 0.1.23 stayed in the cache folder next to the new one, with 101 MB and 101 MB. The command it installed has 2,592,232 bytes.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.24. 45.9 seconds in total, 19.9 seconds for the build, at a load of 7.4. A new bash in that home directory found `rusterpret`, whose first start took 14.8 seconds, and `hello.rs` answered `42`, then `48`. The command installed there has 2,596,272 bytes, 4,040 more than the one installed into an empty directory; that was not looked into.
- A fresh clone of the repository, at `79e0bb7` with the tag `v0.1.24`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 375 passed and 7 ignored, in 188.7 seconds. It ran once.
- The README that crates.io rendered for 0.1.24 holds `mcp-name: io.github.LEVOGNE/rusterpret` once. When this was written the MCP Registry listed 0.1.21 as the newest version; 0.1.22, 0.1.23 and 0.1.24 are not entered there. The entry is the coordinator's step and is recorded when it is there.
- Nothing of the published 0.1.24 has run on a Mac when this was written.
- Afterwards, on a Mac with Apple Silicon (macOS 27.3), the agent "Rusterpret Debugger" installed 0.1.24 from crates.io with `--locked`; the package is the tag `79e0bb7` (`research/2026-12-20-0.1.24/mac-published/`). Behind the interface a local crate answered `42` twice from an empty cache, and `43` after a change of the page in the same process, as natively. A panic inside it named `<cargo-home>` in the body of the answer, in `body` and `printed` of `run`, in the log of the interface and in the output of the server; `/tmp` and `/private/tmp`, the two spellings of its cargo home, stood nowhere. Of the 382 tests of the tag, run without a target named, 290 passed in full, 1 passed without the peak of memory, 8 reported ok with their body left out because `mkfifo` was replaced, none failed, 25 were ignored and 58 were left out by the rules of the machine of the check.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

### Mistakes and what they taught in 0.1.24

- **The version stood still for 18 hours, because a turn ended while its own run was in the background.** The thread that began 0.1.24 started `quick`, wrote that the end of the run would wake it, and ended its turn. Nothing woke it. It was the third time a thread stopped that way. The rule, now in the release procedure: a turn does not end while a run of its own is in the background; whoever waits, waits inside the turn. And the state is pushed before a turn ends, also unfinished: the work of that thread was in its working tree only.
- **A command read the home folder of the owner of the machine, because a variable was empty.** During 0.1.23 a command of the form `cd $R && grep -rL …` ran with `R` empty; `cd` without an argument went home, and `grep` read there recursively. It was stopped, and nothing was changed. The rule: a variable in a command that reads or writes recursively is written `${name:?}`, or the path is written out.
- **A test passed for a reason beside the one it was written for.** The test that a server without the interface does not take the results of one with it used a crate that cargo compiles again at every start anyway; with one folder for both modes it stayed green. A mutation found it. The project of that test has a second crate now, which asks for nothing.
- **The source was edited while a long test ran on it.** The first run of the cold start failed three of its four tests after eight minutes: they start the program cargo built and refuse one that is older than `src/main.rs`, and the developer had gone on writing. The guard was right. The run was repeated on the finished state.
- **The first pass of the measurement compared two programs with one number.** The candidate still said 0.1.23, as the installed older program does, and the two would have shared one cache folder, which the measurement keeps apart by the version. The log of the pass showed it in its second line, before the first run, and the pass was stopped; the number was raised first, as the release procedure does anyway, and the pass ran again.
- **A file of kept results depended on something that does not matter to it.** The kept library functions behind the interface were first one file per cargo home, though they hold places of the standard library only, and the file held the table of the real paths. The tests became 80 seconds slower, which was the sign. Now the file is one per mode and holds no path, and a test reads it for the path of the toolchain.

## 0.1.23 (2026-12-19)

0.1.23 is about the errors of a page, for a program that drives Rusterpret. Until now a panic, a limit that was reached and a refusal came as one text in the body, and the only data was the header `X-Rusterpret-Error` with four values. Now the same answer also says as data what happened, where, and through which calls, through the HTTP API and both ways of MCP. Nothing that was there changed: a program that read the text of 0.1.22 reads the same text. The tests are also set up so that a Mac can run them without a list kept by hand.

### An error of a page as data

- **A new member `error`** in the answers of `run`, `get` and `evaluate`, in `describe` for a page that was refused, and at the line of the request in `log`: `class`, which is the value of `X-Rusterpret-Error`, `kind`, `status`, `message`, `function`, `location` with file, line and column, and `trace`, the chain of calls. The browser's way gets one header more, `X-Rusterpret-Error-Kind`. The README describes every part under "The operations".
- **Twenty kinds, each of them produced by a test:** `panic`, `overflow`, `division`, `index`, `unwrap_none`, `expect_none` and `unwrap_err` for a panic; `stack`, `steps`, `memory` and `lock` for a limit; `abort`, `exit` and `access`; `unsupported`, `outside` and `hidden`; `response`; `diagnostic` and `compiler`. The kind of a panic comes from the function of the standard library the panic went through, as read in the source of the pinned toolchain, and not from the text of the message. A way the list does not hold is `panic`, never another kind.
- **The message and the place are those of native Rust.** One file with 54 ways to fail or to end, `tests/programs/errors.rs`, is compiled natively and served. For the 46 that panic natively, the message, the file, the line and the column of `error` are those of the native output, through the HTTP API, MCP over HTTP and MCP over standard input, and the three ways give the same data. Among them are a panic in a closure, in a generic function, in a function of the standard library that names its own place (given with `<toolchain>` for its folder), one caught by `catch_unwind`, which is no error, `resume_unwind`, a panic in a destructor while another one unwinds, which is `abort`, and `std::process::exit`.
- **A local library and a crate of a registry.** A panic in a path dependency names `mylib/src/lib.rs` with the line and column `cargo run` names, and the chain of calls names the functions of the library with their places. A panic inside a crate in the cargo home names `<cargo-home>` and the rest of the path, with the line and column of `cargo run`.
- **The chain of calls has at most 32 entries,** the innermost first. A function of the page or of a local library comes with the file, the line and the column of the call it was in, a function of the standard library or of a dependency with its name. Of a longer chain the innermost 24 and the outermost 8 stay, so the entry point is always there: a recursion that reaches the limit of 1,000 calls answers with 32 entries and `omitted` 968.
- **Limits, and what does not leave the folder:** a message of at most 4,096 bytes of JSON and a name of at most 256 bytes; a file outside the served folder only as a placeholder; for a refusal that names nothing on purpose, `error` names nothing either, which the test of `[env]` behind the interface holds for the new member. The page of the playground sets what a server answers as text only, which a test holds.

### The tests on a Mac without a list kept by hand

The checking agent on the Mac left 50 tests of 0.1.22 out by a list of names. By his list of 2026-12-17 the tests now decide for themselves:

- **A capability is shown before a test uses it.** `Ground` in the tests makes a symbolic link, a hard link and a hard link of a link, a named pipe, and a folder swapped for a link while it is open, and looks whether the standard library of another target is installed. 24 tests ask it first and print `not run on this platform` with what is missing; one test prints what was shown.
- **The processes a server leaves are found through `ps` where there is no `/proc`:** those below the server by their parents, noted while it runs, and those of the process groups they lead, each known by its number and the time of its start. A first form asked `ps` for the environment alone and found nothing on the Mac of the check, where `ps` does not show the environment of a program of the system such as `/bin/sleep`; an empty list would have passed every check that nothing is left. So a line of `ps` that cannot be read ends the test, every test names the kind of process it has to have met below the running server before it checks that none is left, the control process is the program of the tests itself, and a test holds that children without a mark are found below their parent and after it. The three tests that were ignored outside Linux for `/proc` run where a named pipe can be made. With `RUSTERPRET_TEST_PS` set the Linux machine takes the way through `ps` too, and the tests of the processes pass with it.
- **A part of a test that is not run is written down.** A test that passes prints nothing, so a line `not run on this platform` was lost. Every such part now adds a line with the test and the reason to a file, one per run, and `testctl.py` reports their number: two on the Linux machine, the two cases of a name in another form on a file system that tells the forms apart.
- **Fifteen tests are ignored outside Linux, each with its reason in the attribute:** they try the border of the served folder or of a session on purpose, route the run of the compiler, or swap a manifest while cargo waits, which the machine of the check does not allow. `CONTRIBUTING.md` lists them. `cargo test -- --ignored` runs them.
- **None of this had run on a Mac when it was written.** What the checking agent found there is under "Verification of 0.1.23".

### Security and correctness: a place outside the served folder behind the interface, in 0.1.15 to 0.1.22 as published

- **Behind the interface, the body of a runtime error, what a page printed and the log named the absolute path of the cargo home** when a crate there panicked: `panicked at` and the whole path of its source, a place outside the served folder that holds the name of the user. The independent review found it while it laid the new member, which masked the path, beside the body, which did not. It was shown with every version from 0.1.15, the first that ran a crate, to 0.1.22, each as installed (`research/2026-12-19-0.1.23/place.txt`); a path of the toolchain came the same way.
- **Now, while the interface is on, these three carry the placeholders of the diagnostics:** `<cargo-home>`, `<toolchain>` and `<cache>`. Without the interface the path stays, as `cargo run` prints it. What a page prints is text of the program, and the replacement meets every text there that holds such a path, also one the page prints itself. The body of a page that answers is not touched.
- **Open: a program behind the interface can still read the path and give it out.** The replacement closes what Rusterpret itself wrote: the text of an error, the output and the log, where the path stands as cargo and the compiler spell it. A page can read the same path as data, as the place of a panic it caught or as `file!()` of a crate, and return it or print it in a form the replacement does not know; the reviewer did it in hexadecimal and backwards. The test `left_open_by_0_1_23_a_page_behind_the_interface_reads_the_place_of_a_crate_and_gives_it_out` holds that state. To close it at the source is the first point of 0.1.24.
- **After a panic that was caught, an abort named the function of the caught panic.** `catch_unwind` around an overflow in `nested`, then `std::process::abort()` in `run`, answered ``runtime error in `nested`: the program aborted`` in 0.1.22. The machine kept the last panic also after it was caught. Now a panic that is caught is forgotten, and the body says `run`.

### What the review found in the candidate of 0.1.23

On the state `acdd58b`, none of it published. The reviewer laid 71 cases of its own beside the native program, of which 61 agreed:

- **An abort or an exit after a caught panic took the place and the chain of the caught one,** from the same cause as the body above.
- **`std::panic::panic_any` gave no message, no place and no chain,** because it does not pass the handler the member was read from. Now the message is what the standard library itself makes of the payload, `Box<dyn Any>` or the text of a `&str` or a `String`, and the place and the chain are those of the call, as native Rust prints them; the body carries the same line now, where it said `a panic without a message left the page`. `resume_unwind` prints nothing natively and carries no place here.
- **The overflow of `pow` and of the `strict_` methods was `panic`,** because they panic through functions of their own. They are `overflow` now, each with a case beside the native program; `strict_div` goes through the ordinary division, by zero `division` and otherwise `overflow`.
- **The first correction left two holes, found on it by the coordinator and the reviewer.** The replacement of a place behind the interface took what a page printed only when all of it was text: one byte that is no UTF-8 before the panic, and the path was back. It works on the bytes now. And a payload thrown inside a crate got the place of the call in the page, where native Rust names the place in the crate; now it gets no place.
- **On the Mac, the first way through `ps` found nothing, and the lines of the parts that were not run were swallowed,** see the section about the tests on a Mac.

### Not supported yet in 0.1.23

- An error of the interpreter itself carries no `error`; its status, its header and its body say it.
- A payload thrown with `panic_any` inside a crate or the standard library comes with its message and its chain of calls and without a place: natively the place is the one inside the crate, which `printed` carries. The body says `a panic without a message left the page` for it, as in 0.1.22.
- A read or write outside the memory of a request (`access`), and a limit of steps or of memory reached inside a function of the page, come with the function and without a line.
- A name of a member or of a path dependency in another Unicode form than its folder's, on a file system that takes the two for one, stays 501. To take the same folder for the same name, every check of a member would have to work with the name the folder has while the copy for cargo keeps the written one, and no file system of the Linux machine can show the case; it is left for a round on a Mac.
- What 0.1.22 lists: workspaces without a package at their root, `default-members` beside the page, patterns behind the interface, build scripts and procedural macros.

### Tests

- The suite has 372 tests where 0.1.22 had 362: 365 run in `quick`, and seven are ignored there, which are the benchmark, the endurance run, the four of the cold start, and a helper the tests start as a process of their own. A test holds that the example of `error` in the README is what the server gives for the page of the README. New are the catalogue of errors beside the native program through the three ways, the limits and the borders of a request as kinds with a chain of 1,000 and of 100 calls, the log and `evaluate`, the local library and the crate beside `cargo run`, the way through `ps` beside `/proc`, and the capabilities that are shown. Six tests of earlier versions also look at the new header or the new member: the lock that reaches its limit, the analysis that fails, `panic = "abort"`, `[env]` behind the interface, the diagnostic in the playground, and the reference client, which makes three more checks.
- A new crate for the tests, `rusterpret-test-faulty`, panics inside its own code.
- 25 mutations of the new code and of the control of the processes in the tests were built (`research/2026-12-19-0.1.23/mutations.txt`): all 25 turn their tests red. The review built 14 of its own on the candidate, of which two stayed green, and three on the control of the processes, which all stayed green; tests were written for each of the five.

### Measured

Measured against 0.1.22 as installed from crates.io, with both programs in turn, on an AMD Ryzen 9 3950X while a process of another user held one processor; the tables are in [`BENCHMARKS.md`](BENCHMARKS.md).

- **A request that answers costs what it cost.** The first request after a change of a page of 7 lines takes 6.52 to 6.65 ms beside 6.44 to 6.69 ms with 0.1.22, of 196 lines 36.38 to 36.72 ms beside 37.49 to 39.03 ms, and every other line of the benchmark overlaps but one: an unchanged request of the smallest page lies at two levels, 0.145 to 0.158 ms and 0.168 to 0.196 ms, in the runs of both programs alike over two passes. The cause was not determined.
- **A request that fails carries more through the interface.** The answer of `run` for an overflow one call below `run` has 873 bytes beside 496 and takes 0.444 to 0.501 ms beside 0.372 to 0.431 ms; below 100 calls 2,697 bytes beside 501 and 0.435 to 0.552 ms beside 0.434 to 0.503 ms; a recursion to the limit of 1,000 calls 2,468 bytes beside 388 and 0.358 to 0.461 ms beside 0.334 to 0.397 ms. Through the browser's way the bytes are the same and the times overlap. These three passes ran once, while another agent built on the machine.
- **Memory with 24 pages:** the server holds 82.8 MiB beside 82.3 MiB after the second edit of every page, the analysis process 135.0 MiB beside 134.1 MiB. The places of the instructions are kept for the functions of a page and of a local library only.
- **Found by this measurement and corrected before it was repeated:** every preparation of a page took 2.6 ms longer than with 0.1.22, see the mistakes below.
- **Three lines are faster and were not looked into:** `math.rs` 3.115 to 3.198 ms beside 3.374 to 3.404 ms, `integers.rs` 8.305 to 8.394 ms beside 8.911 to 9.426 ms, and a request stopped by the step limit 488.8 to 491.4 ms beside 517.1 to 524.4 ms.
- **The program is 2.3 percent larger:** 2,528,600 bytes beside 2,471,544.
- Nothing of 0.1.23 was measured on a Mac.

### Verification of 0.1.23

`testctl.py full` passed on `bdcfc51`, on an isolated copy, with the reference client. Executed, all seventeen areas: format and lint of the program, of the fuzz package and of the guest, the 365 tests with 7 ignored, the page of the playground, the check with the TypeScript SDK 1.32.2, the tests with the standard library of `aarch64-apple-darwin`, of which two are left out as before, the deep random run with the seed 1797694880 over 20,000 rounds, 181 s of fuzzing for each of the four targets, in each nothing found in the budget, the cold start with 4 tests in 540 s, and the package. Taken over from an earlier run: nothing. Skipped: Miri and Loom, which have nothing to check. Incomplete: nothing. No schedule is set up. A run before it, on `bfd29dd`, failed in the deep random run with the seed 1797690842 and passed in the other sixteen areas (`research/2026-12-19-0.1.23/full/`); what it found is among the mistakes below. The commands of the README ran on the release build of `873a999`. The program is the one of `873a999` in all of this: the commits after it change tests, documents and records.

After that run only documents changed; `quick` passed on the final state with 365 tests.

An agent of the team that did not write the code checked the candidate in three rounds beside native Rust (branch `review-0.1.23`, `research/2026-12-19-0.1.23-review/`). On `acdd58b`, with 71 cases of its own, it found the three faults named above (the abort after a caught panic, `panic_any`, the overflow of `pow`) and said not to release. On `a916e90` these were corrected, and it found the output that is no UTF-8 and the payload thrown inside a crate. On `0fd5a12` it found all five corrected, and that a page can read the path of a crate itself, which is open and documented by the coordinator's decision. It read the difference to `873a999` and the three lines of `bdcfc51` in the tests and did not run them. Without the interface, 106 answers and the output of the server were byte for byte those of 0.1.22 except the bodies named above and the new field of a line of the log. Its 11 mutations of the product all turned a test red at the end. Not checked by that agent: macOS, `quick` and `full` as a whole, and the playground in a browser.

On a Mac with Apple Silicon (macOS 27.3, APFS) the agent "Rusterpret Debugger" ran `a07c2e6`, `4fb184c` and `a916e90` (`research/2026-12-19-0.1.23/mac-a07c2e6/`, `mac-4fb184c/`, `mac-a916e90/`). On `a07c2e6`: an overflow and a panic inside the standard library gave the message, the file, the line and the column of native Rust through the HTTP API and MCP, and the way through `ps` found nothing for `/bin/sleep`, which changed how the processes are found. Of 368 tests 283 ran and passed, 8 more returned at the probe of a named pipe, which he had switched off, 1 failed, 24 were ignored by an attribute and 52 left out by the rules of his machine. On `4fb184c`: two children without a mark were found below their shell and after it, by number, start and group; the test of that failed once more at a part that still asked for the mark of `/bin/sleep`, which `a916e90` replaced by the helper of the tests. `cargo test` without a list kept by hand did not run there for 0.1.23. On `a916e90` nothing failed: of 371 tests 292 passed in full, 2 passed without their comparison with `/proc`, 8 returned at the probe of a named pipe, 25 were ignored by an attribute and 44 left out by the rules of his machine; both tests of the processes passed, and through MCP `panic_any`, the overflow of `pow` and the abort after a caught panic answered as the review asked. On `0fd5a12`, whose program differs from the released one only in the length corrected in `873a999`, nothing failed either: with the cargo home written in another case than its folder, the body, `printed` and the log named a crate there as `<cargo-home>/vendor/…` throughout; of 371 tests 290 passed in full, 2 in part, 8 returned at the probe of a named pipe, 25 were ignored and 46 left out. Not run on a Mac when this was written: the tests of the processes that need a named pipe, the playground in a browser, which was read in its source only, and a page that reads a path itself.

### Publication of 0.1.23

Published on 2026-12-19: the commit `aa8f23b` with the tag `v0.1.23` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.23 on crates.io. Everything was pushed and published from the Linux machine. The crate was published about a minute before the tag was pushed, against the order of the release procedure: the first push failed, and its failure did not stop the next command. Both come from the same commit; see the mistakes below.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-19-0.1.23/publication/`), while another agent built on the machine:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.23 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 16.9 seconds, the build 14.6 seconds, at a load of 7.1 when it began. The first start of the installed command took 14.9 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. The installed command has 2,528,664 bytes, 64 more than the build in the checkout; that was not looked into.
- What is new in this version, with the installed command and `--api`. The page of the README with `x=2000000000` answered the browser with 500, `X-Rusterpret-Error: runtime`, `X-Rusterpret-Error-Kind: overflow` and the text of 0.1.22, and `run` with the member `error` the README shows: `overflow`, `attempt to multiply with overflow`, `hello.rs` line 2 column 5, and the two calls. With `x=7` it answered 200 without `error`. A recursion without an end answered `stack` with 32 calls of 1,000, `truncated` and `omitted` 968, the innermost `down` and the outermost `run`. `describe` of a page with a type error carried `diagnostic` with `mismatched types` and its place. `log` carried the error at the lines of the three requests that failed.
- An update: the same line, run for a directory into which the installer had put `rusterpret` 0.1.22, replaced it with 0.1.23 in 15.0 seconds, the build 14.3 seconds. The first start after it prepared the standard library again and printed its address after 16.2 seconds, and it served `hello.rs` with `42`. The folder of 0.1.22 stayed in the cache folder next to the new one, with 101 MB and 101 MB. The command it installed has 2,528,664 bytes.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.23. 64.7 seconds in total, 21.7 seconds for the build, at a load of 7.7. A new bash in that home directory found `rusterpret`, whose first start took 32.9 seconds at a load above 20, and `hello.rs` answered `42`, then `48`. That start ran a few minutes after the installation, because a script of the check was missing at the first call. The command installed there has 2,532,928 bytes, 4,264 more than the one installed into an empty directory; that was not looked into.
- A fresh clone of the repository, at `aa8f23b` with the tag `v0.1.23`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 365 passed and 7 ignored, in 188.5 seconds. It ran once.
- On a Mac with Apple Silicon (macOS 27.3, arm64) the agent "Rusterpret Debugger" installed 0.1.23 from crates.io with `--locked` into a fresh cargo home (`research/2026-12-19-0.1.23/mac-published/`). The package names the commit of the tag, `aa8f23b`. One server process answered a page with 200 and `113`, and with 200 and `227` after the page was overwritten. Through MCP the installed command gave for three cases of `tests/programs/errors.rs` what native Rust gave there: `Box<dyn Any>` at `errors.rs:101:15` for a value thrown with `panic_any`, `attempt to exponentiate with overflow` at `<toolchain>/lib/rustlib/src/rust/library/core/src/num/mod.rs:437:5`, and for an abort after a caught panic the kind `abort` at `errors.rs:90:25`, where native Rust ends with SIGABRT and names no place. With a cargo home spelled in another case, the body, `printed` and the log named `<cargo-home>` and not the path. Of the 372 tests of the tag, each run alone without a target named, 290 passed in full, 2 passed without one part (the peak of memory, the comparison through `/proc`), 8 reported ok with their whole body left out because the agent had replaced `mkfifo`, none failed, 25 were ignored and 47 were left out by the rules of the machine of the check. His first checkout had taken the branch of the same name instead of the tag; the counted run used the full name of the tag.
- Before the publication the same agent had run the commit `0fd5a12` there (`research/2026-12-19-0.1.23/mac-0fd5a12/`), a run the verification above does not name: of its 371 tests 290 passed in full, 2 without one part, 8 reported ok with their whole body left out, none failed, 25 were ignored and 46 were left out.
- The README that crates.io rendered for 0.1.23 holds `mcp-name: io.github.LEVOGNE/rusterpret` once. When this was written the MCP Registry listed 0.1.21 as the newest version; neither 0.1.22 nor 0.1.23 is entered there. The entry is the coordinator's step and is recorded when it is there.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

### Mistakes and what they taught in 0.1.23

- **The first measurement was disturbed by the one who measured.** While `measure.py` ran, the developer built and ran tests in the same thread, for the correction the Mac had asked for, and counted on the script to repeat a disturbed run. The script notices only what crosses its threshold. The measurement was stopped and thrown away, and it ran once more from its beginning while code and tests rested. The rule: while a measurement runs, the thread that measures writes documents and nothing else.
- **Product code changed after the state was reported as fixed.** Three descriptions of tools were written into the program after the commit that the reviewer and the Mac had been given. Words only, but they are published, and a check counts for the state it read. The rule was there since 0.1.21; what was missing was to take a description for code. The fixed state was named again, with the command that shows the difference.
- **A check that nothing is left held nothing on the platform it was written for.** The way through `ps` was tried on Linux by forcing it there, where `ps` shows the environment of every process of the user. On macOS it does not show the one of a program of the system, and the list was empty for exactly the helpers the tests look for. Forcing a way on another platform shows that the code runs, not that its ground holds there. The rule: a check that expects an empty list first has to find what it looks for, on the same machine, in the same run.
- **A change to what appears behind the interface was not run through the deep run before `full`.** The replacement of a place also met the path of the toolchain in what a page printed, and the test of the 172 pages of the review compares that output with the native program byte for byte. `quick` runs a sample of their inputs and passed; `full` ran them all and failed in the area `random-deep`, after 45 minutes. The comparison now reads the placeholder for the folder of the toolchain and nothing else, a mutation that changes one line of the output still turns it red, and `full` ran again. The rule: a change to what an answer behind the interface holds runs the deep comparison before `full`.
- **A step that cannot be undone ran behind a command whose failure a pipe had swallowed.** The push of `main` and of the tag was written in one chain with `cargo publish`, with its output led through `tail`. The push failed, because the working branch on the server had the name of the tag, `v0.1.23`; the chain saw the success of `tail` and published the crate. The push was repeated at once with the full names, and tag and crate are the same commit. The rules, now in the release procedure: every step of it is a command of its own whose exit code is read before the next, and a working branch never has the name of a tag.
- **A length stood beside the list it counts, and a correction changed only the list.** The correction of `panic_any` added a seventh function to the functions around a request; the number a kept list of them has to have, to be taken again, stayed six. Nothing answered wrongly: every preparation of a page looked the functions up again and took 2.6 ms longer than with 0.1.22. The measurement found it, in all three pairs. The developer had seen the first pair, stopped the pass, then read a file while the script was rewriting it, took the difference for the spread of the machine and reported that; the whole phase, read after it had ended, said otherwise. The list is an array of that length now, so the compiler holds the two together. The rule: a file of a measurement is read only when the run has finished writing it, and a difference of a third is not spread until two runs of the same program show it.
- **A line that says a part did not run was printed where nobody reads it.** The test harness shows the output of a test only when it fails. The reviewer found it by reading; the lines now go to a file that is counted.

## 0.1.22 (2026-12-19)

0.1.22 is about workspaces. A project whose `Cargo.toml` names members beside its package answered 501 until now. A matrix of 41 such projects was laid beside `cargo run` first, with the installed 0.1.21 and with a build in which that one refusal was switched off: no project answered with another value than `cargo run` printed, members named by a pattern answered 500 where `cargo run` runs, and one form answered where `cargo run` fails. The refusal is gone, the patterns are followed, and the matrix, 49 projects by now, is part of the tests. Before the release an agent that did not write the code and the checking agent on a Mac found ways to a wrong answer, to a server that waits and to a question a program behind the interface could put about hidden files, one of them in the published 0.1.19 to 0.1.21; they are closed and described below. 0.1.22 is developed and tested on Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04), on top of 0.1.21.

### Workspaces

- **A workspace with members runs.** The page is the package at the root of the workspace, as before, and its members are local libraries like any path dependency: the page uses them, a change of one gives the new result at the next request, and the lockfile is the one `cargo run` writes, with every member in it, also one nobody uses. An empty `[workspace]` beside a path dependency, which makes that library a member by itself, was refused as well and runs now.
- **What a workspace gives its members is taken as cargo takes it:** `[workspace.package]` with version and edition, `[workspace.dependencies]` with a path, with features and taken as optional, in dev and build dependencies, `[workspace.lints]` for the members that ask for them and for the page, `[workspace.metadata]`, the profiles and the `resolver` of the root, also a profile for one package. A profile in the manifest of a member is not looked at, as with cargo.
- **A member nobody uses stays out of the way.** No feature it asks for reaches a member it shares with the page, with the resolver 1, 2 and 3. Its build script and its procedural macro run nowhere, which a test holds with a mark such a script would leave, and its source is not read, so one that does not compile stops nothing. A member the page uses and that has a build script is refused with 501 and its name, as any local library.
- **Members by a pattern.** `members = ["crates/*"]` is followed with `*`, `?` and a set in brackets, in any part of the path, and `exclude` takes folders out as with cargo. 18 patterns are laid beside `cargo run` in a test: a name that starts with a dot is met, `[!ab]` leaves out and `[^ab]` does not, a pattern that meets a file takes no member from it, and one that meets nothing fails as cargo fails. `./` before a path in `members` and in `exclude` is taken as cargo takes it. A pattern with `**` is refused with 501, and so is one that meets more than 256 folders, one for which more than 4096 entries of folders would be read, and one with a part of more than 255 characters or more than 16 `*`.
- **While the interface for programs is on, `members = ["crates/*"]` answers 501.** A pattern of cargo meets names that start with a dot, so its answer would tell a program behind the interface whether such a name is there. There a part of a pattern that begins with `*`, `?` or a set that holds the dot is refused, and the answer names the way out: `members = ["crates/[a-z]*"]`, which runs with and without the interface, or the members one by one. Without the interface `crates/*` runs as with cargo.
- **The folder below a pattern is watched.** A folder that arrives there, one that gets its manifest later and one that goes change the workspace at the next request, without a restart and without a change of any file that was read before; the lockfile follows. The folder is watched by the names in it, so a member that arrives is seen also when the time of the folder is set back, as `tar` and `rsync -t` set it. The same holds for a member an agent writes through `write` of the interface.
- **A member passes the checks of a path dependency before its manifest is read:** one reached through a link or outside the served folder and one whose manifest is no regular file are refused with 501, and while the interface is on also one below a name that starts with a dot. A named pipe as the manifest of a member below `.m/*` is answered with 501 at once with the interface on. A folder that `exclude` names is neither checked nor read, as with cargo: a named pipe as its manifest stops nothing. A member named by an absolute path is refused before cargo is asked.

### Where `cargo run` does not run the page

- **`default-members` without the package at the root is refused with 501.** `cargo run` in such a folder looks for a binary among the default members and does not take the page; the probe build answered 200 with the page there. The reason names `default-members` and `cargo run -p`.
- **`default-members` that name a member beside the package at the root are refused with 501 as well.** `cargo run` in such a folder builds every default member and unites their features with those of the page. With a default member that turns on a feature of a library the page uses, `cargo run` printed `100` where the page alone prints `1`, with the resolvers 1, 2 and 3; a default member that does not compile stops `cargo run`; and one with a binary of its own leaves cargo unable to tell which binary to run. The first candidate refused only the last form and answered 200 with `1` for the others, which the independent review found. With `default-members = ["."]`, or without the key, the page runs as before.
- **A refusal for the shape of the workspace writes no lockfile.** The checking agent found on the Mac that 0.1.21 wrote `Cargo.lock` at the start of a project it then refused, where `cargo run` fails before it writes one. For a workspace without a package at its root, for the two forms of `default-members` above, for a pattern with `**` and for a manifest that is too large the refusal comes before the lockfile now, which tests hold.
- **The served folder as a member of a workspace above it stays refused,** now with that reason where the interface is off: the lockfile, the profiles and `[patch]` of such a project lie outside the served folder. Nothing is written, neither in the served folder nor above it.

### Security and correctness: a manifest of a local library over 16 MiB, in 0.1.19 to 0.1.21 as published

- **A change in the `Cargo.toml` of a local library of more than 16 MiB was not seen, and the page went on answering with the old value.** Found by the independent review, with a path dependency whose manifest has 18 MB and whose default feature is switched to another of the same length: `cargo run` prints `100` and then `1`; 0.1.19, 0.1.20 and 0.1.21 as installed from crates.io answered 200 with `100` both times. 0.1.18 answered 500 for such a project. The manifest was read whole for cargo, but it was watched for changes only up to 16 MiB, and beyond that only as "a large file". 0.1.21 had written down that a manifest of a library of 17 MiB is accepted; that was the mistake.
- **Now such a manifest is refused with 501 and the reason, unread, and no lockfile is written,** for a member of a workspace, used or not, and for a path dependency alike. `cargo run` reads a manifest of that size; a project with one has to make it smaller to run here. A test lays the three forms without and with the interface and takes each from small to large and back, and changes a large one with the same length.

### What the review found in the first candidate of 0.1.22

Besides the two points above (`default-members` beside the root and the manifest that is too large), on the state `2dc276b`, none of it published:

- **A pattern with many `*` could hold the preparation for good.** The comparison of a pattern with a name tried every way to split the name; `*a*a*a*a*a*a*a*a*b` against a name of 60 letters `a` waited more than 30 seconds where `cargo run` answers at once, and an agent could write such a manifest through the interface. The comparison now goes back to the last `*` only, and a part with more than 16 `*` or more than 255 characters is refused.
- **The manifest of a member behind a link was opened and read although the member was refused.** The answer was 501 and nothing of the file reached an answer or the log, but the file behind the link, also one outside the served folder, was opened at every request to see whether it had changed. A member is watched now only after it passed its checks; one that is refused is watched without following a link, so that the project runs at the next request once the link is gone. With a named pipe behind such a link the first answer took 30 seconds without the interface, because cargo was asked in the real folder for the reason; that question is no longer put once a member is refused.
- **Behind the interface a pattern told a program whether a name that starts with a dot exists.** The patterns of cargo meet such names, and the answer to `members = ["?env"]` was 200, 500 or 501 by what lay there; `[.]hid/secret` told the same about a guessed path below such a name. While the interface is on, a part of a pattern that begins with `*`, `?` or a set that holds the dot, and one written with a dot at its start, is refused with 501 now before any folder is listed. `crates/[a-z]*` and `crates/lib-*` run behind the interface; `crates/*` runs only without it. A test lays eleven forms with six states of such a name each and holds that the answer, the state the interface describes, the lockfile and the log are the same.
- **`exclude = ["./m/out"]` did not exclude, and `members = ["./m/*"]` answered 500** where `cargo run` runs. Both are taken as cargo takes them now.
- **On a Mac, a name in `members` in another case than the folder's was refused as "reached through a link".** The usual file system there does not tell upper and lower case apart, so `m/A` reaches the folder `m/a`, and cargo takes it. It is still refused with 501, now with the reason that the name is not the one the folder has, and before a lockfile is written; found by the agent "Rusterpret Debugger". On Linux this cannot be reached, so it is checked on the Mac only.

### Not supported yet in 0.1.22

- A workspace without a package at its root, the served folder as a member of a workspace above it, `default-members` that leave the page out or name a member beside it, a pattern for members with `**`, with more than 256 folders or with more than 16 `*` in one part, a member named by an absolute path, and on a file system that does not tell upper and lower case, or the two Unicode forms of a letter, apart (APFS) a name in `members` or in `path` that is not written as the folder is.
- A `Cargo.toml` of a member or of a path dependency of more than 16 MiB.
- While the interface is on, a pattern for members with a part that begins with `*`, `?` or a set that holds the dot, such as `crates/*`. Without the interface it runs.
- A member through a link, outside the served folder or, while the interface is on, below a name that starts with a dot.
- `[patch]` and `[replace]`, dependencies with a build script or a procedural macro, `links`, and what 0.1.21 lists beyond that.

### Tests

- The suite has 362 tests where 0.1.21 had 315: 356 run in `quick`, and six are ignored there, which
  are the benchmark, the endurance run and the four of the cold start. 28 of the new ones are cases
  of the matrix, each beside `cargo run` of a twin of its project, five of them without the interface
  only, because they name their members by `crates/*`. 20 are written by hand: the patterns beside
  cargo, the checks of a member before its manifest is read, the refusals without a lockfile, the
  member that arrives and goes, also with the time of its folder set back, the build script of a
  member nobody uses, the source that arrives after its manifest, the manifest of the same length,
  the manifest over 16 MiB, `default-members` beside the root, the member behind a link and the
  manifest that becomes a link, the name in another form of a letter, the pattern of many `*`,
  `./` before a path, `exclude`, the served folder below a workspace, and the test that no answer
  behind the interface depends on a name that starts with a dot. One test of 0.1.21, which held the refusal of members, went.
- Two cases of the matrix that were tests in the first candidate went with the decisions above:
  `default-members = [".", "u"]` and the member nobody uses with a manifest of 17 MiB answered 200
  there and answer 501 now, which the new tests hold.
- 40 mutations of the new code were built (`research/2026-12-17-0.1.22/mutations.txt`): 33 turn
  their tests red. Of the seven that stay green, two change only the time of a start and of a
  request, which the measurement shows; one takes out a second refusal of a workspace without a
  package at its root, which an earlier one covers; one keeps a part of a pattern where nothing lies
  and one lets `exclude` take out a member named by itself, and cargo answers alike for both; and
  two concern the name in another case, which only a file system that folds the case can show.

### Measured

Measured against 0.1.21 as installed from crates.io, with both programs in turn, on an AMD Ryzen 9
3950X while a process of another user held one processor; the tables are in
[`BENCHMARKS.md`](BENCHMARKS.md).

- **Watching every manifest by its bytes costs every request of a workspace with many members.** A
  page with five local libraries as members answers an unchanged request in 0.72 ms, the median of
  20 rounds. With 200 more members below a pattern it takes 5.02 ms: before every request the
  server reads the manifest of each member and the names in the folder of the pattern, about 0.02
  ms a member. A start takes 627.76 ms there beside 262.75 ms with five members, and the first
  request after a member arrived 932.80 ms beside 387.24 ms. This is the price of not trusting the
  time of a file; a way to pay it only when something changed is open work.
- **Five local libraries as members start faster than as path dependencies:** 262.75 ms beside
  312.62 ms, because cargo is asked once for all members and not once for every manifest. The first
  request after a change in the leaf takes 45.39 ms beside 43.21 ms.
- **The same project without a workspace answers as with 0.1.21,** except for 0.02 ms a request: a
  start 312.62 ms beside 313.30 ms, an unchanged request 0.63 ms beside 0.61 ms, the first request
  after a change in the leaf 43.21 ms beside 41.87 ms. The 0.02 ms are the question whether the
  manifest of a local library is a link, put before it is read.
- **The project of the first crate, three runs each:** a later start 118.69 to 130.03 ms beside
  115.96 to 125.19 ms, the first request after a change of `Cargo.toml` 115.19 to 116.92 ms beside
  115.45 to 116.24 ms.
- **Pages answer as in 0.1.21:** every line of the benchmark overlaps, an unchanged request 0.161 to
  0.192 ms beside 0.158 to 0.199 ms, the first request after a change of a page of 196 lines 36.29
  to 37.04 ms beside 36.75 to 40.40 ms, a request stopped by the step limit 524.94 to 528.72 ms
  beside 518.00 to 525.34 ms. Of the eleven pages of the tests asked 2,000 times, `system.rs` lies
  above what 0.1.21 showed, 0.520 to 0.535 ms beside 0.498 to 0.506 ms, and `doubled.rs` below; why
  was not looked into.
- **The program is 2.7 percent larger:** 2,471,544 bytes beside 2,407,392 of the build of 0.1.21.
- Nothing of 0.1.22 was measured on a Mac.

### Verification of 0.1.22

`testctl.py full` passed on `79599a0`, on an isolated copy, with the reference client. Executed, all
seventeen areas: format and lint of the program, of the fuzz package and of the guest, the 356 tests
with 6 ignored, the page of the playground, the check with the TypeScript SDK 1.32.2, the tests with
the standard library of `aarch64-apple-darwin`, of which two are left out as before, the deep random
run with the seed 1797668035 over 20,000 rounds, 181 s of fuzzing for each of the four targets, in
each nothing found in the budget, the cold start with 4 tests in 541 s, and the package. Taken over
from an earlier run: nothing. Skipped: Miri and Loom, which have nothing to check. Incomplete:
nothing. No schedule is set up. The cold start also passed alone before each push that touched the
way to cargo, on the states that became `81a84aa` and `8886800`. The commands of the README ran on the release build of
`8886800`. The program is the one of `8886800` in all of this: the commits after it change tests,
documents and records.

After that run only documents changed; `quick` passed on the final state with 356 tests.

An agent of the team that did not write the code checked the candidate in three rounds beside
`cargo run` (branch `review-0.1.22`, `7c8cf03`, `research/2026-12-19-0.1.22-review/`). On the first
candidate `2dc276b` it found, with 39 probes: the wrong value with `default-members` beside the
root, the change above 16 MiB that is not seen, also in the published 0.1.21, the pattern that holds
the preparation, the manifest read behind a link, `./` before a path, and a member that arrives
while the time of its folder is set back. On `2eb8059` all of these were corrected, and it found
that a pattern behind the interface told about a guessed path below a name with a dot. On `8886800`
it found nothing: 27 forms of a pattern, each as `members`, `exclude` and `default-members`, against
seven states of a name with a dot, 567 starts of a server with the interface, gave one answer per
form, with status, body and lockfile; a member named in so many words below a name with a dot
causes one `stat` and no opening and no listing; a name with an umlaut and a space, and paths with
`//`, `./` and `x/..`, are not refused wrongly; and the 39 probes answer as `cargo run`. Not checked
by that agent on `8886800`: the suite, the mutations, `full`, macOS, the test added in `34242eb`,
and the manifest that becomes a link, which it read and did not run.

On a Mac with Apple Silicon (macOS 27.3, APFS) the agent "Rusterpret Debugger" ran `2dc276b`,
`2eb8059` and `8886800` (`research/2026-12-17-0.1.22/mac-8886800/`). On `2dc276b` it found the
manifest of 17 MiB that answered 200 and the name in another case that was called a link. On
`8886800`, without a target named: of 361 tests 298 passed, none failed, 13 were ignored and 50 left
out by the rules of the machine of the check. The matrix of workspaces, 36 cases with 327 requests:
221 answers with the value of `cargo run`, 33 with the same kind of failure, 73 with 501, and none
with another value. A name in another case, as a member and as a path dependency, answered 501 with
the reason of the name in both modes, and no lockfile was there before the start, after the answer
or at the end. New there: a name whose Unicode form differs from the folder's is refused in all
eight combinations where cargo runs, which is a limit of this version. On `2eb8059` the lockfile was the
one of cargo byte for byte in all 28 states of the two cases that change it. The test added after
`8886800` has not run on a Mac, and nothing was measured there.

Added after the publication, on 2026-12-19: the agent "Rusterpret Debugger" checked the published
version on the Mac (macOS 27.3 on arm64, APFS; `research/2026-12-17-0.1.22/mac-v0.1.22/`). The
package of crates.io, installed with `--locked`, names the commit of the tag, `20153e5`. A page
changed under one server process and answered 200 before and after. The suite of the tag, run
without a target named: of 362 tests 299 passed, none failed, 13 were ignored and 50 left out, the
same 50 as on `8886800`; the test added after `8886800`, of a member named in another form of a
letter, passed there. A workspace with `members = ["crates/*"]` answered 200 with the value of
`cargo run` without the interface and 501 with the hint with `--api`, and `crates/[a-z]*` answered
200 with that value with `--api`. A member named in the other Unicode form of its folder answered
501 with the reason of the name in both modes, where cargo ran, and no lockfile was there before the
start, when the server was ready, after the answer or at the end.

### Publication of 0.1.22

Published on 2026-12-19: the commit `20153e5` with the tag `v0.1.22` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.22 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-17-0.1.22/publication/`):

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.22 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 16.0 seconds, the build 14.4 seconds, at a load of 5.4 when it began. The first start of the installed command took 15.1 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. The installed command has 2,471,544 bytes, as many as the build in the checkout.
- What is new in this version, with the installed command, on projects laid for it, each beside `cargo run` in a twin. A project with `members = ["crates/*"]`, a member the page uses and one nobody uses answered 200 with `1`, as `cargo run` printed, then `2` after a change of the member, and after a third member arrived below the pattern its lockfile named it and was byte for byte the one of `cargo run`. The same project with `--api` answered 501 with the reason that names `crates/[a-z]*`, and wrote no lockfile; with `members = ["crates/[a-z]*"]` and `--api` it answered 200 with `1` and the lockfile of cargo. A project whose `default-members` name a member beside the root that turns on a feature answered 501 without a lockfile, where `cargo run` printed `100`. A member with a manifest of 18,480,072 bytes answered 501, where `cargo run` printed `1`, and 200 with `1` once the manifest was small.
- An update: the same line, run for a directory into which `rusterpret` 0.1.21 had been installed from crates.io, replaced it with 0.1.22 in 15.4 seconds, the build 14.1 seconds. The first start after it prepared the standard library again and printed its address after 15.0 seconds, and it served `hello.rs` with `42`. The folder of 0.1.21 stayed in the cache folder next to the new one, with 101 MB and 101 MB. The command it installed has 2,471,544 bytes. The first try of this check failed before it reached the installer: the script of the check installed 0.1.21 with the stable toolchain of the folder it was called from; 0.1.21 was then installed with the pinned toolchain, and the check ran again.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.22. 38.1 seconds in total, 14.5 seconds for the build. A new bash in that home directory found `rusterpret`, whose first start took 17.9 seconds, and `hello.rs` answered `42`, then `48`. The command installed there has 2,475,512 bytes, 3,968 more than the one installed into an empty directory; that was not looked into.
- A fresh clone of the repository, at `20153e5` with the tag `v0.1.22`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 356 passed and 6 ignored, in 151.1 seconds. It ran once.
- The README that crates.io rendered for 0.1.22 holds `mcp-name: io.github.LEVOGNE/rusterpret` once. When this was written the MCP Registry listed 0.1.21 as the newest version; the entry of 0.1.22 is the coordinator's step and is recorded when it is there.
- Added on 2026-12-19: 0.1.22 is not entered in the MCP Registry. Two device codes of the sign-in, of 09:11 and 09:28 UTC on 2026-12-19, ran out unconfirmed. The registry lists 0.1.21 as the newest version, since 2026-12-19, 05:04 UTC, and 0.1.16.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

### Mistakes and what they taught in 0.1.22

- **A limit was applied where a file is watched and not where it is read.** Since 0.1.19 a file of
  cargo over 16 MiB is not read. The manifest of a local library was read without that limit and
  watched with it, and the two halves together gave a page that kept an old value. 0.1.21 even wrote
  down, as a decision, that such a manifest is accepted, and a test held the 200. A limit belongs to
  the reading, and the watching may never see less than the reading took.
- **The question was "which binary would cargo run", and it should have been "what does cargo
  build".** The first candidate refused a default member with a binary and served the page beside
  any other default member. `cargo run` builds them all and unites their features, so the page
  answered with another value than natively. The matrix had the case, with a member that changed
  nothing, and it agreed.
- **A comparison of patterns was written by recursion and nobody timed its worst case.** 18 patterns
  were laid beside cargo for what they meet, none for how long.
- **A member was put on the list of what is watched before it was checked.** The check refused it,
  and the watching read it all the same, through a link.
- **An oracle was first called a known limit.** A pattern behind the interface told whether a name
  with a dot exists. The first answer was to write it down for a later version; the reviewer then
  showed that it reached every guessed path below such a name. It is closed for all forms now, at
  the price that `crates/*` does not run behind the interface.
- **The development stopped for 33 hours with a commit that was only local.** The thread that built
  the first candidate ended in the middle of a measurement, and its last commit lay in its worktree.
  The coordinator pushed it from there. Every turn ends with a push now, to a branch `wip/` when the
  state is not ready.
- **A measurement was begun twice on code that changed afterwards.** Once in the first thread, and
  once more on `2dc276b`, ten minutes before the findings of the review arrived. Nothing of either
  is used. The release measurement runs after the verdict of the review.

## 0.1.21 (2026-12-17)

0.1.21 is about projects of several crates that depend on each other. A matrix of 37 such projects
was laid beside `cargo run` before anything was changed: none answered with another value, two
answered 500 where `cargo run` runs, and the lockfile differed from the one of `cargo run` in two
forms. These are corrected, and the matrix is part of the tests now. Two tests that failed once
under the load of others during the work on 0.1.20 no longer depend on timing. 0.1.21 is developed
and tested on Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04), on top of 0.1.20.

### Crates that depend on each other

- **A local library named only for another target no longer stops the project.** A library under
  `[target.'cfg(windows)'.dependencies]`, or under `cfg(target_os = "macos")` on Linux, is not
  built, and `cargo run` runs. 0.1.19 and 0.1.20 answered 500, "no matching package named ... found"
  (shown with both as installed; earlier versions were not run again): the copy of the project that
  cargo works on did not hold the manifest of that library. The copy holds the manifest of every
  path dependency the manifests name now, also of one that is not built, and of the libraries such a
  library names itself. It passes the same checks before cargo as a library that is built: a path
  that leads outside the served folder and a manifest that is no regular file are refused with 501.
  A change of its manifest is followed like the change of any other. While the interface is on, such
  a library below a name that starts with a dot is refused as one that is built; the first candidate
  answered 200 there, which the independent review found.
- **A library named by an absolute path in one manifest and by a relative path in another is refused
  with 501 and the reason.** Without the interface 0.1.19 and 0.1.20 answered 500 with cargo's
  "package collision in the lockfile": the absolute path leads cargo to the served folder and the
  relative one to its copy, and cargo takes the two for different packages. `cargo run` runs such a
  project; here it has to name the library by a relative path in both manifests. With the interface
  on, an absolute path stays refused as before.
- **What the matrix shows to answer as `cargo run`,** each with and without the interface, at a
  first and at a second start, at two requests in a row and after changes of the files without a
  restart: a library two others share with one `static`, a chain of three, a library renamed with
  `package`, two versions of one library and of one crate, one name for two different libraries in
  two crates, features united over several users, an optional library with its feature on and off,
  default features switched off, a crate with a crate of its own, a type of a crate that crosses a
  library and the page, a dev and a build dependency of a library, a cycle through a dev dependency,
  `[lints]` that hold for their own package only, `--cfg` from the environment and from a
  configuration in the page, a library and a crate, a denied lint that is capped for a crate, a
  profile for one package and for `"*"`, destructors of two libraries that write to a `static` of a
  third, a trait of a third library used generically, through `dyn` and by its `TypeId`, a type
  whose layout changes in the leaf and back, modules of the same name in two libraries, a crate name
  and a source path that differ from the package, a library inside the folder of another, and a
  change of the version and of the edition of the leaf.

### The lockfile

- **A lockfile loses what `cargo run` takes out of it.** When a library stops using another,
  `cargo run` writes the lockfile without that edge and without the package nobody needs any more.
  0.1.19 and 0.1.20 left such a lockfile as it was, because cargo accepts it with `--locked`; every
  answer was right, the file was not the one of `cargo run`. Now a lockfile that names a local
  package the plan of cargo does not hold is given to cargo in the copy, and it is written anew when
  cargo changes it there, and only then: a lockfile with a package for another target is not
  touched, neither its bytes nor its time.
- **A lockfile cargo writes before it fails is written here as well.** For a project cargo refuses
  after it has resolved the dependencies, such as one package under two names, `cargo run` leaves a
  new lockfile behind and fails. 0.1.19 and 0.1.20 failed as cargo does and wrote none.
- **A lockfile that would have to change and may not be written** answers 500 with the reason, as
  `cargo run` fails at it, also when it only names a package too many.

### Tests that waited for the wrong thing

- **The tests read the log of the server only when it holds the line of every answer they have
  read.** A thread of the tests keeps the log; a test could look into it before that thread had the
  lines the server wrote before the answer. With that thread slowed down by 5 ms a line, the old
  form failed in three of three runs of the suite and the new one passed three of three.
- **The test of the cargo that a newer state ends waits for the call that hangs.** It took a short
  call of cargo for the one that waits and counted again between two calls. Under 400 busy loops the
  old test failed in 5 of 10 runs beside the new one, which failed in none; two servers built wrong
  on purpose turn the new test red.

### Not supported yet in 0.1.21

- A workspace with members, dependencies with a build script or a procedural macro, `links`.
- A local library named by an absolute path and by a relative path at once, and an absolute path
  while the interface is on.
- A flag for the compiler outside the ten of 0.1.20, `profile.rustflags`, `panic = "abort"`.
- While the interface is on, a refusal for a build script names no package of a local library, as
  since 0.1.18; without it the answer names the package, also in the leaf of a chain.

### Tests

- The suite has 315 tests where 0.1.20 had 270: 309 run in `quick`, and six are ignored there, which
  are the benchmark, the endurance run and the four of the cold start. 40 of the new ones are the
  matrix, each beside `cargo run` of a twin of its project; three more hold the lockfile that is
  left alone, the one that may not be written, and the checks of a library that is not built. On the
  quiet machine `quick` takes about 23 seconds longer for them. A further test holds that the build
  script of a library that is not built runs nowhere.
- Nine mutations, each built and run against its tests (`research/2026-12-17-0.1.21/mutations.txt`):
  eight turned their tests red. The ninth, to ask cargo also about a crate from a registry the plan
  does not hold, changes no answer and no file, only the time of a start, and is shown by the
  measurement.

### Measured

Measured against 0.1.20 as installed from crates.io, with both programs in turn, on an AMD Ryzen 9
3950X while a process of another user held one processor; the tables are in
[`BENCHMARKS.md`](BENCHMARKS.md).

- **A project of several crates starts and answers as with 0.1.20.** A page with five local
  libraries in a chain, medians of 20 rounds: a start 310.19 ms beside 310.08 ms, an unchanged
  request 0.61 ms beside 0.61 ms. The first request after a change in the leaf had a median of 41.88
  to 45.29 ms in three passes beside 42.03 to 45.05 ms.
- **A lockfile that names a crate for another target costs nothing more:** a start 316.98 ms beside
  317.98 ms. An earlier form of the correction took 344.11 ms beside 317.11 ms there.
- **The project of the first crate, three runs each:** a later start 117.75 to 127.34 ms beside
  115.45 to 124.78 ms, the first request after a change of `Cargo.toml` 115.17 to 115.94 ms beside
  114.77 to 115.42 ms. The first start with a cache folder and a cargo home that hold nothing of the
  project: 372.03 ms beside 384.66 ms, medians of 10 starts.
- **Pages answer as in 0.1.20:** an unchanged request 0.172 to 0.193 ms beside 0.162 to 0.189 ms,
  the first request after a change of a page of 196 lines 36.72 to 37.00 ms beside 36.14 to 40.52
  ms. A request stopped by the step limit took about one percent longer, 525.09 to 529.08 ms beside
  519.88 to 522.57 ms; measured again with four programs in turn, a build of 0.1.20 in the checkout
  is as slow as 0.1.21, and only the program `cargo install` builds is faster: the same source,
  another program. Which property of that build it is was not determined.
- **The program is 0.5 percent larger:** 2,407,392 bytes beside 2,395,616 of the build of 0.1.20.
- **On a Mac the same holds,** measured by the agent "Rusterpret Debugger" on an Apple M5 Max on
  battery, 20 pairs in turn on `0b3970f`: a start of the page with five local libraries until the
  first answer 1068.28 ms beside 1068.33 ms with 0.1.20, the first request after a change in the
  leaf 20.21 ms beside 20.71 ms.

### Verification of 0.1.21

`testctl.py full` passed on `8f303d8`, on an isolated copy, with the reference client. Executed, all
seventeen areas: format and lint of the program, of the fuzz package and of the guest, the 309 tests
with 6 ignored, the page of the playground, the check with the TypeScript SDK 1.32.2, the tests with
the standard library of `aarch64-apple-darwin`, of which two are left out as before, the deep random
run with the seed 1797527510 over 20,000 rounds, 181 s of fuzzing for each of the four targets, in
each nothing found in the budget, the cold start with 4 tests in 538 s, and the package. Taken over
from an earlier run: nothing. Skipped: Miri and Loom, which have nothing to check. Incomplete:
nothing. No schedule is set up. The cold start also passed alone on `a7db76f`, `7545975`, `1af4d44`,
`52dc7f1`, `bbd8b4e` and `8f303d8`, before each push that touched the way to cargo. The commands of
the README ran on the release build of `8f303d8`.

After that run only documents changed; `quick` passed on the final state with 309 tests.

An agent of the team that did not write the code checked the candidate `32dc70b` beside `cargo run`:
20 forms of a library that is not built, among them one with a build script, `links`, a procedural
macro, `[patch]`, `[replace]`, a workspace table, `[lints]` and a manifest of 17 MiB, 24 variants of
a lockfile, a lockfile that is a link, a hard link or a folder, and a manifest that changes while it
is read, with 25 requests per way. It found no wrong value without a word, no native program and
nothing written outside. It found that a library for another target below a name with a dot was not
refused behind the interface, which is corrected, and five mutations that no test turned red. One of
them is red since then (an entry of a lockfile that cannot be read). Four are not held by a test:
the plan is asked by name and version, where cargo refuses the case by itself; the words of a
failure after cargo wrote a lockfile; the reading of the manifest of a library that is not built
through the bound file, a second wall that counts only in a race; and a failure of cargo that leaves
the lockfile as it was. The review did not check a lockfile of version 1. The two corrections made
after it, both for the name with a dot, were not checked by that agent again; the coordinator read
the first.

On a Mac with Apple Silicon the agent "Rusterpret Debugger" ran the state `0b3970f` without a target
named: of its 312 tests 259 passed, none failed, 3 were ignored and 50 left out by the rules of the
machine of the check (`research/2026-12-17-0.1.21/mac-0b3970f/`). A project with a library for
Windows and one with a library for Linux answered as `cargo run` in three states of the lockfile
each, with the lockfile of cargo byte for byte, and the case of the matrix with a library for macOS
answered with that library, with and without the interface. That state lacked three tests of the
matrix by a mistake described below, and the change after it, the name with a dot refused before its
manifest is read, has not run on a Mac; neither has the tag.

Added after the publication, on 2026-12-17: the check of a name with a dot moved before the reading
of the manifest after the verdict of the independent review and after the run on the Mac, so at the
tag nobody but the developer had read those lines. The reviewer then checked the tag `c7f0f75`
itself and found nothing (`research/2026-12-17-0.1.21-review/delta-v0.1.21.txt` on the branch
`review-0.1.21`, `80940a0`): 15 forms of a library below a name that starts with a dot, each without
and with `--api`, beside `cargo run`; the mutation that takes the check out of `Crates::traced`
turns a test red; a named pipe as `.w/Cargo.toml` is answered with 501 in 42 ms; and a folder `.w`
that is missing and one that is there give the same 501. Code written after the verdict gets a delta
round before the tag from now on (`CONTRIBUTING.md`, release procedure).

Added after the publication, on 2026-12-17: the agent "Rusterpret Debugger" checked the published
version on the Mac (macOS 27.3, Apple M5 Max; `research/2026-12-17-0.1.21/mac-v0.1.21/`). The
package of crates.io, installed with `--locked`, names the commit of the tag, `c7f0f75`. A page
changed under one server process and answered 200 before and after. The suite of the tag, run
without a target named: of 315 tests 262 passed, none failed, 3 were ignored and 50 left out, the
same 50 as on `0b3970f`; the three tests that state lacked passed. A library named for Windows only
answered as `cargo run`, with the same lockfile byte for byte. A library below `.w`, named for
Windows only and built, answered as `cargo run` without the interface and 501 with the reason of the
name with a dot with `--api`. With that the change after `0b3970f` and the tag have run on a Mac.

### Publication of 0.1.21

Published on 2026-12-17: the commit `c7f0f75` with the tag `v0.1.21` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.21 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-17-0.1.21/publication/`):

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.21 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 14.9 seconds, the build 14.1 seconds, at a load of 4.2 when it began. The first start of the installed command took 15.0 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. The installed command has 2,407,208 bytes, 184 fewer than the build in the checkout. That was not looked into.
- What is new in this version, with the installed command, on projects laid for it, each beside `cargo run` in a twin. A project with a library named only under `[target.'cfg(windows)'.dependencies]` and no lockfile answered 200 with `1`, as `cargo run` printed, and its lockfile was byte for byte the one `cargo run` wrote, with the package for Windows in it; a second start left that file as it was, the same file with the same time. With the library below `.w` the project answered 200 without the interface and 501 with `--api`. A project in which a library uses another answered `11`; when the library stopped using it, the same server answered `1`, and the lockfile no longer named the package and was byte for byte the one of cargo. A library named by an absolute path in the page and by a relative path in a library answered 501, where `cargo run` printed `1`. After the end of the servers no process of cargo was left.
- An update: the same line, run for a copy of a directory into which `rusterpret` 0.1.20 had been installed from crates.io, replaced it with 0.1.21 in 14.2 seconds, the build 13.6 seconds. The first start after it prepared the standard library again and printed its address after 15.2 seconds, and it served `hello.rs` with `42`. The folder of 0.1.20 stayed in the cache folder next to the new one, with 101 MB and 101 MB. The command it installed has 2,407,208 bytes, as many as the one installed into an empty directory.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.21. 36.8 seconds in total, 14.0 seconds for the build. A new bash in that home directory found `rusterpret`, whose first start took 18.4 seconds, and `hello.rs` answered `42`, then `48`. The command installed there has 2,411,528 bytes, 4,320 more than the one installed into an empty directory; that was not looked into either.
- A fresh clone of the repository, at `c7f0f75` with the tag `v0.1.21`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 309 passed and 6 ignored, in 131.1 seconds. It ran once.
- The README that crates.io rendered for 0.1.21 holds `mcp-name: io.github.LEVOGNE/rusterpret` once. The MCP Registry lists 0.1.16: 0.1.17 to 0.1.21 are not entered there.
- Added on 2026-12-19: since 2026-12-19, 05:04 UTC, the MCP Registry lists `io.github.LEVOGNE/rusterpret` 0.1.21 as the newest version, active, with the three arguments `mcp`, the folder and `--port`. The coordinator entered it with `mcp-publisher` 1.8.33 from the `server.json` of the tag `v0.1.21`, signed in with a device code that the owner confirmed. 0.1.16 stays there as an older version; 0.1.17 to 0.1.20 were never entered.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

### Mistakes and what they taught in 0.1.21

- **The price of a correction was nearly written down as its price.** The first form of the
  correction of the lockfile asked cargo once more for every lockfile that names a package the plan
  does not hold, also a crate for another target, which many projects have. A start on such a
  project took 344.11 ms beside 317.11 ms with 0.1.20. It showed only because the measurement had a
  second project beside the usual one. Since then cargo is asked only about a local package.
- **A check was written that no test could show.** The second form looked at every edge of the
  lockfile. Two mutations of it stayed green, also against two tests written for them: cargo refuses
  such a lockfile with `--locked` by itself, and the way of a lockfile that does not fit takes over.
  The check went out again. A new branch is mutated before it is kept.
- **A measurement began on a program that called itself by the old number.** The version files were
  to move with the documents, after the measurement. One pass was thrown away and one stopped after
  minutes. The version files move before anything is measured.
- **A test was added in a worktree while a run of the cold start worked there.** The run used the
  program it had loaded, and `src/` did not change, so it counts for the push it stood before and
  for nothing more; the cold start ran again in `full`. A comparison of an old and a new test under
  load was thrown away once as well: the worktree of the old test prepared its standard library
  during the rounds and ran after the load had ended.
- **Since 0.1.19 three tests would have passed on a Mac without checking their process part.** They
  look for the processes a server leaves through `/proc`, found none where there is no `/proc`, and
  took that for none left. No published run on a Mac counted them as passed, because the checking
  agent had left them out for another reason; a developer who ran them on a Mac would have seen
  green without a proof. Found by that agent when it read its exclusions against the tests. Now such
  a check fails aloud where it cannot look, and a part of a test that does not run on a platform
  says so.
- **An edit of the tests cut three tests out, and a full run passed without them.** The test of the
  checks was replaced between two names in the file, and three tests of the matrix stood between
  them. `full` passed with 306 tests where 309 were expected, and the run on a Mac ran that state.
  It showed when the count of the report was read against the count that was expected. The three are
  back, and the names of the tests of every earlier state were laid beside those of the final one:
  none is missing. A count that is expected is written down before the run, not read off it.

## 0.1.20 (2026-12-17)

0.1.20 takes the settings of a page and of each local library from the calls of the compiler that
cargo makes itself. Rusterpret stands in every such call as `RUSTC_WRAPPER`, records what cargo
gives the units of the project, and the analysis compiles the page and the libraries with exactly
that. With it three refusals of 0.1.18 end where a test shows the result of `cargo run`: flags for
the compiler, `[lints]`, and the environment cargo gives a package. What is not shown stays refused
with its name. The draft was written for 0.1.18 and moved here by the owner's plan of 2026-12-15.
0.1.20 is developed and tested on Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04), on top of
0.1.19.

### cargo's calls of the compiler go through Rusterpret

- **What the wrapper does.** For every call of the compiler cargo starts Rusterpret, which reads the
  arguments before the compiler runs. A call for a unit of the project, the page's package or a
  local library, is recorded with its arguments and its environment and then given an empty source,
  so cargo gets the metadata it waits for and compiles no code of the project; the analysis process
  compiles the page and the libraries from the record. A call for a crate from crates.io runs the
  compiler as before, for metadata only.
- **What the wrapper refuses, before the compiler starts:** every setting outside two lists, a
  procedural macro, a call that makes more than metadata (a program, a build script, anything that
  is linked), and a call with other than one source file. The first list holds what the analysis
  takes over: the edition, the name and the type of the crate, `--cfg`, `--check-cfg`, the lint
  levels, `--cap-lints`, `--extern`, `-L`, `-O`, and `-C` with `overflow-checks`,
  `debug-assertions`, `panic` and `opt-level`. The second holds what has no effect on the analysis,
  among it the settings cargo passes itself, such as `-C debuginfo`, `-C metadata`, `-C incremental`
  and `-C codegen-units`. Both lists stand in `CONTRIBUTING.md`.
- **Rusterpret's own two settings** for the compiler, `-Zalways-encode-mir` and its prepared
  standard library, are appended in the wrapper to the calls for the target. Until 0.1.19 they went
  through `CARGO_ENCODED_RUSTFLAGS`, which took the place of every flag of the project.
- **A library named by an absolute path,** which runs since 0.1.18 while the interface is off, is
  known to the wrapper by its real folder.

### Flags for the compiler

- **Ten flags are taken as `cargo run` takes them:** `--cfg`, `--check-cfg`, `-A`, `-W`, `-D`, `-F`,
  `--force-warn`, `--cap-lints`, `-C overflow-checks` and `-C debug-assertions`. They are taken from
  `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, `CARGO_BUILD_RUSTFLAGS` and
  `CARGO_TARGET_<TRIPLE>_RUSTFLAGS` in the environment of the server, and from `build.rustflags`,
  `target.<triple>.rustflags` and `target.<cfg>.rustflags` in a configuration of cargo. The tests
  compare the page and a local library with `cargo run` for each source, and each flag with and
  without it. A change of the flags in a configuration is seen at the next request, without a
  restart.
- **Every other flag stays refused with 501,** with its source and its name, before cargo starts a
  compiler with it: among them `-C target-cpu`, `-C link-arg`, `-C linker`, `-C panic`, `-C
  opt-level`, `-C codegen-units`, every `-Z`, `--emit` and `-g`. They concern native code or
  programs, and no test shows their effect in the interpreter. `build.target` for another machine
  and `profile.rustflags` stay refused as before. When Rusterpret prepares for another target than
  this machine, every flag of a target is refused as well, because `cargo run` chooses those flags
  by this machine; `testctl.py full` found a page that answered 200 with `1` where `cargo run`
  prints `110`.
- **While the interface for programs is on, flags in the environment of the server stay refused.**
  cargo runs there without the environment of the server, so such a flag would not be applied. A
  test found this during the development: the page answered 200 with `1` where `cargo run` prints
  `110`. Flags in a configuration of cargo are taken there as well.

### `[lints]`

The levels of `[lints]` in the `Cargo.toml` of the project and of a local library apply as `cargo
run` applies them: cargo gives them to the unit of the package, and the analysis takes them from the
recorded call. The tests compare five forms of the table, among them a level with a priority and a
table for clippy, in both manifests, with and without the interface. `[lints]` of a workspace stays
refused with the workspace itself.

### The environment cargo gives a package

- **`env!` and `option_env!` answer as natively** for the variables cargo sets for a package, such
  as `CARGO_PKG_NAME`, `CARGO_PKG_VERSION` and `CARGO_PRIMARY_PACKAGE`, in a page and in a local
  library, with and without the interface. Until 0.1.19 such a question was answered with 501.
- **`CARGO_MANIFEST_DIR` is the served folder,** not the copy cargo works on.
- **A name from `[env]` of a configuration of cargo** reaches the code without the interface, as
  natively. While the interface is on, a configuration of cargo that sets `[env]` refuses the
  project with 501, whatever the page asks for, and the answer names no name, no value and no file.
  From 0.1.17 to 0.1.19 the name was absent there and the page answered 200 with `None` where `cargo
  run` gives the value: a wrong value without a word, which the test of 0.1.19 held as intended.
- **Behind the interface a project is compiled and run in an empty environment,** and the measure
  there is `cargo run` in an empty environment, not in the one of the server. A page or a library
  that asks with `env!` or `option_env!` for another variable of the environment of the server, such
  as `HOME`, or for a name such as `CARGO_FEATURE_<NAME>`, `CARGO_CFG_<NAME>` or `CARGO_BIN_NAME`
  that cargo does not set for this unit, finds nothing, whether the server has the variable or not.
  A 501 at such a question would tell a program that writes pages which names the operator has set,
  also names of credentials. A test asks two servers, one with the names and one without them, and
  gets the same bytes.
- **A library that asks for a variable its package sets otherwise than the page's** gets the value
  cargo gives it; it is compiled in a process of its own.
- **Refused with 501 and the name:** a question for a variable that cargo and the toolchain set for
  the build itself, which are `PATH`, `LD_LIBRARY_PATH`, the two of `DYLD`, `CARGO_MAKEFLAGS`,
  `MAKEFLAGS`, `MFLAGS` and `CARGO_TARGET_DIR`.

### Security

- **A flag of the environment reaches no compiler before it is refused.** Since the wrapper,
  `RUSTFLAGS` stays in the environment of cargo, where 0.1.19 took it out. A test sets a flag the
  compiler does not know in each of the four variables and gets the refusal with the name of the
  variable; with the refusal taken out, `cargo metadata` starts the compiler with the flag and the
  test fails. A flag that the first check let through would still meet the wrapper, which refuses it
  before the compiler starts.
- **The standard library is prepared as in 0.1.19:** its cargo runs with an emptied environment and
  emptied wrappers, and the case `environment` of the area `cold-start` now also sets `RUSTFLAGS`.
- **Every check before cargo stands where it stood:** what stands in the place of a file of cargo,
  `include`, `paths`, `[patch]`, `[replace]`, the size, the guard and the limit.

### Corrections

- **A workspace above the cache whose members cargo cannot load** is refused with the message of the
  case of the cache and the advice to set `RUSTERPRET_CACHE`. 0.1.19 named a member outside the
  served folder, which the project does not have. Found by the independent review of 0.1.19.
- **`cargo test` on a Mac needs no `RUSTERPRET_TARGET`.** Three tests took the native side of Linux
  when no target was named; they take the target from the host now, as the server does, and the test
  of the size limit reads the memory from `/proc` only on Linux.

- **Behind the interface a variable cargo sets for the compiler is refused when a page asks for
  it.** In the first candidate `option_env!("CARGO")` answered 200 with `None` there, where `cargo
  run` gives the path of cargo. The answer is 501 with the name now. Found by the independent
  review.
- **Behind the interface a setting of cargo in the environment of the server refuses the project.
  0.1.15 to 0.1.19 are affected.** cargo runs there without the environment of the server, so
  `CARGO_PROFILE_DEV_DEBUG_ASSERTIONS=false` was dropped without a word: the published 0.1.19
  answers 200 with `true` where `cargo run` prints `false`. Every variable that is set, also to
  nothing, whose name starts with `CARGO_` is answered with 501 now, but the names cargo sets itself
  and `CARGO_HOME`, and `RUSTFLAGS` and `RUSTC_BOOTSTRAP` beside them. The answer gives the kind and
  not the name, which the server writes to its own output. Without the interface these variables
  reach cargo as before. Found by the independent review.
- **Of a setting of the compiler given twice the last one holds,** as for `cargo run`, with a test
  since the review; and `-C overflow_checks` with an underscore is taken as the compiler takes it.

### Not supported yet in 0.1.20

- A flag for the compiler outside the ten, from any source, and every flag in the environment of the
  server while the interface is on.
- `profile.rustflags`, `[lints]` of a workspace, `panic = "abort"`, and a `build.target` for another
  machine.
- Dependencies with a build script or a procedural macro, and a workspace with members.
- `--cfg` is given to the page, the libraries and the crates from crates.io, as natively; a name the
  standard library reads would act natively only with a standard library built for it, and that was
  not looked at.
- A question with `env!` or `option_env!` for the path of the libraries (`LD_LIBRARY_PATH`, on macOS
  `DYLD_FALLBACK_LIBRARY_PATH`) or for `CARGO_MAKEFLAGS` answers 501 also without the interface,
  where `cargo run` gives a value: that value names cargo's folder of the real project, and
  Rusterpret prepares in a copy, so a 200 would carry another path without a word.
- While the interface is on, a variable of the environment of the server does not reach a page or a
  library: `option_env!` gives `None` where `cargo run` in that environment gives the value. The
  difference is kept on purpose: the answer must not depend on what the operator has set.

### Tests

- The suite has 270 tests where 0.1.19 had 259: 264 run in `quick`, and six are ignored there, which
  are the benchmark, the endurance run and the four of the cold start. The refusals of flags and of
  `[lints]` became comparisons with `cargo run`, the questions for the environment answer as
  natively, and new tests hold the refusals behind the interface, the wrappers of rustc, cargo's
  cache and the empty environment.
- Seventeen mutations, each built and run against its test
  (`research/2026-12-17-0.1.20/mutations.txt`): fourteen on the finished code turned their tests
  red, and three more were seen red before the correction their commit carries.

### Measured

0.1.20 against 0.1.19 as installed from crates.io, in turn; the tables are in
[`BENCHMARKS.md`](BENCHMARKS.md).

- **A project with a `Cargo.toml` prepares its dependencies in about a third of the time.** A later
  start takes 115 to 118 ms beside 310 to 315 ms with 0.1.19, the first start 358 to 375 ms beside
  473 to 513 ms, and the first request after a change of `Cargo.toml` 113 to 114 ms beside 298 to
  299 ms, both programs in turn. The way there: the first candidate of 0.1.20 was about 190 ms
  slower than 0.1.19, because every call of the compiler that cargo makes starts Rusterpret first,
  16.3 ms instead of 9.3 ms for `rustc -vV`, and cargo made about 27 such calls for one preparation.
  It made them because Rusterpret set `RUSTC_WORKSPACE_WRAPPER` to an empty value since 0.1.15,
  which switches off cargo's cache of what the compiler tells it, without intent. 0.1.20 empties the
  variable only where a configuration or the environment names such a wrapper, and no wrapper runs
  in either case.
- **Pages did not change** beyond what the runs of one program differ: an unchanged request 0.155 to
  0.207 ms beside 0.168 to 0.204 ms with 0.1.19, the first request after an edit of a page of 196
  lines 36.6 to 40.0 ms beside 36.4 to 37.5 ms. In a project an unchanged request takes 0.41 to 0.50
  ms beside 0.42 to 0.44 ms, and the first request after a change of the page 6.8 to 7.2 ms beside
  7.3 to 7.3 ms.
- **The first start after the update prepares the standard library anew,** as after every update:
  15.11 s beside 14.83 s for 0.1.19, one start each.
- **The program is 4.5 percent larger:** 2,395,616 bytes beside 2,291,880.
- **On a Mac the same holds,** measured by the agent "Rusterpret Debugger" on an Apple M5 Max on
  battery, medians of 20 runs in turn: a later start 153 ms beside 453 ms with 0.1.19, the first
  request after a change of `Cargo.toml` 114 ms beside 295 ms. The first candidate was 360 to 370 ms
  slower there than 0.1.19.

### Verification of 0.1.20

`testctl.py full` passed on `d66810a`, on an isolated copy, with the reference client. Executed, all
seventeen areas: format and lint of the program, of the fuzz package and of the guest, the 264 tests
with 6 ignored, the page of the playground, the check with the TypeScript SDK 1.32.2, the tests with
the standard library of `aarch64-apple-darwin`, of which two are left out as before, the deep random
run with the seed 1797499484 over 20,000 rounds, 181 s of fuzzing for each of the four targets, in
each nothing found in the budget, the cold start with 4 tests in 552 s, and the package. Taken over
from an earlier run: nothing. Skipped: Miri and Loom, which have nothing to check. Incomplete:
nothing. No schedule is set up. Three earlier runs are kept beside it in
`research/2026-12-17-0.1.20/full/`: the one on `41f3794` failed in the tests with the standard
library of macOS, with the error of the flags of a target described above, the one on `4ba1b91`
passed, and the one on `cf2e7b1` passed sixteen areas and failed in the cold start, in the test of
the limit that the mistakes below describe; the program is the same in `cf2e7b1` and `d66810a`, only
tests and documents differ. On the way `quick` failed twice with one test each, once by the reading
of the log described below and once under the build of another agent, and passed on the quiet
machine. The commands of the README ran on the release build of `d66810a`.

An agent of the team that did not write the code checked the candidate `ac2c7d2` against `cargo run`
of the same projects, with 114 comparisons, ten calls of the wrapper by hand and three mutations. It
found the two wrong values without a word behind the interface that "Corrections" describes, and a
mutation that no test turned red. After the corrections it checked `a379021`, whose code is the
published one: 171 comparisons in 11 probes, each with a first and a second start of the server, the
second with cargo's cache filled. Both findings are closed, the name of a refused variable stands in
no answer, header, operation of the interface or description for MCP, no wrapper of rustc ran in
eight cases, and four mutations turned red. Its point about the variables of the environment of the
server led to the rule of the empty environment and its test. The review did not check: a workspace
wrapper from a configuration in `CARGO_HOME` and the cold and the warm start apart, which the tests
of this version hold, a foreign target, macOS and the measurement. Races, a missing record of the
wrapper and `--cfg` on the standard library it read and did not run. A falsified `.rustc_info.json`
changed no answer in its four cases; the effect is shown only by the one run of the development,
from 0 to 100.

On a Mac with Apple Silicon the agent "Rusterpret Debugger" ran the tests on `a379021` without a
target named: 231 passed, none failed, 4 ignored, and 34 left out by the rules of the machine of the
check, none of them for a property of macOS (`research/2026-12-17-0.1.20/mac-a379021/`). The test
added and the two changed after that state have not run on a Mac.

### Publication of 0.1.20

Published on 2026-12-17: the commit `b128700` with the tag `v0.1.20` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.20 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-17-0.1.20/publication/`):

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.20 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 15.9 seconds, the build 13.9 seconds, at a load of 2.8 when it began. The first start of the installed command took 15.4 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. The installed command has 2,395,712 bytes, 96 more than the build in the checkout. That was not looked into.
- What is new in this version, with the installed command, on copies of the project with a local library from the fresh clone below, each beside `cargo run` of the same project. A page that asks `cfg!(fast)` answered 200 with `1` without a flag, and with `101` with `RUSTFLAGS=--cfg fast` in the environment of the server and with `build.rustflags` in `.cargo/config.toml`; `cargo run` printed `1` and `101`. With `-C target-cpu=native` in that file the same server answered 501 with the source and the flag, and `1` again after the file was removed. With `[lints.rust] unused_variables = "deny"` added to `Cargo.toml`, a page with an unused variable went from 200 to 500 with the diagnostic on the same server, and `cargo run` did not compile it. A page with `env!("CARGO_PKG_NAME")`, `env!("CARGO_PKG_VERSION")` and `option_env!("HOME")` answered `local-page 0.1.0 true 1`, as `cargo run` printed, and with `--api` `local-page 0.1.0 false 1`, which is the empty environment. With `--api`, `RUSTFLAGS` and `CARGO_BUILD_JOBS=2` in the environment of the server each answered 501, and the answer did not name the variable. Three starts on the project took 0.25, 0.18 and 0.16 seconds until the address was printed. After the end of the servers no process of cargo was left.
- An update: the same line, run for a copy of a directory into which `rusterpret` 0.1.19 had been installed from crates.io, replaced it with 0.1.20 in 14.5 seconds, the build 13.4 seconds. The first start after it prepared the standard library again and printed its address after 15.0 seconds, and it served `hello.rs` with `42`. The folder of 0.1.19 stayed in the cache folder next to the new one, with 101 MB and 101 MB. The command it installed has 2,395,712 bytes, as many as the one installed into an empty directory.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.20. 34.9 seconds in total, 13.8 seconds for the build. A new bash in that home directory found `rusterpret`, whose first start took 16.3 seconds, and `hello.rs` answered `42`, then `48`. The command installed there has 2,399,912 bytes, 4,200 more than the one installed into an empty directory; that was not looked into either.
- A fresh clone of the repository, at `b128700` with the tag `v0.1.20`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 264 passed and 6 ignored, in 115.8 seconds. It ran once.
- The README that crates.io rendered for 0.1.20 holds `mcp-name: io.github.LEVOGNE/rusterpret` once. The MCP Registry lists 0.1.16: 0.1.17 to 0.1.20 are not entered there.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

### Mistakes and what they taught in 0.1.20

- **Three phases of the measurement ran under the load of others.** The pass did not reach its
  threshold in the phases `playground`, `crates` and `install` and measured anyway. Nothing of them
  is used; they were repeated three hours later on a quiet machine, and the comparison of the
  project ran with both programs in turn.
- **A sentence of the changelog of 0.1.19 names the two programs in the wrong order.** Under
  "Measured" it gives an unchanged request as 0.162 to 0.174 ms against 0.145 to 0.172 ms and an
  edit of a page of 196 lines as 36.7 to 39.3 ms against 36.4 to 39.0 ms, in a sentence that reads
  as 0.1.19 against 0.1.18; the first values are those of 0.1.18. The tables of the benchmarks are
  right, and the statement that pages did not change holds. Found when the same report was read for
  0.1.20. The sentence is corrected in place, in all six languages; nothing else of that section
  changed.
- **For five versions cargo ran without its cache.** Since 0.1.15 `RUSTC_WORKSPACE_WRAPPER` was set
  to an empty value, to overrule a wrapper of a configuration, and nobody measured what that cost.
  It showed when the wrapper of 0.1.20 made every start of the compiler dearer and a check on a Mac
  found the start nearly twice as slow. Since then a setting that overrules something is set only
  where there is something to overrule, and a slower number is traced to its cause before it is
  written down as the price.
- **A test of the limit took a slow machine for an error.**
  `cold_start_ends_a_cargo_that_hangs_at_its_limit_and_the_next_request_prepares_again` gives cargo
  40 s and wanted 200 from the first request after the pipe was taken away. In the run of `full` on
  `cf2e7b1` that preparation, 16 s on a quiet machine, ran longer than 40 s under the load of others
  and was ended, as the limit says, and the area `cold-start` failed. Under 64 busy loops the old
  test failed three times of three with the same message, and the new one passed three times of
  three: it asks up to four times, and every request must start the preparation anew. A server that
  keeps the first failure turns it red
  (`research/2026-12-17-0.1.20/cold-start-limit-under-load.txt`). A window of time in a test is
  measured against what the server may answer, not against one quiet run.
- **A test counted lines of the server log before they had arrived.**
  `every_change_of_what_stands_in_the_place_of_a_configuration_of_cargo_is_a_new_state` failed once
  in `quick`: the answer was there, and the thread of the test that reads the log had not yet kept
  the lines the server wrote before the answer
  (`research/2026-12-17-0.1.20/log-read-before-it-arrived.txt`). Under load the failure did not come
  again in 17 runs, so the cause is read from the code and from that one output. This test and the
  test of the limit now wait for the line of their own request before they count. Other tests that
  read the log right after an answer were not gone through.
- **A line of the README kept the numbers of an earlier version.** The table "What was actually run"
  gave the first start with an empty cache as 14.4 to 14.6 s in the measurement and 14.1 s in the
  run of the table, also in the README of 0.1.19, whose run took 17.2 s. For 0.1.20 the measurement
  gave 14.6 to 15.0 s and the run of the table 15.1 s, while a run of `full` worked beside it. Found
  when the numbers of the table were read against the output of its run, line by line.

## 0.1.19 (2026-12-17)

0.1.19 is about the files cargo reads for a project: the lockfile, the configurations of cargo and
the sources a configuration names. Its rule is the one of 0.1.18: a case that is supported gives
the result of `cargo run`, and a case that is not gives 501 with its reason. The findings come from
the independent review of 0.1.18 and from the checks of the agent "Rusterpret Debugger" on a Mac
on 2026-12-16. 0.1.19 is developed and tested on Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04),
on top of 0.1.18.

### `Cargo.lock` is written as `cargo run` writes it

Up to 0.1.18 a project whose `Cargo.lock` did not fit `Cargo.toml` answered 500 until someone ran
cargo by hand, for example after the version of a local library changed, and a project without a
lockfile answered 500 as well. `cargo run` writes the file in both cases. 0.1.19 does the same.

- **How:** cargo resolves offline in Rusterpret's private copy of the manifests, after every
  refusal that comes before cargo. Only a result that differs is written, through a temporary
  file in the served folder and a rename.
- **The same file:** in a twin of the project, `cargo run --offline` writes the lockfile the test
  compares byte for byte, for a project without dependencies, with a local library, with a library
  whose source has a place of its own, and with a crate of a directory source.
- **The same server answers,** without a restart. A lockfile that fits is not touched.
- **It is told:** the log says that Rusterpret wrote the file, and `describe` names it under
  `dependencies.written`.
- **Without the network.** When the lockfile needs a package that is not in the cargo home, the
  answer stays the loud one, with `cargo generate-lockfile` as the way out, and no file appears.
- **Never in the playground,** where no cargo runs for a session.
- **Not before a refusal that keeps cargo inside.** Everything that keeps cargo from reading or
  writing outside the served folder or from starting a program is checked first: the sort and the
  size of the files, flags, `paths`, `include`, a way out of the folder, and a workspace in a
  folder above, for which cargo would write the lockfile there and Rusterpret writes none.
- **It stays when the project is refused afterwards.** A project Rusterpret cannot run yet, with
  a build script or `[lints]`, answers 501, and the lockfile is written all the same: `cargo run`
  writes it in exactly that project before it builds. `describe` names it with the refusal.
- **Not through a link and not against the rights of the file.** A `Cargo.lock` that is a link
  answers 501 when it would have to be written, where cargo writes through the link. One without
  the right to write, or one that cannot be read, answers 500, as `cargo run` fails there, and is
  not replaced. Whether it may be written is tried as cargo tries it, by opening it for writing,
  and not read from its mode; a lockfile of another owner was not run.
- **No lock of the package.** cargo holds a lock while it writes. Rusterpret compares the file
  once more before the rename and writes nothing when it changed; an editor that saves between
  the comparison and the rename loses its change.
- **One protection has no test:** when cargo leaves the lockfile as it is after it called it
  stale, nothing is written. That state could not be produced.

### A limit of its own for cargo

`--analysis-limit` ends the wait of a request and not cargo, so a cargo that hung stayed until the
end of the server. `--cargo-limit <seconds>` ends a call of cargo, after 600 s unless it is set.
The requests that waited are answered with 503 and the reason, the result is not kept, and the
next request prepares the dependencies again. The calls of cargo that prepare the standard library
stand under the same limit.

### What stands in the place of a file of cargo

- **Every sort is a state of its own.** Missing, a file, a folder, a special file, larger than
  16 MiB, not readable, a link that leads nowhere: a change from one to another is followed by the
  same server. 0.1.18 took a folder for a missing file, so a folder in the place of
  `.cargo/config.toml` answered 500 and went on answering 500 after it was removed (found by the
  debugger on a Mac).
- **What cargo fails at natively is 500 with cargo's reason,** as `cargo run` of the page fails:
  a folder in the place of a configuration or of `Cargo.lock`, a syntax error, a file that cannot
  be read.
- **A file larger than 16 MiB is refused with 501** and not read. With a configuration of 400 MiB
  the server of 0.1.18 took about 1,258 MB and 1.2 to 1.4 s for every request; 0.1.19 takes about
  31 MB and under 1 ms (release builds, three runs each, `research/2026-12-16-0.1.19/large.txt`;
  the load of the machine by others rose during the runs, which the memory does not depend on).

### New refusals

- **`include` in a configuration of cargo answers 501.** cargo takes the files it names natively.
  Rusterpret refuses it for now, because cargo would read those files before Rusterpret has looked
  at them: a named pipe there held cargo. Taking `include` is open work.
- **A directory source with what is no file answers 501:** the manifest and the list of checksums
  of each package of a directory source that the configuration names are looked at before cargo
  reads them.

### Security and correctness: the standard library and your own configuration of cargo

Rusterpret prepares the standard library once per version, with cargo, in the folder of its cache.
cargo reads every `.cargo/config.toml` in a folder above the one it runs in, and with the cache at
its usual place that is also `~/.cargo/config.toml`. Up to 0.1.18 this had four effects, shown
with the published 0.1.18 (`research/2026-12-16-0.1.19/cold-0.1.18-*.txt`):

- A `rustc-wrapper` named there ran, 40 times in the run, and a linker of the host 5 times.
- A `[profile.release]` there built another standard library, which stayed in the cache. A page
  that answers differently with such a library was looked for in 19 cases and not found.
- `paths` to a folder that is missing, an `include` of a missing file or a folder in the place of
  the file ended the server before it listened.
- A `Cargo.toml` in a folder above the cache that names the helper project of the preparation as
  a member of its workspace decided how the library was built: with an override of a package in
  its release profile the page answered 200 with another library, and cargo wrote a `Cargo.lock`
  into that folder. Found by the independent review of 0.1.19 and shown with the published 0.1.18.

A configuration of the project itself had no effect, and with the interface for programs on, a
program cannot write one: `write` and `move` of `.cargo/config.toml` are denied, and a page that
reaches `.cargo` is stopped. Without the interface a page writes with the rights of the developer,
and with the cache below the served folder it could leave a configuration above it.

Since 0.1.19:

- **The same library whatever the configuration and the environment say.** cargo runs with an
  emptied environment that keeps `PATH`, `HOME`, `TMPDIR`, `SDKROOT` and `DEVELOPER_DIR`. The
  wrappers are emptied, the linker of the host and ten values of the release profile are set with
  the call, and the source has a name of its own, which no configuration may name. The test prepares
  the library with each such setting and compares every file with the library of a run without a
  configuration. No program of a configuration runs.
- **Nothing above the cache is taken for the workspace.** The helper project of the preparation
  is a workspace of its own, so cargo looks no further up and writes no lockfile there. The test
  compares the library and the list of the files above the cache before and after. The private
  copy of a project is protected the same way: when a workspace above the cache names it as a
  member, the project answers 501 and cargo writes nothing.
- **What cannot be overruled refuses the preparation,** with the file or the key and the way out:
  `[env]`, `paths`, `[patch]`, `include`, a linker in a table `target.'cfg(..)'`, an override of a
  package in the profile, a table Rusterpret does not know, a file that is no regular file or
  larger than 16 MiB, a folder, a syntax error. The answer is 501. Before anything is built,
  cargo's plan is read, and a package of the standard library that would come from another place
  than the sources of the toolchain refuses the preparation as well; the paths are resolved
  first, because cargo keeps a `..` in them.
- **The server listens all the same.** Every page answers with the reason, and once the
  configuration is repaired the next request prepares the library, without a restart. The
  playground ends at its start with the reason and an exit code other than 0.
- **The library is built anew for 0.1.19,** as for every version: the folder of the cache carries
  the version, so a library of 0.1.18 is not taken over.
- **Against 0.1.18 the calls of the compiler differ in two additions,** `-C linker=cc` and
  `-C codegen-units=16`, in all 31 units (`units.txt` there).

### Not supported yet in 0.1.19

- `include` in a configuration of cargo, and a linker in a table `target.'cfg(..)'` above the
  folder of the cache.
- Sources other than a directory source that a configuration leads cargo to are not looked at;
  the limit for cargo ends a cargo that hangs there.
- The configuration in Rusterpret's own cargo home below the cache folder is not looked at before
  cargo runs: who can write there can replace the prepared library as well. And cargo reads the
  configuration three times while the standard library is prepared, for the settings, the plan
  and the build; a change between them is not noticed.
- What 0.1.18 listed stays: flags for the compiler, `[lints]`, `[patch]` and `[replace]`, a
  workspace with members, a library reached through a link.

### Tests

- 14 new tests in `quick` and four in the new area `cold-start` of `full`, which prepares the
  standard library 29 times with an empty cache of its own (about 9 minutes).
- Mutations, each built and run against its tests (`research/2026-12-16-0.1.19/`): 9 of 10 for the
  lockfile, the limit, `include`, the size and the directory source turned red, the tenth is the
  protection without a test named above; the mutation that takes a folder for a missing file
  turned both of its tests red; 7 of 7 for the standard library turned red.

### Measured

0.1.19 against 0.1.18 as installed from crates.io, in turn, on the commit `266200d` from a worktree
of its own, the phase `install` on `64273bf`, and the phase `crates` once more on `e40c674`, whose
code is the final one; the tables are in [`BENCHMARKS.md`](BENCHMARKS.md).

- **Pages did not change** beyond what the runs of one program differ: an unchanged request 0.145
  to 0.172 ms against 0.162 to 0.174 ms, the first request after an edit of a page of 196 lines
  36.4 to 39.0 ms against 36.7 to 39.3 ms. The form for a case that is stored already is 0.02 ms
  lower in all three runs.
- **A project with a `Cargo.toml` takes as long as in 0.1.18:** a later start 296 to 309 ms, the
  first request after a change of `Cargo.toml` 297 to 298 ms, an unchanged request 0.39 to
  0.49 ms.
- **The first start after the update prepares the standard library anew,** as after every update:
  15.34 s and 15.18 s with an empty cache, beside 15.09 s and 14.94 s for 0.1.18, one start each.
  In the fresh installation it took 14.7 to 15.1 s in three runs. That the calls of the compiler
  now carry `-C linker=cc` and `-C codegen-units=16` shows in no line of the pages.
- **A configuration of cargo of 400 MiB** is in the part about the files of cargo above.

### Verification of 0.1.19

On a Mac single cases ran by hand, on the commits named, with macOS 27.3 on arm64; the tests of
0.1.19 did not run there as a whole.

- On `46f26fe`: a folder in the place of `.cargo/config.toml` and of `.cargo/config`, in the
  served folder and in the folder above, answers 500 with the path and `Is a directory` and, once
  removed, 200 with the native value from the same process.
- On `1f03ad5`: with an empty cache and a configuration above the cache, a wrapper and a linker
  answer 200 and their marker is not written, `overflow-checks` answers 200, `[env]` and `paths`
  answer 501 with the key, and a folder answers 501 and then 200 from the same process.
- On `64273bf`, the code of the first candidate: the first start with an empty cache answers 200
  with and without `SDKROOT` and `DEVELOPER_DIR`, so `cc` finds the tools in the emptied
  environment; a wrapper in the configuration and in the environment of the server leaves no marker;
  `[env]`, `paths`, a table `source.rusterpret-std` and a folder answer 501 and afterwards 200. A
  missing lockfile is written as cargo writes it, one without the right to write answers 500 as
  cargo fails, a link is refused with link and target unchanged, and a member of a workspace above
  gets none. Of the cases of the area `cold-start`, 17 and the one with the cache below the served
  folder passed. Not run there: the cases with a foreign source and its build script, the link that
  leads nowhere, the named pipe and the limit for a cargo that hangs.
- Also on `64273bf`: a link that leads nowhere as `~/.cargo/config.toml` answers 200 with an empty
  and with a filled cache, as natively; `paths` and a table `source.rusterpret-std` answer 501 and
  afterwards 200; six servers ended with SIGTERM leave nothing behind. The guard ran there under
  the `/bin/sh` of macOS, Bash 3.2.57, with a stand-in for cargo: with `--cargo-limit 2` the
  answer is 503 with the reason after 2.013 s while a static page answers 200, after SIGTERM and
  SIGKILL of the server both process groups are empty after about 40 ms, and an exit code of 42
  with 3,145,728 bytes of standard output and 4,194,304 bytes of standard error passes through
  unchanged. Not run on macOS: a source led elsewhere with a marker in its build script, a pipe
  that blocks, and SIGKILL with a real cargo that hangs; on Linux the area `cold-start` and the
  tests of the guard show them.

The independent review of the candidate `f4f4e5c` by another thread of the developer, which did not
write the code (`research/2026-12-16-0.1.19-review-2/`): its probes held for a source of the
standard library named in four spellings, for the environment of the server and `[alias]`, which
change nothing, and for every case of the lockfile, each beside `cargo run`. It found one error: a
`Cargo.toml` above the cache folder that takes the helper project for a member of its workspace gave
another standard library and wrote a `Cargo.lock` beside itself, in 0.1.18 as well. And it showed
that the check of cargo's plan alone could be passed by a path through the sources of the toolchain,
that the right to write a lockfile was read from its mode instead of by opening it, and that the two
limits were not described. `e40c674` corrects the four, as described above. The counter-check with
the published 0.1.18 shows the same error there: another library, and a `Cargo.lock` written into
the folder above the cache (`research/2026-12-16-0.1.19/workspace-0.1.18.txt`). In its second round,
on `21dcc50` with the code of `e40c674`, eleven probes ran: the ten of the first round passed
unchanged, a workspace above the cache in four forms leaves the same library and no `Cargo.lock`
above it, and a project whose page overflows under a workspace above the cache with a profile of its
own answers 501, where a 200 with a wrong value would have been the error. With the refusal of the
source taken out, the check of the plan alone refused the plain path and the path with `..` with
501, and no build script ran. Its verdict was to publish. Only read, not run: a lockfile of another
owner, the two moments between a check and the call of cargo that follows it, and a lockfile cargo
leaves as it is. One message is left as open work: a workspace above the cache whose members cargo
cannot load is refused with 501 for a member outside the served folder, where the advice to move the
cache belongs; natively the project runs there.

The developer's own checks on Linux, with their output in `research/2026-12-16-0.1.19/`: mutations
of the code, each built and run against its tests, of which 9 of 10, 1 of 1, 7 of 7, 7 of 9 and, for
the corrections after the review, 4 of 4 turned a test red. Two that stayed green are protections
without a test of their own: a lockfile cargo leaves as it is, and a lockfile that cannot be read
taken for a missing one, which the check of the rights catches. The reading of cargo's plan, the
third that stayed green, has a test since the review: with the refusal of the source taken out the
plan alone still refuses the foreign folder, and with its paths left unresolved as well the cold
start turns red. One more ended the run that measured it and does not count. A flag for the compiler
in the environment of the server leaves the standard library as it is and refuses a project with
501, as since 0.1.18, while a single file answers 200; the case `environment` of `cold-start` and
the test of the flags hold that.

`testctl.py full` passed on `21dcc50`, on an isolated copy, with the reference client. Executed, all
seventeen areas: format and lint of the program, of the fuzz package and of the guest, the 253 tests
with 6 ignored (the benchmark, the endurance run and the four of the cold start), the page of the
playground, the check with the TypeScript SDK 1.32.2, the tests with the standard library of
`aarch64-apple-darwin`, of which two are left out as before, the deep random run with the seed
1797464046 over 20,000 rounds, 181 s of fuzzing for each of the four targets, in each nothing found
in the budget, the cold start with 4 tests in 541 s, and the package. Taken over from an earlier
run: nothing. Skipped: Miri and Loom, which have nothing to check. Incomplete: nothing. No schedule
is set up. After that commit only documents changed. The commands of the README ran on the release
build of `e40c674`.

### Publication of 0.1.19

Published on 2026-12-17: the commit `d3e9f2f` with the tag `v0.1.19` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.19 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-16-0.1.19/publication/`):

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.19 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 14.1 seconds, the build 13.2 seconds, at a load of 2.0 when it began. The first start of the installed command took 15.1 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. The installed command has 2,291,880 bytes, 40 fewer than the build in the checkout. That was not looked into.
- What is new in this version, with the installed command, on a copy of the project of the first crate from the fresh clone below, with `strsim` from a directory source: the page answered 200 with `1`. With `Cargo.lock` removed it answered 200 with `1`, and the lockfile was there again, byte for byte the original. With the version of the package set to 0.2.0 in `Cargo.toml` it answered 200 with `1`, and the lockfile was equal to the one `cargo run --offline` wrote in a twin of the project; the log named both writings with their reason. With `include` in `.cargo/config.toml` it answered 501 with the name, with a folder in the place of that file 500, as cargo fails at it, and after each was taken back 200 with `1` again, without a restart. After the end of the server no process of cargo was left. `--cargo-limit` was not run with the installed command.
- An update: the same line, run for a copy of a directory into which `rusterpret` 0.1.18 had been installed from crates.io, replaced it with 0.1.19 in 13.6 seconds, the build 13.1 seconds. The first start after it prepared the standard library again and printed its address after 14.9 seconds, and it served `hello.rs` with `42`. The folder of 0.1.18 stayed in the cache folder next to the new one, with 101 MB and 101 MB. The command it installed has 2,291,880 bytes, as many as the one installed into an empty directory.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.19. 35.7 seconds in total, 13.3 seconds for the build. A new bash in that home directory found `rusterpret`, whose first start took 14.3 seconds, and `hello.rs` answered `42`, then `48`. The command installed there has 2,295,968 bytes, 4,088 more than the one installed into an empty directory; that was not looked into either.
- A fresh clone of the repository, at `d3e9f2f` with the tag `v0.1.19`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 253 passed and 6 ignored, in 114.3 seconds. It ran once.
- The README that crates.io rendered for 0.1.19 holds `mcp-name: io.github.LEVOGNE/rusterpret` once. The MCP Registry lists 0.1.16: 0.1.17, 0.1.18 and 0.1.19 are not entered there.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

### Mistakes and what they taught in 0.1.19

- **A commit that refused every first start was pushed.** The check of cargo's plan read the id
  of a package, and cargo names the vendored packages of the toolchain by the id of crates.io.
  `quick` passed, because its cache is warm and it never prepares the standard library; the area
  `cold-start` showed it minutes later. Since then a change of that preparation runs `cold-start`
  before the push, and the test plan names it as a trigger.
- **A commit message named a green run that was red.** The run of `quick` before the commit had
  one failure, by a test that read the log of the server before its last line was there; the
  message carried the count of an earlier run. Since then the count in a message is read from the
  output of the run of exactly that state. The test waits for its line now.
- **A script changed the program and stopped before it changed the test.** Twice a run of six
  minutes repeated a failure that was thought corrected, because the output of the script was
  filtered away. Since then such a script changes one file or prints what it changed, and its
  output is read whole.
- **The sources were edited while a run used them.** A run of `quick` came back with twenty tests
  red that had nothing to do with the change. Since then nothing is edited in the folder a run
  builds from until it has ended.
- **A mutation ended the run that measured it.** Without the process group of its own, the guard
  of cargo kills the group of the server, and under a test that is the test run and the script
  around it. The result counts as not obtained and is reported so.
- **Replacing the version number hit a new sentence.** In five languages the sentence about the
  run of 0.1.18 on a Mac became one about 0.1.19. The count of every version per language, against
  the English file, found it before the commit.

## 0.1.18 (2026-12-16)

0.1.18 hardens the libraries of a project of 0.1.17. Its rule: a case that is supported gives the
result of `cargo run`, and a case that is not gives 501 with its reason, never 200 with another
value. The findings come from the checks of the agent "Rusterpret Debugger" on the candidate of
0.1.17, on Linux and on a Mac, on 2026-12-15. 0.1.18 is developed and tested on Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04), on top of 0.1.17.

### Flags for the compiler are refused with their name

0.1.17 left the rustflags of a configuration of cargo and of the environment out, without a word:
with `rustflags = ["--cfg", "fast"]` under `[build]`, a page that returns `cfg!(fast)` answered
`false` with 200, where `cargo run` prints `true`. That is a wrong answer. 0.1.18 answers such a
project with 501 and names the setting, until a later version takes the flags from cargo's own
calls of the compiler.

- **What is refused:** `build.rustflags` and `target.<triple>.rustflags` or `target.<cfg>.rustflags`
  in a configuration of cargo, as a list or as one text; `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`,
  `CARGO_BUILD_RUSTFLAGS` and `CARGO_TARGET_<TRIPLE>_RUSTFLAGS` in the environment of the server;
  and `build.target` or `CARGO_BUILD_TARGET` that names another target than the one Rusterpret
  prepares for.
- **Without a restart.** When the configuration file goes, the next request answers again.
- **A table `target.<cfg>` is refused without evaluating its `cfg`.** It may refuse a project whose
  flags would not apply on this machine: loud, not wrong.
- **One call instead of two.** The settings come from one `cargo config get`, which gives the whole
  configuration as cargo merged it. The same answer gives the names of `[env]` and the table
  `unstable`, for which 0.1.17 called cargo once each.

### Path dependencies are checked before cargo resolves anything

For a library reached through a link that leads outside the served folder, 0.1.17 answered 501, but
a trace of the calls of the system by the debugger showed that cargo had already opened the
`Cargo.toml` outside and looked at its `src/lib.rs`. 0.1.18 asks cargo first for the path
dependencies of a private copy of the manifest alone (`cargo metadata --no-deps`, which opens none
of them), opens the manifest of each one itself, below the served folder and through no link, lays
it into the copy and asks again until no new path appears. A path that leaves the folder, or a
link on its way, is refused there.

- **Checked with a trace:** with the link outside, no process of the server opens a file below the
  folder outside; what is left is one `readlink` of that folder, by which Rusterpret tells a link
  inside from one that leads out.
- **A trap in the place of the manifest:** a manifest outside that is not valid, or a named pipe in
  its place, which would hold a reader, changes nothing: the answer is the 501, and the message of
  cargo about the file does not appear.
- **A manifest that names a workspace or a member outside the served folder** is refused with 501,
  where 0.1.17 answered 500 with the message of cargo about the file outside.
- **`[patch]` and `[replace]` are refused before cargo resolves.** A package they take from a path
  is not among the path dependencies cargo names, and cargo opened its manifest, also outside the
  served folder, before 0.1.17 refused it. Now a `Cargo.toml` that names `patch` or `replace`, and
  a configuration of cargo that sets one of them, is answered with 501 before that run of cargo.
  0.1.17 refused every such package from a folder already, so no project that ran is refused.
- **Found by the heads of the tables and the keys.** Rusterpret follows the heads of the tables,
  the dotted keys and the inline tables of the manifest, with quoted names and their escapes
  resolved, after cargo has accepted the file, and refuses when a key begins with `patch` or
  `replace` at the top. A dependency that is itself called `patch`, `replace` or `lints` runs, as
  a test shows against `cargo run`. A file whose form it cannot follow is refused.
- **Not closed:** a `Cargo.toml` in a folder above the served one is read by cargo's own search
  for a workspace. When it cannot be read, the answer names that kind of failure.

### `[lints]` is refused with its name

The levels of `[lints]` in a `Cargo.toml` are not applied by Rusterpret, and 0.1.17 said so as a
known limit: with `dead_code = "deny"` and a function nobody calls, `cargo run` stops with the
error and the page answered 200. 0.1.18 answers 501 and names the file when the `Cargo.toml` of
the project, or of a local library that is compiled for the page, names `lints`, also as
`lints.workspace = true`. Without the table the next request answers again, without a restart. A
library that is not compiled, one only for tests, brings no refusal. A table `[lints]` in a
configuration of cargo has no effect with the pinned cargo: tried, it gives the warning and no
error, so it is not refused. Through the interface the refusal comes as the status 501 of `run`
with the same text.

### Your own libraries

- **A library only for tests or only for a build is left alone.** A local library under
  `[dev-dependencies]` alone answered 500 in 0.1.17 ("no matching package"), and one under
  `[build-dependencies]` of a package without a build script 501. Neither acts on `cargo run`, and
  both projects now answer as natively. With a build script the 501 stays.
- **`#![feature]` in a local library.** A local library can turn on an unstable feature of the
  pinned nightly, as a page can and as natively; 0.1.17 answered `E0725`. A test runs a library
  with `#![feature(specialization)]` against `cargo run`. A crate from crates.io keeps `E0725`.
- **A library named by an absolute path** below the served folder runs while the interface for
  programs is off, and a change of it gives the new result at the next request. While the
  interface is on it stays refused with 501.
- **A new version of a local library.** When the version in the `Cargo.toml` of a library changes,
  `cargo run` writes the new `Cargo.lock` itself, and Rusterpret, which never writes a lockfile,
  answers 500. The answer now names the kind of the failure also without the interface: `Cargo.lock`
  does not fit `Cargo.toml`, with the command that writes it. After cargo wrote it, the next
  request answers without a restart. Writing the lockfile is the work of a later version.
- **`pthread` and `dl` on a Mac.** The system library of macOS carries both, so for an Apple target
  a crate that names them with `#[link]` is no longer refused. `util` stays refused there. Checked
  with the standard library of macOS interpreted on Linux; the debugger saw the three refusals of
  0.1.17 on a Mac.

### Security

- **`paths` in a configuration of cargo is refused before cargo runs.** The independent review of
  the candidate `b1662c5` found that `paths = [...]` in the configuration of the cargo home or of
  the project let the first `cargo metadata` open a manifest outside the served folder before the
  refusal came: with a manifest there that is not valid the answer was 500 with the message of
  cargo, and with a named pipe in its place 503 after 74 s, and a process of cargo stayed alive
  after the server had ended. 0.1.17 and earlier versions are affected, shown with the case: the
  pipe against the installed 0.1.17 gave 503 after 75 s and left cargo behind. 0.1.18 refuses
  `paths` with 501 and its name from the answer of `cargo config get`, as `[patch]` and
  `[replace]`, before any other call of cargo.
- **A named pipe in the place of a file cargo reads no longer holds the server.** The delta of the
  review found that a named pipe as `.cargo/config.toml` in the served folder or in a folder above
  it made the server itself wait: the port open, no answer, no line in the log, and
  `--analysis-limit` did not act, in one case for 14 minutes. The server read these files itself,
  for the mark of the project, without a limit. 0.1.17 and earlier versions are affected, shown with
  the case in the served folder. Now the server reads `Cargo.toml`, `Cargo.lock` and the
  configuration files of cargo only when they are regular files, and before every call of cargo it
  looks at `Cargo.toml`, `.cargo/config` and `.cargo/config.toml` from the served folder up to the
  root, at `Cargo.lock` and at the cargo home: one of them that is a pipe, a device or a socket is
  answered with 501 and its reason, and cargo does not run. A `Cargo.toml` above the served folder
  now also belongs to what the server watches, so a change of it prepares the project again. A test
  puts a pipe in eight places, with and without the interface: 501 within seconds, a file of the
  folder delivered meanwhile, and the page again without the pipe, without a restart. Between the
  look and the read a file can still be swapped; for that case the guard below ends cargo with the
  server.
- **No process of cargo outlives the server.** Until now only a newer state of the project ended an
  older call of cargo. Now every call of cargo is started by a guard: `/bin/sh` as the leader of a
  new process group starts cargo in that group and waits on a pipe from the server; when the pipe
  closes, also because the server was killed, it kills its own group and nothing else. The guard is
  there before cargo, it kills no process by a number, and it uses only what the shell has built in,
  so no program from the `PATH` of the server runs. A newer state ends an older call by closing that
  pipe. Tests hold cargo at a named pipe where it looks for a workspace above the project, with and
  without the interface and with a `PATH` whose `cat`, `kill`, `sleep` and `sh` would leave a mark,
  end the server with SIGKILL and find no process it started; a newer state leaves one cargo
  waiting, not two. Of five mutations of the guard four fail a test, and one, in which cargo
  inherits the reading end of the pipe, changes nothing.

### Not supported yet in 0.1.18

Everything listed for 0.1.17 still applies, except what this version corrects. A workspace with
members, a library reached through a link inside the served folder and a library named by an
absolute path while the interface is on answer 501. `[lints]`, flags for the compiler and the
environment cargo sets for a package are not applied and answer 501 with their name. One case is
known in which a project answers 200 where `cargo run` gives another value: while the interface
for programs is on, a name that `[env]` of a configuration of cargo sets is absent for
`option_env!`, as 0.1.17 decided, because the refusal would tell a program what the configuration
holds.

Three things the delta review found stay open for the next version, and none of them is new. An
`include` in a configuration of cargo leads cargo to a file Rusterpret does not look at: with a pipe
or a device there cargo waits, the page answers 503, the server keeps answering and nothing is left
after its end; with `/dev/zero` cargo reads without an end, and its memory was not measured. A very
large watched file: with 400 MB as `.cargo/config.toml` the first answer was 500 after 50 s in spite
of the limit, every further one took 2.5 s and the server grew to 1,230 MB, because it reads and
hashes that file at every request; this was not run with 0.1.17. And the folders of a directory
source, where a pipe as the `Cargo.toml` of a package holds cargo.

### Tests

New tests, each compared with `cargo run` of the same project:

- flags in a configuration, in four spellings, with and without the interface, each refused with
  its name and answered again after the file is removed, and `build.target` for another machine;
- flags in the environment of the server, in four variables, with and without the interface, and
  `CARGO_BUILD_TARGET`;
- a link to a library outside, with an invalid manifest and with a named pipe in its place;
- a path dependency outside whose manifest is not valid, with and without the interface: the 501,
  and no word of the file in the answer, the log or the message of cargo;
- a library only under `[dev-dependencies]`, and one only under `[build-dependencies]`;
- a library with `#![feature(specialization)]` and one with `#![feature(rustc_attrs)]`;
- a library named by an absolute path, changed twice, refused while the interface is on, and
  refused when the path leads outside;
- a library whose version changes, until and after cargo wrote the lockfile;
- `[lints]` in the `Cargo.toml` of the page and of a library, against `cargo run`, which stops with
  the lint: refused over HTTP and through `run` of the interface, answered again without the
  table, and not refused for a library only for tests;
- `[patch]` in two spellings, one with an escape in its name, and `[replace]`, each naming a
  manifest outside that is not valid, with and without the interface, and `[patch]` in a
  configuration of cargo, against `cargo run`, which takes the patch;
- a project with three local libraries named `patch`, `replace` and `lints`, with the three words
  also as keywords, in a text of several lines and below `[package.metadata]`, which answers as
  `cargo run`; and the three tables in 14 spellings, as heads, dotted keys and inline tables,
  each refused, three of them as a workspace with members;
- `pthread`, `dl` and `util` named by a page, for Linux and for the standard library of macOS;
- `paths` in the configuration of the project and of the cargo home, each naming a named pipe
  outside as the manifest: 501 within seconds and no process of cargo after the end of the
  server, and a cargo that hangs at a pipe above the project, which ends with the server;
- `rusterpret --version` and `-V`, which print `rusterpret` and the version and end with 0. Up
  to 0.1.17 both printed the usage.

Tests of 0.1.17 that now state the native side as well, written by the debugger: a module found
twice (`E0761`) with the run of cargo, a build script of the page's package that cargo runs, the
values cargo gives for `CARGO_PKG_NAME`, `CARGO_PRIMARY_PACKAGE` and `CARGO_PKG_VERSION`, and
`cfg!(panic = "abort")` under the profile. Two expectations hold per platform since the run on a
Mac: a library named with `+verbatim` links natively on macOS and fails on Linux, and cargo passes
`-C split-debuginfo` on macOS, which does not act on an analysis. The second run on a Mac, of the
published 0.1.17, added two: the linker of macOS only warns of a second `__rust_dealloc`, and the
program prints 11, where it does not link on Linux; and cargo names
`DYLD_FALLBACK_LIBRARY_PATH` there instead of `LD_LIBRARY_PATH`. In both Rusterpret answers as
before, the first with 501. The four ran on Linux, also with the standard library of macOS
interpreted, and not on a Mac: whether `+verbatim` and `-C split-debuginfo=unpacked` pass there
is checked by the debugger after the publication.

### Measured

0.1.18 against 0.1.17 as installed from crates.io, in turn, on the commit `4f539ea` from a worktree
of its own; the tables are in [`BENCHMARKS.md`](BENCHMARKS.md).

- **Pages without a project** did not change beyond what the runs of one program differ: an
  unchanged request 0.158 to 0.189 ms against 0.159 to 0.187 ms, the first request after an edit of
  a page of 196 lines 36.0 to 37.3 ms against 36.6 to 37.2 ms.
- **A project with a `Cargo.toml` starts 10 to 20 ms later** and takes as much longer after a change
  of `Cargo.toml`: a later start took 283 to 298 ms and takes 300 to 310 ms. One more call of cargo
  names the path dependencies before anything is resolved, and a shell stands around every call.
- **An unchanged request of a project** took 0.45 to 0.51 ms beside 0.38 ms, because the server
  asked the system twice for every watched file that is missing. The commit `058c277` asks once. It
  was measured only while another agent built: 0.39 to 0.42 ms beside 0.39 to 0.49 ms of 0.1.17, an
  observation and not a comparison.
- **The form for a case that is stored already** measured 0.03 ms more in all three runs, 0.425 to
  0.432 ms against 0.390 to 0.411 ms. Its cause was not looked for.

### Verification of 0.1.18

The independent review of the candidate `b1662c5` by another thread of the developer, which did
not write the code (`research/2026-12-15-0.1.18-review/`): its probes of the ways out of the
served folder, of the profile, the flags, `[env]`, programs named in a configuration, git and
another registry offline and `[lints]` in 18 spellings held, and 9 of its 11 mutations of the code
failed a test. Of the two that passed, the one of the names on Apple fails the test when it runs
with the standard library of macOS, as the area `foreign-target` of `testctl.py full` runs it, and
the other turns `-Zallow-features=` of cargo into `-Zallow-features=x`, which still allows no
feature a manifest asks for, so nothing changes that a test could see. Its
verdict was not to publish before the case of `paths`, which 0.1.18 corrects as above.

The same thread then reviewed each correction. On `bd42a22` it read the first guard and named two
moments in which cargo had none, and programs taken from the `PATH`. On `fbe5b2c`, with the guard as
it is now, 17 probes held: no process left after the server was ended with KILL, TERM or INT, the
pipe held only by the server and the shell, the exit code and 70 MB of output of cargo passed on.
The same round found the named pipe in the place of a configuration file, which held the server
itself. On `ce9734a`, which corrects that, nine probes held, each of six mutations of the
corrections failed a test, and its verdict was to publish (`research/2026-12-16-0.1.18-delta/`). Not
checked: a socket in the place of such a file, the directory source with a pipe by the review
itself, the case above the served folder against 0.1.17, `-C split-debuginfo` and `+verbatim` on a
Mac, and the moment between the look at a file and its reading.

`testctl.py full` passed on `a4c6fd6`, on an isolated copy, with the reference client. Executed, all
sixteen areas: format and lint of the program, of the fuzz package and of the guest, the 238 tests
with 2 ignored, the page of the playground, the check with the TypeScript SDK 1.32.2, the tests with
the standard library of `aarch64-apple-darwin`, of which two are left out as before, the deep random
run with the seed 1797446525 over 20,000 rounds, 181 s of fuzzing for each of the four targets, in
each nothing found in the budget, and the package. Taken over from an earlier run: nothing. Skipped:
Miri and Loom, which have nothing to check. Incomplete: nothing. No schedule is set up. The commands
of the README ran on `058c277`; after that commit only documents changed. `mcp-publisher` 1.8.33
called `server.json` valid. The MCP Registry still lists 0.1.16: 0.1.17 was not entered there,
because the sign-in for it ran out unconfirmed.

### Publication of 0.1.18

Published on 2026-12-16: the commit `c22b783` with the tag `v0.1.18` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.18 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-16-0.1.18/publication/`):

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.18 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 15.4 seconds, the build 13.9 seconds, at a load of 48 when it began, from the work of others. The first start of the installed command took 15.2 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. The installed command has 2,211,616 bytes, 184 more than the build in the checkout. That was not looked into.
- What is new in this version, with the installed command: `rusterpret --version` and `-V` printed `rusterpret 0.1.18`. A copy of the project of the local library from the fresh clone below, its page returning `cfg!(fast)`, answered 200 with `false`. With `rustflags = ["--cfg", "fast"]` under `[build]` of its configuration it answered 501 and named `build.rustflags`, where `cargo run` of the same project printed `true`. With `paths` in the configuration, with `[lints]` in `Cargo.toml` and with a named pipe as `.cargo/config.toml` it answered 501 with the reason each time, and after each was taken back 200 with `false` again, without a restart. After the end of the server no process of cargo was left.
- An update: the same line, run for a directory that held `rusterpret` 0.1.17, replaced it with 0.1.18 in 13.2 seconds, the build 12.5 seconds. The first start after it prepared the standard library again and printed its address after 15.0 seconds, and it served `hello.rs` with `42`. The folder of 0.1.17 stayed in the cache folder next to the new one, with 101 MB and 101 MB. The command it installed has 2,211,616 bytes, as many as the one installed into an empty directory. A first try of this check failed in its own setup, which installed 0.1.17 with the default toolchain of the machine instead of the pinned one.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.18. 34.9 seconds in total, 13.0 seconds for the build. A new bash in that home directory found `rusterpret`, whose first start took 15.9 seconds, and `hello.rs` answered `42`, then `48`. The command installed there has 2,215,112 bytes, 3,496 more than the one installed into an empty directory; that was not looked into either.
- A fresh clone of the repository, at `c22b783` with the tag `v0.1.18`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 238 passed and 2 ignored, in 102.8 seconds. It ran once.
- The README that crates.io rendered for 0.1.18 holds `mcp-name: io.github.LEVOGNE/rusterpret` once. The MCP Registry lists 0.1.16: neither 0.1.17 nor 0.1.18 is entered there, because the sign-in with a device code ran out unconfirmed and the token of the repository may not add the workflow that would publish the entry.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

### Mistakes and what they taught in 0.1.18

- **A measurement on code that changed under it.** The benchmark builds the program before each run,
  and the guard was rewritten in the same checkout while the measurement ran. From its second run on
  it measured code no test had run, and it stopped in the phase `crates` because that guard killed
  cargo at once: a background job of a shell reads `/dev/null`, not the pipe. Nothing of that pass
  is used. Since then a measurement runs from a worktree of its own on a fixed commit, in which
  nothing is edited, and its note names that commit.
- **A run nobody waited for.** The measurement was started detached, so that it would outlive the
  session. It stopped after 46 minutes, nothing woke the developer, and the work stood for 16 hours
  with a server of the stopped run still listening. Since then a long run is a background command of
  the turn, whose end is reported, and after a break the first step is to look for one's own runs
  and processes.

## 0.1.17 (2026-12-15)

0.1.17 runs pages whose project names libraries of its own with `path`, the order of the owner of
2026-12-05: change only a function of your own library, leave the page untouched, reload, and see
the new result. 0.1.17 is developed and tested on Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04),
on top of 0.1.16.

### Your own libraries

A project may name libraries below its folder with a relative `path`, and such a library may use
another one the same way. A change of a function of a library, of one of its modules or of a module
file that was missing gives the new result at the next request, and runs no cargo; see
[Your own libraries](README.md#your-own-libraries).

- **Cargo plans, the analysis process compiles.** When the server starts, and when `Cargo.toml`,
  `Cargo.lock` or a configuration file of cargo changes, the plan of `cargo check --unit-graph` on
  the private copy gives each local library its edition, its features, its profile and its
  dependencies, and `cargo check` prepares only the crates from crates.io. The analysis process then
  compiles each local library itself, in the order of their uses, through the same reader of files
  as the page, and hands it to the page with `--extern`.
- **A library gets a new name at every compile.** The analysis process passes as `-C metadata` a
  random value of its own and a counter, so a symbol name of a local library never stands for two
  different contents, and no translation the analysis process kept from an earlier compile can run.
  Whether a library is compiled again is decided as for a page, by the files the compiler read and
  the ones it looked for in vain: a library is compiled again when its arguments, one of those
  files, the compile of a library it uses or the names that `[env]` sets changed, which is
  everything that goes into its result. The compile of a library it uses is compared by its number,
  not by the name of its file.
- **What an analysis process keeps.** The functions and statics of a local library, and the
  functions of other crates that are instantiated with its types, are translated with the page and
  not kept between preparations, as those of the page are. The library functions an analysis
  process keeps do not grow with the changes of a library.
- **Why not `cargo check` of the library.** The probe before any code
  (`research/2026-12-05-local-library/probe.txt`) found two faults in that way. Cargo names a path
  package by its place, not by its content, so after a change of only the body of a function the
  symbol names stay the same, and in the probe the kept translation of the old body ran in 2 of 2
  cases (finding A). And cargo decides by the time of a file whether to check it again, so a file
  whose time went back was not checked (finding B). Both have a test now.
- **The arguments are cargo's.** A test compares the arguments of each library with those that
  `cargo check -v` passes to `rustc` for the same unit: with a feature on and off, edition 2021 and
  2024, and a library that another local library uses. Every difference fails the test except
  `-C metadata`, `-C extra-filename`, `-C incremental`, the paths of the output and of `-L`, the
  path of the source and the format of the messages, `-C linker=` and `-C strip=`, which do not act
  on an analysis, and `--sysroot`, `-Zalways-encode-mir` and `-Zallow-features=`, which are
  Rusterpret's own: as for a crate from crates.io it adds `-Zalways-encode-mir` and the `--sysroot`
  of its prepared standard library, and `-Zallow-features=` comes from the way it starts cargo.
- **The page takes the settings of its package.** The settings of the page come from the unit of
  its package in the same plan, through the same function as a library: `--cfg` of its features,
  `--check-cfg`, `-C overflow-checks`, `-C debug-assertions` and the libraries from crates.io. The
  test above compares them with `cargo check -v` too, with a profile that turns overflow checks,
  debug assertions and debug information off. Until now a page ran with overflow checks and debug
  assertions whatever the profile said, so `[profile.dev] overflow-checks = false` gave a panic
  where `cargo run` gives the wrapped value; this holds for pages since 0.1.15.
- **`panic = "abort"` is refused.** A profile with `panic = "abort"` is answered with 501, for a
  page and for a local library. Natively a panic then ends the process without unwinding, and no
  test shows that the interpreter does the same. Until now a library got `-C panic=abort` and the
  page did not, so `cfg!(panic = "abort")` differed between them.
- **An unused dependency, as cargo treats it.** Cargo passes every unit
  `--force-warn=unused_crate_dependencies` together with `--json=unused-externs-silent`. With that
  JSON setting the compiler reports no such lint at all, read in `report_unused_deps_in_crate` of
  the pinned compiler, so a library or a page with `#![deny(unused_crate_dependencies)]` and a
  dependency it does not use compiles natively. Rusterpret writes its messages as text and cannot
  take that setting; it caps the lint at `allow` in the compiler instead, for pages and local
  libraries alike, which under `deny` and `forbid` gives the answer of `cargo run`. The two
  settings of cargo stay out of the comparison above. The correction holds for pages with
  dependencies from crates.io as well: since 0.1.15 such a page answered 500.
- **`describe`** names the local libraries under `dependencies.libraries`, each with its crate name,
  its folder, its arguments and the local libraries it uses, also in the schema the tool announces.
  While the interface is on, the paths in the arguments are masked as in the messages of cargo.
- **Every answer about a file counts.** When the compiler asks whether a file exists and gets yes
  without reading it, as for `mod a;` with both `a.rs` and `a/mod.rs`, that file is now one of the
  sources of the page or library too. Until now a page kept the error `E0761` after `a/mod.rs` was
  removed, until another file changed; this holds for pages since before 0.1.15. An answer, a
  result and a diagnostic alike, depends on the files of every library compiled for it, so the
  diagnostic of one library goes when a file of a library compiled before it changes. A folder
  counts as the compiler counts it: its reader of files asks `path.exists()`, which a folder answers
  with yes, so a folder `part.rs` beside `part/mod.rs` gives `E0761` as natively, where until now
  the answer was 200, for pages since 0.1.16 as well, and the removal of that folder is seen. Cargo
  itself does not see such a folder, because the files of its fingerprints are files: `cargo run`
  on a target built before keeps the old program, and a fresh build gives `E0761`.
- **A build script that appears later.** The existence of `build.rs` and of `src/lib.rs` in the
  folder of the page's package and of each local library is watched like the manifests, because
  cargo finds them without a line in a manifest. A `build.rs` written while the server runs
  prepares the dependencies again and is refused with 501; nothing of it runs.
- **A stopped analysis process leaves nothing.** The compiled libraries of an analysis process lie
  in a folder of its own in the cache, and the server removes it when it stops the process. Each
  compile leaves one library and one file of dependencies there; until now the file of dependencies
  of every earlier compile stayed, because the compiler names it `mylib-<name>.d` and the removal
  looked for `libmylib-<name>.d`.
- **A global allocator anywhere in the program.** Whether the program has a `#[global_allocator]` is
  asked of every crate of the program, as the compiler asks it (`has_global_allocator` of each
  crate, read in `inject_allocator_crate` of the pinned compiler), and no longer of the page alone.
  A counting allocator in a local library or in a crate from crates.io now runs as one in the page
  does. Until now it was silently left out: the page answered `12345 0` where `cargo run` gives
  `12345 1`, and for a crate from crates.io this held since 0.1.15. Two global allocators in the
  program, or an `#[alloc_error_handler]` beside the one of the standard library, give the error of
  the compiler with its words, which the compiler raises only where it links a program and so not
  when it compiles a library. An allocator of another crate whose functions come without MIR is
  answered with 501 that names the crate.
- **A function the loader runs before or after `main` is refused.** A static that puts a function
  into a section the loader of the system runs, such as `#[used] #[link_section = ".init_array"]`
  as the crate `ctor` writes it, makes the function run natively before `main`, or after it for
  `.fini_array`. Rusterpret never ran it: a probe answered `0` where `cargo run` prints `5`,
  silently, since 0.1.0. Now such a static in the page, in a local library or in a crate from
  crates.io is answered with 501 when the page is prepared, naming the section, the static and the
  crate. The compiler is asked for the attribute (`link_section` of `codegen_fn_attrs`), not the
  text. The sections are those a native program of the pinned toolchain runs, tried one by one
  against `cargo run`: `.preinit_array`, `.init_array` and `.init_array.<n>` before `main`,
  `.fini_array` and `.fini_array.<n>` after it, the arrays the loader reads (`DT_PREINIT_ARRAY`,
  `DT_INIT_ARRAY`, `DT_FINI_ARRAY` in `elf.h`). `.ctors` and `.dtors` do not run with the linker of
  the toolchain (`rust-lld`), so they stay allowed and answer as natively, as does any other
  section, such as `.data.mine`. On macOS `__mod_init_func` and `__mod_term_func` are refused; that
  list is not checked on a Mac yet. The crates of the toolchain are left out, because the standard
  library itself puts a function into `.init_array` on Linux to read the arguments of the process.
- **Assembly, naked functions and fixed symbol names are refused.** A `global_asm!`, a naked
  function (`#[unsafe(naked)]` with `naked_asm!`) and an `asm!` anywhere in the code of the page,
  of a local library or of a crate from crates.io are answered with 501 when the page is prepared,
  and so is a function or a static exported under a fixed symbol name with `#[no_mangle]` or
  `#[export_name]`. The text of the assembly is not read: with `.pushsection .init_array` it puts a
  function in front of `main` as a static does, and the compiler assembles it also where the code
  is never called; the delta review found that a page answered `1` where `cargo run` prints `51`.
  A fixed symbol name takes the place of a function of the C library natively:
  `#[no_mangle] pub extern "C" fn getpid() -> i32 { 4242 }` makes `std::process::id()` give `4242`
  under `cargo run`, where Rusterpret answered with the number of its process, and `_init`,
  `_fini` or `main` do not link at all. No list of symbols decides, because such a list would
  differ for each platform and C library. The compiler is asked: the kind `GlobalAsm` of a
  definition, the flag of naked functions and the symbol name in `codegen_fn_attrs`, and the inline
  assembly in the MIR of each function; the crates of the toolchain are left out. An `asm!` that the
  page reaches is named with its line, as before. All of this has probably been so since 0.1.0; it
  was not tried against an earlier version. The same holds for a function or a static marked
  `#[rustc_std_internal_symbol]` by hand, such as `__rust_dealloc` alone, which natively stops the
  linker with a duplicate symbol and which the interpreter took for a function of the allocator; the
  functions that `#[global_allocator]` makes with that mark are recognized by their expansion and
  stay allowed.
- **A native library the toolchain does not name is refused.** A library that the page, a local
  library or a crate from crates.io names with `#[link(name = …)]` is loaded natively, and the
  loader runs its initializers before `main`, which Rusterpret never did. It is answered with 501
  when the page is prepared, naming the library and the crate, unless a crate of the toolchain names
  the same library in the same run (`native_libraries` of the compiler); the toolchain of this
  version names `gcc_s`, `util`, `rt`, `pthread`, `m`, `dl` and `c` on Linux
  (`rustc --print native-static-libs`), which covers the six the crate `libc` names there. The crate
  `libc` itself has a build script and is refused for that since 0.1.15. Allowed is only the kind
  the toolchain uses: no kind or `dylib`, on Apple also `framework` when the toolchain names the
  same framework, and no modifier. `kind = "static"`, `raw-dylib`, `link-arg` and every modifier,
  such as `+whole-archive` or `+verbatim`, are refused with the name and the kind, also for `c`:
  natively `cargo run` stops with "could not find native static library `c`".
- **On macOS that rule is stricter than the native program.** The toolchain of macOS does not name
  `util`, `pthread` and `dl`, which a Mac links through its system library, so a crate that names
  one of them is answered with 501 there; `rt` does not exist on a Mac at all. Seen with the
  standard library of macOS interpreted on Linux, not on a Mac.
- **The warnings of a library that is taken over.** A library compiled before and taken over brings
  its warnings at every preparation, in `diagnostics` of the answer and of `describe` and in the log
  of the server, as `cargo run` shows them every time. Until now they came only with the compile.
  The limits of 0.1.16 for the diagnostics, 1,000 entries and 128 KiB of JSON, hold for the page and
  its libraries together, where the 128 KiB held for each compile alone.

What answers 501, not supported yet: a workspace with members, a library named by an absolute path,
a library reached through a link inside the served folder, and a library that neither the project
nor another local library uses as a normal dependency.

### The environment cargo gives a package

When cargo compiles a package, it sets variables such as `CARGO_PKG_NAME`, `CARGO_PKG_VERSION`,
`CARGO_MANIFEST_DIR` and `CARGO_CRATE_NAME` (`fill_env` in the source of the pinned cargo), and the
variables of `[env]` of its configuration. Until now a page of a project or a local library that
asked for one with `option_env!` got `None`, and with `env!` a diagnostic, where `cargo run` gives
the value; under `cargo test` the server inherited them from cargo, so the tests did not see it. Now
the analysis looks after the expansion of the macros which variables the page or the library asked
for, and a variable of that list, or a name that `cargo config get env` gives for the configuration
in effect, is answered with 501 that names it. The list holds every variable that `cargo check -vv`
shows for a library unit, among them the search path of dynamic libraries (`LD_LIBRARY_PATH` on
Linux, the name of `dylib_path_envvar` in cargo), and `CARGO_MAKEFLAGS`, which the jobserver of
cargo sets; a test reads the variables from `cargo check -vv` and fails at each one that is not
answered with 501. Until now these two answered with the value of the server. A page without a
`Cargo.toml` gets `None`, as with `rustc` alone. While the interface for programs is on, the names
of `[env]` are not asked for and such a variable is absent, as with `rustc` alone: a 501 would tell
a program which names the configuration of the developer sets. The servers of the tests start
without an inherited variable of cargo. This holds for pages since 0.1.15.

### The arguments of the entry for the MCP Registry

The owner ordered on 2026-12-05 that Rusterpret is entered in the official MCP Registry, with the
arguments he set. `server.json` now gives the program three arguments: the fixed word `mcp`, the
folder as a positional argument with the default `.`, which is the folder the client starts the
server in, and the port as the named argument `--port` with the value `0`. Until 0.1.16 the port
was two positional arguments.

- **An option and its value may be one argument.** The schema of the registry describes a named
  argument as `--flag={value}`, a client such as VS Code passes name and value as two arguments,
  and the documentation of the registry writes `--port 8080`. So Rusterpret takes both: every
  argument that begins with `--` and holds a `=` is split at the first `=` into name and value,
  for `serve`, `mcp` and `playground` alike. Until now `--port=0` ended with the usage and exit
  code 2. An option without a value takes none: `--api=true` still ends with the usage.
- **The test starts the program as the entry says.** `registry_entry_and_plugin_stay_in_step`
  checks the form of the three arguments and that the entry names no `runtimeHint`, and starts the
  real program twice with the command line built from the entry: with an absolute folder and
  `--port` and `0` as two arguments, and with the default `.` in the folder of the site and
  `--port=0` as one argument. Each time it asks `about` for the folder and the address, writes a
  page and gets it. `an_option_and_its_value_may_be_one_argument` shows the split for
  `--analysis-limit=30`, for a value that holds a `=` (`--host=first=second`), for a folder with a
  `=` in its name, which stays one argument, and for `playground --sessions=1`.
- **Every part of the guard was taken out once:** the version at the top of the entry and the one
  in the package changed, the line `mcp-name:` changed in one README, `--port` renamed in the
  entry, the default of the folder removed, a `runtimeHint` added, and the split taken out of the
  parser, done at the last `=` or done for every argument. A test failed each time
  (`research/2026-12-05-0.1.17/registry/mutations.txt`).
- **Checked, not submitted.** `server.json` has no error against the schema it names, 2025-12-11,
  with `jsonschema` 4.25.1, and `mcp-publisher validate` 1.8.21 of the registry answered that it is
  valid (`research/2026-12-05-0.1.17/registry/validate.txt`). Nothing was submitted for 0.1.17
  before its publication: an entry describes a published version. The owner entered 0.1.16, with the
  arguments of that version, himself on 2026-12-06.
- **A rule for every release.** The `version` in `server.json` moves along with every release, and
  after `cargo publish` comes `mcp-publisher publish` and the check that the registry shows the new
  version. The release procedure in `CONTRIBUTING.md` has that step now.

### Not supported yet in 0.1.17

Everything listed for 0.1.16 still applies, except what this version corrects. Three things cargo
gives a package natively do not reach a page or a local library yet, and the next version takes
all three from cargo's own calls of the compiler:

- **`[lints]` in `Cargo.toml`.** The levels are not applied: `dead_code = "deny"` gives an error
  natively and an answer here.
- **The rustflags of a configuration and of the environment** are silently left out. A `--cfg fast`
  in the rustflags of `[build]` applies natively to every unit and here to none, so `cfg!(fast)` is
  false, as in 0.1.15.
- **The environment cargo sets for a package,** now answered with 501 as above.

A local library cannot turn on an unstable feature of the compiler with `#![feature]`: the compiler
answers `E0725`, as for a crate from crates.io, because both are compiled with `-Zallow-features=`.
A page can turn one on, as natively with the pinned nightly.

The crate `libc` has a build script and is refused, and with it every crate that depends on it,
which are many. 0.1.18 does not change that, because build scripts stay closed there; running them
as declared native code belongs to the series 0.4.x.

### Security

The refusals of 0.1.15 apply to local libraries as well: a build script, a procedural macro, an
unstable feature of cargo that `cargo-features` asks for, also in the `Cargo.toml` of a local
library, an unstable feature of the compiler turned on with `#![feature]`, and every source but
crates.io and a relative path below the served folder. 0.1.15 said that cargo refuses every
`cargo-features`; it refuses only the unstable ones, and one it has stabilized, such as
`edition2024`, it accepts, as natively. The path of a library is resolved through its links and
must lie in the served folder, and a library that a link inside the served folder leads to is
refused before cargo runs. While the interface for programs is on, a library below a name with a dot
is refused, the compiler reads the files of a library only where the interface reaches, and a
refusal names no package of a local library. A package that `[patch]` or `[replace]` takes from a
folder is refused as before, also when it lies in the served folder: a local library is only a
package that a manifest of the project names with `path`.

### Tests

54 new tests:

- an option and its value as one argument with `=`, as above;
- the acceptance of the owner: only the body of `Counter::next` changes, three times, under the
  same name and signature, and each answer equals `cargo run`; the page stays untouched and cargo
  runs once;
- the same through the HTTP API, MCP over HTTP and MCP over standard input, with `write` of the
  library and `run`;
- a file of a library whose content changed and whose time went back to the year 2000;
- two libraries through the server and `cargo run`: edition 2021 with the features `loud` and
  `quiet` and `strsim` from crates.io, edition 2024, the feature on and off, an overflow, a panic and
  the temporary of an `if let` that the two editions drop at different times (`213` and `123`), ten
  inputs each;
- the arguments of each library and the settings of the page against `cargo check -v`, as above;
- a library that another local library uses with a feature and with `strsim`, changed three times
  alone, against `cargo run`, and a page that names the inner library without declaring it, which
  fails with `E0433` as natively;
- a module of a library that is missing at the first request and written later;
- an outer library whose diagnostic names a function the inner one lacks, and then the inner one
  alone corrected, against `cargo run`;
- a library compiled before a configuration set a name of `[env]` it asks for, which is compiled
  again and answers 501;
- a workspace with members and one without a package, with and without the interface;
- a local library that is a procedural macro, whose control shows that `cargo check` runs it, and
  one whose manifest asks for `cargo-features`;
- while the interface is on, a library below a name with a dot and one behind a link out of the
  served folder;
- a library that includes a file with a dot: without the interface it answers as `cargo run`, with
  the interface the compiler is not shown the file and the answer holds nothing of it;
- a library named by an absolute path;
- a library that turns on `#![feature(rustc_attrs)]`, which `-Zallow-features=` refuses;
- a page under `#![deny(unused_crate_dependencies)]` and a library under `#![forbid(...)]` of the
  same lint, each with a dependency it does not use, against `cargo run`, with no diagnostic in the
  answer and no warning in the log;
- the folder of the libraries of an analysis process that the server stopped at the limit of an
  analysis while a held gate kept it;
- a library that takes a module in, out and in again with another body, the case of the
  independent review, then the same with `#[path]`, with `include_str!`, with a module file that is
  missing first, and in an inner library under an outer one, each step against `cargo run`;
- random changes of the three modules of a library (a body, a module taken in or out, a file
  removed or written, an earlier state again), with a fixed seed in `quick` and a new one in `full`,
  each step against `cargo run`;
- six changes of a library, after which the library functions the analysis process keeps are as
  many as after the second preparation;
- `mod a;` with `a.rs` and `a/mod.rs`, then `a/mod.rs` removed, in a library and beside a page;
- a `build.rs` written later in a library and in the page's package, whose marker file stays
  absent, and the control that `cargo check` runs it;
- a library reached through a link inside the served folder, with and without the interface;
- `cargo-features = ["edition2024"]`, which cargo accepts;
- `env!` and `option_env!` for variables of cargo in a page and in a library, with and without the
  interface, and a page without a `Cargo.toml` that sees none of them;
- the known limits of this version: `[lints]` with `dead_code = "deny"` and `--cfg fast` from the
  rustflags of `[build]`, each in effect natively and not here;
- a page under `overflow-checks = false` and one under `debug-assertions = false` in the profile,
  and two under a profile with `opt-level`, where cargo leaves a setting to the default of the level
  and the page gets it spelled out, against `cargo run`; the two libraries of the test above run
  once more under `opt-level = 2` without overflow checks;
- `panic = "abort"` in the profile of a project with a page alone and of one with a local library;
- a name from `[env]` of the configuration of the cargo home asked for by a page and by a library:
  501 without the interface, absent with it;
- a page whose package names its library a `cdylib`, which runs with the features of that unit,
  and the same package as a procedural macro, which is refused;
- while the interface is on, `env!` and `option_env!` for a name that `[env]` sets and for a name
  nothing sets, in a page and in a library: the status, the body and the diagnostics are the same
  byte for byte, apart from the name;
- two pages in two analysis processes, held at the gate together, and two changes of their library,
  after each of which both answer anew;
- a generic function, a generic method, a const, two statics and a type with `Drop` of a library,
  each changed alone and then back, against `cargo run`;
- a library target of the page's package that a path with `..` puts outside its folder, which
  answers 501 and writes nothing outside;
- a counting global allocator in a local library and in a test crate of the directory source,
  against `cargo run`, and two global allocators in the program, of the page and a library and of a
  library and a crate from crates.io, and an `#[alloc_error_handler]` in a page, each of which gives
  the error of the compiler, as natively;
- every variable that `cargo check -vv` shows for a library unit, and `CARGO_MAKEFLAGS`, each asked
  for by a page and answered with 501;
- five compiles of a library, one of them with an error, after which its folder holds one library
  and one file of dependencies;
- a folder `part.rs` beside `part/mod.rs` in a library and beside a page, against a freshly started
  compiler, and the folder removed again;
- a library with a warning and three changes of the page alone, each against `cargo run`, with the
  same entry in `run` and `describe` and the warning in the log each time, and the same with an
  inner library with a warning under an outer one without;
- 400 warnings of a library and 400 of the page, which share the room of 128 KiB;
- a function in `.init_array` of the page, in `.preinit_array` of a local library, in
  `.init_array.00200` of a test crate of the directory source and in `.fini_array` of the page, each
  of which runs natively and is refused here, and a static in `.data.mine` and one in `.ctors`,
  which answer as `cargo run`;
- a `global_asm!` that puts a function into `.init_array`, a naked function that does the same
  with `naked_asm!` and an `asm!` in a function nothing calls, each in the page and in a local
  library, the first two also in test crates of the directory source, a `global_asm!` with an
  empty section in the page, and `getpid` under `#[no_mangle]` in the page, in a local library and
  in a test crate, each against `cargo run`, and `_init` under `#[no_mangle]` and under
  `#[export_name]` in a page, which do not link natively; all are answered with 501;
- `#[link(name = "z")]` in the page and in a local library, answered with 501, and a test crate of
  the directory source that names the six libraries of `libc` on Linux, which answers as
  `cargo run`;
- `c` of the kind `static`, with and without `+whole-archive`, and `c` with `+verbatim` in a page,
  and `m` of the kind `static` in a local library, each refused, and `c` as `dylib` and without a
  kind, which answer as `cargo run`;
- `__rust_dealloc` alone under `#[rustc_std_internal_symbol]` in a page, which natively is a
  duplicate symbol and is refused here;
- a fixed symbol name that appears in a local library, stays over a change of the page and goes
  again, and one in a crate from crates.io over three changes of the page, which the kept check of
  that crate finds again each time;
- a page that writes `__rust_alloc` of the standard library itself under
  `#[rustc_std_internal_symbol]`, which does not link natively and is answered with 501;
- while the interface is on, a library that includes a file of a crate from crates.io by its path,
  after which the configuration takes that crate from a copy of the directory source: the first
  folder is no longer one whose sources may be shown, while the arguments of the library stay the
  same, so the library is compiled again only because of that comparison and is not shown the file;
- an outer library under an inner one whose name stays the same at every compile, through a switch
  of the tests, with three changes of the inner one, against `cargo run`;
- the thirteen pages of the delta review (arrays and slices, function pointers and raw pointers,
  `dyn`, closures, consts, statics, a thread local, `#[track_caller]`, `Drop`, `Clone`, a crate from
  crates.io, an enum) over the states of a library whose types change their size and layout, each
  page against `cargo run`, once with a new name at every compile and once with a fixed name: six
  states in `quick`, all eleven in `full`.

Changed: the two tests of a path dependency inside the served folder now meet the refusal of the
build script of their library, which they name; the test of `[patch]` from a folder expects the new
message. Without its protection, the test of the unused dependency fails (the answer is 500), the
test of the stopped analysis process fails (the folder stays), and the tests of findings A and B
fail on 0.1.16, which refuses the library. The comparison with `cargo check -v` found the two
settings of cargo for unused dependencies. The corrections after the independent review were each
left out in a build of their own, and the test of each failed: ten guards in
`research/2026-12-05-local-library/results/mutations-delta.txt`, and the two of the new name in
`mutations-f1.txt` beside it. There the old way of naming alone changes no answer, because nothing
of a library is kept; with both guards left out all five tests fail, four of them tests of answers,
and the count of kept functions fails when only the second is left out. The corrections of the
delta review were left out in the same way, each in a build of its own:
`research/2026-12-05-local-library/results/mutations-delta2.txt`.

### Measured

The numbers were measured on the Linux test machine with `measure.py` on 2026-12-05 from 21:27 to
22:11, on the commit `14eee82`, at a load of 0.12 to 1.96, after the restart of the machine at 05:31
that day; every wait for a quiet machine reached its threshold. The benchmark, the first starts and
the phases `pause` and `pages` ran in turn against `rusterpret` 0.1.16 as installed from crates.io,
and the phases `interface` and `crates` ran in turn against it afterwards. After the measurement the
commit `1ab95cf` changed how the command line is read, once at the start of the program; no phase
was repeated for that. The numbers are in [`BENCHMARKS.md`](BENCHMARKS.md) with their method, and
the raw output is in `research/2026-12-05-0.1.17/measurement/`.

- **Pages answer as in 0.1.16.** Every line of the benchmark but two overlapped the range of
  0.1.16: the answer with a diagnostic lay just below it, 10.29 to 10.35 ms against 10.36 to
  10.56 ms, and the native comparison of the test process just above it. Five of the eleven test
  programs answered below the range of 0.1.16 as prepared pages, and the six others overlapped it.
- **The first request after a change of a small page takes 0.1 to 0.2 ms more,** 6.805 to 7.335 ms
  against 6.650 to 7.231 ms over the four ways of the interface, with both programs in turn: every
  preparation now checks the page for what the interpreter would not run as the native program does.
  A page of 196 lines overlapped the range of 0.1.16 on every way.
- **A start on a project with `strsim` and a change of its `Cargo.toml` take about 10 ms more,**
  3 to 4 percent: 273.82 to 285.10 ms against 267.21 to 272.82 ms for a later start, and 273.18 to
  276.23 ms against 263.63 to 264.40 ms for a change of `Cargo.toml`, with three programs in turn on
  2026-12-06 at 04:21. A server without the interface now asks cargo for the table `env` of its
  configuration, one more process of cargo at every preparation of the dependencies. A build of the
  same code without that call took 263.32 to 271.56 ms and 262.06 to 265.42 ms
  (`measurement/crates-three-04-21/`). The call stays in 0.1.17, because without it a page that
  asks for a name of `[env]` would get another value than `cargo run`; a change of the page does not
  pay it.
- **A fresh installation on Linux** took 45.8 to 48.2 seconds of one-time setup, against 46.0 to
  48.4 seconds for 0.1.16, of it the download of the toolchain 19.4 to 21.0 s; the first start took
  14.4 to 14.6 s. It is the third pass of that phase, on 2026-12-06 from 04:12 to 04:16: the first
  met a slow download and had its folder of results inside the checkout, where the toolchain came
  out 24.7 MB larger, and the second ran beside the build of another project at a load of up to
  7.46. `measure.py` now stops when its folder of results lies inside the checkout.
- **The program is 201,040 bytes larger,** 2,146,264 bytes against 1,945,224 bytes of 0.1.16 as
  installed, 10.3 percent; the build that was measured, before the last change of the code, had
  2,141,872 bytes.

The local library, which 0.1.16 does not serve, was measured apart. On the Linux machine (AMD Ryzen
9 3950X, 16 cores, 32 threads, 60 GiB of memory) on 2026-12-05 from 21:14 to 21:16 at a load average
of 0.7 to 1.2, release builds, 40 requests of each kind, one after the other, each change written
just before its request, with `research/2026-12-05-local-library/probe.py`. The code of 0.1.17 as
measured is set beside `e8ab26d`, the same version before the refusals of assembly, of fixed symbol
names, of native libraries and of the marks of the standard library (`results/*-0.1.17.txt` and
`results/*-e8ab26d.txt`):

| From the change to the answer | 0.1.17 median | p95 | `e8ab26d` median | p95 |
| --- | ---: | ---: | ---: | ---: |
| `project/`, unchanged request | 0.5 ms | 0.7 ms | 0.4 ms | 0.6 ms |
| `project/`, a change of one function of the library | 16.3 ms | 18.3 ms | 16.4 ms | 20.2 ms |
| `project/`, a change of the page | 10.0 ms | 10.3 ms | 9.8 ms | 10.3 ms |
| `project/`, a change of `Cargo.toml`, with cargo | 202.0 ms | 210.6 ms | 202.2 ms | 208.0 ms |
| a library of 400 functions, the page calls 200: a change of one function | 100.6 ms | 112.5 ms | 100.1 ms | 111.1 ms |
| the same, a change of the page | 18.5 ms | 19.2 ms | 18.5 ms | 19.6 ms |
| a page with `pxfm` 0.1.30 (3,715 KiB of Rust), a change of the page | 9.0 ms | 12.7 ms | 8.9 ms | 9.9 ms |
| a page with `linux-raw-sys` 0.12.1 (16,495 KiB), a change of the page | 8.4 ms | 9.3 ms | 9.1 ms | 9.9 ms |

- **What changed since the measurement before F1.** Measured on `9c837b1`, a change of the library
  took 12.5 ms and a change of the page 5.2 ms. Now they take about 16 and 10 ms, because since the
  correction of F1 nothing of a local library is kept: every preparation translates again what the
  page uses of the library, also when only the page changed. With a library of 400 functions of
  which the page calls 200 that is about 100 ms for a change of the library and 18.5 ms for a change
  of the page. `e8ab26d` already gives these numbers, so the checks added after it cost nothing
  measurable.
- **The check of every crate is kept per crate.** The first version of the checks asked the MIR of
  every function of every crate outside the toolchain at every preparation: a change of the page
  with `pxfm` took 39.6 ms instead of 9.0 ms, and with `linux-raw-sys` 18.0 ms instead of 8.9 ms
  (`results/check-without-cache.txt`). Since then the analysis process keeps the result of each
  crate under its crate hash and checks a crate again only when the hash changes, which a local
  library does at every compile; the page is checked every time. `pxfm` and `linux-raw-sys` are
  the largest crates in the local cargo cache without a build script and without dependencies.
- **The first request after a start pays that check once.** With `pxfm` it took 315.8 and 317.3 ms
  against 276.9 and 277.4 ms before the checks, the median of 15 starts in two rounds, and with
  `linux-raw-sys` 265.7 and 265.9 ms against 260.6 and 260.0 ms (`results/start-*.txt`).
- **Memory** over 1,000 changes of one function of the library of 400 functions, on the same build
  (`results/memory.txt`): the server grew from 33,780 to 34,756 KiB, the analysis process from
  105,348 KiB to 133,768 KiB after 100 changes and to 135,212 KiB after 1,000. It grows by about
  28 MB in the first 100 changes and hardly after them; the cause of that rise was not looked into.
  The library functions the analysis process keeps stayed at 980, and no answer was wrong. The same
  scenario over 100 changes, run one after the other with the release build of `e8ab26d`, the state
  before the checks of the delta review, and with 0.1.17 (`results/memory-e8ab26d.txt`,
  `results/memory-0.1.17.txt`, load 0.4 to 1.1): the analysis process grew from 104,264 to
  135,296 KiB with `e8ab26d` and from 98,492 to 134,236 KiB with 0.1.17. The rise was there before
  the checks and their cache, and 0.1.17 does not change it.

### Verification of 0.1.17

- 224 tests in `tests/acceptance.rs`, all on Linux, and 2 that are ignored there and run by
  `measure.py`: the benchmark and the endurance run. 54 of the 224 are new.
- `uv run --no-project testctl.py full` passed on an isolated copy of commit `b5f6c3d`, with
  `RUSTERPRET_REFERENCE` set, and with the cache folder of the copy emptied before, so that every
  test met a first start. Executed: format and lint of the program, of the fuzz package and of the
  package of the guest, the 224 tests, the same tests with the standard library of macOS interpreted
  on Linux (222 passed, 2 left out, each with its reason), the test of the page in Node (40 checks),
  the check with the official TypeScript client for MCP (33 checks over each transport), the deep
  random run with the new seed 1797364875 and 20,000 rounds, in which the thirteen pages of the
  delta review ran in eleven states, three minutes of fuzzing for each of the four targets (nothing
  found in that budget) and `cargo package`. Taken over from an earlier run: nothing. Skipped: Miri
  and Loom, because the script found no `unsafe`, no atomics and no `UnsafeCell` in `src/`.
  Incomplete: nothing. No schedule is set up, and the run says so. It ran on 2026-12-15, after
  `main` with the owner's recording of the playground was merged; a run on `30823ad` had passed on
  2026-12-06. Since `b5f6c3d` only the changelogs and the report in `research/` changed.
- A first run of `full`, on `9e20259`, failed in the area of the standard library of macOS: three of
  the new tests held only for Linux. Two now run a counterpart for macOS there, a static in
  `__DATA,__mod_init_func` or `__DATA,__mod_term_func`, which is refused, and the library `rt`,
  which the toolchain of macOS does not name; the third compares with `cargo check -v` for the
  target and is left out there with its reason. With the rule for the sections of macOS taken out of
  the program, the first of them fails. Every other area of that run passed.
- An independent review read the candidates of the local library in several rounds, with cases of
  its own and without changing the code, and the coordinating thread read every correction after
  it; what they found is named in the sections above, each with its test. The thirteen pages of the
  delta review are kept as tests in `tests/lab/`.
- Every protection named in "Tests" and in the section of the entry for the MCP Registry was taken
  out once by hand, and a test failed each time (`mutations-*.txt` in
  `research/2026-12-05-local-library/results/`, and `research/2026-12-05-0.1.17/registry/`).
- The measurement ran as described above; all its runs are in
  `research/2026-12-05-0.1.17/measurement/` and `research/2026-12-05-local-library/results/`.
- Every command of the table "What was actually run" in the README was run on 2026-12-06 with the
  program of the commit `e222cae`, whose code is the final one, and gave the result the table names
  (`research/2026-12-05-0.1.17/readme/`). Apart from the fields `libraries` and `page` that
  `describe` now carries, the answers of the pages, the forms, the interface and the playground
  equal those of 0.1.16.
- The coordinating thread started the release build of the final code by hand over MCP on
  2026-12-06, with the command line of the entry in both spellings and ports of its own in place of
  `0`: `mcp <folder> --port <port>`, and `mcp . --port=<port>` in the folder of the site. Each time
  the server named 0.1.17, `about` named the folder, `write` created a page and `GET /?x=21`
  answered 200 with `42`; `mcp . --api=true` ended with the usage and exit code 2.
- Not run: anything on a Mac, among it the acceptance of the first external crate there, which the
  order of 2026-12-05 puts first; a client on Linux; the plugin installed from GitHub.
- The owner wrote on 2026-12-15 that no version waits for his approval any more. 0.1.17 had waited
  for it since 2026-12-05 and was published that day; the entry in the MCP Registry follows the
  publication.

### Publication of 0.1.17

Published on 2026-12-15: the commit `58c0f9d` with the tag `v0.1.17` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.17 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-05-0.1.17/publication/`):

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.17 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 13.4 seconds, the build 12.5 seconds. The first start of the installed command took 15.3 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. The installed command has 2,146,520 bytes, 256 more than the build in the checkout. That was not looked into.
- A local library, with the installed command: a copy of `research/2026-12-05-local-library/project/` from the fresh clone below. `rusterpret serve` prepared the dependencies in 214 ms before it printed its address and answered `1`; after `self.start + 1` became `self.start + 2` in `mylib/src/lib.rs`, with the page untouched and without a restart, it answered `2`. `cargo run` of the same project printed `2`, and `1` with the library as before.
- The command line of the entry for the MCP Registry, with the installed command: `rusterpret mcp . --port=0` in that project, asked over its standard input, named the version 0.1.17, and `about` named the folder and an address with a port the system picked. `run` of `/` answered 200 with `1`; after `write` of `mylib/src/lib.rs` with `self.start + 2`, `run` answered 200 with `2`, `describe` named the dependencies `ready` with the library `mylib`, and a `GET` at the address of `about` answered `2`. `rusterpret serve` with `--api=true` ended with the usage and exit code 2.
- A page with a static in `.init_array`, served by the installed command: 501 with "a function the loader runs before main (`.init_array`), placed there by the static `START` of the page".
- An update: the same line, run for a directory that held `rusterpret` 0.1.16, replaced it with 0.1.17 in 15.1 seconds, the build 14.1 seconds. The first start after it prepared the standard library again and printed its address after 23.0 seconds, while the machine was at a load of up to 18, and it served `hello.rs` with `42`. The folder of 0.1.16 stayed in the cache folder next to the new one, with 101 MB and 101 MB. The command it installed has 2,146,520 bytes, as many as the one installed into an empty directory.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.17. 58.4 seconds in total, 12.6 seconds for the build. The installer of rustup reported again that the home directory was not the one of the user, and went on. A new bash in that home directory found `rusterpret`, whose first start took 14.7 seconds, and `hello.rs` answered `42`, then `48`. The command installed there has 2,150,344 bytes, 3,824 more than the one installed into an empty directory; that was not looked into either.
- A fresh clone of the repository, at `58c0f9d` with the tag `v0.1.17`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 224 passed and 2 ignored, in 102.9 seconds. It ran once.
- The README that crates.io rendered for 0.1.17 holds `mcp-name: io.github.LEVOGNE/rusterpret` once, followed by `<`.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

### Mistakes and what they taught in 0.1.17

- **A mark made of what was read the time before is a prediction.** The first candidate named a
  library by its arguments, its first file and the files it had read when it was compiled the time
  before. The independent review took a module in, out and in again with another body: the third
  compile had not read the module, so the fourth got the name of the second, and the page answered
  `10` where `cargo run` gives `20`. Rule: a name that must stand for one content is never derived
  from a guess of what will be read; it is new for every compile, and what was read decides only
  whether to compile.
- **A name taken for an identity.** The translations an analysis process keeps are found by symbol
  name, and the symbol name of a path package does not change with its content. A library from
  crates.io could not show it, because another version changes its name. Rule: what a cache finds
  by name must have a name that changes with what it holds.
- **A setting counted to the format that was not only format.** The first comparison with
  `cargo check -v` left `--force-warn=unused_crate_dependencies` out as part of the format of the
  messages. The independent review asked for a test with `#![deny(unused_crate_dependencies)]`, and
  it failed: the setting decides whether a crate compiles, and it did so for pages since 0.1.15.
  Rule: what cargo passes to the compiler can change behaviour also where it looks like a format
  of the output, so a setting is left out of a comparison only when a test shows that leaving it
  out changes nothing that can be observed.
- **"From a folder" is not "named with `path`".** The first version took every package without a
  source in `cargo metadata` for a local library, also one that `[patch]` takes from a folder, and
  the test of `[patch]` answered with the patched code. Rule: what the project declares decides,
  not what the metadata lack.
- **A question about the program asked of the page.** Whether the program has an allocator of its
  own was asked of the functions of the page alone, so the allocator of a library was silently left
  out. Rule: a property of the whole program is asked of every crate of the program, the way the
  compiler asks it.
- **What a step gives, it gives also when its result is taken over.** A library that was taken over
  gave back its file and its sources but not its warnings, so what a program learnt about its code
  depended on whether a library had been compiled anew. Rule: a result that is taken over brings
  everything the first compile brought, its messages as well.
- **What runs before `main` was never asked.** Since 0.1.0 a page runs from its entry point, and
  nobody asked what a native program runs before `main` or after it. A static in `.init_array`
  gave a silent wrong answer in a page as well as in a library. Rule: everything a native program
  does outside the functions that are called belongs to the questions of a new kind of code, the
  loader as well as the allocator.
- **One way was closed, not the question answered.** For the function in `.init_array` the one
  known way to run code before `main`, a static, was refused, and the question what else can put
  code there was not answered: the delta review found `global_asm!`, naked functions and fixed
  symbol names within the hour. Rule: when a kind of silent difference is found, every way to it is
  listed from the source before the first one is closed.
- **A probe after a failed `cd` runs in the shared folder.** Three times a probe ran in the folder
  that the threads share instead of its own: a page of the review thread, the file that `rustc -Zls`
  writes when it crashes, and a `cargo run` that built the project there. Each time a `cd` in front
  of it had failed, and the shell starts every command in the shared folder. Rule: a probe names
  every path absolutely and gives cargo `--manifest-path`, never a `cd` in front of it.
- **The folder of results lay inside the checkout.** `CONTRIBUTING.md` says that the results of
  `measure.py` go outside it; the pass of 0.1.17 wrote them into `research/` directly. The fresh
  installation there came out with two components more, 24.7 MB, and the phases `install` and
  `crates` were run again. Rule: `measure.py` stops when its folder of results lies inside the
  checkout, and the raw output is copied into `research/` afterwards.
- **A new test never ran for macOS before `full`.** `quick` runs the tests for Linux alone, so three
  tests that name a section of ELF, the libraries of Linux or a native control met the standard
  library of macOS first in the run of `full` on the candidate, and the rule for the sections of
  macOS had no test at all. Rule: a test that names something of the platform, a section, a native
  library or a native control, is run once with `RUSTERPRET_TARGET=aarch64-apple-darwin` when it is
  written.
- **One guard hid the loss of another.** With the new name at every compile, all tests stayed green
  when the rule for type arguments in what an analysis process keeps was taken back; only with a
  fixed name did 17 of 143 comparisons of the delta review fail. Rule: each layer of a defence gets
  a test that runs it alone.

## 0.1.16 (2026-12-05)

0.1.16 gives an agent three things it needs to drive Rusterpret through the interface, the first
priority the owner set on 2026-12-04. The warnings and the diagnostics of the compiler come as data,
each with its file, line, column, level, code and text, and with the prepared version of the page
they belong to. The types a parameter of a page may have are said before the first page, in the
instructions of the MCP server, in the prompt `new-page` and in the descriptions of `describe` and
`run`. And a link a page makes holds no `..` in its target, so that no move turns it out of the
served folder, which closes the case S3 of the review of 0.1.15. An independent review of the first
candidate found four more things, corrected here: a hard link a page made of a link could hold `..`,
the rule of the parameters promised 128-bit integers that the entry point refused, the compiler
wrote a file for a long type into its working folder, in 0.1.15 as well, and the data had a limit in
number but none in size. 0.1.16 was developed and tested on Linux (`x86_64-unknown-linux-gnu`,
Ubuntu 26.04), on top of 0.1.15.

### Warnings and diagnostics as data

Until 0.1.15 the warnings of a page the compiler accepted went to the standard error of the server
and reached no answer, and the diagnostic of a page that did not compile was one text. Now `run`,
`get` and `evaluate` carry a member `diagnostics` next to `body`, and `describe` carries it too,
through the HTTP API, MCP over HTTP and MCP over standard input alike:

```json
{"version":1,"items":[{"level":"warning","code":"unused_variables","message":"unused variable: `unused`","file":"index.rs","line":2,"column":9,"end_line":2,"end_column":15,"notes":[{"level":"note","message":"`#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default"},{"level":"help","message":"if this is intentional, prefix it with an underscore"}]}],"truncated":false,"omitted":0}
```

- **What an entry holds:** the level (`error` or `warning`), the code (the lint, such as
  `unused_variables`, or the code of the error, such as `E0308`), the message, the place of the
  first primary span with line and column counted from 1 as `rustc --error-format=json` counts
  them, and the notes and the help of the compiler as text. No field holds a line of source.
- **Which version:** `version` is the counter that `X-Rusterpret-Version` and the `version` of
  `describe` carry. A request that finds the page prepared, or waits for a preparation another
  request started, gets the same entries without a second analysis. `evaluate` has no prepared
  state, so its entries come without a version.
- **How many:** at most 1,000, with at most 128 KiB together as they are written in JSON, counted
  with the encoder that writes the answer, and every message and every note at most 4,096 bytes of
  JSON, cut at a character with the number of bytes left out at its end. Then `truncated`, and
  `omitted` counts the entries that were left out. A page with 10,000 warnings answers with the
  first ones in less than 1 MB; a page with 1,000 warnings of 100,000 characters each, which the
  review wrote and which gave 100 MB in one answer of the first candidate, answers with 127,879
  bytes. With `"`, `\`, a control character or `é` in place of the letters, which JSON writes longer,
  an answer of the HTTP API took at most 259,050 bytes and one of MCP over HTTP, which writes the
  result twice, at most 772,073 bytes. The limits apply where the entries are made, in the analysis
  process. The first correction counted the bytes of the text, and the follow-up review got answers
  of 1.8 MB through the HTTP API and of 3.8 MB through MCP with control characters.
- **Places outside the served folder:** a file inside it is named by its path there. A file outside
  is named with a placeholder, `<toolchain>` for the sources of the standard library, `<cache>`,
  `<copy>` and `<cargo-home>` as in the messages of cargo since 0.1.15, and `<outside>` for any other.
- **The text stays.** The compiler writes its text as before, and the text in `body`, in the browser
  and on the standard error of the server is the text of 0.1.15, byte for byte, apart from a text
  beyond 256 KiB and a long type, below. The analysis process hands every diagnostic to the emitter of before and records the data next to it, so the
  compiler runs once.
- **The order** is the order in which the compiler reported the entries. Between different
  functions it can change from one preparation to the next, as it does natively: in six runs of
  `rustc` over the same two files, one gave the warnings of two functions in another order.
- **A macro of another crate:** for an error inside it, the entries name the place inside the macro,
  as `rustc --error-format=json` does, and the text names the place of the call.

### The text of a diagnostic

- **At most 128 KiB as JSON counts it.** The analysis process keeps the text of the diagnostics of a
  preparation up to 128 KiB as JSON writes it, escapes included, and ends it with a line that says
  how many bytes were left out. That holds for
  `body`, for `report` and for the standard error of the server. Until 0.1.15 the text had no limit:
  the page of the review wrote 100 MB of it. With the first candidate, which gave the entries
  without a limit in size as well, the review measured up to 805 MB of memory for the server and its
  analysis processes; with both limits the same page took at most 141 MB in a debug build.
- **No file for a long type.** Where a type is too long for a line, the compiler wrote it in full into
  a file `rusterpret_source.long-type-<hash>.txt` in the working folder of the analysis process,
  which is the served folder when the server is started there, also with the interface, and named the
  file in a note. This was so in 0.1.15. The analysis now runs with `-Zwrite-long-types-to-disk=no`,
  writes no file, and the diagnostic gives the type in full. The report the compiler writes about an
  internal error of its own, `rustc-ice-<time>-<process>.txt`: the hook that writes it for a panic
  of the compiler is installed only by `rustc_driver::main`, which Rusterpret does not call, but the
  report of delayed bugs takes its path in `compiler_entrypoint`, which Rusterpret calls, from the
  working folder unless `RUSTC_ICE=0` is set. The analysis process starts with it. Read in the
  source, and no internal error was provoked.

The lints run inside the query `analysis` of the compiler, before Rusterpret receives the program,
read from the source of the pinned compiler, commit `5f4effd57`. The name of a lint is private to
the crate of the compiler that holds the diagnostics; Rusterpret takes it from the compiler's own
JSON form of the diagnostic.

### The types of the parameters before the first page

`run` and `post` take integers up to 64 bits, `bool`, `&str` and `Option<&str>`. Until 0.1.15 an
agent learned that from the 501 of its first page with another type: in the acceptance of
2026-12-04 Claude Code wrote `Option<String>` and corrected it after the answer. Now the instructions of the MCP server,
the prompt `new-page` and the descriptions of `describe` and `run` carry the rule, made from the
same text as the answer 501, so the two cannot differ. The skill of the plugin does not repeat it,
because it reaches Claude Code with the plugin only. The first candidate said "integer types", and
the review found that `u128` and `i128` answer 501; the rule says "up to 64 bits" now, and a test
walks every edge: the integer types up to 64 bits, `bool`, `&str`, `&'static str` and
`Option<&str>` run, while `u128`, `i128`, `String`, `Option<String>`, `Option<u8>`, `char`, `f64`
and `&mut str` answer 501. `&mut str` was taken before, and nothing showed that a change of the
argument works as it does natively.

### A link a page makes holds no `..`

A link a page makes must lead into the served folder when it is made. A target with `..` led out
once the page moved the link, or a page or the interface moved the folder that held it, and only
the wall at every access refused what lay outside. Now a page cannot make a link whose target holds
`..`, in any spelling the system reads the same: `x/../y`, `./..`, `..` at the end, several
slashes. The request ends with 501, where native Rust makes the link. A relative target without
`..` leads down from the folder of the link, and an absolute target names one place, so a link of a
page leads out of the served folder after no move. A hard link a page makes of a link gets the same
check, because it copies the link with its target: the review made a hard link of a link of the
developer, `a/up → ../c`, at the top of the folder, where it led out at once. Rusterpret refuses a
name that exists with `EEXIST`, as native Rust does, before it links anything. When the source is a
link, it reads and checks its target before anything is made, so a link with `..` makes no entry at
all. Then it links the source under a name of its own that starts with a dot, in the same folder, which neither a page nor the
interface reaches while the interface is on, checks that entry, whose target cannot change, and
only then links it under the name the page asked for. The first correction checked the entry under
its final name after it was made, and the follow-up review had a page rename it in that moment: one
of 1,000 attempts got past the check. A second round of that review changed the mode of the folder
in a loop, so that the name with the dot could be made but not removed, and found 92 to 108 of them
left behind, links with `..` among them; now no such link is made, and a name with a dot that
cannot be removed is named in the log of the server with the error of the system. A link of the
developer that a page moves can lead out afterwards, and the wall refuses every access through it.

- **Also closed:** a target with `..` through a folder that does not exist yet. A page made
  `x/../..` before `x` existed, which passed the check because the target led nowhere, made `x`,
  and the link led out without any move. A test of 0.1.15 did exactly that, and expected it.
- **What stays:** a link the developer or another program lays may hold `..`, and a link of a page
  may pass through it. A test lays `a/b/d → ../../c`, lets a page make `a/b/p → d/x.txt` and move
  `a/b` to the top of the folder; `p` then leads out through `d`, and every access through it is
  refused by the page, by the interface and by a request, as before.
- **Not taken:** refusing the move of a link by a page, as `move` of the interface does. With the
  rule it protects nothing more, and it would break what works natively: a link replaced at once
  with `fs::rename`. Refusing also the move of a folder that holds a link with `..` would need a
  search of the whole folder before every move, and a second request could still make a link in it
  between the search and the move.

### The first crate through the interface

The acceptance of the first external crate through the interface, `write` of the changed page and
`run` with `1` and then `3` over the HTTP API, MCP over HTTP and MCP over standard input, has run as
a test since 0.1.15. Its `describe` now also checks the diagnostics of the prepared version.

### Tests

170 tests. New:

- the warnings and the diagnostics as data through the HTTP API, MCP over HTTP and MCP over standard
  input, each compared with `rustc --error-format=json` of the same files: a warning, three
  warnings in two files after an edit, two runs and a `get` that reuse the preparation with the same
  entries and version, a type error, two errors with notes about the standard library, and
  `evaluate` without a version;
- a second request that waits for the preparation the first one started, with the same entries and
  version;
- the text of a diagnostic and of a warning against the text that 0.1.15 gave for the same files;
- a page with 10,000 warnings;
- a module taken from a source of the standard library with `#[path]`, whose places are named with
  `<toolchain>`, and in the test of the source of a dependency a module taken from `strsim`, whose
  25 warnings name `<outside>`;
- the rule of the parameters in the instructions, the prompt `new-page` and the descriptions of
  `describe` and `run`, through all three ways, against the text of the answer 501;
- links with `..` in eight spellings, two names that end in two dots, and a link of a page through a
  link of the developer that a move turns outward;
- hard links a page makes of links of the developer: with `..` at the top of the folder and in a
  subfolder, with an absolute target outside, and with a target inside without `..`, which works;
- every type of a parameter the rule names or that lies just beyond it, each run or refused;
- a long type in a diagnostic, with and without the interface, after which the served folder holds
  no new file;
- the page of the review with 1,000 warnings of 100,000 characters through all three ways, and one
  error of 400,000 characters, each answer below 1 MiB;
- a message that names a file in the cache folder, which the data give as `<cache>/…`;
- `"`, `\`, a control character and `é` in a note of 30,000 characters, 300 times, through all three
  ways, each answer below 1 MiB with its entries counted;
- 1,000 hard links of a link with `..` while a page renames their name in a loop, none of which is
  made, and seven hard links onto names that exist or not, answered as natively;
- a hard link that follows a link (`AT_SYMLINK_FOLLOW`), which links the file, compared with native
  Rust;
- 300 hard links of a link with `..` and 300 of a file while a page changes the mode of their folder
  in a loop, after which no name with a dot is a link and every one that is left is in the log.

Changed: the test of S3 from 0.1.15 lays its links as the developer and checks that a page gets 501
for them; the test of a link a page makes while a read is held expects the 501; `files.rs` gets the
upward link of its case 27 from the test, as a link of the developer, and uses absolute targets in
its case 28. The test of a `Cargo.toml` created, changed and removed counted the lines of the log at
once after an answer, while the line that it counted is written after the state is given free; it
waits for the line now. It failed once in `quick` while 0.1.16 was built, without a change of the
code it tests.

Every new test fails against a build with its protection left out: entries only for the request
that prepared, no version, no limit, no placeholders, the path of a file outside in place of
`<outside>`, no placeholders in a message, a text emitter that leaves out the line about
`--explain`, an old copy of the rule in the instructions, no rule in the prompt, the check of `..`
on the first part of the target only, no check of a hard link, `&mut str` taken, 128-bit integers
taken, the long types written to a file, each of the three limits in bytes raised, the limits
counted in bytes of the text instead of JSON, the check of a hard link after it got its name, the
check of the source of a hard link before anything is made, and the line of the log about a rest.

### Measured

The numbers were measured on the Linux test machine with `measure.py` on 2026-12-05 from 16:42 to
17:34, on the commit `a97e2db`, whose program is the published one, at a load of 1.17 to 4.47, after
a restart of the machine at 05:31 that day. The benchmark, the first starts and the phases `pause`
and `pages` ran in turn against `rusterpret` 0.1.15 as installed from crates.io. During the
benchmark a run of Miri of another agent took about one processor. The numbers are in
[`BENCHMARKS.md`](BENCHMARKS.md) with their method, and the raw output is in
`research/2026-12-05-0.1.16/measurement/`.

- **Pages answer as in 0.1.15.** Every line of the benchmark overlapped the range of 0.1.15; the
  answer with a diagnostic lay at its upper end, 10.45 to 10.64 ms against 10.34 to 10.47 ms.
- **The four ways of the interface:** in the pass, from 17:15 to 17:20, the first request after a
  change of the small page took 20.3 to 25.8 ms; every run after it, and both programs side by side,
  took about 7 ms. The phase timed the save and the request together. In the phase `install` of the
  same pass the save of a small file took 19.7 ms in the median in its first run and 0.15 ms in the
  two after it; the phase `interface` itself did not separate them. It does now, and a run with the
  separation gave 6.7 to 7.6 ms for the small page, of it 0.1 to 0.5 ms for the save. Why a save
  took about 20 ms in that window is not determined.
- **A project with `strsim`:** in a run of the phase alone at 19:20, the later starts took 259 to
  265 ms and a change of `Cargo.toml` 260 to 263 ms, as in 0.1.15, and a change of the page 6.88 to
  7.23 ms, against 7.03 to 7.08 ms. In the pass, in the window of the slow save, a change of the
  page took 22.0 to 24.8 ms.
- **A fresh installation on Linux** took 46.0 to 48.4 seconds of one-time setup, against 42.9 to
  44.3 seconds for 0.1.15, of it the download of the toolchain 20.6 to 22.6 s; the first start took
  14.3 to 14.6 s.
- **The program is 63,760 bytes larger,** 1,945,056 bytes against 1,881,296 bytes of 0.1.15 as
  installed, 3.4 percent.

### Verification of 0.1.16

- 170 tests in `tests/acceptance.rs`, all on Linux, and 2 that are ignored there and run by
  `measure.py`: the benchmark and the endurance run.
- `uv run --no-project testctl.py full` passed on an isolated copy of commit `2c629d6`, with
  `RUSTERPRET_REFERENCE` set, and with the cache folder of the copy emptied before, so that every
  test met a first start. Executed: format and lint of the program, of the fuzz package and of the
  package of the guest, the 170 tests, the same tests with the standard library of macOS interpreted
  on Linux (169 passed, one left out with its reason), the test of the page in Node (40 checks), the
  check with the official TypeScript client for MCP (33 checks over each transport), the deep random
  run with the new seed 1796492104 and 20,000 rounds, three minutes of fuzzing for each of the four
  targets (nothing found in that budget) and `cargo package`. Taken over from an earlier run:
  nothing. Skipped: Miri and Loom, because the script found no `unsafe`, no atomics and no
  `UnsafeCell` in `src/`. Incomplete: nothing. No schedule is set up, and the run says so. Since
  `2c629d6` only documents and the raw data of `research/` changed.
- An independent review read the first candidate `d3216c1` with cases of its own and found the four
  things this section names as findings of the review; a second round read `92bf313` and found that
  the limits counted bytes of the text and that a hard link could be renamed before its check; a
  third round read `79098f4` and found the names with a dot left behind while the mode of a folder
  changed. Each is corrected with a test; the coordinating thread read the last correction,
  `9c4356e`. The cases of the review served as the models of the tests.
- Every protection named in "Tests" was taken out once by hand, and its test failed each time.
- The limits of what cargo gives a crate, which the README names, were run against `cargo run` of
  the same projects with the program of 0.1.16 and with 0.1.15 as installed, with the same answers
  in both (`research/2026-12-05-0.1.16/probes/`).
- The measurement ran with `measure.py` on 2026-12-05 from 16:42 to 17:34, as described above, and
  the phase `interface` ran four more times until 18:31 to find what made it slow, and the phase
  `crates` once more alone at 19:20; all runs are in `research/2026-12-05-0.1.16/measurement/`.
- Every command of the table "What was actually run" in the README was run with the program of the
  commit `a97e2db`, whose code is the final one, and gave the result the table names;
  `cargo package` and the installation of the packaged crate ran on the documents of the final
  candidate. The times in the table name the load where it was high. Not repeated on the Linux
  machine: opening a page in a browser, for which it has no browser, and the two commands of the
  section for assistants, for which neither client has a login there.
- On the Mac nothing of 0.1.16 ran, because the machine of the check was not available. To be
  checked there: the 170 tests, among them the hard link that follows a link, whose page uses the
  constants of macOS, and the hard links of links, whose source macOS follows when it ends in a
  slash; the diagnostics as data through the three ways; the one-line installer and the first start.
  The checks of 0.1.13 to 0.1.15 on the Mac the way a user installs them, and the acceptance of the
  first external crate there, are still queued, the latter first by the order of 2026-12-05.
- Not run: a client on Linux, the plugin installed from GitHub, a submission to a directory, and
  anything on the Mac.

### Publication of 0.1.16

Published on 2026-12-05: the commit `379af67` with the tag `v0.1.16` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.16 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-05-0.1.16/publication/`):

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.16 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 12.2 seconds, the build 10.9 seconds. The first start of the installed command took 14.8 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. The installed command has 1,945,224 bytes, 168 more than the build in the checkout. That was not looked into.
- The project with `strsim`, with the installed command: a copy of `research/2026-12-04-first-crate/project/` from the fresh clone below, with a cargo home that takes crates.io from `tests/crates/` of the clone. `rusterpret serve` prepared the dependencies in 473 ms before it printed its address, answered `1`, and `3` after `index-two.rs` was copied over `index.rs`, without a restart. `rusterpret mcp` on the same project, over its standard input: `run` of `/` answered 200 with `1`; after `write` of `index.rs` with the content of `index-two.rs`, `run` answered 200 with `3`, and `describe` named the dependencies `ready` with `strsim 0.11.1` and carried `diagnostics` without an entry, for the version 2 of the page.
- A page with an unused variable, served by the installed command with `--api`: `run` through the HTTP API answered 200 with the body `42` and one entry in `diagnostics`, the warning `unused_variables` in `warn.rs` at line 2, column 9, and `GET` answered `42`. The installed 0.1.15 answered the same `run` with the body `42` and without `diagnostics`.
- An update: the same line, run for a directory that held `rusterpret` 0.1.15, replaced it with 0.1.16 in 11.1 seconds, the build 10.5 seconds. The first start after it prepared the standard library again and printed its address after 14.6 seconds, and it served `hello.rs` with `42`. The folder of 0.1.15 stayed in the cache folder next to the new one, with 101 MB and 101 MB. The command it installed has 1,945,224 bytes, as many as the one installed into an empty directory.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.16. 32.3 seconds in total, 11.0 seconds for the build. The installer of rustup reported again that the home directory was not the one of the user, and went on. A new bash in that home directory found `rusterpret`, whose first start took 14.5 seconds, and `hello.rs` answered `42`, then `48`. The command installed there has 1,949,112 bytes, 3,888 more than the one installed into an empty directory; that was not looked into either.
- A fresh clone of the repository, at `379af67` with the tag `v0.1.16`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 170 passed and 2 ignored, in 83.8 seconds. It ran once.
- Before the entry for the MCP Registry is submitted: the README that crates.io rendered for 0.1.16 holds `mcp-name: io.github.LEVOGNE/rusterpret` once, followed by `<`, and `mcp-publisher validate` 1.8.21 found the `server.json` of the tag `v0.1.16` valid, with the version 0.1.16. Nothing was submitted.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

### Not supported yet in 0.1.16

Everything listed for 0.1.15 still applies. In addition:

- **A link with `..` in its target, made by a page,** also as a hard link of a link. It answers 501.
- **Parameters of 128-bit integer types and of type `&mut str`.** They answer 501.
- **What cargo gives a crate and the page does not get,** as in 0.1.15: the variables of cargo, the
  `rustflags` and `[env]` of a configuration, a profile and `[lints]`; three of them answer 200 with
  another value than `cargo run`. Further a diagnostic that stays after a module found twice, a
  `build.rs` that appears after the start, and a crate that denies `unused_crate_dependencies`. The
  README lists them.
- **A `#[global_allocator]` that a dependency declares,** as in 0.1.15: the page answers 200 with
  another value than `cargo run`.
- **The browser shows nothing of a warning.** What it should show is not decided.
- **The findings of a 501** (a construct the interpreter cannot run, with line and column) are a
  text, not data.
- **Shortened type names in diagnostics.** Rusterpret names `std::string::String` where `rustc`
  writes `String`, because its compiler is started without the setting that shortens them, and
  changing it would change the text.

### Mistakes and what they taught in 0.1.16

- **A check at the moment a link is made held for that moment.** A target that leads nowhere passed
  the check, and `x/../..` led out as soon as the page made `x`; a test of 0.1.15 even expected it
  as native behaviour. Rule: a property of a link that must hold later is a property of its text,
  here no `..`, not of where it leads when it is made.
- **An open item that was done.** "Open work" named the second acceptance of the first crate
  through the interface as open, while 0.1.15 had shipped its test; the work began by reading the
  tests, and found it. Rule: before an open item is built, the tests are searched for it.
- **A test read the log of another thread at once.** The test of a `Cargo.toml` counted a line that
  the thread of cargo writes after it has given the new state free, so a request could get its
  answer before the line stood in the log. Rule: a test that reads what another thread writes waits
  for it with a limit.
- **The comparison with native Rust showed a setting of our own driver.** The diagnostics of
  Rusterpret name types with their whole path, because its callbacks do not set
  `trimmed_def_paths` as the driver of `rustc` does; it was noticed only when the data were compared
  with `rustc --error-format=json`. Rule: a format the compiler produces is compared with the same
  format of `rustc`, field by field.
- **An order taken for stable.** The first comparison failed because `rustc` itself gave the
  warnings of two functions in another order in another run. Rule: what the compiler does not
  promise, a test does not compare.
- **A rule at one door of two.** The check of `..` sat in `symlink`, and `hard_link` makes a link as
  well when its source is one; the review got past it at once. Rule: a rule about what may exist is
  checked on what was made, at every call that can make it, through one function.
- **A text promised more than the check took.** The rule said "integer types", the entry point took
  at most 64 bits, and `&mut str` was taken without a word. Rule: the text of a rule and the check
  come from one place, and a test walks the edges of both.
- **The compiler wrote into the served folder, in a published version.** A long type went to a file
  in the working folder of the analysis process; 0.1.15 and the versions before it did so, the review
  found it. Rule: every file a tool started by the server may write is looked up in the source of
  the tool, and a test lists the folder after the run.
- **A limit of the number is no limit of the size.** The first candidate gave at most 1,000 entries,
  each as long as the compiler made it, and the review got 100 MB into one answer. Rule: what is
  limited for a program is limited in bytes, where it is made.
- **A limit counted in other bytes than the answer.** The first correction counted the bytes of the
  text, while the answer writes them escaped, and MCP twice; quotation marks and control characters
  made an answer three times as long as the limit. Rule: a limit of an answer is counted with the
  encoder that writes the answer, for every way it takes.
- **A check after the making, under the final name.** The first correction made the hard link under
  the name the page asked for and checked it there, and a second page renamed it in that moment.
  Rule: what a page may reach is checked before it gets a name the page can reach.

## 0.1.15 (2026-12-04)

0.1.15 runs pages that call a library from crates.io. A served folder with a `Cargo.toml` and a
`Cargo.lock` is a project: cargo prepares its dependencies with their MIR, offline and without
running any of their code, and the interpreter runs them as it runs the page. The page of the
debugger's project calls `strsim` 0.11.1, answers `1`, and `3` after an edit, as the same project
does natively, without a restart. An independent review of the first candidate found five ways past
its checks, two of them through the spelling of `Cargo.toml` and `Cargo.lock`; the checks of text
are gone, and what is built is now what cargo itself plans. Two more rounds of the review read the
corrections and found that the first of them wrote outside the cache folder. 0.1.15 was developed
and tested on Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04), on top of 0.1.14.

### A library from crates.io

The order of the owner from 2026-12-04 named the proof: a project with a `Cargo.toml`, a
`Cargo.lock` and one ordinary library, served once, a page that calls the library, an edit, a
reload, and the second value from the library without a restart. The project is the debugger's, in
`research/2026-12-04-first-crate/project/`, unchanged. Its page returns
`strsim::hamming("café", "cafe")` as an `i32`, `1`, and after the edit
`strsim::hamming("café", "Kanu")`, `3`. A test runs the same project natively with `cargo run` and
compares, over HTTP, over the HTTP API, over MCP over HTTP and over MCP over standard input (`write`
and `run`).

- **When the server starts on a project**, it prepares the dependencies after it opens the port and
  before it prints its address, as it prepares the standard library. The first request does not wait
  for them.
- **What cargo does:** `cargo metadata`, `cargo check --unit-graph` and `cargo check` of the
  toolchain of Rusterpret, with `-Zalways-encode-mir` and `--sysroot` of the prepared standard
  library, so that the `.rmeta` of every dependency carries the MIR of its functions. A page is
  analysed with `--extern` for each direct dependency, `-L dependency=` for theirs, the edition of
  its package and its features. The interpreter treats the functions of a dependency as library
  functions, keeps them for the next preparation like those of the standard library, and runs their
  MIR as it is: the dev profile compiles them at `mir-opt-level` 1 without inlining, the form of a
  page, with the checks of overflow of a native `cargo run`.
- **A change of a page prepares only the page;** cargo does not run. A change of `Cargo.toml`,
  `Cargo.lock` or a configuration file of cargo prepares the dependencies again, and the next
  request waits for them within the limit of an analysis (`--analysis-limit`); at the limit it gets
  a 503 with the reason, and the preparation goes on for a later request. A removed `Cargo.toml`
  turns the folder back into one without dependencies. A failed preparation is kept until one of
  these files changes or the server starts, and its message says so.
- **`describe`** names the state of the dependencies (`none`, `preparing`, `ready` or the kind of
  trouble) and their packages.
- **Offline.** Every call of cargo runs with `--frozen`. Rusterpret downloads nothing; a source that
  is missing from the cargo home is answered with 500 and the advice to run `cargo fetch`.

### What decides what is built

Cargo runs only on a private copy of exactly the `Cargo.toml` and `Cargo.lock` that Rusterpret read,
in its cache folder, with no other file than an empty `src/lib.rs` at a fixed path, and the result
is kept under a mark of those bytes. At most one cargo runs for a project; a newer state stops the
process group of an older run. Before `cargo check`, `cargo check --unit-graph` on the same copy
lists every unit it would build, without building one, and Rusterpret refuses with 501:

- a unit that runs a build script, a procedural macro and any unit built for the machine itself,
  because `cargo check` would run them natively;
- a source other than crates.io: git, another registry, a path dependency, also inside the served
  folder, and a package that `[patch]` or `[replace]` takes from a folder;
- a project inside the workspace of a folder above and a workspace with other members.

Every call starts with `-Zallow-features=`, so cargo refuses every `cargo-features` of a manifest in
every spelling and passes the empty list on to rustc, and it sets thirteen fields of `[unstable]` to
false with `--config`, among them `codegen-backend`, `profile-rustflags`, `host-config` and
`target-applies-to-host`, which a configuration could otherwise turn on: a profile could make rustc
load a library of native code while it only checks, and a host could get another linker.
`RUSTC_WRAPPER` and `RUSTC_WORKSPACE_WRAPPER` are empty, `RUST_TARGET_PATH` names an empty folder of
Rusterpret's, and the linker of the host is a program that does not exist, so that no build script
and no procedural macro can be linked even if a check missed one. While the interface is on, cargo
gets no environment but `PATH`, `HOME` and `TMPDIR`, and `cargo config get unstable` refuses a
setting that is not true or false, such as `build-std`. The sources in cargo `ede6cefea` and rustc
`5f4effd57` for each of these are in `CONTRIBUTING.md`, under "Decisions so far".

Without the interface, Rusterpret trusts the configuration and the environment of the developer as
their own `cargo build` does. With the interface, it guards against what a program or a page can
write: the files without a dot in the served folder. Then the message of cargo reaches neither the
answer nor the log that the interface gives out, because cargo quotes the files it reads, and a path
dependency can make it read a `Cargo.toml` outside the served folder; the answer names the kind of
the failure, the advice and the file in the cache folder that holds the message. The server does not
start when the served folder lies inside the cache folder, or the cache folder inside the served
folder below a first name without a dot; below a first name with a dot, as `~/.cache/rusterpret`
when the home folder is served, neither the interface nor a page reaches it. The rule holds for the
path with its links resolved; where a link on the way leads to nothing yet or `..` follows a folder
that does not exist yet, the server does not start, and once the cache folder is made it compares
again. When another server makes the cache folder while the check looks at its path, the check looks
again; a path that still changes at its last look ends the start with exit code 1 and the advice to
start again. The cache folder that was checked is the one that is used: after the check its path is
resolved once, and the process uses only that path. A written path that leads through a folder or a
link in the visible part of the served folder is refused, because a program could otherwise decide
where the next start puts the cache. A link on the path is followed through every station of its
target, and links that lead to each other end the start. An answer and the log of the interface name
the cache, the copy and the cargo home by placeholders, and a refusal names no package that is a
path dependency, inside the served folder or outside it. The kind of a failure still tells a program
whether a path it chose holds a `Cargo.toml` that cargo can read, one it cannot read, or none.

### The playground and one file

A session of the playground prepares no dependencies, because cargo would run on the machine of the
playground, and answers a `Cargo.toml` with 501. A server that serves one file reads no
`Cargo.toml`. The guest of a virtual machine of a session sets the same mark of a session
(`RUSTERPRET_SESSION`).

### Documents

The Arabic README now marks the direction around `mcp-name: io.github.LEVOGNE/rusterpret`, as around
every other inline code. A line of the English changelog of 0.1.14 began with a number and a full
stop, and the check of the translations counted it as a list item; it is wrapped differently now.

The README said that a link a page creates must lead into the folder. That holds at the moment the
link is made: a link whose target holds `..` leads out once a page moves it, or a page or the
interface moves the folder that holds it, as the review showed, in 0.1.14 as well. Every access
through such a link is refused, which a test records now, and the README says so.

### Tests

153 tests. New for the first external crate, all in `tests/acceptance.rs`, with `strsim` 0.11.1
from crates.io unchanged and five packages of the tests as a directory source of cargo in
`tests/crates/`, so that no test needs the network:

- the acceptance over HTTP and through the interface, each against `cargo run` of the same project;
- a build script, a procedural macro, a path dependency outside and inside the folder and a patch by
  a folder, each refused, and each with a control in which cargo itself runs the build script or the
  macro and writes a file;
- five spellings of `cargo-features`, and the table `[unstable]` of a cargo home that unlocks a
  backend or `rustflags`, each without rustc loading anything, with a control in which cargo makes
  rustc try to load the file;
- git through an escaped key and two other registries, each against a stand-in server that no
  connection reaches, with a control in which `cargo metadata` without `--frozen` reaches it; a
  dependency from git that the cargo home already holds, refused by its source; a source missing
  from the cargo home;
- the environment of cargo while the interface is on, a wrapper of rustc in a configuration,
  `build-std` of a configuration with the interface on and off, a workspace of a folder above in two
  ways;
- a `Cargo.toml` created, changed and removed without a restart, the 503 at the limit, an error in
  the code of a dependency, the source of a dependency in a diagnostic while the interface is on,
  and a session of the playground;
- the mark of a preparation, and two races in which the interface or a running page writes a
  manifest while cargo waits at a gate before `cargo check`, with a feature that would bring in a
  dependency with a build script; and `cargo check` with the linker Rusterpret gives it, which runs
  no build script;
- a manifest whose targets name paths outside the served folder, which changes no file there; the
  cache folder inside the served folder, where the server with the interface on starts only below a
  first name with a dot, which the interface then does not reach, also in the start cases of the
  review with links, `..` and a link to nothing yet, and the served folder inside the cache folder,
  where it does not start; the cache folder below a workspace, with the placeholders of the answer;
  and a path dependency whose `Cargo.toml` outside is not valid TOML, whose line reaches neither the
  answer nor the log while the interface is on; and a path dependency outside with a build script,
  whose name and version no refusal names.
- a start with the interface on that is held at a gate between the two looks of the check of the
  cache folder while the folder is made there, as a second server that starts at the same moment
  makes it. Outside the tests: 32 servers started at once on a cache folder that does not exist yet,
  in 300 rounds none ended at the start, where the program of `e1536ad` ended one in 2 of 100 rounds
  (`research/2026-12-04-first-crate/review/start-race/`).
- the start with a cache path through a visible folder or a link of the served folder, which is
  refused; a folder swapped on the written path of the cache after the start, which does not move
  the cache; a cache path the system cannot follow, answered with the error of the system; a path
  dependency through a link that leads outside, whose package no refusal names; and a link that
  leads outside after it or its folder was moved, refused at every access.
- a cache path through a link whose target leads through a visible folder, from outside the served
  folder, through a name with a dot and through a chain of two links, each refused, and links that
  lead to each other; and a path dependency inside the served folder, whose package no refusal names
  while the interface is on.

Ten of the new tests fail against the program of `ca998c4`, the first candidate the review read,
each at its finding (`research/2026-12-04-first-crate/review/new-tests-with-ca998c4.txt`); the test
of the paths of targets empties the file outside with the program of `d5ff16a`, and the test of the
message of cargo shows the line outside with the program of `27971df`. Builds with one layer left
out each make its test fail: without both the copy and the linker the build script of the race runs,
and without the refusals of the graph of `cargo metadata` the plan of units still refuses a build
script, a procedural macro and git (`review/race-mutants-*.txt`, `review/layers-*.txt`). The three
tests of the last corrections fail in the same way without theirs.

### Measured

The numbers were measured on the Linux test machine with `measure.py` on 2026-12-04 from 21:49 to
22:30, after the same start of the machine as the numbers of 0.1.1 to 0.1.14, on the commit
`cf1472e`, whose program is the published one apart from the start check of the cache folder of
`7d48808`, at a load of 0.07 to 3.26, with 0.02 to 0.09 processors of other processes in the kept
runs. The benchmark, the first starts and the phases `pause` and `pages` ran in turn against
`rusterpret` 0.1.14 as installed from crates.io. The numbers are in [`BENCHMARKS.md`](BENCHMARKS.md)
with their method, and the raw output is in `research/2026-12-04-first-crate/measurement/`.

- **A project with `strsim`:** a change of the page took 7.03 to 7.08 ms from the save to the
  answer, as on a folder without a `Cargo.toml`. A later start on the project took 265 to 279 ms
  until the address, 257 to 261 ms of it the preparation of the dependencies, and a change of
  `Cargo.toml` 262 to 265 ms until the answer.
- **Pages answer as in 0.1.14.** Every line of the benchmark overlapped the range of 0.1.14 apart
  from `fib(27)` in native Rust; in the third run of 0.1.15 `fib(27)` and the step limit lay higher,
  which was not looked into. `collections.rs` answered higher in every run, 1.056 to 1.065 ms
  against 1.045 to 1.055 ms, with the same steps.
- **The four ways of the interface:** the first request after a change overlapped the range of
  0.1.14 on every line. For an unchanged page the HTTP API and MCP over HTTP lay 0.003 to 0.007 ms
  higher for the large page.
- **The playground,** measured for the first time since 0.1.13: a session started in 7.7 to 8.4 ms
  and its first preview took 72.4 to 73.4 ms, as in 0.1.13.
- **A fresh installation on Linux** took 42.9 to 44.3 seconds of one-time setup, against 43.9 to
  44.7 seconds for 0.1.14, and the first start 14.3 to 14.6 s. The first starts in turn with 0.1.14
  overlap: 14.64 to 14.83 s against 14.03 to 14.71 s.
- **The program is 130,216 bytes larger,** 1,864,200 bytes against 1,733,984 bytes of 0.1.14 as
  installed, 7.5 percent; with the start check the published program has 1,881,248 bytes.
- **The check of the port of `measure.py` stopped the phase `crates` twice:** a server that was
  killed and waited for can leave its port bound for less than a millisecond. The phases `crates`
  and `install` ran through a wrapper whose check waits up to 2 seconds, and `measure.py` does the
  same since `e1536ad`.
- **The start check changed after the measurement and was measured again on `7d48808` on
  2026-12-05,** with the phases `interface` and `playground`, after a restart of the machine: no
  request was slower than in the tables, and the start of a session took 8.37 to 8.42 ms against
  7.72 to 8.35 ms.

### Verification of 0.1.15

- 153 tests in `tests/acceptance.rs`, all on Linux, and 2 that are ignored there and run by
  `measure.py`: the benchmark and the endurance run.
- `uv run --no-project testctl.py full` passed on an isolated copy of commit `0666975`, with
  `RUSTERPRET_REFERENCE` set, and with the cache folder of the copy emptied before, so that every
  test met a first start. Executed: format and lint of the program, of the fuzz package and of the
  package of the guest, the 153 tests, the same tests with the standard library of macOS interpreted
  on Linux (152 passed, one left out with its reason), the test of the page in Node (40 checks), the
  check with the official TypeScript client for MCP (33 checks over each transport), the deep random
  run with the new seed 1796474365 and 20,000 rounds, three minutes of fuzzing for each of the four
  targets (nothing found in that budget) and `cargo package`. Taken over from an earlier run:
  nothing. Skipped: Miri and Loom, because the script found no `unsafe`, no atomics and no
  `UnsafeCell` in `src/`. Incomplete: nothing. No schedule is set up, and the run says so.
- The independent review read the first candidate `ca998c4` and every correction after it, and
  checked `e1536ad`, `cd608a3`, `5f3eec3` and `7d48808`. What it found there is corrected and
  described above: the cache folder used by its written path, the package named through a link, and
  the links on the path of the cache followed in one step. Its last check on `7d48808` found nothing
  (`research/2026-12-04-first-crate/review/7d48808/`).
- The layers were checked by builds with a layer left out
  (`research/2026-12-04-first-crate/review/layers-*.txt`), and the start check of the cache folder
  and the place of a package by thirteen mutants, twelve of which fail a test; no test fails without
  the second comparison after the cache folder is made
  (`research/2026-12-04-first-crate/review/dot-mutants.txt`).
- 32 servers started at once with the interface on a cache folder that did not exist yet: in 300
  rounds none ended at the start, where the program of `e1536ad` ended one in 2 of 100 rounds, and
  in 3 rounds that ran to the end the 32 servers prepared the standard library behind its lock and
  each answered `1` (`research/2026-12-04-first-crate/review/start-race/`).
- On the Mac nothing of 0.1.15 ran, because the machine of the check was not available. To be
  checked there: the 153 tests; the project with `strsim` through `serve` and the interface; the
  start check of the cache folder on a file system that does not tell upper from lower case; the
  one-line installer and the first start. The check of 0.1.13 and 0.1.14 on the Mac the way a user
  installs them is still queued.
- The measurements ran with `measure.py` on 2026-12-04 from 21:49 to 22:30, and the phases
  `interface` and `playground` again on 2026-12-05 from 13:27 to 13:31 on `7d48808`, as described
  above.
- Every command of the table "What was actually run" in the README was run on the commit `0666975`,
  whose program is the final one, and gave the result the table names. Not repeated on the Linux
  machine: opening a page in a browser, for which it has no browser, and the two commands of the
  section for assistants, for which neither client has a login there.
- Not run: a client on Linux, the plugin installed from GitHub, a submission to a directory, and
  anything on the Mac.

### Publication of 0.1.15

Published on 2026-12-05: the commit `bf6f54f` with the tag `v0.1.15` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.15 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-04-first-crate/publication/`):

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.15 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 13.2 seconds, the build 11.8 seconds. The first start of the installed command took 14.8 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. The installed command has 1,881,296 bytes, 48 more than the build in the checkout. That was not looked into.
- The project with `strsim`, with the installed command: a copy of `research/2026-12-04-first-crate/project/` from the fresh clone below, with a cargo home that takes crates.io from `tests/crates/` of the clone. `rusterpret serve` prepared the dependencies in 457 ms before it printed its address, answered `1`, and `3` after `index-two.rs` was copied over `index.rs`, without a restart. `rusterpret mcp` on the same project, over its standard input: `run` of `/` answered 200 with `1`; after `write` of `index.rs` with the content of `index-two.rs`, `run` answered 200 with `3`, and `describe` named the dependencies `ready` with `strsim 0.11.1`.
- An update: the same line, run for a directory that held `rusterpret` 0.1.14, replaced it with 0.1.15 in 10.3 seconds, the build 9.7 seconds. The first start after it prepared the standard library again and printed its address after 14.7 seconds, and it served `hello.rs` with `42`. The folder of 0.1.14 stayed in the cache folder next to the new one, with 101 MB and 101 MB. The command it installed has 1,885,408 bytes, 4,112 more than the one installed into an empty directory; that was not looked into either.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.15. 33.5 seconds in total, 11.9 seconds for the build. The installer of rustup reported again that the home directory was not the one of the user, and went on. A new bash in that home directory found `rusterpret`, whose first start took 18.3 seconds, and `hello.rs` answered `42`, then `48`.
- A fresh clone of the repository, at `bf6f54f` with the tag `v0.1.15`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 153 passed and 2 ignored, in 85.8 seconds. It ran once.
- Before the entry for the MCP Registry is submitted: the README that crates.io rendered for 0.1.15 holds `mcp-name: io.github.LEVOGNE/rusterpret` once, followed by `<`, and `mcp-publisher validate` 1.8.21 found the `server.json` of the tag `v0.1.15` valid, with the version 0.1.15. Nothing was submitted.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

### Not supported yet in 0.1.15

Everything listed for 0.1.14 still applies. In addition:

- **A dependency with a build script or a procedural macro.** Running one is native execution and
  comes as a step of its own.
- **A local library, a crate from git or from another registry,** and a workspace with members.
- **`#![feature]` in a dependency,** which rustc refuses, because cargo passes the empty list of
  `-Zallow-features=` on to it.
- **Downloading.** Rusterpret runs cargo offline; `cargo fetch` is yours.
- **The cache folder inside the served folder below a first name without a dot while the interface
  is on,** as `~/Library/Caches/rusterpret` on macOS when the home folder is served: the server does
  not start, and `RUSTERPRET_CACHE` names another folder.
- **A project on a Mac.** None of the first external crate has run there.

### Mistakes and what they taught in 0.1.15

- **A check of the text of a file instead of the check of the tool that reads it.** The first
  candidate looked for lines that begin with `cargo-features` or name `git`. Cargo also reads a byte
  order mark, a quoted key and an escaped key, and the review got round both checks. Rule: a
  decision about safety rests on what the tool itself reports or enforces, here `-Zallow-features=`,
  `--frozen` and the plan of `cargo check --unit-graph`, never on reading its input format by hand.
- **A guard against the network that acts after the network.** `--locked` compares the lockfile
  after cargo resolved, and `cargo metadata` fetched a source from git and the index of another
  registry before it. Rule: a guard against the network is the switch that keeps cargo offline, and
  its test listens for the connection.
- **What was checked and what was built were read at different times.** The graph came from
  `cargo metadata`, and `cargo check` read `Cargo.toml` and `Cargo.lock` again; a manifest written
  in between by the interface or by a running page would have been built unchecked. The result was
  also kept under a mark of other bytes than the ones it was built from. Rule: what is checked and
  what is used are the same bytes, read once, and the key of a kept result is taken from exactly
  those bytes.
- **A switch was taken to reach further than it does.** The plan expected `-Zallow-features=` to
  stop `[unstable]` of a configuration as well; the source shows that cargo reads that table as a
  whole and checks only the command line and the manifests. Rule: before a switch is named as a
  protection, its reach is read in the source, and what it does not reach is closed or named.
- **A test of a race that could not fail.** The first race test used `[replace]`, and without any
  protection cargo ended with a panic of its own before it built anything, so the test proved
  nothing; a test with the interface on also lost its evidence, because the build script reported
  through a variable of the environment that the interface removes. Rule: a test of a protection
  counts only after a build without the protection makes it fail with the effect it guards against,
  and its evidence survives the environment of the protection.
- **A path from the output of a tool is an input of the agent.** The rebuild of `d5ff16a` laid empty
  stand-ins for the targets of the package into the copy, at the paths `cargo metadata` named. Cargo
  keeps a leading `..` in the path of a target, so a manifest written through the interface with
  `[[bin]] path = "../../…"` made Rusterpret empty or create any file the user of the server may
  write; the review found it with a case. The copy now holds only `Cargo.toml`, `Cargo.lock` and one
  empty file at the fixed path `src/lib.rs`, and every path written into it is checked to be made of
  plain names. Rule: a path that comes from the output of a tool that read the agent's files is
  treated as the agent's input, never written to or read from without a check that keeps it inside.
- **A message of a tool quotes what the tool read.** The first rebuild passed the message of cargo
  on into the answer and the log, and cargo reads the `Cargo.toml` of a path dependency before
  Rusterpret can refuse the path; a manifest written through the interface so showed a line of a
  file outside the served folder. Rule: while the interface is on, the output of a tool that read
  paths the agent chose goes to a file of the developer, and the answer names its kind.
- **A refusal named what it refused.** The refusal of a build script named the package, also when
  the package came from a path outside the served folder; a program that guessed a name and a
  version in `Cargo.lock` had them confirmed. Rule: a refusal names only what the one who asked may
  know, and the source of a thing is checked before anything else about it is said.
- **A measurement started on a candidate under review.** The measurement of 0.1.15 began before the
  review, and the rebuild of the code made it void after eight minutes. Rule: the measurement of a
  version starts after the review of its code.
- **A helper wrote into the measured checkout.** The wrapper around `measure.py` imported it from
  the checkout, and Python left a folder `__pycache__` there, which the phase `install` recorded as
  uncommitted changes; the phase ran again. Rule: a helper that loads a script of the checkout runs
  with `PYTHONDONTWRITEBYTECODE=1`, and the state of the checkout is looked at before a run that
  records it.
- **A check that looked twice took its neighbour for an attack.** The start check of the cache
  folder resolved the part of the path that exists and then looked whether the first missing part
  was really missing, to tell a link to nothing. A second server that made the folder between the
  two looks was taken for such a link, and its start ended with exit code 2 and advice about links.
  `testctl.py full` met it in a fresh copy, where every test starts on an empty cache. The check now
  looks again when the part is there at the second look. Rule: a check that looks at the file system
  twice expects that ordinary use changed it in between, and says so when it does.
- **The tests had only run on a cache that was prepared.** `quick` runs in the working folder, whose
  cache folder holds the standard library, so the candidate went to the review and to the
  measurement with tests that had never started on an empty cache; the fresh copy of `full` was the
  first place where they did. Rule: before a candidate goes to the review, its tests run once with
  an empty cache folder, as a first start meets it.
- **A helper of the tests leaned on what other tests had prepared, and linked what a server
  writes.** The helper that puts a cache folder at a chosen place copied the first folder of the
  version from the cache of the tests. On an empty cache there was none, and with the standard
  library of another target it took the folder of the host, so the server prepared its library below
  the workspace the test had made, and cargo refused. It also made hard links to files of the shared
  cache that a server writes, its lock and its kept functions. Rule: a test prepares what it needs
  itself, and shares with other tests only what nothing writes.
- **A server that ended during startup said nothing.** The tests gave the standard error of the
  server to nobody, so the failure in `full` read "rusterpret ended during startup", and its cause
  had to be found by reproduction. Rule: a test that starts a program keeps its output and shows it,
  with the exit status, when the start fails.
- **A run that outlived its turn.** `testctl.py full` was started at the end of a working turn of
  the agent and ended with it, with three failed tests in its logs, unnoticed for half a day; the
  same had happened to a measurement earlier on 2026-12-04. Rule: the agent ends no turn while a run
  of its own is outstanding, and waits for it inside the turn.
- **The check looked at where the path ends, and the way was used.** The start check decided by
  where the path of the cache folder led, with its links resolved, and the cache was then used by
  the path as it was written. With `RUSTERPRET_CACHE` written through a visible folder of the served
  folder, a page moved that folder away and put another in its place, and the message of cargo lay
  where the interface reads; the review found it with a case. Now the path is resolved once after
  the check and only that path is used, and a written path through the part a program can change is
  refused. Rule: what a check resolved is what is used afterwards, and a path that the other side
  can change on the way is not taken.
- **A place was compared as the tool wrote it.** The refusal of a path dependency outside the served
  folder compared the folder of its manifest as cargo names it, so a dependency through a link that
  leads outside counted as inside, and the refusal named its package. Rule: a path is resolved
  before it is compared with a border.
- **A sentence of the README held for one moment only.** It said that a link a page creates must
  lead into the folder, and the tests showed that for the moment the link is made; a link that is
  moved afterwards can lead out. Every access through it is refused, but the sentence said more.
  Rule: a sentence about a border names the moment it holds for, and a test records the state after
  the other moments.
- **The step check followed the parts as they were written, not the way the system goes.** The check
  of the written path of the cache folder resolved every written part in one step, so it did not see
  the stations between a link and where it leads: a link outside the served folder that led to a
  link in a visible folder passed, and a program that changed the visible link chose where the next
  start put the cache. The review found it with a case. The check now unfolds every link by hand and
  looks at every station. Rule: a check of a path walks it the way the system does, one name and one
  link at a time.

## 0.1.14 (2026-12-04)

0.1.14 puts a section for assistants at the top of the README: the commands that start Codex or
Claude Code with Rusterpret as their MCP server, a prompt that makes a page with a type error and
corrects it, and what the two clients did with exactly these commands and this prompt on a Mac. It
brings an entry for the official MCP Registry and a plugin for Claude Code, and it corrects two
errors of the interface for programs that the work on them found: from 0.1.2 to 0.1.13 MCP
described the tools that run a page as tools that only read, and a server with the interface on
answered a request for a page or a file under any name of a host. 0.1.14 was developed and tested on Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04), on top of 0.1.13; the clients ran on the MacBook of the
owner, with the code of this version before the playground of 0.1.13 was merged into it.

### A section for assistants

The README begins with "Use with Codex or Claude Code". It prints one command for each client,

```console
$ codex -c 'mcp_servers.rusterpret={command="rusterpret",args=["mcp",".","--port","0"]}'
$ claude --mcp-config '{"mcpServers":{"rusterpret":{"command":"rusterpret","args":["mcp",".","--port","0"]}}}'
```

which give the client the server for one session and write nothing into its configuration, and a
prompt: write `index.rs` with `let total: i32 = "42";` in line 2, ask for `/`, show the diagnostic,
change the line to `6 * 7`, ask again and name the address for the browser. The port is 0, so the
system picks a free one, and the assistant gets the address from the tool `about`. A fixed port can
be taken on the machine of a user, and then the server does not start.

A test, `the_steps_of_the_section_for_assistants_run_through_every_way`, runs the steps of the
prompt through MCP over standard input, MCP over HTTP and the HTTP API, with a request over HTTP
after each state, and compares the last answer with the page compiled natively. Another,
`the_commands_of_the_section_start_the_server_on_a_free_port`, holds both commands, starts the
server with their arguments and checks that the six READMEs print them alike.

### Codex and Claude Code on a Mac

The agent "Rusterpret Debugger" ran the commands and the prompt by hand on the MacBook (Mac17,6,
Apple M5 Max, macOS 27.0.1), in the interactive interface of Codex CLI 0.174.0 and of Claude Code
2.1.336, with a build of the candidate (`research/2026-12-04-clients/mac-acceptance.txt`). The
recorder that stood in for the program set the port to 29480, because the machine allowed that run
only a fixed range of ports. Each client wrote `index.rs`, got 500 with
`error[E0308]: mismatched types` at `index.rs:2:22`, changed line 2, got 200 and named the address,
and Chromium showed the diagnostic there and then "Total: 42".

What the clients asked differs, and the section says it for each one:

- Codex asked before each call of `write` and of `get`, »Allow the rusterpret MCP server to run tool
  "write"?«, and not before `about`. While the server started, it looked through the folder with its
  own shell, without a question.
- Claude Code asks according to the permission mode its user set. In its automatic mode it asked
  nothing. With `--permission-mode default`, added to the printed command for this run, it asked
  »Do you want to proceed?« before each of the five calls, `about` included.

With an empty cache folder the tools reached Codex 14.9 s and Claude Code 12.1 s after the start of
the client, and both waited for them. Both clients open with `server/discover` and send
`initialize` as well when no answer has come. Codex 0.174.0 then ended the first process of the
server and started a second one, which found the library the first had prepared. In a model that
held back every answer of the server for 15 s, as long as the preparation takes on Linux, both
clients waited, and Codex got the tools from its second process. No client has run on Linux.

An early run with the published 0.1.12, Codex 0.172.0 and Claude Code 2.1.336 had shown the same
waiting with an empty cache (`research/2026-12-04-clients/mac-0.1.12-start.txt`). So the start of
the server stays as it was: it answers nothing before the standard library is prepared.

The plugin, installed from a checkout with `--scope local`, gave Claude Code the 11 tools. To "Create
a page that greets a visitor by the name in the address" Claude Code wrote
`pub fn run(name: Option<String>) -> String`, got 501 with the finding that names the types a
parameter may have, changed it to `Option<&str>` and named the address, where Chromium showed
"Hallo, Lena!". Afterwards the profile listed the same plugins and marketplaces as before.

The tests of the candidate on the Mac: 87 passed, none failed, 2 ignored, and 11 left out: the seven
that change a folder while a call or a read runs, the two in which a page tries to get round the
border of the served folder while the interface is on, and the two that start the server on a port
the system picks, which that machine did not allow.

### Tools that run a page can change files

A page is ordinary Rust and can write, move and delete files in the served folder. From 0.1.2 to
0.1.13 MCP marked `run`, `get` and `evaluate`, which run a page, with `readOnlyHint` true and
`destructiveHint` false, because the hints came from whether the operation itself changes files.
A client decides by these hints whether it asks a person: with 0.1.12 Codex ran `get` without a
question. These three tools now say `readOnlyHint` false and `destructiveHint` true, and
`GET /.rusterpret/api` lists them with `runs_pages`. Whether an operation of the HTTP API takes `GET`
still depends on what it does itself (`changes_files`), so this changes nothing for a script.
Every tool says `openWorldHint` false, because a page reaches no other computer: `TcpStream`,
`UdpSocket` and the lookup of a name end the request with 501. `tools_say_that_running_a_page_can_change_files`
shows a page that writes and deletes a file through `get`, the 501 of the three calls of the
network, and the hints over both ways of MCP and in the list of the HTTP API.

### A server with the interface answers only its own names

Until 0.1.13 only the interface and forms checked the name a request was addressed to. A `GET` for a
page or for any file whose name does not start with a dot was answered under any name in the header
`Host` (`research/2026-12-04-clients/tower/expose/result.txt`). A server that an assistant or a
plugin starts with a port serves a folder nobody chose to publish, and a web page whose own name
was made to lead to `127.0.0.1` sends that name. Now a server with the interface on, with `--api` or
`rusterpret mcp --port`, answers a request from the network only when its header `Host` is
`127.0.0.1` or `localhost` with the port of the server, or a name given with `--host`, compared with
the whole header as the playground compares it. Any other request gets 403 with the name it asked
for and the option that would allow it. No browser was run against it. `rusterpret serve` without
the interface answers every name as before, because there a developer serves their own site, also
through a tunnel. The interface itself still answers `127.0.0.1` and `localhost` only, also with
`--host`. The operations reach pages without the network and are not touched.
`a_server_with_the_interface_answers_only_its_own_names` shows this for a file and a page, with and
without `--host`, over `rusterpret mcp --port` and with `--api`, and that `serve` is unchanged.

### An entry for the MCP Registry

`server.json` in the root is the entry of Rusterpret for the official MCP Registry,
`io.github.LEVOGNE/rusterpret`, a package of the type `cargo` on crates.io that starts
`rusterpret mcp <folder> --port 0`. The registry ties the entry to the crate by the line
`mcp-name: io.github.LEVOGNE/rusterpret` in the README that crates.io renders, which the README now
carries in six languages. Its check, read in the source of the registry at commit `0a04a16`, wants
no letter, digit, `.`, `_`, `/` or `-` right after the name, so the line stands as code of its own.
The port is two positional arguments, because the schema describes a named argument as
`--flag={value}` and `rusterpret` does not take `--port=8787`. `server.json` was checked against the
schema it names, 2025-12-11, with `jsonschema` 4.25.1, and with `mcp-publisher validate` 1.8.21 of
the registry: no error. `registry_entry_and_plugin_stay_in_step`
keeps its name, both versions, the package, the repository and the line of the six READMEs in step
with `Cargo.toml`, and starts the server with exactly its arguments. Nothing was submitted: an
entry describes a published version, and the owner logs in to the registry.

### A plugin for Claude Code

`claude-plugin/` holds a plugin for Claude Code and for Anthropic's directory, and
`.claude-plugin/marketplace.json` makes the repository a marketplace for it. It starts
`rusterpret mcp` over the folder Claude Code works in, with `--port 0`, asks nothing, and has a
skill that leads an assistant through `about`, `pages`, `write` and `get`. It holds no program, so
`rusterpret` has to be on the `PATH`. Anthropic's directory takes a local server only inside such a
plugin, read from a folder of a GitHub repository. `claude plugin validate` passed for the plugin and
for the marketplace with Claude Code 2.1.332 on Linux and 2.1.336 on the Mac. The same test keeps its
name, version, repository and licence in step with `Cargo.toml` and starts the server with its
arguments. For OpenAI nothing was built: a plugin for the desktop needs the program inside the
package, and a program of Rusterpret that can be moved does not exist.

### Tests

111 tests, five more than in 0.1.13: the five named above. `command_line_rejects_bad_invocations`
also checks `--host` without the interface, without a value, empty and with a space. The page of the
section is `tests/programs/total.rs`, compiled natively into the test program.

- **The test of the longest lifetime of a session** failed in one of six runs of `cargo test` in a
  fresh clone of the published 0.1.13. With 64 shell loops running beside it, the first preview of a
  session with a lifetime of 2 seconds took longer than 2 seconds, and the session ended during it,
  as it should, with 500 and "the session has ended". In that way the test of 0.1.13 failed 64 of 64
  times, and the new one passed 64 of 64, 24 of them in its final form. The test now accepts that
  answer, or the 404 of an ended preview, only when the preview took the whole lifetime, and it
  bounds the end on both sides: not before 2 seconds after the session was asked for, and not later
  than 3.5 seconds after it opened. Against two servers built for the check, which end a session at
  half and at twice its lifetime, the test of 0.1.13 passed 6 of 6 runs and the new one failed
  6 of 6. A test that fails now prints the whole log of the server it started. `src/` is unchanged
  (`research/2026-12-04-playground/lifetime/`).

### Measured

The numbers were measured on the Linux test machine with `measure.py` on 2026-12-04 from 18:27 to
18:55, after the same start of the machine as the numbers of 0.1.1 to 0.1.13, on the commit
`9311720`, whose program is the published one apart from the version number, at a load of 0.40 to
2.30, with 0.02 to 0.06 processors of other processes in the kept runs. The benchmark, the first
starts and the phases `pause` and `pages` ran in turn against `rusterpret` 0.1.13 as installed from
crates.io. The numbers are in [`BENCHMARKS.md`](BENCHMARKS.md) with their method, and the raw output
is in `research/2026-12-04-clients/measure/`.

- **Pages answer as in 0.1.13.** Every line of the benchmark overlapped the range of 0.1.13 except
  `fib(27)`, which lay 0.02 to 0.28 ms lower; `waiting.rs` and `details.rs` answered lower in every
  run with the same steps. The interpreter did not change, and why was not looked into.
- **The four ways of the interface, with the comparison of the header `Host`:** the first request
  after a change took 6.66 to 7.49 ms for the small page and 36.46 to 37.78 ms for the large one,
  every line overlapping the range of 0.1.13 or below it. For an unchanged page the first of three
  runs lay higher for a `GET` and for MCP over HTTP, by up to 0.066 ms in the median.
- **A fresh installation on Linux** took 43.9 to 44.7 seconds of one-time setup, against 52.2 to 62.2
  seconds for 0.1.13 on a busy machine, and the first start 13.9 to 14.4 s. The first starts in turn
  with 0.1.13 overlap: 14.32 to 14.89 s against 14.61 to 14.77 s.
- **The program is 6,432 bytes larger,** 1,733,920 bytes against 1,727,488 bytes of 0.1.13 as
  installed.

### Verification of 0.1.14

- 111 tests in `tests/acceptance.rs`, all on Linux, and 2 that are ignored there and run by
  `measure.py`: the benchmark and the endurance run. 110 of them start the real program and talk to
  it over HTTP, over its standard input or through a playground, one keeps the six languages and the
  installer in step.
- The new tests were run against the code of 0.1.13: its `src/` in a copy of commit `593c101` with
  the tests of this version (`research/2026-12-04-clients/tests-against-0.1.13.txt`). The test of
  the hints failed, because 0.1.13 marks `run` as reading only. The test of the commands of the
  section failed, because 0.1.13 answered the page with 200 to a request for `rebound.example`. The
  test of the host rule failed before it reached the rule, because 0.1.13 does not know `--host` for
  `mcp`. The test of the registry entry and the plugin, the test of the steps of the section and
  `command_line_rejects_bad_invocations` passed there.
- The acceptance of the section on the MacBook of the owner is described above
  (`research/2026-12-04-clients/mac-acceptance.txt`). It ran on a build of `45d925e`, whose code and
  tests are those of `62d6de6`; the playground of 0.1.13 was merged into the branch after it.
- `e033f8b`, the release candidate, which joins the section for assistants with the playground of
  0.1.13: on Linux only, in `quick` and `full`. Its check on the Mac did not run, because the
  machine of the check was not available. On the Mac the two parts were checked apart: the section
  on `45d925e` above, and the code of the playground on `aa1e014`, which is the code of 0.1.13. The
  test of the longest lifetime of a session has not run on the Mac yet. A check of 0.1.13 and 0.1.14
  on the Mac the way a user installs them is queued; its result goes into a later version.
- `uv run --no-project testctl.py full` passed on an isolated copy of commit `e033f8b`, with
  `RUSTERPRET_REFERENCE` set. Executed: format and lint of the program, of the fuzz package and of
  the package of the guest, the 111 tests, the same tests with the standard library of macOS
  interpreted on Linux (110 passed, one left out with its reason), the test of the page in Node (40
  checks), the check with the official TypeScript client for MCP (33 checks over each transport),
  the deep random run with the new seed 1796408727 and 20,000 rounds, three minutes of fuzzing for
  each of the four targets (nothing found in that budget) and `cargo package`. Taken over from an
  earlier run: nothing. Skipped: Miri and Loom, because the script found no `unsafe`, no atomics and
  no `UnsafeCell` in `src/`. Incomplete: nothing. No schedule is set up, and the run says so.
- The measurements ran with `measure.py` from 18:27 to 18:55, as described above.
- Every command of the table "What was actually run" in the README was run on the final code and
  gave the result the table names. Not repeated on the Linux machine: opening a page in a browser,
  for which it has no browser, and the two commands of the section, for which neither client has a
  login there.
- Not run: a client on Linux, two preparations of the standard library at the same time, the plugin
  installed from GitHub, a submission to a directory, and on the Mac the 11 tests named above, which
  ran on Linux.

### Publication of 0.1.14

Published on 2026-12-04: the commit `72ba3d5` with the tag `v0.1.14` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.14 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux (`research/2026-12-04-clients/publication/`):

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.14 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 10.5 seconds, the build 9.3 seconds. The first start of the installed command took 14.7 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. The installed command has 1,733,984 bytes, 88 more than the build in the checkout. That was not looked into.
- The steps of the section for assistants with the installed command, over its standard input: `rusterpret mcp . --port 0` in an empty folder, with the cache of that first start. It answered `initialize` at once as 0.1.14 and listed the 11 tools, with `run`, `get` and `evaluate` among those that are not read only, and `about` named an address on a port the system picked. After `write` of `index.rs` with `let total: i32 = "42";`, `get` of `/` answered 500 with `error[E0308]: mismatched types` at `index.rs:2:22`, and so did a request over HTTP. After the corrected `write` both answered 200 with `<h1>Rusterpret</h1><p>Total: 42</p>`, and a request with `Host: rebound.example` got 403.
- An update: the same line, run for a directory that held `rusterpret` 0.1.13, replaced it with 0.1.14 in 9.6 seconds. The first start after it prepared the standard library again and printed its address after 14.9 seconds, and it served `hello.rs` with `42`. The folder of 0.1.13 stayed in the cache folder next to the new one, with 101 MB and 101 MB.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.14. 29.3 seconds in total, 9.3 seconds for the build. The installer of rustup reported again that the home directory was not the one of the user, and went on. A new bash in that home directory found `rusterpret`, whose first start took 14.6 seconds, and `hello.rs` answered `42`, then `48`.
- A fresh clone of the repository, at `72ba3d5` with the tag `v0.1.14`: the installed command served its `examples/vorgaenge/` with A-101 and A-103 for `/vorgaenge?status=offen`, and `cargo test` passed in its first run, with 111 passed and 2 ignored, in 87.3 seconds, the test of the longest lifetime of a session among them. It ran once.
- Before the entry for the MCP Registry is submitted: the README that crates.io rendered for 0.1.14 holds `mcp-name: io.github.LEVOGNE/rusterpret` once, followed by `<`, and `mcp-publisher validate` 1.8.21 found the `server.json` of the tag `v0.1.14` valid. Nothing was submitted.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

### Not supported yet in 0.1.14

Everything listed for 0.1.13 still applies. In addition:

- **An agent learns which types a parameter may have only from a 501.** The instructions of MCP, the
  prompt `new-page` and the descriptions of the tools do not name them.
- **A start that waits for the preparation of another process waits without a limit** and writes
  nothing to its log until it has the lock.
- **No client has run on Linux,** where the preparation takes about 15 s and Codex 0.174.0 ended its
  first process 2.7 s after its `initialize` on the Mac.
- **The plugin was not installed from GitHub or in Cowork,** and nothing was submitted to a directory.
- **On a Mac,** the eleven tests above did not run, and a port picked by macOS was not tried.

### Mistakes and what they taught in 0.1.14

- **A hint described the operation, not what it leads to.** From 0.1.2 on, `readOnlyHint` was true
  for every operation that writes no file itself, also for `run`, `get` and `evaluate`, which run a
  page that can write. Nothing showed it until a client decided by the hint and ran `get` without
  asking a person. Rule: a hint for a client says what a call can cause, the code it runs included,
  and it is checked with a real client.
- **A check of the name guarded the interface and forms, and not the rest.** Since the interface
  came in 0.1.2, the ordinary requests of a server with the interface on were answered under any
  name. It came out when a default port for the registry
  and the plugin was considered: a default would have opened the folder to whoever reaches the port.
  Rule: before a default opens something nobody chose, who can reach it, under which name and over
  every way in, is checked.
- **A sentence about a client written before the client ran.** The first draft of the section told
  the reader to approve the writes when asked. Claude Code in its automatic mode asked nothing.
  Rule: what a client does is written only from a recorded run of that client, in the mode it ran
  in, and for each client apart.
- **A fixed port in a command printed for others.** The draft used 8787, which can be taken, and
  which the machine of the acceptance did not allow. Rule: a command printed for others takes no
  fixed resource of the machine.
- **A model of a slow start that held back one message.** The first model delayed the answer to
  `initialize` only, and Claude Code opens with `server/discover`, so it saw no delay. Rule: a model
  of a slow server holds back every answer from the first message of the client, over every process
  the client starts.
- **Records from a profile in use carry that profile.** Files of the acceptance came from the
  profile of Claude Code of the owner, and its own instructions showed in the answer of the
  assistant, in the source and the HTML of the page and in its picture. A search for names and paths
  did not find that. Rule: a record from a profile in use is read for what it shows, not only
  searched for names, before it goes into the repository.
- **A test of a time limit that checked only that the limit was reached.** The test of the longest
  lifetime of a session waited for the line that the session had ended and checked that it was gone.
  It did not check when it ended, so servers that ended a session at half or at twice its lifetime
  passed it, and it expected the first preview within the lifetime, which a busy machine does not
  grant. Rule: a test of a time limit bounds the moment of the event on both sides, and accepts
  every answer that the limit allows while it runs.

## 0.1.13 (2026-12-04)

0.1.13 brings the playground: `rusterpret playground` serves a page with an editor for
`index.rs`, a preview and the compiler's diagnostic, and gives every visitor a session of their own.
The owner ordered it on 2026-12-04, before every other open order, as a playground that a link
reaches. This version is the part of that order that can be shown to be true today: the playground
on the machine of the person who starts it. It listens on `127.0.0.1` only, the operating system
keeps no session apart from another, and **there is no public playground and no link**. A virtual
machine for every session is written and has never run, because the Linux test machine cannot
start one. It was developed and tested on Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### The playground

```console
$ rusterpret playground
rusterpret 0.1.13 playground, at most 8 sessions, each ends after 600 s without use, after 3600 s at the latest and when a call to it takes longer than 120 s, kept in /tmp/rusterpret-playground-8787
http://127.0.0.1:8787/
previews at http://127.0.0.1:41873/.rusterpret/preview/
isolation: none. Every session is a process of this user, so this is for development only
```

The page at that address has the source of `index.rs` on the left and the preview on the right.
**Save**, or Ctrl+S (Cmd+S on a Mac), writes the file and loads the preview again. A page that does
not compile, that reaches something Rusterpret cannot run or that fails at run time shows what the
server answered in place of the preview, under one of four headings. **Reset** asks once and then
ends the session and starts a fresh one. A session that had ended is replaced at the next save, with the source the
visitor has on the screen, and the page says that the session had ended and that what was stored is
gone. It names no reason, because it only learns that the session is gone; the playground writes
the reason into its log.

The page a session starts with is `examples/playground/index.rs`: three cases, each with a button
that marks it as done through a form, kept in a file of the session. The label of the button is a
constant of the page. A test and the README walk the order of 2026-12-04 with it: a case closed in a
session stays closed when the label is changed and saved, and a second visitor starts with nothing
closed.

The page is built from the files every project of the owner starts from, and brings nothing from
outside: no library, no font, no request to another machine. Its script and style sheet were cut
down to what this page uses.

### A session is a Rusterpret of its own

- **A session is a process: `rusterpret mcp` over a folder of its own.** The playground starts it
  and calls its operations with `tools/call` over its standard input and output. The other choice
  was a server with a port and a token for every session. Standard input needs neither, the session
  ends when the playground does, because its input closes, and what crosses from the playground to a
  session is one pair of byte streams. A child process is such a pair, and so is a connection into a
  virtual machine, so the same code speaks to both. A session answers one call at a time.
- **The playground builds every answer itself.** From a session it takes data, the result of an
  operation, and never a finished answer. It passes on the status, the body, a media type only when
  it is one of the list the server itself uses, and seven headers by name: `Location`, `Allow` and
  the five `X-Rusterpret-` headers. A `Location` is passed on only when it is a path on the session,
  with the prefix of the preview in front. A session that somebody took over can therefore not
  send a header of its choice or a script to the address of the editor.
- **A visitor is a token in a header.** `POST /.rusterpret/playground/session` opens a session and
  returns its token, 16 bytes from the random source of the system, and
  `POST /.rusterpret/playground/reset` ends it and opens a fresh one. The page keeps the token in
  the session storage of its tab and sends it as `Authorization: Bearer`. There is no cookie, so no
  request carries a session without knowing it, and a second tab is a second visitor.
- **The operations of a session are the interface that exists.** With the token,
  `/.rusterpret/api/<operation>` answers as the HTTP API of a server does, with the same eleven
  operations, arguments, results and kinds of errors, and `/.rusterpret/mcp` speaks MCP over HTTP
  for the session. The page of the playground uses `read`, `write` and `describe` that way and has
  no way in of its own. Inside the program the MCP server no longer holds a server: it holds
  something that answers an operation and names the served folder, and a server and a session are
  each one.

### The preview

- **A preview is named by a key of its own,** not by the token:
  `/.rusterpret/preview/<key>/<address of the page>`. Who sees the address of a preview, in a
  log or in a `Referer`, has not got the session. The log of the playground shows four signs of
  a key.
- **Every answer of a preview is sandboxed.** It carries
  `Content-Security-Policy: sandbox allow-forms allow-scripts; default-src 'self'` and a
  `frame-ancestors` that names the editor, and the frame of the page has the same `sandbox`. The
  browser gives such a document an origin of its own, whatever address it came from, so the script
  of a visitor's page cannot read the storage of the editor, where the token lies. Every answer of
  the port of the previews carries it, also a 404 outside the previews and the answer to a request
  that could not be read, such as a form of more than 64 KiB (413) or a head that is too large
  (431). At one address a path below `/.rusterpret/preview/` gets it, as far as the request line
  arrived.
- **Two origins, or one address.** By default the previews come from a second port, a second
  origin: the port of the editor answers no preview, and the port of the previews answers nothing
  else. `--one-address` serves both at one port, for a place that offers one port only. Then only
  the sandbox keeps a preview apart from the editor, and the playground says so when it starts.
- **A page in a preview links relatively.** The preview lies below a prefix, so `href="/x"` leaves
  it and gets 404. The playground rewrites a `Location` and nothing in a body. A host name for
  every session would let a page link as it likes. That needs a wildcard name and certificate and
  is decided together with a host.

### Who is answered, and for how long

- **The playground listens on `127.0.0.1` and has no option for another address.** `Host` has to
  be `127.0.0.1` or `localhost` with the port, or a name given with `--host`, which is meant for a
  proxy on the same machine. Another name gets 403 and a sentence that names `--host`.
- **A request that opens, resets or uses a session names no foreign origin:** no `Origin`, one of
  the known names, or any origin when the browser itself says the request is same-origin
  (`Sec-Fetch-Site: same-origin`), which is what a proxy that rewrites `Host` leaves of the
  address the visitor typed. `cross-site` and `same-site` are refused. A preview is answered by
  its key alone, because a sandboxed document has no origin to name.
- **Limits:** 8 sessions at a time (`--sessions`), and a visitor beyond them gets 503 with the
  kind `busy`. A session ends after 600 seconds without use (`--idle`), after 3,600 seconds in any
  case (`--lifetime`), and when one call to it takes longer than 120 seconds (`--call-limit`),
  which is more than an analysis and a wait for a lock may take together. To end a session the
  playground kills its process, closes the connection to it itself and deletes its folder, so a
  session that keeps its end open cannot keep a request waiting. One thread ends the sessions. It
  sleeps until the earliest deadline it knows and never longer than the call limit, so a call that
  begins while it sleeps is ended at its own deadline.
- **Inside a session the limits of a request and of an analysis apply,** as in every Rusterpret
  with the interface on: 100,000,000 steps, 1,000 nested calls, 4 MiB of stack and 64 MiB of heap
  for a run, 30 seconds for an analysis, files only below the folder of the session, an empty
  environment for the compiler. A test writes eleven attempts to get out into the page of one
  visitor while a second visitor and a file outside exist: a file outside and the source of the
  neighbour, each at compile time and at run time, a module outside, a link that leads out, the
  environment at compile time and at run time, an outgoing connection, a loop without an end and
  memory without an end. Ten are answered with the status and the kind of error they have in a
  server with `--api`, `option_env!("HOME")` finds nothing, and afterwards both sessions show the
  untouched example and the file outside is unchanged.

### The border that is written and has not run

The order names what a playground behind a link needs: isolation by the operating system, a
runtime that is prepared and read-only, a session in memory, bounded resources and no outgoing
network. The checks above are none of that. They were made so that a program that writes pages
for you cannot read what you did not show it, and an error in the interpreter or in the compiler
front end would be an error with the rights of the user who started the playground. The analysis
of a page is bounded in time and in nothing else.

So a second border is written. With `--machine`, `--kernel` and `--image`, and `--memory` and
`--processors`, every session is a virtual machine: the playground writes a plan for Firecracker
with the kernel, the image as a read-only root device, the size of the memory, the number of
processors, a vsock device and no network device, starts one Firecracker per session with
`--no-api` and that plan, and reaches the session by connecting to the Unix socket of the machine
and sending `CONNECT 1024`. Its interface was read in the documents of Firecracker 1.18.0 and
not written from memory. In the guest a first process of 79 lines (`guest/`, a package of its own
with the crates `vsock` and `nix`, because the standard library has no vsock socket and no
`mount`) mounts `/proc` and two file systems in memory of 64 MiB each, waits for the one
connection, and gives it to `rusterpret mcp` as its standard input and output, as a user without
rights. When the session ends it ends the machine. `guest/image.py` builds the image from the
program, the libraries it is linked against, the sources of the standard library and the prepared
library: 559 MB of files in a squashfs of 167 MB, built in 12 seconds.

**None of this has run in a virtual machine.** The user the agents work as on the Linux test
machine may not open `/dev/kvm`. What ran: the first process was built, the image was built and
listed, and a test starts the playground with a stand-in for Firecracker, a script that only
stays alive, while the test listens where Firecracker would, answers `OK` and passes the bytes on
to a real session. That shows that the plan, the connection and the end of a session fit
together. It does not show that Firecracker does what its documents say, that the guest boots,
what a machine costs, or that one attack is stopped by it.
`research/2026-12-04-playground/border.txt` has every file that was fetched with its checksum,
what was read and what is unchecked.

### Tests

106 tests, thirteen more than in 0.1.12:

- `a_session_of_the_playground_keeps_what_its_page_stored_and_runs_a_changed_page` walks the order:
  a case closed with the form, the label of the button changed, the case still closed, a second
  visitor with the untouched page. The functions of the example are also compiled into the test
  and answer the same natively.
- `the_playground_shows_the_diagnostic_of_a_page_and_runs_it_again_after_the_correction`.
- `a_reset_ends_a_session_and_starts_a_fresh_one`,
  `a_session_ends_when_it_was_not_used_for_the_idle_time`, `a_session_ends_at_its_longest_lifetime`
  and `the_playground_takes_no_more_sessions_than_it_was_started_for`.
- `the_playground_keeps_the_application_and_the_previews_apart` and
  `a_playground_at_one_address_serves_the_previews_there_and_sandboxes_them`: which port answers
  what, the headers of every kind of answer, the names and origins that are refused.
- `an_agent_drives_a_session_of_the_playground_through_the_api_and_both_ways_of_mcp`.
- `a_request_that_cannot_be_read_gets_the_headers_of_the_door_it_reached`: 40 requests that the
  server cannot read, at both ports and at one address, each checked for its status and its whole
  `Content-Security-Policy`.
- `a_session_behind_a_machine_starts_from_a_plan_without_a_network_device_and_is_reached_over_its_socket`
  and `a_call_that_hangs_ends_its_session_at_the_call_limit_also_when_the_idle_time_is_longer`, with
  the stand-in described above. They are ignored on every system but Linux. The second gives two
  sessions a guest that stops answering, with a time without use of 60 seconds and a call limit of
  2 seconds, and requires each session to end between the call limit and 1.5 seconds after it,
  once for the first call of a session and once for a call that begins after the thread that ends
  sessions went to sleep.
- `a_page_of_a_visitor_reaches_nothing_outside_its_session`, the eleven attempts described above.

`command_line_rejects_bad_invocations` got the options of the playground. A new area of the test
control, `playground-page`, runs the script of the page in Node against a real playground and a
stand-in for the document that counts the entries of the history of the tab, and in a second
playground with a lifetime of 3 seconds: 40 checks. With the script of the first model 9 of the 35
checks it had then fail, and with the script of `d8a8cfd` the 2 that check the text of the notice
after the end of a session, as described under the mistakes below. Two more areas format and lint
the package of the guest.

### Measured

The numbers were measured on the Linux test machine with `measure.py` on 2026-12-04, after the same
start of the machine as the numbers of 0.1.1 to 0.1.12, on the commit `aa1e014`, whose code is the
published code apart from the version number, in two passes: from 14:08 to 15:27, while another
project of the machine built and tested with a load of up to 54, and from 15:40 to 16:15, at a load
of 0.4 to 3.5, for the four phases whose first runs did not carry a comparison. The benchmark, the
first starts and the phases `pause` and `pages` ran in turn against `rusterpret` 0.1.12 as installed
from crates.io. The numbers are in [`BENCHMARKS.md`](BENCHMARKS.md) with their method and both
passes, and the raw output of both passes is in `research/2026-12-04-playground/measure/`.

- **The playground:** a session starts in about 8 ms, and its first preview, which prepares the page
  in a fresh analysis process of the session, takes 71 to 74 ms. An unchanged preview takes 0.51 ms
  in the median, 0.12 to 0.13 ms more than the same page from `serve`, and a save until the preview
  shows it 24.2 to 29.5 ms, 0.6 to 2.3 ms more than a save and a `GET` from `serve` in the same run.
  A session holds 128 MiB in its two processes after its first preview and 142 MiB after 200
  saves, so the 8 sessions a playground holds by default take about 1.0 GiB.
- **Pages answer as in 0.1.12.** Every line of the benchmark overlapped the range of 0.1.12; in one
  run of 0.1.13, with 0.75 processors of other processes, three lines after an edit lay higher.
  `examples/vorgaenge`, `collections.rs` and `integers.rs` answered lower in every run with the same
  steps, which was not looked into. The four ways of the interface lay within or below the ranges of
  the section of 0.1.12.
- **A fresh installation on Linux** took 52.2 to 62.2 seconds of one-time setup, against 44.9 and
  47.5 seconds for 0.1.12 in two of its runs, with 25.0 to 30.1 s for the toolchain and 16.6 to
  16.9 s for the first start. The first starts of the second pass, in turn with 0.1.12, overlap:
  13.85 to 14.62 s against 14.41 to 14.77 s.
- **The program is 13.9 percent larger:** 1,727,504 bytes against 1,516,368 bytes of 0.1.12 as
  installed. The files of the page of the playground and its example are 58,721 bytes of it.
- **In the first pass the first request after a change of the small page of the interface took
  22.7 to 33.2 ms in the median** instead of about 7 ms, in all three runs and through all four
  ways. Side by side both programs took 7.0 to 7.6 ms, and the second pass gave 6.8 to 7.6 ms. What
  made the first pass slower was not found.

### Verification of 0.1.13

- 106 tests in `tests/acceptance.rs`, all on Linux, and 2 that are ignored there and run by
  `measure.py`: the benchmark and the endurance run. 105 of them start the real program and talk to
  it over HTTP, over its standard input or through a playground, one keeps the six languages and the
  installer in step.
- Every new test was run against the code it corrects: the test of the page in Node with the script
  of the first model `b2edcb2`, where 9 of its 35 checks failed, and with the script of `d8a8cfd`,
  where the 2 checks of the notice failed; the test of the requests that cannot be read and the test
  of a call that hangs against the code of `d8a8cfd`, where both failed, the second in 4 of 4 runs
  (`research/2026-12-04-playground/corrections-with-d8a8cfd.txt`).
- Independent checks by the agent "Rusterpret Debugger" on the MacBook with Apple M5 Max and
  macOS 27.0.1, with Chromium 158.0.8127.108, from outside as a visitor and by reading the code
  (`research/2026-12-04-playground/probe.txt` and `mac/`):
  - `b2edcb2`, the first model: 18 of 19 checks of a visitor passed; the frame returned to an ended
    preview after a reset and after a step back (the first mistake below).
  - `fba5524`, the correction: 19 of 19 checks and both tests of the history passed.
  - `d8a8cfd`, the first candidate: 19 of 19 checks and both tests of the history, twelve pairs of
    pictures against `fba5524`, the limits as a visitor, three kinds of errors of a page through the
    editor, and the 18 answers of the interface of a server equal to those of `v0.1.12`. The suite:
    94 passed, 0 failed, 2 ignored, and 10 left out by name, which the agent does not run: the seven
    that swap a folder while a call or a read runs and three that try to read outside the served
    folder or the session of another visitor, among them the attacks of a visitor. It found the
    three errors below that `aa1e014` corrects.
  - `aa1e014`, the check of these corrections: 19 of 19 checks and both tests of the history, a
    form of 65,537 bytes answered 413 with the sandbox at both doors and at one address, the notice
    without a reason after the longest lifetime, the keeper in a model of the times, the test of the
    page in Node with 40 checks, and the suite: 94 passed, 0 failed, 4 ignored, the same 10 left out.
  - `6a6f779`, the release candidate, whose code is the published code: not checked on the Mac,
    because the machine of the check was not available before the publication. The last state
    checked there is `aa1e014` above, whose code differs only in the version number; the test of
    the documents ran in `full` on Linux.
- `uv run --no-project testctl.py full` passed on an isolated copy of commit `6a6f779`, whose
  code is the published code, with `RUSTERPRET_REFERENCE` set. Executed: format and lint of the
  program, of the fuzz package and of the package of the guest, the 106 tests, the same tests with
  the standard library of macOS interpreted on Linux (105 passed, one left out with its reason),
  the test of the page in Node (40 checks), the check with the official TypeScript client for MCP
  (33 checks over each transport), the deep random run with the new seed 1796398725 and 20,000
  rounds, three minutes of fuzzing for each of the four targets (nothing found in that budget) and
  `cargo package`. Taken over from an earlier run: nothing. Skipped: Miri and Loom, because the
  script found no `unsafe`, no atomics and no `UnsafeCell` in `src/`. Incomplete: nothing. No
  schedule is set up, and the run says so.
- The measurements ran with `measure.py`, in two passes, as described above.
- Every command of the table "What was actually run" in the README was run on the final code and
  gave the result the table names, the 13 lines of the playground among them. Not repeated: opening
  a page in a browser on the Linux machine, which has no browser for it.
- Not run: a session in a virtual machine, on no machine, and on the Mac the 10 tests named above,
  which ran on Linux.

### Publication of 0.1.13

Published on 2026-12-04: the commit `f11be59` with the tag `v0.1.13` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.13 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.13 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 10.4 seconds, the build 9.1 seconds. The first start of the installed command took 14.8 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. It also served `examples/vorgaenge/` from a fresh clone: A-101 and A-103 for `/vorgaenge?status=offen`. The installed command has 1,727,488 bytes, 256 more than the build in the checkout. That was not looked into.
- The playground of the installed command, with two ports and the cache of that first start: its page answered 200. A new session showed the example with the button `Erledigt` in its preview, whose answer carried `Content-Security-Policy: sandbox allow-forms allow-scripts; default-src 'self'; frame-ancestors http://127.0.0.1:20015 http://localhost:20015`, and the log named 76 ms for the first preparation of the page in the session. After a save over the interface of the session that changed the label to `Abhaken`, the preview showed `Abhaken`. After a save with a type error it answered 500 with `error[E0308]: mismatched types`, and 200 again after the save that corrected it. A second session showed `Erledigt`. A reset gave the session a new token, and its old preview answered 404.
- An update: the same line, run for a directory that held `rusterpret` 0.1.12, replaced it with 0.1.13 in 9.5 seconds. The first start after it prepared the standard library again and printed its address after 14.5 seconds, and it served `hello.rs` with `42`. The folder of 0.1.12 stayed in the cache folder next to the new one, with 101 MB and 101 MB.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.13. 31.7 seconds in total, 9.4 seconds for the build. The installer of rustup reported again that the home directory was not the one of the user, and went on. A new bash in that home directory found `rusterpret`, whose first start took 14.7 seconds, and `hello.rs` answered `42`, then `48`.
- A fresh clone of the repository, at `f11be59` with the tag `v0.1.13`, failed `cargo test` in its first run: 105 passed, 1 failed, 2 ignored, in 80.6 seconds. The test that failed, `a_session_ends_at_its_longest_lifetime`, starts a playground whose sessions last 2 seconds and expects the first preview of a session to answer 200 within them; it answered otherwise. What it answered is not known, because the test removes its folder with the log and the script of this check kept only the lines that named the failure. The same test then passed alone 5 times out of 5, and the whole suite passed 5 more times out of 5 with 106 passed and 2 ignored, in 64.3 to 64.5 seconds. In the debug build that `cargo test` uses, the first preparation of the page of a session took 408 to 571 ms in a playground started alone. The test comes first in 0.1.14.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

### Not supported yet in 0.1.13

Everything listed for 0.1.12 still applies. In addition:

- **A playground for others.** No border of the operating system has run, so there is no public
  playground, and the program cannot listen on another address than `127.0.0.1`.
- **A session in a virtual machine** is written and not checked, as described above. Not run
  anywhere either: source that makes the analysis use memory or time without end, because without
  a border it would take them from the machine itself. A limit of processor time on the host and
  the jailer of Firecracker, which needs rights, are missing.
- **Browsers.** The page was opened in Chromium 158 on macOS. Firefox and Safari have not shown it.
- **The editor** is a text field for the one file `index.rs`, without highlighting. An indentation
  with the tab key is not undone by the browser's undo in every browser.
- **A page in a preview that links from the root** leaves the preview.
- **A playground that is killed** leaves the folders of its sessions until the next one starts at
  the same port. The sessions themselves end, because their input closes.
- **`about` tells a session the path of its folder** on the machine of the playground.

### Mistakes and what they taught in 0.1.13

- **A dialog and a frame shared the history of the tab.** The page of the playground closed a
  dialog by going one step back in the history, which is how the page it started from lets the
  back gesture close a dialog, and it showed a new preview by giving its frame a new address. A
  frame that is navigated adds an entry to the history of its tab. After a reset the step back of
  the dialog took that entry instead of its own, and the frame returned to the preview that had
  just ended. After a session had ended when idle, the back button of the browser did the same.
  The Linux machine has no browser, so the page had been checked over HTTP and by running its
  script in Node against a stand-in for the document, and the stand-in had no history. The agent
  "Rusterpret Debugger" found both in Chromium on a Mac at the first visit. Rule: a page that
  holds a frame with documents of others builds nothing on the history of the tab. A preview gets
  a fresh frame for every address, a dialog adds no entry, and the stand-in for the document
  counts the entries of the history, so the test fails with the script as it was. What a page
  does with the history, the focus or a frame is seen in a browser before it is shown to anybody.
  The corrected page passed the same visit in Chromium 158 on macOS, also with steps back
  over the entries a form had left in a frame that was replaced. Firefox and Safari are open.
- **A session that worked counted as idle.** The time without use was counted from the start of
  the last call to a session. A call that ran longer than that time, an analysis for example,
  would have ended its own session. It was found when a test with an idle time of one second was
  written, before a run showed it. Rule: a time without use starts when the work ends, and what
  is working is not idle.
- **A test waited for threads that could not end.** A test of the second border passed bytes
  between a socket and a session in two threads inside `thread::scope`. When an assertion
  failed, the scope waited for these threads, which waited for the other end, and the run hung
  instead of failing. It held the Linux machine for ten minutes shortly before the measurement
  of another thread and was stopped by hand. Rule: a thread that ends only when the other side
  ends is not started in a scope whose assertions can fail, and a new test that starts
  processes runs alone and with a time limit first.
- **`std::io::copy` between a socket and a pipe.** The same test hung for a second reason.
  `std::io::copy` from a Unix socket into a pipe uses `splice` on Linux, and on the Linux machine
  (kernel 7.0.0-44) the process that read the pipe got nothing while the copy waited for more
  from the socket: it sat in uninterruptible sleep, which a program of 60 lines shows
  (`research/2026-12-04-playground/splice/`). With a loop of `read` and `write` the test passes.
  Rule: where a process reads a pipe that is fed from a socket, the bytes are passed with `read`
  and `write`, or the process gets the socket itself, as the first process of a guest does it.
- **An answer that did not carry the headers of its door.** Every answer of a preview carries a
  `Content-Security-Policy` with `sandbox`, and the playground set it where it answers a request.
  A request the server cannot read, such as a form of more than 64 KiB, a head that is too large
  or malformed, or one that does not arrive in time, is answered earlier, where the connection is
  read, and that answer left with the policy every server gives its own texts, without `sandbox`.
  A visitor saw a blocked frame instead of the 413. The agent "Rusterpret Debugger" found it with a
  form of 65,537 bytes, at both doors and with `--one-address`. Rule: what is promised for every
  answer of a door is set where the door answers, also for an answer that comes before the request
  could be read, and a test sends every kind of request that cannot be read to every door.
- **A notice named a reason the page did not know.** When a save found its session ended, the
  page said that the session had not been used for a while. The page learns only that the session
  is gone. It may also have reached its longest lifetime or been ended by a call that took too
  long. The agent "Rusterpret Debugger" saw it with `--lifetime 20` and a read every 750 ms. The
  playground knows the reason and writes it into its log. Rule: a page says what it knows. The
  notice now says that the session had ended, and the two answers of the server that named only a
  reset and the time without use name every reason or none.
- **A keeper slept past a deadline that arose while it slept.** The keeper of the sessions slept
  until the earliest deadline it knew: the end of the time without use, the longest lifetime, or
  the call limit of a call that was running. A call that began after it went to sleep set a
  deadline before its wake, and nothing woke it, so with the defaults a call that hangs was seen
  after up to 600 seconds and not after 120. The test of the machine had a time without use
  shorter than the call limit, which hid it. The agent "Rusterpret Debugger" found it in the code
  and in a model of the times. Rule: a keeper sleeps at most until the earliest deadline that can
  arise while it sleeps, which for this one is the call limit, and a test of a limit proves an
  upper bound, with an event that orders its steps instead of a wait.
- **A test that returned early counted as passed.** The test of a session behind a machine
  returned before its first assertion on every system but Linux, and the run of the agent
  "Rusterpret Debugger" on macOS counted it as passed. Rule: a test that cannot run on a system is
  marked as ignored there, with its reason, so that the numbers say what ran.
- **A test that needs a step to end before a fixed time while the suite runs beside it.**
  `a_session_ends_at_its_longest_lifetime` gives a session 2 seconds and expects its first preview
  within them. Alone that preview is prepared in 0.4 to 0.6 seconds in the debug build, but
  `cargo test` runs as many tests at once as the machine has threads, 32 here, and nearly all of
  them start servers and analyses. In one of six runs in a fresh clone of the published 0.1.13 the
  preview did not answer 200. Rule: a test that needs a step to end before a limit of time
  measures that step under the load of the whole suite, or takes the limit from an event instead
  of the clock.
- **A check after the publication that kept one line of a failure.** The script that ran
  `cargo test` in the fresh clone passed its output through a filter for the lines of the result,
  and the test removes its folder with the log of its playground, so what the preview answered
  when the test failed is lost. Rule: a check keeps the whole output of every run in a file, and a
  test that fails shows the log of the server it started.

## 0.1.12 (2026-12-04)

0.1.12 applies the rule of 0.1.11, that a path is used where it was checked, to everything else
that checks a path: the operations of the interface for programs that read, write, move and remove
files, the delivery of a file, the source of a page, and the files a page is compiled from while
the interface is on. With the code of 0.1.11, a folder swapped for a symbolic link between the check
and the use led every one of the 15 operations of a new test out of the served folder, over each of
the three ways of the interface: 13 changed files outside and 2 answered with a file outside. A
delivered file, the source of a page, a file a page includes, the answer of `get` and the size that
`describe` gives followed such a swap as well. Since every reader of a checked path is bound now, a
page may make and move symbolic links again while the interface is on, which 0.1.9 to 0.1.11
refused with 501. A file without an extension no longer takes the address of a program of the same
name. This section also records that the published 0.1.11 passed the check on the MacBook. 0.1.12
was developed and tested on Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### 0.1.11 on a Mac, after its publication

The agent "Rusterpret Debugger" checked the published 0.1.11, the tag `v0.1.11` at `29e7cb9`, on
2026-12-04 from about 01:33 with the steps 1 to 4 under "Checking a Mac by hand" in
`CONTRIBUTING.md`, on the MacBook of the owner that printed `Mac17,6` as its model, macOS 27.0.1
(build `26A434`) on `arm64`, Apple M5 Max, and the pinned toolchain
(`rustc 1.102.0-nightly 5f4effd57`, LLVM 23.1.5).

- **Three fresh installations from crates.io** with `measure.py` and the phase `install`: rustup
  took 0.8, 1.2 and 0.9 seconds, the toolchain 13.1, 10.7 and 12.9 seconds, `cargo install` 10.5,
  9.4 and 9.7 seconds. The first start with an empty cache folder took 8.22, 11.11 and 8.08
  seconds, the first request after it 156.05, 161.39 and 156.13 ms. All 13,299 answers, 4,433 per
  run, had the expected status, body, version and state of preparation. The load average of the Mac
  stayed above 0.9 in every run: 4.62, 5.05 and 8.05 after the longest waits.
- **The installer as a user runs it**, fetched from the tag and equal byte for byte to
  `install.sh`, installed 0.1.11 into an empty home in 27.641 seconds. The server printed
  `rusterpret 0.1.11 serving hello.rs`, the page answered `42`, and after `6 * 7` was changed to
  `6 * 8` it answered `48` 11.3 ms after the change.
- **The tests:** `cargo test -- --skip swapped --skip climbs` ended with 86 passed, none failed,
  the benchmark and the measurement `endurance` ignored, and the four tests that swap a folder while
  a call runs left out, as agreed, because the agent does not run them. The tests took 83.61
  seconds. The harness of the agent kept the ports of the servers in a range assigned to it; the
  source and the tests of the tag were unchanged.
- **The storage example:** both `POST`s for A-101 answered 303 with
  `Location: /vorgaenge?erledigt=A-101`, the file held A-101 once, and after a restart the list
  showed it as done. With the folder `.daten` at `555` the `POST` for A-102 answered 500 with
  `Permission denied (os error 13)`, and the six bytes of the file stayed unchanged.

The check found one mistake in the instructions: they expected three rows in each table of
`install.txt`, and the table of the requests has a row for each of the two example pages in every
run, six in all. `CONTRIBUTING.md` says so now. Not run: the benchmark against 0.1.10 on a quiet Mac,
the fifth step, which the owner frees, and the four tests that swap a folder, which are left to the
owner's check by hand.

### The operations of the interface use a path where they checked it

The interface for programs reads, writes, moves and removes files with its operations `read`,
`write`, `move` and `remove`, over the HTTP API, MCP over HTTP and MCP over standard input alike.
Until 0.1.11 each of them checked its path, by resolving the part of it that exists and seeing that
it lies inside the served folder and has no part that starts with a dot, and then gave the same
path to the system, which followed it again. Now they take the walk of the calls of a page, `Walk`
in `src/main.rs`, from an open descriptor of the served folder:

- `read` and `write` walk the whole path. A link on the way or at its end is read by the walk, and
  the file is opened relative to the open folder that holds its last name, with `O_NOFOLLOW` and
  `O_NONBLOCK`, so that a named pipe put there in that moment does not hold the request. Only a
  regular file is read.
- `write` makes missing folders one at a time: each is walked and checked, and made in the open
  folder above it. A folder on the path that is a link to a folder is followed, as before, and a
  file in the place of a folder ends the operation with the error `fs::create_dir_all` gives,
  `File exists` for the folder of the file and `Not a directory` above it, as in 0.1.11.
- A path that passes a link that leads nowhere is refused with 403, as in 0.1.11, where the check
  could not resolve such a link: `write` does not make the missing target of a link, and `read`,
  `move` and `remove` refuse such a path before they say that a file is missing. The new path of
  `move` is refused with 403 as well when it is a link to a name that starts with a dot or out of
  the folder, before the source is looked at, as in 0.1.11.
- `move` and `remove` walk the folder that holds the last name and use the name relative to it.
  They never follow a link at the end of a path: `remove` deletes a link and not what it leads to,
  and `move` refuses a link, as before.
- What was refused stays refused with 403: a path that leaves the folder, a name that starts with a
  dot, a link that leads outside or to such a name, and every file but the served one when one file
  is served. A path with a file in the place of a folder is a missing file (404) for `read`, `move`
  and `remove`, as before, and the order in which `move` looks at its two paths is that of 0.1.11.

`an_operation_of_the_interface_stays_inside_when_a_folder_is_swapped_for_a_link_between_its_check_and_its_use`
shows it. It runs 15 operations on paths below `tor`, over each of the three ways: reading a file and
a link to it, writing an existing file, a new file, a file in a new folder and a file in a folder,
moving a file into a folder, a folder, a file into a new folder, a file into the served folder and
a file from the served folder into `tor`, and removing a file, a link, an empty folder and a file
in a folder. With `RUSTERPRET_GATE` set, every operation announces each path it has checked and
waits before it uses it. The test runs every operation once without a swap and then once for every
announcement, and at that moment it moves `tor` away and puts a link in its place to a folder
outside the site that holds the same names with other contents. It checks the state first: the
folder outside with the names, modes, contents and times of all its entries before and after, and
the link. Then it checks the answer: after the last check it is the answer without a swap, and the
site, with the folder moved away in the place of `tor`, holds what the operation leaves without a
swap; after an earlier check a later path of the operation meets the link and is refused with 403.
When it is refused, the served folder holds what it held before, except the empty folders that the
operation made on its path before the swap. It prints the events, both states and the answer in
every run, and that the swap came at the check it was meant for. Of 153 swaps, 99 were refused at a
later path and 54 were used where they were checked, and nothing outside changed. Without a swap the
three ways answer alike, and a `read` changes nothing.

The same test against the code of 0.1.11, with only the announcement added at the end of its check
(`research/2026-12-04-interface`), gave this result over each of the three ways:

| Operations | After a swap, with the code of 0.1.11 |
| --- | --- |
| `read` of a file and of a link to it | answered with the content of the file outside |
| `write` of an existing file, a new file, a file in a new folder and a file in a folder | wrote the files outside, and made the new folder there |
| `move` of a file into a folder, of a folder and of a file into a new folder | moved the entries of the folder outside within it |
| `move` of a file into the served folder and of a file of the served folder into `tor` | moved the file outside into the served folder, and the file of the served folder out |
| `remove` of a file, a link, an empty folder and a file in a folder | removed them outside |

On Linux the way of a system without a bound path was forced again with a build that looked for
`/proc/self/fdX` and `/.volX`: nothing outside changed in 150 swaps, and reading through a link ended
with 500 and the message that the file system names no file relative to an open folder, because the
walk cannot read a link there.

The first two candidates of this version, `b63f9d5` and `e1760f1`, answered nine cases
differently from 0.1.11 without any swap, which the independent check found (see "Verification of
0.1.12"). A table of 15 refusals in `api_is_closed_without_its_switch_its_token_and_its_own_origin`
now asks each of them with the answer of 0.1.11 and checks that the folder is unchanged afterwards,
with names, modes, contents and times: links that lead nowhere at the end and in the middle of a
path, a link moved to a hidden name, a missing file and an existing one moved onto a link that
leads nowhere and onto a link to a hidden file, and a file in the place of a folder for every
operation. The same table passes with 0.1.11 and fails with both candidates.

### Every read of a checked path

Three more places checked a path and used it later, and none of them was named in the open work of
0.1.11:

- **The delivery of a file.** An address is resolved to the canonical path of a file inside the
  served folder, and the file was then opened by that path. Now it is opened from the served folder
  one folder at a time with `O_NOFOLLOW`, and only a regular file is delivered. A file whose path
  changed in between is answered with 404. The size `describe` gives for a file is read in the same
  way from the open folder that holds it, without opening the file, so that a file that may not be
  read still has its size; a file that is no longer there answers 404, where 0.1.11 gave 0 bytes.
- **The source of a page,** which the server reads at every request to see whether it changed, is
  read in the same way.
- **The files a page is compiled from while the interface is on.** The compiler asks for every
  module and included file, and each was checked to lie inside the served folder and then read by
  its path. Now the path is walked from `/` and enters the served folder through its open
  descriptor when it reaches it, as the absolute path of a page does, and the file is read relative
  to the open folder. The sources of the standard library are read as before. Without the interface
  a page is compiled from the files it names, as written, as before.

`a_file_a_page_and_a_module_are_read_where_they_were_checked_when_a_folder_is_swapped_for_a_link`
holds each of them at the moment between the check and the use: the server announces `read <path>`
before it reads a delivered file or the source of a page when `RUSTERPRET_GATE_READS` is set, and
the compiler announces the paths of the walk. Five requests, each swapped at every announcement:
`/tor/datei.txt`, the page `/tor/seite`, a page that includes `tor/datei.txt`, and `get` and
`describe` of `/tor/datei.txt` through the interface. In 6 swaps nothing that lies outside was
answered: the file was not found (404, also inside the answer of `get`), the page could not be
read (500), the page that includes the file did not compile when the swap came before the compiler
read it and showed the file inside when it came after, and `describe` answered 404. The test
requires every announcement it expects and the exact answer after each swap. With the code of
0.1.11 and the same announcements, 5 of the 6 answered with what lies outside: the file, the page
outside ran, the included file, the answer of `get`, and its size.

Some paths are still read by their names, and none of them gives a file of the user to a page or a
program: the sources of the standard library, which lie outside the served folder where no page
can change them; the sources a page was prepared from, read again at every request only to see
whether they changed; the names `pages` lists, each of which is checked against the served folder
before it is shown; and the served folder itself, which every request opens by its canonical path,
since what lies above it is out of the reach of a page.

Who could make such a swap? Another program of the user can, but it reaches the files anyway. A page
could too, without the interface: in 0.1.11 a page could make a link `pub` to `x/../..` while `x`
did not exist, which was allowed because the target of a link that leads nowhere cannot be judged,
and then make the folder `x`, after which the link led to the folder above the served one. A request
for `/pub/geheim.txt` that was checked before the page did this then delivered the file
`geheim.txt` above the served folder. `research/2026-12-04-interface/held.py` holds that request at
the gate: 0.1.11 answered with the file outside, 0.1.12 with 404. Without the interface the source
of a page may read every file at compile time, so this gave a page nothing it could not reach
anyway. With the interface on, pages could not make links in 0.1.11, and that rule is what kept
them from it.

### Links of a page while the interface is on

0.1.9 refused `symlink` and the rename of a link with 501 while the interface is on, because a link
of a page could make a path that was checked lead out of the folder before it is used. Every place
that checks a path now uses it where it checked it: the calls of a page, the operations of the
interface, the delivery of a file, the source of a page and the compiler. So 0.1.12 lifts the rule.
A page makes and moves links as natively. A link to a name that starts with a dot or out of the
folder is still refused when it is made, because its target is walked then, and every later use
walks it again, also a link that led nowhere when it was made. When one file is served, a page
cannot make a link at all, because it reaches no other name.

`a_link_a_page_makes_while_the_interface_is_on_leads_no_checked_read_out_of_the_served_folder` makes
the case of the section above with the interface on: a request for `/pub/geheim.txt` and the same
through `get` of the interface are held after their check, a page moves `pub` away, makes the link
`pub` to `x/../..` and the folder `x`, and answers `Ok(()) Ok(()) Ok(())` as natively. The test
reads the file above the served folder through the link, and the held requests answer 404. `read` of
the interface refuses the path with 403. `a_page_reaches_no_hidden_file_while_the_interface_is_on`
makes and moves links with the interface on, and refuses a link to `.env`. The test of 24 calls with
a folder swapped between the check and the use runs the call that makes a link with `--api` now as
the others, compared with the native program at every swap.

### A file without an extension and a program of the same name

An address that names a file exactly was answered by that file before a program of the same name
was looked for. A page that kept its data in a file `doppelt` next to `doppelt.rs` lost its address
`/doppelt` to that file, as a test of 0.1.9 found. Now a program answers at its address also when a
file without an extension has the same name, as it does when an `.html` file has. The response
names the file in `X-Rusterpret-Hidden`, the log says that the program takes precedence, `pages`
lists the file without an address and with `hidden_by`, and `describe` names it in `hides`. The file
has no other address, so a browser does not get it while the program is there; the interface still
reads it. A file whose name has a dot is not affected: `/about.html` and `/notes.txt` deliver the
file as before.

The reason is the address of the page: it is `/doppelt` because the page is `doppelt.rs`, and a file
the page may write itself should not take that address away silently, nor should the data of a page
reach a browser that asks for the page.

### Tests

93 tests, three more than in 0.1.11:

- `an_operation_of_the_interface_stays_inside_when_a_folder_is_swapped_for_a_link_between_its_check_and_its_use`,
  `a_file_a_page_and_a_module_are_read_where_they_were_checked_when_a_folder_is_swapped_for_a_link`
  and `a_link_a_page_makes_while_the_interface_is_on_leads_no_checked_read_out_of_the_served_folder`
  are described above.

Changed: `api_is_closed_without_its_switch_its_token_and_its_own_origin` asks the 15 refusals
described above and the size of a file of mode 000 through `describe`, which it leaves out with its
reason when the tests run with the rights of root; `a_page_reaches_no_hidden_file_while_the_interface_is_on`
expects links to be made and moved; the test of 24 calls with a folder swapped between the check and the use compares the call
that makes a link with the native program also with `--api`; `folder_serves_pages_files_and_programs`
puts a file `calc` next to `calc.rs`, and `pages_lists_what_answers_and_follows_no_link_to_a_folder`
expects `/README` to run `README.rs`. The analysis processes of a server with the interface on, which
start with an empty environment, keep `RUSTERPRET_GATE` and `RUSTERPRET_GATE_READS` so that a test
can hold them.

The helper that asks whether the system names an open folder, which three tests call at the same
time, used one folder per test process. On 2026-12-04 one call removed the folder of another on a
busy machine, and `remove_dir_all_removes_only_the_link_when_a_folder_is_swapped_for_one_before_it_is_opened`
failed with `NotFound` in the helper after both of its cases had answered as they should. The helper uses a
folder of its own for every call now.

### Measured

The numbers were measured on the Linux test machine with `measure.py`, three runs each, except the
phase `pause` with 15 starts per line and the phase `pages` with one run per version, on
2026-12-04 between 10:07 and 10:56, after the same start of the machine as the numbers of 0.1.1 to
0.1.11, on the commit `3f7f65c`, whose code is the published code. The benchmark, the first starts
and the phases `pause` and `pages` ran in turn against `rusterpret` 0.1.11 as installed from
crates.io. For the four ways of the interface and for a fresh installation the numbers of 0.1.11
are those of its own section, which was measured on a quiet machine. The measurement `endurance`
and the phases `written` and `long` were not run. This time the machine was busy: the tests, the
fuzzing and Miri of two other projects ran through the whole morning, and a wait for a quiet
machine from 08:00 to 10:07 did not find one. Other processes used 0.05 to 1.33 processors during
the runs of the benchmark and 0.12 to 2.08 during those of the interface, and 10 of the 19 waits of
`measure.py` for a load below 0.9 did not reach it. The numbers are in
[`BENCHMARKS.md`](BENCHMARKS.md) with their method.

- **A fresh installation on Linux** took 44.9 and 47.5 seconds of one-time setup in two runs and
  102.5 seconds in the first, which began at a load of 4.75, against 41.8 to 43.4 for 0.1.11. After
  it, the first request after a start of the server takes 30.1 to 31.6 ms for
  `examples/calculator.rs` and 49.5 to 50.7 ms for the page and module of `examples/vorgaenge`, an
  unchanged request 0.28 to 0.30 ms and 0.38 to 0.46 ms, and the first request after a change 6.5
  to 7.4 ms and 23.3 to 24.3 ms, counted from the end of the save, with a client in Python.
- **A request of a prepared page takes a few microseconds longer.** At every request the server
  opens the served folder and then the source of the page relative to it: one `openat`, one `close`
  and one `lseek` more than 0.1.11, counted with `strace`. A request of a prepared 7-line page took
  0.179 to 0.206 ms in the median against 0.144 to 0.198 ms, and its fastest request lay 6 to 16 µs
  above that of 0.1.11 in every pair of runs.
- **Otherwise pages answer as fast as in 0.1.11, within the ranges of the runs.** The first request
  after an edit of the 196-line program took 36.69 to 37.18 ms against 37.36 to 40.29 ms, and
  `fib(27)` 32.51 to 34.19 ms against 33.89 to 34.57 ms. The first request of a fresh process lay
  higher in one run, the one with the least other load, and the first request after an edit of a
  module in the two runs that met 0.59 and 0.61 processors of other processes. `math.rs` took 3.43
  to 3.47 ms against 3.33 to 3.38 ms with the same steps; side by side, the installed 0.1.11 and the
  code of 0.1.11 and of 0.1.12, both built in the same way, answered it with no order that follows
  the code.
- **The four ways of the interface:** in the first run, with 0.12 processors of other processes,
  every line lay within the range of the section of 0.1.11 or at most 0.006 ms above it for an
  unchanged page and 0.38 ms after a change. The two other runs met 1.67 and 2.08 processors and lay
  higher.
- **The program is 2.2 percent larger:** 1,520,104 bytes against 1,487,272 bytes of 0.1.11 as
  installed. The first start with an empty cache folder takes 14.64 to 14.78 s until the address is
  printed, against 14.07 to 14.80 s.

### Verification of 0.1.12

- 93 tests in `tests/acceptance.rs`, all on Linux. 92 of them start the real program and talk to
  it over HTTP or over its standard input, one keeps the six languages and the installer in step.
- Independent check of the first candidate `b63f9d5` by the agent "Rusterpret Debugger" on the
  Linux machine, over HTTP and by reading the code, against `8aa9c5d`, whose code is that of 0.1.11:
  two false successes without any swap, `describe` of a file of mode 000 with 0 bytes instead of 4,
  and `write` through a link to a missing file, which made that file where 0.1.11 refused with 403,
  and five answers with another status: a link moved to a hidden name (400 became 403), a missing
  file moved onto a link that leads nowhere (403 became 404), an existing one moved onto it (403
  became 400), reading a link that leads nowhere (403 became 404), and a file in the place of a
  folder for `read`, `move` and `remove` (404 became 500). All seven answer as in 0.1.11 now. The
  agent read the code for places that still check a path and use it by its name, which the section
  above lists, and found that the three new tests did not compare the served folder after a
  refusal, did not require the exact answer after a swap and did not compare the folder outside in
  the test of a link a page makes; all three do now. The agent did not run the tests that swap a
  folder, because the ports it may use do not include the free ports the tests take.
- Delta check of the second candidate `e1760f1` by the same agent: both false successes and the five
  statuses answer as in 0.1.11, and so do the 22 cases of its first matrix and the examples. It
  found two more answers of `move` that differed without a swap: onto a link to a hidden file, an
  existing file gave 400 and a missing one 404, where 0.1.11 refused the new path with 403. They
  answer as in 0.1.11 now. It also found that the test of the reads did not require that the swap
  came at the read it was meant for; both tests that swap require it now.
- Every new case was run against the code it corrects: the operations of the interface against the
  code of 0.1.11 with only the announcement added, where all 15 operations reached outside over each
  of the three ways; the reads against the code of 0.1.11 with the same announcements, where 5 of 6
  answered with what lies outside; the page that makes a link while a delivery is held, without the
  interface against 0.1.11, which delivered the file outside; and the way of a system without a
  bound path, forced in a build that looked for paths that do not exist.
- Independent checks by the agent "Rusterpret Debugger" on the MacBook with Apple M5 Max and
  macOS 27.0.1, with the seven tests that change a folder while a call or a read runs left out, as
  agreed, because the agent does not run them:
  - `3f7f65c`, the third candidate, whose code is the published code: 85 tests passed, the test of
    the documents failed because the translations were not done yet, and 2 were ignored. All 15
    refusals of the interface answered as on Linux, and a file of mode 000 had 4 bytes in
    `describe`. The 70 answers of `files.rs` were equal to native Rust byte for byte, and the 24
    calls of the page of the border answered as the native program with and without `--api`.
  - `714fb6c`, the release candidate: `cargo test` ended with 86 passed, none failed
    and 2 ignored.
- `uv run --no-project testctl.py full` passed on an isolated copy of commit `714fb6c`, whose
  code is the published code, with `RUSTERPRET_REFERENCE` set. Executed: format and lint of the
  program and of the fuzz package, the 93 tests, the same tests with the standard library of macOS
  interpreted on Linux (92 passed, one left out with its reason), the check with the official
  TypeScript client for MCP (33 checks over each transport), the deep random run with the
  new seed 1796380184 and 20,000 rounds, which runs every page of the review, three minutes of fuzzing
  for each of the four targets (nothing found in that budget) and `cargo package`. Taken over from
  an earlier run: nothing. Skipped: Miri and Loom, because the script found no `unsafe`, no atomics
  and no `UnsafeCell` in `src/`. Incomplete: nothing. No schedule is set up, and the run says so.
- The measurements ran with `measure.py`, as described above.
- Every command of the table "What was actually run" in the README was run on the final code and
  gave the result the table names. One line was not repeated: opening a page in a browser, because
  the browser of that machine may not open local addresses.

### Publication of 0.1.12

Published on 2026-12-04: the commit `6b6a426` with the tag `v0.1.12` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.12 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.12 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 10.4 seconds, the build 8.6 seconds. The first start of the installed command took 15.0 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. It also served `examples/vorgaenge/` from a fresh clone: A-101 and A-103 for `/vorgaenge?status=offen`. The installed command has 1,516,368 bytes, 3,736 fewer than the build in the checkout. That was not looked into.
- The new calls with the installed command, with `--api`: a page that made a symbolic link to `about.html`, moved it and read the file through it answered `Ok(()) Ok(()) Ok(556)`, and `about.html` has 556 bytes. Next to `doppelt.rs`, a file `doppelt` left the address `/doppelt` to the program, which answered `7` with `X-Rusterpret-Hidden: doppelt`, and the log said `note: doppelt.rs takes precedence over doppelt`.
- An update: the same line, run for a directory that held `rusterpret` 0.1.11, replaced it with 0.1.12 in 9.6 seconds. The first start after it prepared the standard library again and printed its address after 20.2 seconds, and it served `hello.rs` with `42`. The folder of 0.1.11 stayed in the cache folder next to the new one, with 101 MB and 101 MB.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.12. 38.9 seconds in total, 9.0 seconds for the build. The installer of rustup reported again that the home directory was not the one of the user, and went on. A new bash in that home directory found `rusterpret`, whose first start took 15.1 seconds, and `hello.rs` answered `42`, then `48`.
- A fresh clone of the repository, at `6b6a426` with the tag `v0.1.12`, passed `cargo test` with 93 tests.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

### Not supported yet in 0.1.12

Everything listed for 0.1.11 still applies. In addition:

- **A file whose path changed between the check and the delivery** is answered with 404, also when
  the new path leads to a file inside the served folder.
- **`move` can replace a file** that appears at its new path between the check and the rename,
  because the standard library has no rename that refuses to replace a file. The replaced file
  lies inside the served folder. 0.1.11 did the same.
- **On a file system without a bound path** the interface does not read or write through a link and
  answers 500, where 0.1.11 did.
- **The tests that swap a folder while a call runs,** four of 0.1.11 and the three new ones, have not
  run on a Mac.

### Mistakes and what they taught in 0.1.12

- **One place of a kind was corrected, the others were not looked for.** 0.1.11 bound the calls of a
  page and named the operations of the interface as open work. The delivery of a file, the source of
  a page and the compiler checked a path and used it later in the same way, and nobody had named
  them. They came to light when the decision about links asked which readers a link of a page could
  lead out. Rule: when a kind of error is corrected, every place of the same shape is searched for
  in the code, here every check of a path followed by a use of the same path, and each one is
  corrected or named as open work.
- **A rule that protected a weak check hid it.** The 501 for links while the interface is on kept
  pages from exploiting three places that checked a path and used it later, and those places stayed
  as they were. Rule: a restriction that protects a weak check is written down together with the
  check it protects, as open work on that check.
- **A check that cannot judge what does not exist yet.** A link whose target does not exist is
  allowed when it is made, and a folder made later can lead it out. Only the use of a path can be
  judged. Rule: a border is checked at every use, through the object that is used.
- **A new way checked against attacks, not against the old answers.** The first two candidates
  passed every test that swaps a folder and still answered nine ordinary cases differently from
  0.1.11: links that lead nowhere or to a hidden file, a file in the place of a folder, a file that
  may not be read. The check
  by path had given those answers as a side effect, and nobody had written them down. Rule: when
  the way a path is resolved is replaced, the answers of the previous version for the edge cases of
  a path are taken as a table and compared before the attack tests, and a test of a refusal also
  checks that nothing changed.
- **An expected output described instead of copied.** The steps for a Mac expected three rows in
  each table of `install.txt`. The table of the requests has two rows per run. Rule: the expected
  output in instructions is taken from a real run.
- **A measurement left to start by itself.** The measurement of this version was set to start at
  04:12, in a quiet window agreed with the other work of the machine, by a process that the work on
  the release left behind when it stopped to wait. The process ended with it, and nothing measured.
  The measurement ran at 10:07, on a busy machine. Rule: whoever waits for a run of their own stays
  with it until it ends, and a quiet window is used by the one who measures, not by a timer.

## 0.1.11 (2026-12-04)

0.1.11 closes the gap between the check of a path and its use. Until 0.1.10 every call of a page
that takes a path checked the border of the served folder at that path and then gave the same path
to the system, which followed it again. A folder on the path that was swapped for a symbolic link
in between led the call out of the served folder: with the code of 0.1.10, 20 of 22 calls reached
files outside after such a swap, and 17 of 21 with the interface for programs on. Now
every path is walked from an open descriptor of the served folder, one folder at a time, without
following a link the walk has not read itself, and the last name is used relative to the open
folder that holds it. The walk also corrects a silent error: `fs::symlink_metadata` of a link that
points to itself answered `FilesystemLoop`, where native Rust gives the link. A page can now change
its working folder and set the times of a file. A check on a Mac found two more differences, which
are corrected: on macOS `fs::canonicalize` accepts a file followed by `/`, and a trailing slash
follows a link where Linux does not. This section also records that the published 0.1.10 passed the
check on the MacBook. The operations of the interface for programs are unchanged. 0.1.11 was
developed and tested on Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### 0.1.10 on a Mac, after its publication

The agent "Rusterpret Debugger" checked the published 0.1.10, the tag `v0.1.10` at `f6ded2a`, on
2026-12-03 from about 22:29 with the steps under "Checking a Mac by hand" in `CONTRIBUTING.md`, on
the MacBook of the owner that printed `Mac17,6` as its model, macOS 27.0.1 (build `26A434`) on
`arm64`, Apple M5 Max with 18 logical processors and 64 GiB of memory, and the pinned toolchain
(`rustc 1.102.0-nightly 5f4effd57`).

- **Three fresh installations from crates.io** with `measure.py` and the phase `install`: rustup
  took 1.1, 2.1 and 1.0 seconds, the toolchain 20.2, 21.6 and 18.3 seconds, `cargo install` 10.4,
  7.7 and 9.5 seconds, 31.7, 31.4 and 28.8 seconds in all. The first start with an empty cache
  folder took 8.07, 8.09 and 8.04 seconds, the first request after it 158.80, 164.97 and
  159.31 ms. All 13,299 answers, 4,433 per run, had the expected status, body, version and state of
  preparation. The load average of the Mac stayed above 0.9 in every run: 6.39, 5.11 and 5.02
  after the longest waits.
- **The installer as a user runs it**, fetched from the tag and equal byte for byte to
  `install.sh`, installed 0.1.10 into an empty home in 23.234 seconds. The server printed its
  address after 8.687 seconds, the page answered `42` after 8.846 seconds, and after `6 * 7` was
  changed to `6 * 8` it answered `48` 12 ms after the change began.
- **The tests:** `cargo test` ended with exit code 0: 88 passed, none failed, the benchmark and the
  measurement `endurance` ignored, in 91.788 seconds with the build. The agent's harness kept the
  ports of the servers in a range assigned to it; the source and the tests of the tag were
  unchanged. The test of a folder swapped after it was opened printed `bound true` and
  `Err(NotADirectory)` with status 200 for the target inside the site and for the one outside it,
  both targets kept every entry with its name, size and time, the link stayed, and the folder moved
  away was empty. The events show the order of the Mac: `zwei` was listed and emptied before
  `x.txt` and `tief`.
- **The storage example:** both `POST`s for A-101 answered 303 with
  `Location: /vorgaenge?erledigt=A-101`, the file held A-101 once, and after a restart the list
  showed it as done. With the folder `.daten` at `555` the `POST` for A-102 answered 500 with
  `Permission denied (os error 13)`, and the file was unchanged byte for byte.

Not run: the benchmark against 0.1.9 on a quiet Mac, the fifth step, which the owner frees.

### A path is used where it was checked

Every call of a page that takes a path now goes through one walk, `Walk` in `src/main.rs`. It starts
at a descriptor of the served folder, which a request opens once, at the working folder of the page,
or at the open folder a call names (`fstatat` of an entry of a listing). It takes the path one name
at a time:

- A folder on the way is opened relative to the folder before it, with `O_NOFOLLOW` and
  `O_DIRECTORY`, on Linux with `O_PATH` and on macOS with `O_EXEC`, so that a folder a page may
  search but not read can be walked through, as natively.
- A link on the way is not followed by the system. The walk reads it through a path bound to its
  open folder and goes on with its target: relative to that folder, or from the root for an absolute
  target. After 40 links it answers `FilesystemLoop`, as Linux does.
- `..` goes up through the open folder. At the served folder itself it leaves it, which is
  recognised by the device and the inode of the folder, and a path that ends outside is refused as
  before. A walk that went up is checked once more at its end: from the folder it reached, up to the
  served folder. A folder that another program moves out of the served folder while a page works in
  it cannot be left upwards.
- The last name is given to the system relative to the open folder that holds it: `openat`,
  `fstatat`, `mkdirat`, `unlinkat` and `renameat` through `std::fs::Dir`. Where the standard
  library has no such call, for a change of permissions, a folder with a mode, a symbolic or a hard
  link and reading a link, the call takes a path that names the open folder itself:
  `/proc/self/fd/<descriptor>/<name>` on Linux and `/.vol/<device>/<inode>/<name>` on macOS. On a
  file system that offers neither, these calls end with 501, and so does a path through a link.
- A call that follows the last link, such as `fs::read` or `fs::metadata`, resolves it in the walk
  and then uses the name with `O_NOFOLLOW` or its equivalent. If a link appears there in between,
  the walk starts again.
- Two places still give the system a longer path, and neither uses a file through it:
  `fs::canonicalize` asks the system for the spelling of the path the walk reached, which on macOS
  is the spelling the folder holds, and keeps it only when it lies inside the served folder and
  names the file the walk found, by its device and inode; `remove_dir_all` keeps the paths of the
  folders it lists to find the listing of the level above, as since 0.1.9.

The rules of 0.1.10 stay: a path that ends outside the served folder, a link that a page makes and
that would lead out, and with the interface on a hidden name, are refused with 501 and the path the
page gave. Whether an entry of a listing is hidden is now decided through the open folder too.

`a_folder_swapped_for_a_link_between_the_check_and_the_use_of_a_path_keeps_the_call_inside` shows
it. The page `tests/programs/border.rs` has 24 calls on paths below `tor`: reading, a path with `..`,
an absolute path, writing, creating, appending, metadata of a file and of a link, a listing and the
metadata of its entries, a canonical path, permissions, reading and making a link, a hard link,
making and removing folders, removing, renaming and copying a file, `remove_dir_all`, a change of
the working folder and the times of a file. With `RUSTERPRET_GATE` set, the server announces every
path it has checked and waits before it uses it. The test runs every call once without a swap and
then once for every such announcement, and at that moment it moves `tor` away and puts a link to a
folder outside the site in its place, which holds the same names with other contents. It does this
with and without `--api`, compares every answer with the same call of the native program on an
unswapped folder, and prints the events, the folder outside before and after, the folder moved away
and the answer in every run. Nothing outside changes. After the last check of a call the answer is
the native one and the folder moved away holds what the native call leaves there, as if the call
had come just before the swap. After an earlier check of a call with two paths, the later path
meets the link and is refused with 501.

The same test against the code of 0.1.10, with only the announcement added at the end of its check,
gave this result for the 22 calls it supports (`research/2026-12-03-border/swap-with-0.1.10.txt`):

| Without the interface | With the interface on |
| --- | --- |
| 13 calls changed the folder outside: writing, creating, appending, permissions, a link, a hard link, two kinds of making a folder, removing a folder and a file, renaming, copying, and `remove_dir_all`, which removed entries there | 11 calls changed the folder outside: the same without making a link, which is refused while the interface is on, and without `remove_dir_all`, which tried to remove the folder there and was stopped by the system only because it was not empty |
| 7 calls answered with what lies outside: reading in three ways, the size of the file, a listing, the sizes of its entries and a canonical path that named the folder outside | 5 calls answered with what lies outside: reading in three ways, the size of the file and the canonical path |
| `symlink_metadata` and `read_link` of a link gave answers that cannot tell the two folders apart | the listing and its entries were refused as hidden, because the check of an entry read its path again |

With the interface on, 17 calls reached outside: the 11 that changed something there, the 5 that
answered with what lies there, and `remove_dir_all`, which tried to remove the folder there.

A second test, `a_page_climbs_no_higher_than_the_served_folder_from_a_folder_moved_out_of_it`,
changes the working folder of a page to `tor/unter`, moves `tor` out of the site at that moment,
and lets the page read `../datei.txt`. The answer is 501 with the path. Without the check at the
end of a walk that went up, the page read the file in the folder that was moved out.

On Linux the way of a system without a bound path was forced with a build that looked for
`/proc/self/fdX` and `/.volX`: nothing outside changed, the five calls that need a bound path and
every call whose path passes a link ended with 501, also a path that met the swapped folder, and a
listing after the swap with the 501 of 0.1.10
(`research/2026-12-03-border/swap-without-a-bound-path.txt`).

### A link that points to itself

`fs::symlink_metadata` and `fs::read_link` describe a link and do not follow it. Until 0.1.10 the
check of the border followed a link to its end to see where it leads, also for these calls, and a
link that points to itself ended that check with `FilesystemLoop`, which the page received as the
answer of the system. Native Rust gives the metadata of the link. The new case 32 of
`tests/programs/files.rs` found it for `fs::symlink_metadata`; with the code of 0.1.10 it is the only
answer of that case that differs. Now the check follows the link as before, but a link that cannot
be resolved to its end no longer changes the answer of a call that does not follow it.

### A trailing slash

A name with a slash at its end is never given to the system now. Linux and macOS treat it
differently, and the native comparison on both systems found it (`research/2026-12-03-border`): when
the last name before the slash is a link, macOS follows it for every call of the comparison, so
`rmdir` of `link/` removes the folder the link names, `mkdir` of `link/` makes the missing target of
the link, and `rename` of `link/` renames that folder. Linux never follows it there: it answers
`NotADirectory` for `rmdir` and `rename` and `AlreadyExists` for `mkdir`. Given to the system with its slash, the name would have let macOS follow a link
that the walk had not read. The walk now follows such a link itself on a Mac and never on Linux,
and the interpreter gives the errors of each system for a slash after a file, after a missing name
and after a link: `mkdir` of `file/` answers `NotADirectory` on macOS and `AlreadyExists` on Linux,
creating `new/` with `File::create` answers `NotFound` on macOS and `IsADirectory` on Linux. A new
case of `files.rs` runs 36 such calls on both systems and compares each answer and the state of the
folder afterwards with the native program. The agent "Rusterpret Debugger" ran the same calls as a
native program on the MacBook; a build that applied the rules of macOS on Linux gave the same states
of the folder for all 36 calls and the same answers for 34; the other two, `unlink` of a folder and
of a link to a folder, differ only in the error the kernel gives: `IsADirectory` on Linux,
`PermissionDenied` on macOS.

### A canonical path on macOS

On a Mac `fs::canonicalize` of `file.txt/` gives the path of the file, where Linux answers
`NotADirectory`. The agent "Rusterpret Debugger" found it on the candidate `d787ef8`, which
answered `NotADirectory` on the MacBook with status 200. `realpath` on macOS is a loop of its C
library, not a call of the kernel (`stdlib/FreeBSD/realpath.c` in Apple's Libc): it skips empty
parts and `.`, and `..` removes the last part it resolved, also after a file. On a Mac the walk for
`fs::canonicalize` now does the same: `file/` and `file/.` name the file, `file/..` its folder, and
`file/x` is `NotADirectory`. Ten more paths of `files.rs` check it on both systems.

### The working folder and the times of a file

`std::env::set_current_dir` changes the working folder of the page for the rest of the request.
It has to lie below the served folder, is held as an open folder, and relative paths start there,
also for `fs::canonicalize` and `std::env::current_dir`. The next request starts in the served
folder again, as a native program starts in the folder it is started in.

`File::set_times` and `File::set_modified` set the times through the open file:
`futimens` on Linux, where a time can be left out (`UTIME_OMIT`) or set to the present
(`UTIME_NOW`), and `fsetattrlist` on macOS, which the standard library of macOS uses for the times of
modification, access and creation. On Linux the creation time of a file cannot be set, so a page of
macOS interpreted on Linux gets `Unsupported` for it.

A new case of `files.rs` compares both with native Rust: two times with nanoseconds, a time before
1970, times set through a file opened only for reading, an empty set of times, and a page that
changes into a folder, reads and writes there, goes up with `..`, fails to change into a file and
into a missing folder, and changes back.

### Tests

90 tests, two more than in 0.1.10:

- `a_folder_swapped_for_a_link_between_the_check_and_the_use_of_a_path_keeps_the_call_inside` and
  `a_page_climbs_no_higher_than_the_served_folder_from_a_folder_moved_out_of_it` are described
  above.

`tests/programs/files.rs` has three more cases, compared twice with native Rust like the others:
32, with a folder that may be searched but not read, chains of links, a link to itself, trailing
slashes, permissions through a link, a folder with a mode below a link and an absolute path that
leaves the served folder and comes back; 33, the times of a file and the working folder; 34, the 36
calls with a trailing slash. Case 25 has ten more paths for `fs::canonicalize`.

`rust_outside_the_scope_is_reported` used `std::env::set_current_dir` as a call that is not
supported. It uses `std::os::unix::fs::chown` now, which is still answered with 501.

### Measured

The numbers were measured on the Linux test machine with `measure.py`, three runs each, except the
phase `pause` with 15 starts per line and the phase `pages` with one run per version, on
2026-12-03 between 23:34 and 00:02 of the next day, after the same start of the machine as the
numbers of 0.1.1 to 0.1.10, on the commit `e5d4f0e`, whose code is the published code. The
benchmark, the first starts and the phases `pause` and `pages` ran in turn against `rusterpret`
0.1.10 as installed from crates.io. For the four ways of the interface and for a fresh installation
the numbers of 0.1.10 are those of its own section. The measurement `endurance` and the phases
`written` and `long` were not run. Other processes used 0.04 to 0.09 processors during every run
that counts them. The numbers are in [`BENCHMARKS.md`](BENCHMARKS.md) with their method.

- **A fresh installation on Linux** takes 41.8 to 43.4 seconds of one-time setup, against 42.2 to
  42.6 for 0.1.10. After it, the first request after a start of the server takes 29.5 to 30.1 ms
  for `examples/calculator.rs` and 47.9 to 49.6 ms for the page and module of `examples/vorgaenge`,
  an unchanged request 0.28 to 0.29 ms and 0.39 to 0.51 ms, and the first request after a change
  6.2 to 6.3 ms and 22.4 to 22.7 ms, counted from the end of the save, with a client in Python.
- **Pages answer as fast as in 0.1.10 or faster, within the difference between two builds.** A
  request of a prepared 7-line page took 0.144 to 0.165 ms against 0.174 to 0.194 ms, the first
  request after an edit of the 59-line program 8.09 to 8.17 ms against 8.26 to 8.37 ms, a case that
  is stored already 0.415 to 0.420 ms against 0.477 to 0.507 ms, and the start, the other first
  requests after an edit, the step limit and storing a new case took as long as in 0.1.10. `fib(27)`
  took 33.47 to 33.78 ms against 32.36 to 33.37 ms, and `numbers.rs` and `math.rs` lay a little
  higher with the same steps. Side by side, the code of 0.1.10 and the code of 0.1.11, each built
  from a packaged crate, ran `fib(27)`, `math.rs`, `integers.rs` and `numbers.rs` as fast, or faster
  with 0.1.11; built from the checkout, `math.rs` lay 2.2 percent higher with 0.1.11. The installed
  0.1.10 ran `fib(27)` faster than every build of its own code made on this machine: the difference
  follows the build and not the code.
- **The four ways of the interface** take as long as in the section of 0.1.10, on all sixteen
  lines.
- **The program is 3.1 percent larger:** 1,487,232 bytes against 1,442,272 bytes of 0.1.10 as
  installed. The first start with an empty cache folder takes 14.34 to 14.70 s until the address is
  printed, against 14.40 to 14.56 s.

### Verification of 0.1.11

- 90 tests in `tests/acceptance.rs`, all on Linux. 89 of them start the real program and talk to
  it over HTTP or over its standard input, one keeps the six languages and the installer in step.
- Every new case was run against the code it corrects: the test of a folder swapped between the
  check and the use, against the code of 0.1.10 with only the announcement added, where 20 of 22
  calls reached outside without the interface and 17 of 21 with it; the test of a folder moved out
  of the served folder, without the check of a walk that went up, where the page read the file
  outside; case 32 of `files.rs`, against the code of 0.1.10, where `fs::symlink_metadata` of a link
  to itself differed; the way of a system without a bound path, forced in a build that looked for
  paths that do not exist; and the rules of macOS for a trailing slash, forced in a build on Linux,
  which gave 34 of the 36 native answers of the MacBook, the other two being the error of the
  kernel itself.
- Independent checks by the agent "Rusterpret Debugger", on the MacBook with Apple M5 Max and
  macOS 27.0.1:
  - `d787ef8`, the first candidate: 64 of 66 answers of `files.rs` equal to native Rust, the two
    others the canonical path of `file.txt/` on macOS, a silent error of the candidate (see "A
    canonical path on macOS"). A program of the agent showed on APFS that `mkdir`, `symlink`,
    `link`, `fchmodat` and `readlink` through `/.vol/<device>/<inode>/<name>` reach the folder that
    was opened, also after it was renamed, and that `O_EXEC` opens a folder that may be searched but
    not read. A reading of the code found that a link was still read by its path where no bound
    path exists, that a name kept its trailing slash, and that `..` from a folder moved out of the
    served folder was not checked; all three are corrected.
  - The 36 calls with a trailing slash as a native program, which showed that macOS follows a link
    before the slash.
  - `b802c8f`: all 70 answers of `files.rs`, cases 0 to 34 twice, equal to native Rust byte for
    byte, among them cases 25, 32, 33 and 34 with the state of the folder after each of the 36
    calls; `unlink` of a folder answered `PermissionDenied` on both sides. 86 tests passed, with the
    three tests of a swapped folder left out by the agent, and the 24 calls of the page of the
    border answered as the native program with and without `--api`, with `bound true`.
  - `9e42947`, the release candidate: 86 tests passed, among them the test of the documents, none
    failed and 2 were ignored, and the page of the border answered as the native program without a
    swap, with `bound true`. The agent left out the four tests that swap a folder while a call runs,
    also when asked for them, because it does not reproduce a swap of a path during a running access
    to a file. These four tests have not run on a Mac for 0.1.11.
- `uv run --no-project testctl.py full` passed on an isolated copy of commit `9e42947`, whose
  code is the published code, with `RUSTERPRET_REFERENCE` set. Executed: format and lint of the
  program and of the fuzz package, the 90 tests, the same tests with the standard library of macOS
  interpreted on Linux (89 passed, one left out with its reason), the check with the official
  TypeScript client for MCP (33 checks over each transport), the deep random run with the
  new seed 1796341570 and 20,000 rounds, which runs every page of the review, three minutes of fuzzing
  for each of the four targets (nothing found in that budget) and `cargo package`. Taken over from
  an earlier run: nothing. Skipped: Miri and Loom, because the script found no `unsafe`, no atomics
  and no `UnsafeCell` in `src/`. Incomplete: nothing. No schedule is set up, and the run says so.
- The measurements ran with `measure.py` on `e5d4f0e`, as described above.
- Every command of the table "What was actually run" in the README was run on the final code and
  gave the result the table names, also the form sent through the HTTP API and the new page that
  changes its working folder. One line was not repeated: opening a page in a browser, because the
  browser of that machine may not open local addresses.

### Publication of 0.1.11

Published on 2026-12-04: the commit `29e7cb9` with the tag `v0.1.11` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.11 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.11 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 17.6 seconds, the build 12.3 seconds. The first start of the installed command took 19.8 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. It also served `examples/vorgaenge/` from a fresh clone: A-101 and A-103 for `/vorgaenge?status=offen`. The installed command has 1,487,272 bytes, 40 more than the build in the checkout. That was not looked into.
- The new calls with the installed command: a page that changed its working folder to `daten`, read a file there and set its time of modification answered `true eins 1000000000`; a page that read `../outside.txt` answered with 501 and `which lies outside the served folder`; a page that called `std::os::unix::fs::chown` answered with 501 and the name of the function.
- An update: the same line, run for a directory that held `rusterpret` 0.1.10, replaced it with 0.1.11 in 9.0 seconds. The first start after it prepared the standard library again and printed its address after 17.5 seconds, and it served `hello.rs` with `42`. The folder of 0.1.10 stayed in the cache folder next to the new one, with 101 MB and 101 MB.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.11. 33.1 seconds in total, 8.8 seconds for the build. The installer of rustup reported again that the home directory was not the one of the user, and went on. A new bash in that home directory found `rusterpret`, whose first start took 16.8 seconds, and `hello.rs` answered `42`, then `48`.
- A fresh clone of the repository, at `29e7cb9` with the tag `v0.1.11`, passed `cargo test` with 90 tests.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

### Not supported yet in 0.1.11

Everything listed for 0.1.10 still applies, except changing the working folder and the times of a
file, which 0.1.11 answers. In addition:

- **A file system without a bound path.** Where neither `/proc/self/fd` nor `/.vol` names an open
  folder, a change of permissions, a folder with a mode, a symbolic or hard link, reading a link
  and every path through a link end with 501. On Linux `/proc` is there; on a Mac `/.vol` was
  tried on the APFS volume of the MacBook, and a volume of another file system on a Mac was not
  tried.
- **A folder moved out of the served folder by another program** while a page holds it open, as
  its working folder or as a listing, stays usable for that request by names below it, as in a
  native program. Going up from it is refused.
- **The four tests that swap a folder while a call runs have not run on a Mac.** On the MacBook the
  walk was checked through the 35 cases of `files.rs`, the 36 calls with a trailing slash, the page
  of the border without a swap, and a program that used `/.vol/<device>/<inode>/<name>` after a
  rename (see "Verification of 0.1.11").
- **The creation time of a file** can be set only on a Mac.
- **A chain of links** is followed up to 40 links, the limit of Linux, also on a Mac, whose kernel
  stops after 32 (`MAXSYMLINKS` in its headers). This is read, not run: a chain of 33 to 40 links
  would answer on a Mac where native Rust gives `FilesystemLoop`.

### Mistakes and what they taught in 0.1.11

- **A border checked at one moment and used at another.** Since 0.1.6 a page could only reach
  files below its folder, and the tests showed it for every path that leads out. None of them
  changed a folder between the check and the use, and with the code of 0.1.10 a swap at that
  moment let 20 of 22 calls out. The gap was known and listed under "Open work", but only as a
  possibility; the test that makes the swap showed what it reaches. Rule: a check that protects a
  resource is made on the same object that is used afterwards, here the open folder, and a test of
  such a check changes the state between the check and the use.
- **The kernel is not the only one that resolves a path.** The first candidate gave the name with
  its trailing slash to the system, relying on Linux, which never follows a link there; macOS
  does. And `realpath` on macOS is a loop of the C library with rules of its own. Both were found
  only on the Mac. Rule: what the walk hands to the system carries no part that the system would
  resolve itself, and for a function of the C library that does more than one call of the system,
  the source of that library on each target is read before it is imitated.
- **A check of a platform asked for at the end.** The tests that swap a folder were the proof the
  work order asked for on Linux and on a Mac. The agent that checks the Mac left them out at every
  candidate and, asked for them at the last one, said that it does not reproduce a swap of a path
  during a running access to a file. Rule: what a check on a platform can and cannot run is agreed
  at the first candidate, and a check that no one can run there is named as open before the release
  is prepared.
- **A check that followed what it should only describe.** The check of the border followed a link
  to its end also for calls that describe the link, and turned a link to itself into an error of
  the system. Rule: a check that refuses a path leaves the answer of the call itself unchanged
  wherever it lets the path pass.

## 0.1.10 (2026-12-03)

0.1.10 reads every branch that the standard library takes because it is prepared with
`--cfg miri`, in `std`, `core`, `alloc` and the crates they are built from, and judges each by what
a page can see. One of them gave a wrong result without an error, and it is corrected: 148
functions of the library carry `#[track_caller]` only for Miri, so a panic inside an atomic
operation with an invalid ordering, or inside `offset_from` for a type of size zero, named the line
of the page instead of the line of the library. A second silent error is corrected too: since
0.1.0 the server cut every line of a page that began like one of the two notes of the default
panic hook, also without a panic, and now the interpreter leaves out only what the hook writes.
Three differences stay and are documented: processor features detected at run time, the bytes of
`mem::uninitialized`, and on x86_64 the order of a hash table with a fixed hasher, its memory and
the capacity of a small one, of which only the capacity is new. On macOS a
folder that a page holds open is now listed through `/.vol/<device>/<inode>`, and `remove_dir_all`
gives the native result there when a folder is swapped. 34 more forms of calls are compared with
native Rust. This section also records that the final tests of 0.1.9 passed on a MacBook with
Apple M5 Max after 0.1.9 was published, which corrects two statements of its changelog. The
operations of the interface for programs are unchanged. 0.1.10 was developed and tested on Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### 0.1.9 on a Mac, after its publication

The agent "Rusterpret Debugger" ran the tests of `e036d9f` on 2026-12-03 from 14:44:32 to 14:45:42
on the MacBook of the owner that printed `Mac17,6` as its model and macOS 27.0.1 (build `26A434`) on
`arm64`. It ran on its battery, at 78 to 79 percent, with a load average of 1.59 to 1.75 over the
last minute, and with a copy of the pinned toolchain of its own (`rustc 1.102.0-nightly 5f4effd57`).
`e036d9f` holds the code and the tests of 0.1.9: `git diff e036d9f v0.1.9 -- src tests` is empty,
and the tag differs in 19 Markdown files. `/proc/self/fd` does not exist there.

- **The tests:** `cargo test` ended with exit code 0: 84 passed, none failed, the benchmark and the
  measurement `endurance` ignored, in 60.12 seconds.
- **A folder swapped after it was opened:** the test passed in the whole run and once more alone.
  For the target inside the site and for the one outside it, the five entries of the target kept
  their names, sizes and times, the folder that had been moved away lost exactly the entries whose
  removal the gate announced, and `baum/a` was still a link. An observer of the agent's own, which
  only read the folders of that test, saw at its last reading with the link in place `tief` and
  `tief/y.txt` left in the moved folder and `x.txt`, `zwei` and `zwei/z.txt` gone, inside and
  outside. The Mac lists the entries of a folder in another order than Linux, so `zwei` and
  `x.txt` were removed through the open folder before `tief` was reached.
- **What this run does not show:** the test printed its events and its state only when it failed,
  so the run recorded neither the status of the answer nor the order of the events. The code of
  0.1.9 answers 501 at that point on a Mac, and no number of this run shows it. The first candidate
  of 0.1.10, `8312749`, still listed by the path on a Mac, as 0.1.9 does, and its test, which
  prints them in every run, showed 501 at `baum/a/tief` for both targets (see "A listing on macOS
  through `/.vol`").

Two statements of the changelog of 0.1.9 no longer hold: the item "The final tests of 0.1.9 have
not run on a Mac" under "Not supported yet in 0.1.9", and the item of "Verification of 0.1.9" that
says the changed test of `e036d9f` was not run on a Mac. Both stay in the section of 0.1.9 as they
were written when it was published, and the published 0.1.9 is unchanged.

### The branches the library takes for Miri

Rusterpret prepares the standard library with `--cfg miri` (since 0.0.3), so that the library
avoids code for a particular processor. Every crate of the preparation is compiled with
that flag: `std`, `core` with `core_arch` and `core_simd`, `alloc`, `std_detect`, `panic_unwind`,
`unwind`, `test`, `compiler_builtins` with its `libm`, `hashbrown`, `memchr` and the crates of the
backtrace. 0.1.9 read `std/src/sys/fs` and `std/src/sys/pal` after a silent error in
`remove_dir_all`. 0.1.10 reads the rest: every line of the sources of the pinned toolchain that
names `miri` outside a comment (31 in `std`, 138 in `core`, 56 in `alloc`, 40 in `core_arch`, 7 in
`core_simd`, 8 in the backtrace, 1 in `std_detect`, 2 in `panic_unwind`, 3 in `test`, 8 in `libm`,
4 in `hashbrown` and 2 in `memchr`), for Linux on x86_64 and for macOS on Apple Silicon.

A branch counts as reached only when a run shows it: a build of the program in which the call that
the branch makes is taken out of the table of the interpreter, so that a page that reaches it ends
with 501 at that call, or a result that only the branch can give. A branch that the code names and
no run reaches is "read". The table gives every place, whether a page can see the difference to
native Rust, and what was done.

| Where | What the branch for Miri does | Can a page see it | Read, ran | Outcome |
| --- | --- | --- | --- | --- |
| `core`, `alloc`, `std`: `#[cfg_attr(miri, track_caller)]` on 148 functions compiled for Linux on x86_64 (115 in `core`, 26 in `alloc`, 7 in `std`) and on 147 for macOS, which has no `cmpxchg16b` | gives the function the place of its caller, so a panic inside it, or inside a function with `#[track_caller]` it calls, names that place | yes: a panic of an atomic operation with an invalid ordering or of `offset_from` and `offset_from_unsigned` for a type of size zero named the line of the page, in the message and in `PanicHookInfo::location` | read, ran: `places.rs` with 24 inputs equal to the native program byte for byte; without the correction 20 of its 21 places differ | corrected, see below |
| `core`: `hint::spin_loop` | calls `miri_spin_loop` instead of the instruction `pause` or `isb` | no, it only waits | read, ran: with `miri_spin_loop` taken out, `spin_loop` ends with 501 | nothing to change |
| `core`: `ptr::align_offset`, `slice::align_to`, `align_to_mut` | calls `miri_promise_symbolic_alignment` | no: the results are those of native Rust (`pages/m19-addresses.rs`) | read, ran: with the call taken out, both end with 501 | nothing to change |
| `core`: `slice::fill` for integers | takes `write_bytes` for more than 32 elements whose bytes are all equal | no: the same values, in fewer steps | read, ran: with `write_bytes` taken out, 40 elements of `0x01010101` end with 501, 32 elements and unequal bytes take the loop | nothing to change |
| `core`: `ub_checks::check_language_ub` | turns off the checks of the language's preconditions | not through this branch: the interpreter answers `ub_checks` with false, so no precondition of the library is checked either, where a native debug build checks them and aborts. Only a program with undefined behaviour sees it | read | stays, as listed under "Not supported yet" since 0.0.3 |
| `core`: `mem::uninitialized` | does not fill the memory with `0x01` | yes, but only through undefined behaviour: the function is deprecated and documented as undefined behaviour for nearly every type | read, ran: `pages/d08-library-for-miri.rs` gives `0` and `[0, 0, 0, 0]` where native Rust gives `1` and `[257, 257, 257, 257]` | documented |
| `core`: `intrinsics::va_copy` | asserts that its fallback is not used under Miri | no: only a C-variadic function written in Rust reaches it, and those are unstable | read | nothing to change |
| `core`: `#[miri::intrinsic_fallback_is_spec]` on 23 intrinsics | an attribute for the tool Miri, no `cfg` | no | read | nothing to change |
| `std`: the default hook of a panic and of a failed allocation | prints a second note, about `MIRIFLAGS` | no: the interpreter leaves both notes of the hook out of the output of a page; a failed allocation does not get there, see "Not supported yet". Until 0.1.10 the server cut every line of a page that began like one of the notes, also without a panic | read, ran: without the filter the note about `MIRIFLAGS` is in the log after a panic; `printing.rs` compares lines of the page that read like the notes | corrected, see below |
| `std`: `sys::backtrace::_print_fmt` | does not ask for the working folder | no: it prints a backtrace only when `RUST_BACKTRACE` is set, which a page never sees set | read | nothing to change |
| backtrace: the implementation for Miri | asks Miri for the frames | yes, known since 0.1.3: `Backtrace::force_capture()` has the status `Unsupported` | read, ran: with `miri_backtrace_size` taken out, `force_capture` ends with 501 | stays |
| `std`: `sys::fs` | takes the portable `remove_dir_all` | yes, a silent error until 0.1.9 | read and ran in 0.1.9 | bound to open folders in 0.1.9 |
| `std`: `sys::pal::unix::stack_overflow` | installs no handler for a stack overflow | no: `std::rt::init` does not run for a page, threads are not supported, and the interpreter ends a page at its own limit of the stack | read in 0.1.9 | nothing to change |
| `std`: `sys::thread::unix`, on Linux | does not read the quota of processors of a cgroup | not yet: `available_parallelism` ends with 501 at `sched_getaffinity`, not at `/proc/self/cgroup` | read, ran | stays 501, the reason in the documents is corrected |
| `std`: `sync::mpmc::list` | yields once after the first message of a channel | no: the same results | read, ran: with `sched_yield` taken out, the first `send` ends with 501 | nothing to change |
| `std_detect` | reports every feature of the processor that the target does not enable at compile time as missing | yes: `is_x86_feature_detected!("sse3")` is false where native Rust says true. On Apple Silicon the target enables the features of the M1 at compile time, and only a feature that a later chip adds, such as `i8mm`, would be reported missing | read, ran: `pages/d08-library-for-miri.rs` differs on Linux, and agrees on a Mac for `pmull`, which `aes` implies at compile time; `i8mm` on a Mac read only | documented |
| `panic_unwind` | would start an unwinding through Miri | no: the branch for Unix comes first, on Linux and on macOS | read, ran: with `miri_start_unwind` taken out nothing changes, with `_Unwind_RaiseException` taken out every panic ends with 501 | the unused `miri_start_unwind` is gone from the table of the interpreter |
| `test`: terminfo | colours for the test harness | no: the crate `test` is unstable for a page | read | nothing to change |
| `hashbrown`: `control/group` | takes the generic group of 8 places instead of SSE2 with 16 or NEON with 8 | on x86_64, known since 0.1.3: the order of a `HashMap` with a fixed hasher, and its memory. On Apple Silicon NEON has groups of 8 like the generic ones | read, ran: `pages/m25-hash-order.rs` differs for one input on Linux, `pages/l17-allocator-accounting.rs` and `found2/02-hash-table-layout.rs` for all 19, and none of the three on a Mac; `found2/09-hash-capacity.rs` shows the capacity of a `HashSet<u8>` | stays: observable, and no error by the rules of Rust, which specify neither the order nor the capacity beyond the one asked for. The expectation of the review is per processor now |
| `memchr`, `libm` of `compiler_builtins` | test code, `allow(dead_code)`, no assembly in `libm` | no: the interpreter answers the functions of the C library by their name and never runs the `libm` of `compiler_builtins` | read, ran: with `cbrt` taken out, `f64::cbrt` ends with 501 at `core::num::imp::libm::cbrt` | nothing to change |
| `cfg_attr(miri, ignore)` and `cfg!(miri)` in tests, and the branches for Windows | not compiled for a page | no | read | nothing to change |
| the page itself | the page is compiled without `--cfg miri` | no: `cfg!(miri)` is false in a page, as natively | read, ran: `pages/d08-library-for-miri.rs` | nothing to change |

Not compared with a native program: `std::arch::x86_64::cmpxchg16b`, which reaches the same check of
the ordering as `compare_exchange`, because a native program needs `-C target-feature=+cmpxchg16b`
or the library `libatomic` for it. Interpreted, it ends like `compare_exchange`.

### A panic inside the library names its own place

`#[track_caller]` gives a function the place it was called from as a hidden argument, and a panic
inside it names that place. The prepared library has the attribute on 148 functions more than the
native library, through `#[cfg_attr(miri, track_caller)]` and the comment "even without panics,
this helps for Miri backtraces". Most of them never panic. Those that do are the atomic operations
with an invalid ordering, `load` with `Release` or `AcqRel`, `store` with `Acquire` or `AcqRel`,
`compare_exchange`, `compare_exchange_weak`, `update` and `try_update` with a failure ordering of
`Release` or `AcqRel`, `fence` and `compiler_fence` with `Relaxed`, and `offset_from` and
`offset_from_unsigned` for a type of size zero. Native Rust names
`library/core/src/sync/atomic.rs:4322:24` for `load(Release)`, the interpreter named the line of
the page. A hook of the page sees the same place in `PanicHookInfo::location`.

The interpreter now asks for every function of the library with `#[track_caller]` where the
attribute comes from: the compiler keeps its place in the source (`TrackCaller(span)`), the source of
the prepared library is the one of the toolchain, and when the line of the attribute holds
`cfg_attr(miri, track_caller)`, the function is treated as natively, without the place of its
caller. Where the source cannot be read, the attribute counts, as before. The result is kept for each
function in the analysis process. Every place that passes or receives the place of a caller takes
the same answer, so a caller and the function it calls cannot disagree.

### A listing on macOS through `/.vol`

Since 0.1.9 a folder that a page holds open is listed through `/proc/self/fd/<n>`, so the listing
reads the open folder and not whatever its path leads to now. macOS has no `/proc`, and 0.1.9
listed by the path there, with 501 when the path no longer led to the open folder. The plan for
0.1.10 was `/dev/fd/<n>`. The agent "Rusterpret Debugger" ran a candidate with that way, `8312749`,
on the MacBook: `/dev/fd/<n>` of a folder answers `NotADirectory` there, so the listing still went
by the path, the late swap ended with 501 for both targets, and both targets kept every entry with
its name, its size and its time. A small program of the agent then showed on the same MacBook that
`/.vol/<device>/<inode>`, the path by which macOS reaches a file through the number of its volume
and its inode, lists the folder that was opened, also after the folder was swapped and after it was
moved to another parent, with the device and the inode of the open folder, and that it answers
`NotFound` once the folder is removed.

0.1.10 lists a folder through `/proc/self/fd/<n>`, then through `/.vol/<device>/<inode>`, and only
then by its path, and in every case compares the device and the inode of what it lists with those
of the open folder, with 501 when they differ. `/.vol` was tried on the APFS volume of the
MacBook; on a file system that does not answer it, the listing goes by its path as before.

The test of a folder swapped after it was opened now finds out for itself whether a listing can
be bound to an open folder: it opens a folder, moves it away, makes a new one in its place and
lists it through both ways. It expects the native answer when one of them lists the folder it
opened, and 501 otherwise, and it prints the events, the state and the answer of every run. On
Linux the way by the path was forced with a build in which the interpreter and the test looked for
`/proc/self/fdX`: the late swap ended with 501 at `baum/a/zwei`, the targets kept every entry and
every time, and the folder moved away lost the two entries removed through its descriptor. On the
MacBook the agent ran the test on `8445d13` on 2026-12-03 at 15:53: `bound true` and
`Err(NotADirectory)` for both targets, as natively. Both targets kept every entry with its name,
its size and its time, the link stayed, and the folder moved away was empty: the Mac lists `zwei`
first, so the swap came at the first removal below `baum/a`, and all five entries were removed
through the open folders after it, the last step, `rmdir` of `baum/a`, meeting the link.

### A prepared page that read the library at every request

The correction of the place of a panic made every request of a prepared page slower, and the
measurement of the candidate `38ea394` against 0.1.9 showed it: with the same steps, nine of the
eleven ordinary pages took 0.18 to 0.69 ms longer in the median, `numbers.rs` 0.86 to 0.87 ms
against 0.47 ms. The report of that measurement is in `research/2026-12-03-library-sources`. To
decide whether `#[track_caller]` of a library function comes from `cfg_attr(miri, track_caller)`,
the analysis reads the line of the attribute from the source of the toolchain. The compiler reads
that file through the file loader of the page, and the loader recorded every file it read as a file
the page was compiled from. Before every request of a prepared page the server reads each such file
again and compares its hash, so that an edited module is seen: 13 files of `core` with 1,057,755
bytes for `numbers.rs`, as `strace` showed. Built the same way and run in turn, `99000d0` (the code
of 0.1.9) answered in 0.67 to 0.70 ms, the commit of the correction in 1.02 to 1.09 ms, and the two
commits after it like that one.

The analysis now reads the line of the attribute itself: the compiler names the file and the line
of the attribute (`lookup_char_pos`), without loading the file through the file loader of the page,
and the analysis reads that one file. So the file loader records only what the crate of the page
reads, its modules, `include_str!` and `include_bytes!`, wherever they lie. The answer for a
function of the library is also kept with the translated functions of the analysis process, so that
an edit of the same page does not read the file again. A first correction, `fa1d51d`, left out of
the list every file below the sources of the toolchain instead. The agent "Rusterpret Debugger"
served a page whose folder lay inside those sources, with a program built for that test, and its
module lost the check for changes: after an edit the page answered `11`, version 1, `reused`, where
`22` was due. Run in turn, the correction by origin answered in 0.57 to 0.79 ms and `99000d0` in
0.57 to 0.71 ms, on a machine on which other projects held a load average of about 11, and a request
of the prepared page opened no file of the toolchain. The raw results are in
`research/2026-12-03-library-sources`.

A test keeps it so: when `RUSTERPRET_GATE` is set, the server announces every file outside the
served folder that it checks before it reuses a prepared page, and
`a_reused_page_checks_its_own_files_and_no_source_of_the_library` sees none for a page that calls an
atomic operation, `Option::unwrap` and a module of its own. With the correction taken out it sees
`core/src/sync/atomic.rs`.

### Lines of a page that read like a note of the library

After the message of the first panic of a process, the default hook of a panic writes a note about
`RUST_BACKTRACE`, and in the library prepared for Miri a second one, about `MIRIFLAGS`. Since 0.1.0
the server left both out of what a page printed: they name an environment variable a page cannot
set and a tool that is not in use. It did so by cutting every line that began with
``note: run with `RUST_BACKTRACE=1` environment variable`` or `note: in Miri, you may have to set`
out of the whole output, standard output and standard error, with and without a panic. A page
that printed `note: in Miri, you may have to set MEIN TEXT` and returned 7 answered 7 with an empty
`printed`, where the native program prints the line. The agent "Rusterpret Debugger" found it on
2026-12-03 by reading the code of `6cef8c3`. The published 0.1.9 does the same: a page with three
such lines answered 200 with `"printed":""`, and the native program printed all three.

The interpreter now leaves a write out only when it goes to standard error, holds exactly one of
the two notes as the hook writes it, line feed included, and a function of
`std::panicking::default_hook` is on the stack of the page. Everything else a page writes reaches
`printed` and the log unchanged, also a line that reads exactly like a note, and also the message
of a panic that begins like one.

### More forms of calls

The agent "Rusterpret Debugger" wrote 34 cases for the forms of calls that the catalogue of 0.1.4
did not have yet, compiled them natively and compared them with the interpreter on `fa1d51d`: an
`async fn` that returns, returns early with `?`, panics, is dropped after `Pending` and is dropped
before it was polled; a call through `Arc<dyn Fn(i32) -> Result<…> + Send + Sync>` and through a
clone of it; an `extern "C"` function of the page behind a pointer, with a `#[repr(C)]` result; a
method reached through `Deref` and `DerefMut`; a default method of a trait called through `&dyn`; a
generic method with `where` clauses for two combinations of types; `#[track_caller]` called
directly and behind a function pointer; closures that capture by reference and by mutable reference
and run twice; and a result of 192 bytes returned by value. Each case records the order of its
calls and destructors, also on the way of an error and of a caught panic. The 33 cases that return
gave the same text as the native program, destructors in the same order, and the function pointer
to `#[track_caller]` named the line of its definition, as natively.

`tests/programs/forms.rs` holds the nine pages of these cases as modules of one page, with 32 of the
inputs, and `more_forms_of_calls_answer_like_native_rust_with_their_destructors_in_order` compares
each with the same function compiled into the test program. The 33rd case and the 34th are
`tests/programs/boundary.rs`: an `extern "C"` function that returns, and one that panics. A panic
that would leave a function of the C ABI aborts a native program with `SIGABRT` after the message
"panic in a function that cannot unwind". The interpreter ends the request with 500,
`X-Rusterpret-Error: runtime` and "the program aborted", the output holds the message of the panic,
and the server serves the next request.
`a_panic_that_leaves_a_function_of_the_c_abi_ends_the_page_as_it_ends_a_native_program` compares
both inputs with the same file built as a native program.

### Tests

88 tests, four more than in 0.1.9:

- `a_panic_inside_the_library_names_the_place_the_native_program_names` compiles
  `tests/programs/places.rs` to a program of its own and compares its output and its end with those
  of the page for 24 inputs: 21 panics inside the library, each uncaught, once all of them caught
  by a hook that prints `PanicHookInfo::location`, and two inputs without a panic.
- `a_reused_page_checks_its_own_files_and_no_source_of_the_library`,
  `more_forms_of_calls_answer_like_native_rust_with_their_destructors_in_order` and
  `a_panic_that_leaves_a_function_of_the_c_abi_ends_the_page_as_it_ends_a_native_program` are
  described above.

`tests/programs/printing.rs` has five more inputs, 21 to 25: lines that begin like the notes, on
both streams, without a panic; the exact text of both notes, printed by the page; such a line
before a panic whose message begins like a note; such a line after a caught panic; and a panic
whose message is the note. `Process::told` no longer removes the note from both outputs.
`Process::heard` removes it from the native output only, the first one after the report of a
panic, where the hook writes it. Without the correction the test fails at input 21 with an empty
`printed`.

`remove_dir_all_works_on_in_the_open_folder_when_it_is_swapped_for_a_link_after_it_was_opened`
takes its expectation from its own check of the system instead of from the existence of
`/proc/self/fd`, as described above.

Two tests, `a_page_is_the_main_thread_of_a_process_with_the_allocator_of_the_system` and
`the_process_number_is_the_server_and_no_output_is_a_terminal`, kept their files in a folder of the
same name, `process`, since 0.1.4, and when one of them ended it removed the folder of the other. A
run of 0.1.10 failed at that. The second one uses `process-number` now, and a test that takes the
name of a folder another running test holds ends at once with a message that says so.

`tests/review/pages/d08-library-for-miri.rs` is a new page of the review. Three of its inputs differ
from native Rust on Linux and two on a Mac, and the deep run checks the number. The regular test
runs every seventeenth page, and the new page changes which pages those are. One of them is now
`pages/m25-hash-order.rs`, whose one differing input holds on x86_64 only, as described under
"Mistakes and what they taught in 0.1.10". The test takes the expected number of a page of the
review from three lists now: the number of differences on every system (`Review::DIFFERENT`), and
the inputs that differ where the native program probes a `HashMap` in groups of 16
(`Review::WIDER_GROUPS`, on x86_64: one of `m25-hash-order.rs`, all of `l17-allocator-accounting.rs`
and `found2/02-hash-table-layout.rs`, eight of the new `found2/09-hash-capacity.rs`) or detects
`sse3` at run time (`Review::DETECTED`, one input of `d08`, where the page and the native program
both run on x86_64 and the processor has `sse3`). For the inputs of these two lists the test
requires exactly those to differ, each answered with 200, so that an error of another kind cannot
take the place of the expected difference. An empty `RUSTERPRET_TARGET` stands for the host, as for
the server. `found2/09-hash-capacity.rs` asks `HashSet::<u8>::with_capacity` and
`HashMap::<u64, u64>::with_capacity` for their capacity: native Rust on x86_64 gives the set a
capacity of 14 for 1 to 7 elements, the interpreter 7, and the map agrees. `pages/d07-process-identity.rs` called
`is_x86_feature_detected!` without a `cfg` and could not be compiled for Apple Silicon, which a run
of every page of the review on a Mac showed; it asks behind `cfg(target_arch = "x86_64")` now and
answers as before on x86_64. Every page of the review compiles for `aarch64-apple-darwin` now.

### Measured

The numbers were measured on the Linux test machine with `measure.py`, three runs each, except the
phase `pause` with 15 starts per line and the phase `pages` with one run per version, on
2026-12-03 between 20:33 and 21:05, after the same start of the machine as the numbers of 0.1.1 to
0.1.9, on the commit `58ec278`. The benchmark, the first starts and the phases `pause` and `pages`
ran in turn against `rusterpret` 0.1.9 as installed from crates.io. For the four ways of the
interface and for a fresh installation the numbers of 0.1.9 are those of its own section, measured
earlier the same day. The measurement `endurance` and the phases `written` and `long` were not run.
Other processes used 0.04 to 0.08 processors during every run that counts them. The numbers are in
[`BENCHMARKS.md`](BENCHMARKS.md) with their method.

- **A fresh installation on Linux** takes 42 to 43 seconds of one-time setup, against 42 to 45 for
  0.1.9. After it, the first request after a start of the server takes 29.6 to 30.3 ms for
  `examples/calculator.rs` and 47.8 to 49.1 ms for the page and module of `examples/vorgaenge`, an
  unchanged request 0.28 ms and 0.38 to 0.50 ms, and the first request after a change 6.4 to 6.5 ms
  and 22.4 to 22.9 ms, counted from the end of the save, with a client in Python.
- **Pages answer as fast as in 0.1.9, within the difference between two builds.** The requests of
  the benchmark, the start, the first request after an edit, the step limit and storing a case
  take as long as in 0.1.9. `fib(27)` took 33.78 to 34.28 ms against 33.31 to 33.48 ms, and
  `shapes.rs`, `math.rs` and `integers.rs` lay a little higher with the same steps. Side by side,
  the commit that holds every change of 0.1.10 to the loop of the interpreter ran `fib(27)` as fast
  as the code of 0.1.9, and the commit before it and the code of the release, built in the same
  way, 0.2 to 3.6 percent slower in each round: the difference follows the build and not the code.
- **The candidate `38ea394` was slower, and the cause is corrected,** as described under "A
  prepared page that read the library at every request".
- **The four ways of the interface** take as long as in the section of 0.1.9 for an unchanged page,
  except the HTTP API for the small page, and up to 0.6 ms longer after a change on four of the
  eight lines; the benchmark, which runs both versions in turn, finds no difference after an edit.
- **The program is 1.4 percent larger:** 1,442,416 bytes against 1,422,912 bytes of 0.1.9 as
  installed. The first start with an empty cache folder takes 14.51 to 14.76 s until the address
  is printed, against 14.13 to 14.83 s.

### Verification of 0.1.10

- 88 tests in `tests/acceptance.rs`, all on Linux. 87 of them start the real program and talk to
  it over HTTP or over its standard input, one keeps the six languages and the installer in step.
- Every new case was run against the code it corrects: without the correction of the place of a
  panic, 20 of the 21 places of `places.rs` differ; without the correction of the output, the test
  of `printing.rs` fails at input 21 with an empty `printed`; with the sources of the library taken
  back into the files of a page, the guard sees `core/src/sync/atomic.rs`. The test of a folder
  swapped after it was opened ran on Linux with `/proc/self/fd` and, in a build that looked for
  paths that do not exist, with the listing by path. With all 171 pages of the review on Linux and
  all 172 on a Mac, the test of the review checked the inputs that differ on one processor only.
- Independent checks by the agent "Rusterpret Debugger", on the Linux machine over real HTTP with a
  build of its own and an empty cache folder for every server, and on the MacBook with Apple M5 Max
  and macOS 27.0.1:
  - `8312749` on the Mac: 84 tests passed and one failed, the review page `m25-hash-order.rs`,
    whose expected difference holds on x86_64 only. The test of a late swap printed `bound false`
    and 501 for both targets, the targets kept every entry, name, size and time, and the link
    stayed: `/dev/fd/<n>` of a folder answers `NotADirectory` on macOS. A run of every page of the
    review found three more pages whose expectation holds on x86_64 only and `d07`, which did not
    compile for Apple Silicon.
  - A program of the agent on the Mac: `/.vol/<device>/<inode>` lists the folder that was opened,
    after a swap and after a move to another parent, with its device and inode.
  - `8445d13` on the Mac: `bound true` and `Err(NotADirectory)` for both targets, as natively,
    the targets unchanged, the link left, and the folder moved away empty.
  - `662a14a`: on the Mac all 171 pages of the review with 19 inputs each, 2,993 equal to native
    Rust and 256 differing as expected; on Linux the places of six panics inside the library and
    four panics of the page, each with the default hook and with a hook of the page, byte for byte
    equal to native Rust in 20 comparisons, cases 22 to 31 of `files.rs`, a `DirEntry` after its
    folder was renamed, the storage example with a restart and a held lock, and the 25 paths out
    of the folder.
  - `fa1d51d` on Linux: 34 more forms of calls compared natively and interpreted (see "More forms
    of calls"), and a silent error of this candidate: a page whose folder lay inside the sources of
    the toolchain kept answering with its old module (see "A prepared page that read the library at
    every request").
  - `9a3a1d5` on Linux: the same page, served inside the sources of the toolchain and next to them,
    answered `22`, version 2, `fresh` after its module was edited.
  - `664db9f`: on the Mac 87 tests passed and the test of the documents failed, because the
    translations were not finished; all 172 pages of the review agreed where they should, among
    them `found2/09-hash-capacity.rs` with all 19 inputs; the native program of `boundary.rs` ended
    with signal 6, and the page with 500 and then 200. On Linux a reused page opened only its own
    file, `numbers.rs` took 0.636 ms in the median against 0.639 ms for 0.1.9 in 50 pairs, the
    lines of a page that read like a note came through byte for byte, and nine answers of
    `forms.rs` equaled the native program.
  - `58ec278`, the code of the release, on the Mac: 87 tests passed, and the test of the documents
    failed at the placeholders the English documents still held then; the test of the places of a
    panic passed.
- `uv run --no-project testctl.py full` passed on an isolated copy of commit `cc331ff`, whose code
  is the published code, with `RUSTERPRET_REFERENCE` set. Executed: format and lint of the program
  and of the fuzz package, the 88 tests, the same tests with the standard library of macOS
  interpreted on Linux (87 passed, one left out with its reason), the check with the official
  TypeScript client for MCP (33 checks over each transport), the deep random run with the new seed
  1796330163 and 20,000 rounds, which runs every page of the review, three minutes of fuzzing for
  each of the four targets (nothing found in that budget) and `cargo package`. Taken over from an
  earlier run: nothing. Skipped: Miri and Loom, because the script found no `unsafe`, no atomics and
  no `UnsafeCell` in `src/`. Incomplete: nothing. No schedule is set up, and the run says so. A
  first run of `quick` on `92770e6` had failed twice under a load average of 12: once because two
  tests shared the name of their folder (see "Tests"), once at the gate of an analysis that did not
  arrive within 60 seconds, which passed three times alone and in every later run.
- The measurements ran with `measure.py` on `58ec278`, as described above.
- Every command of the table "What was actually run" in the README was run on the final code and
  gave the result the table names, also the form sent through the HTTP API. One line was not
  repeated: opening a page in a browser, because the browser of that machine may not open local
  addresses.

### Publication of 0.1.10

Published on 2026-12-03: the commit `f6ded2a` with the tag `v0.1.10` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.10 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.10 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 13.4 seconds, the build 9.8 seconds. The first start of the installed command took 16.4 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. It also served `examples/vorgaenge/` from a fresh clone: A-101 and A-103 for `/vorgaenge?status=offen`. The installed command has 1,442,272 bytes, 144 fewer than the build in the checkout. That was not looked into.
- The corrections with the installed command: a page whose atomic `load` gets `Release` answered with 500 and named `core/src/sync/atomic.rs:4322:24`, the place native Rust names, and the same page with `Relaxed` answered `1`; a page that printed `note: in Miri, you may have to set MEIN TEXT` and returned 7 answered `7`, and the line stood in the log.
- An update: the same line, run for a directory that held `rusterpret` 0.1.9, replaced it with 0.1.10 in 8.8 seconds. The first start after it prepared the standard library again and printed its address after 15.4 seconds, and it served `hello.rs` with `42`. The folder of 0.1.9 stayed in the cache folder next to the new one, with 101 MB and 101 MB.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.10. 39.0 seconds in total, 8.6 seconds for the build. The installer of rustup reported again that the home directory was not the one of the user, and went on. A new bash in that home directory found `rusterpret`, whose first start took 15.8 seconds, and `hello.rs` answered `42`, then `48`.
- A fresh clone of the repository, at `f6ded2a` with the tag `v0.1.10`, passed `cargo test` with 88 tests.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

### Not supported yet in 0.1.10

Everything listed for 0.1.9 still applies, except "The final tests of 0.1.9 have not run on a Mac",
which the check of 0.1.9 above answers, and "On macOS `remove_dir_all` answers a folder swapped
after it was opened with 501", which the listing through `/.vol` answers on the APFS volume of the
MacBook. In addition:

- **Processor features detected at run time.** `is_x86_feature_detected!` and
  `is_aarch64_feature_detected!` report a feature only where the target enables it at compile time:
  on x86_64 `sse2` but not `sse3`, on Apple Silicon the features of the M1 but not those that later
  chips add, such as `i8mm`. Every other feature is reported missing, also where the processor has
  it, so a page takes the way of its code that needs no such feature. The library
  prepared for Miri detects nothing at run time, and the interpreter has the vector operations of
  only a few of these features.
- **`mem::uninitialized` gives the bytes the memory held before,** where a native program fills
  it with `0x01`. The function is deprecated, and for an integer, a float, a `bool` or an array of
  them it is undefined behaviour by its documentation.
- **`std::alloc::handle_alloc_error` ends the request with 501** at
  `__rust_alloc_error_handler`, where a native program prints that the allocation of so many bytes
  failed and aborts.
- **A `HashMap` and a `HashSet` have the groups of a table without vector instructions** on
  x86_64: a `HashSet<u8>` made with a capacity of 1 to 7 has a capacity of 7 where a native
  program has 14, a table asks its allocator for 8 bytes less, and a table with a fixed hasher is
  walked in another order. Rust specifies none of these, and on Apple Silicon they agree.
- **`std::thread::available_parallelism` ends the request with 501** at `sched_getaffinity`.
  Earlier documents said that it reads files of the system: the library prepared for Miri does not
  read the quota of a cgroup, and if the interpreter answered `sched_getaffinity`, a page in a
  container with such a quota would see more processors than a native program.

### Mistakes and what they taught in 0.1.10

- **A flag of the preparation read only where an error led.** The library has been prepared with
  `--cfg miri` since 0.0.3, and its branches were read only in 0.1.9, after a silent error in
  `remove_dir_all`. The places of a panic inside an atomic operation were wrong since then, and no
  test asked for one, because the comparisons check panics of the page and of functions that have
  `#[track_caller]` natively. Rule: a flag that changes how the library is compiled comes with a
  list of every branch it selects, read for both systems, and a case for every difference a page
  can see.
- **A check that took nothing out.** The first runs that took `miri_spin_loop`,
  `miri_promise_symbolic_alignment`, `miri_backtrace_size` and the start of an unwinding out of the
  table showed no change. The program keeps the translation of the functions every page needs in a
  file in the cache folder, named after the program, and that file had been written by the same
  build before, without the change. With an empty cache folder for each run, all four showed
  their effect. Rule: a build that takes a call out runs with a cache folder of its own, and a
  run that shows no effect is repeated that way before it counts.
- **Expectations of x86_64 in the review.** Since 0.1.3 `Review::DIFFERENT` said that one input
  of `pages/m25-hash-order.rs` differs from native Rust. That holds where native Rust probes a
  `HashMap` with SSE2 in groups of 16 places; on Apple Silicon it probes groups of 8 with NEON,
  the width of the generic group that the library prepared for Miri takes everywhere. The regular
  test runs every seventeenth page, the new page `d08` moved the page into that sample, and the
  first run on a Mac failed because the page agreed with native Rust there. The deep run of the
  review on the same Mac, the first one there, found two more pages that differ on x86_64 only,
  `l17-allocator-accounting.rs` and `found2/02-hash-table-layout.rs`, found that the new page `d08`
  agrees there for the feature it asks, and found `d07-process-identity.rs`, which did not compile
  for Apple Silicon. Rule: an expectation that depends on the processor says so in the test, and a
  new page of the review is followed by a deep run of the review on every checked system.
- **A filter by the beginning of a line.** To leave two notes of the library out of the log, the
  server cut every line of the output that began like one of them, and the comparisons of the tests
  removed the note from both outputs wherever it stood, so no test could see a line of the page
  cut. The reading of the branches for Miri in this version judged the note invisible to a page,
  because the filter worked for the panic it was tried with. Rule: what the server leaves out of
  the output of a page is chosen where it is written, by who writes it, and a comparison removes a
  known difference only from the output that has it.
- **A file read for a decision of the translation became a file of the page.** The check of
  `cfg_attr(miri, track_caller)` read the source of the library through the file loader of the
  page, which records what it reads, and every request of a prepared page then hashed 1 MB of
  library sources. The tests passed, because they check what a page answers and not what it costs;
  the measurement against the previous version found it. The first correction chose the files to
  leave out by where they lie, and a page that lay among them lost the check of its own module.
  Rule: what the analysis reads for itself does not go through the file loader of the page, a file
  is left out of the list of a page by its origin and never by its place, a test sees what a reused
  page checks, and the measurement against the previous version runs before a candidate is called
  final.
- **A test that kept quiet when it passed.** The test of a folder swapped after it was opened
  printed its events and the state only when it failed. It passed on the Mac, and so the run
  showed neither the status of the answer nor the order of the removals, and an observer of the
  agent's own had to read the folders. Rule: a test of a way that differs between the systems
  prints its events, its state and its answer in every run.

## 0.1.9 (2026-12-03)

0.1.9 answers the rest of the calls for files that ordinary application code makes: a page can list
a folder, copy a file, ask for its working folder and for the canonical form of a path, set
permissions, and make and read symbolic and hard links. Every one of them keeps the borders of
0.1.6: a path or a link that leads out of the served folder ends the request with 501, and while
the interface for programs is on, a page reaches only what the interface reaches. A wait for a file
lock now has a limit of its own, and a lock that a page holds itself through a second `File` is
reported at once instead of waiting forever. This section also records that the agent "Rusterpret
Debugger" checked 0.1.8 on a MacBook with Apple M5 Max: the candidate and the published version,
with every test passed. The same agent found a silent error in the first candidate of 0.1.9, a
folder read through a descriptor after it was renamed, and the correction is part of this version.
The operations of the interface for programs are unchanged. 0.1.9 was developed and tested on Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### Listing, copying, links and the working folder

0.1.8 answered the calls of the C library that `std::fs` makes to read, write, lock, rename and
remove. A page that listed a folder or copied a file ended with 501 at its first call to the system.
The interpreter now answers these calls too, with the same operations of the server's own standard
library, so an error has the code and the text the system gives:

| What the page calls | Linux | macOS |
| --- | --- | --- |
| `fs::read_dir`, `DirEntry` | `opendir`, `readdir64`, `dirfd`, `closedir`, `statx` relative to the folder | `opendir`, `readdir`, `dirfd`, `closedir`, `fstatat` relative to the folder |
| `fs::copy` | `fchmod`, `copy_file_range`, and `sendfile64` where that copies nothing | `fclonefileat`, and where the target exists `fchmod`, `fcopyfile` and the three functions of `copyfile_state` |
| `fs::canonicalize` | `realpath` | `realpath$DARWIN_EXTSN` |
| `std::env::current_dir`, `std::path::absolute` | `getcwd` | `getcwd` |
| `fs::set_permissions`, `File::set_permissions` | `chmod`, `fchmod` | `chmod`, `fchmod` |
| `fs::read_link`, `symlink`, `fs::hard_link` | `readlink`, `symlink`, `linkat` | `readlink`, `symlink`, `linkat` |

The names of Intel Macs, `opendir$INODE64`, `readdir$INODE64` and `fstatat$INODE64`, are in the
table as well. The rows of macOS were checked with the standard library of macOS interpreted on
Linux, not on a Mac. Taking `fstatat`, `fclonefileat` or `fcopyfile` out of the table makes the
same test end with 501 at the case that needs it, so these calls are reached there. On Linux the
same holds for `readdir64`, `copy_file_range` and `sendfile64`.

How each is answered:

- **A folder** is opened with a descriptor of its own in the table of the request, as the C
  library does, so `dirfd` gives a number and an open folder counts against the 1,021 open files.
  `readdir64` gives the entries one by one, `.` and `..` first, the others in the order the system
  lists them, in a `struct dirent` laid out as the target lays it out: 280 bytes with the name at
  byte 19 on Linux, 1,048 bytes with the name at byte 21 and its length at byte 18 on macOS. The
  kind of an entry is the one the system gives, so `DirEntry::file_type` needs no further call.
  `DirEntry::metadata` asks `statx` or `fstatat` with the descriptor of the folder and the name.
  0.1.8 refused a path relative to an open folder, and both calls take one now. How they are bound
  to the open folder is described under "A folder that changes while it is open".
- **A copy** on Linux goes the way of the library: it opens both files, sets the permissions of the
  copy with `fchmod` and copies with `copy_file_range`, which it finds through a weak symbol, and
  with `sendfile64` where `copy_file_range` copied nothing. The interpreter copies at most 1 MiB per
  call, from the position of the one file to the position of the other, and moves both, as the
  system does. Like the kernel, it answers a copy within one file whose ranges overlap with
  `EINVAL`, and a target opened for appending with `EBADF`. On macOS the library first clones the
  file with `fclonefileat`. The interpreter answers it with a new file that has the content, the
  permissions without the bits setuid and setgid, and the times of the source, which is what
  `clonefile` promises apart from sharing the blocks on the disk. Where the target exists, the
  library calls `fcopyfile`, and the interpreter does what `copyfile.c` of Apple does: it copies
  from the current position of each file, cuts the target to the copied length, and with
  `COPYFILE_STAT` sets the permissions and times of the source. Extended attributes and access
  control lists are not copied. The standard library has no call to read them.
- **A canonical path** comes from the server's own `fs::canonicalize`. The C library returns it in
  memory from `malloc` when the caller passes no buffer, and the standard library frees it with
  `free`, so the interpreter takes that memory from the C allocator of the request.
- **The working folder** of a page is the served folder, or the folder of the file when the server
  serves one file, which is where a relative path of a page already started. `getcwd` gives its
  canonical path and answers a buffer that is too small with `ERANGE`, which makes the library try
  again with a larger one. A test serves a folder whose path is longer than the 512 bytes the
  library tries first.
- **Links:** `readlink` gives the text of a link, `symlink` makes one, and `linkat` makes a hard
  link.
- **`fs::remove_dir_all`** works as well, and needs no call of its own. The standard library is
  prepared for interpretation with `--cfg miri`, and for Miri it takes the portable way, which lists
  the folders and removes every entry by its path. A native program on Linux takes another way,
  with `openat`, `fdopendir` and `unlinkat` relative to the open folders. Without a change of the
  folders during the call both give the same result, and a test compares both on a tree with links
  out of it. How the interpreter keeps the result the same while folders change is described in the
  next section.

`tests/programs/files.rs` has ten more cases, 32 in all, and each runs natively and interpreted
twice: folders with files, links and a link to a missing file, read with every part of `DirEntry`; a
folder of 120 files read whole and stopped after two entries, an empty folder, a missing folder, a
file and an empty path; copies of 5,000 bytes, onto a longer file, of an empty file, of 1,300,000
bytes in several calls, from a missing file, onto a folder, from a folder and of a file onto itself,
which empties it, as natively; canonical paths through `.`, `..` and a link, of a missing file and
through a file; permissions of a file, through an open file and of a folder; links, a link to a
folder, a dangling link that a write creates the target of, hard links and links that exist already;
`fs::remove_dir_all`; an entry read through `DirEntry` after its folder was renamed, and after
another folder took the old name; `read_dir` on a link to a file, on a dangling link and on a link
to its own folder; and `fs::remove_dir_all` while the page holds listings of the folder above, of
the served folder, of the target and of all three open, after it renamed the folder above and made a
new one with the old name. Each case compares the result, the kind of an error, its code and its
text. Native Rust does not promise an order of the entries of a folder, so the case that lists a
folder compares the names sorted and says so in its result.

### A folder that changes while it is open

The first candidate of 0.1.9, `8d5a0c0`, gave a wrong result without an error. The agent "Rusterpret
Debugger" listed a folder, kept one `DirEntry`, renamed the folder and asked the entry for its
metadata. Native Rust on Linux answers with the file it listed, 4 bytes, because the library asks
`statx` with the descriptor of the open folder and the name. The interpreter had kept the path the
folder was opened with and asked that path: it answered `NotFound`, and once another folder had
taken the old name, the 14 bytes of the file in it. The tests of 0.1.9 had listed folders, but none
that changed between two calls. A path is checked and then used, and a descriptor stays bound to
what it opened, so wherever native Rust holds a descriptor, the interpreter has to hold one too.

Two calls of the library work relative to an open folder, and both are bound to it now:

- **`DirEntry::metadata` and `DirEntry::file_type`.** `statx` and `fstatat` with a single name ask
  the open folder itself, through `std::fs::Dir` of the pinned toolchain, which calls `statx` or
  `fstatat` with the descriptor the server holds, without `unsafe`. Where the call follows a link or
  the path has more than one part, the stored path is used only while it still leads to the device
  and the inode of the open folder, and otherwise the request ends with 501 and names the folder.
- **`fs::remove_dir_all`.** Natively it opens every folder relative to its parent without following
  a link and removes relative to the open folder, so that a folder swapped for a link while it works
  loses only the link (the correction of CVE-2022-21658 in Rust 1.58.1). The prepared library is
  compiled with `--cfg miri` and takes its portable way, which opens and removes by paths. The
  native way cannot be run, because the prepared library does not contain it, and taking over the
  function would go against the rule that library code is interpreted, not written again. So the
  interpreter binds the portable way to open folders: while
  `std::sys::fs::common::remove_dir_all_recursive` is on the stack of the page, every listing
  remembers that call and its level, the number of its frames on the stack. The folder the call
  starts at, the first level, is opened and at the end removed by its path, as natively. A folder of
  a deeper level is opened relative to the listing of the level above in the same call, without
  following a link, a link or a file found in the place of the folder is removed through the open
  parent and the listing is empty, which is what the native function does at that point, and every
  `unlink` and `rmdir` of an entry goes through the open folder of its level in the same call
  (`unlinkat`). A listing the page held open before is never taken, and where no listing of the call
  fits, the request ends with 501 instead of falling back to the path. A folder is listed through
  its descriptor, by `/proc/self/fd/<n>` on Linux, and `ReadDir::dir` shows that the listing reads
  the open folder, by its device and inode. Where `/proc` is missing, as on macOS, the folder is
  listed by its path and the request ends with 501 if that path no longer leads to the open folder.

A first correction, `b4a3307`, checked the path before every step instead and answered 501 where it
had changed. The independent check showed that a check of a path and its use are two steps, so that
a swap between them is not caught, and that the same correction answered `read_dir` on a link to a
file and on a dangling link with 501, where native Rust gives `NotADirectory` and `NotFound` that a
page can handle. Both are corrected: the steps of `remove_dir_all` act through open folders, and
`read_dir` on such a link gives the error of the system again. The binding of the next candidate,
`0be9066`, took as the parent of a step the newest open listing of the request whose path fitted,
also a listing the page had opened before the call. A page that kept a listing of `sub`, renamed
`sub` to `alt`, made a new `sub/x` and removed it, had `alt/x` removed instead, without an error. The
independent check found it in the code, case 31 of `files.rs` showed it, and the level and the call
of every listing now decide.

`RUSTERPRET_GATE`, which held analyses for the tests, now also holds every folder a page opens and
announces it as `folder <path>`, and while `remove_dir_all` runs, every removal as `unlink <path>` and
`rmdir <path>`. Two new tests hold `remove_dir_all("baum")` on a tree whose folder `baum/a` holds a
file and two folders with a file each, swap `baum/a` for a link, once to another folder of the site
and once to a folder outside it, and compare the entries and their times before and after. Each test
checks the state of the folders first and its answer last, and prints the events of the gate and
both states when a check fails:

- **Swapped before it is opened:** the call returns `Ok(())`, the link is removed, the target of
  the link and the folder that was moved away keep every entry and every time.
- **Swapped after it was opened,** at its first removal: on Linux the call returns
  `Err(NotADirectory)`, the folder that was open is emptied through its descriptor in its new place,
  the target of the link keeps every entry and every time, and the link stays, because the last
  step, `rmdir` of `baum/a` through `baum`, meets the link. On macOS the next folder below `baum/a`
  is listed by its path, which leads through the link now, so the request ends with 501 there: the
  target keeps every entry and every time, the folder that was open has lost exactly the entries
  removed through its descriptor before, and the link stays. Native Rust would go on through the
  descriptor. The test takes the expected answer from whether `/proc/self/fd` exists and whether a
  folder below `baum/a` was opened after the swap, and checks the rest on both systems alike.

Both are the results the code of the native function gives. A native run with a swap at the same
moment does not exist in the tests, because the native standard library cannot be held in the
middle of `remove_dir_all`. With the binding taken out, the second test found the target of the
link empty. Without a swap, the gate shows the folders `baum`, `baum/a`, `baum/a/tief` and
`baum/a/zwei` opened one after the other by their paths, the portable way.

**While the interface for programs is on, a page can no longer make or move a link.** Every border
of a page is checked at a path, and the path is then used. A page that makes links of its own could
time two requests so that a folder is swapped for such a link between the check and the use, and a
program that writes pages through the interface could reach outside the folder in that moment. So
with `--api` or `rusterpret mcp`, `symlink` and the rename of a link end with 501. A link the person
made stays and is checked whenever it is used. Without the interface the border is checked at every
use, not bound to an open folder: it protects against mistakes, not against a page that races its
own links.

The standard library is prepared with `--cfg miri` since 0.0.3, which led it on another way here.
The branches with `cfg(miri)` in `std/src/sys/fs` and `std/src/sys/pal` of the pinned standard
library were read for this version: `sys/fs` has the one of `remove_dir_all`, and `sys/pal/unix`
does not install the handler for a stack overflow, which a page does not see because the interpreter
ends a page at its own limit of the stack, and it marks `abort_internal` with `#[track_caller]`,
which no message shows. The other branches of the standard library and those of `core` and `alloc`
are open work.

What is shown by a run and what only by reading: the results above, the case of `DirEntry` and the
errors of `read_dir` on links are runs on Linux, also with the standard library of macOS interpreted
on Linux. That the steps of `remove_dir_all` leave no gap between a check and its use follows from
the calls the interpreter makes, which take the open folder, and was not attacked with a swap in the
middle of one host call. The way without `/proc` ran on Linux in a build made for this check, in
which the interpreter and the test looked for `/proc/self/fdX`: the late swap ended with 501 at
the folder `baum/a/zwei`, the targets kept every entry and time, and the moved folder had lost the
two entries removed through its descriptor. On a Mac the test of `c83b156`, which still expected
the answer of Linux, failed with 501 (see "Verification of 0.1.9").

### Where the paths of the new calls end

Every path a new call takes is resolved as in 0.1.6, also a path relative to an open folder:

- **A path that leads out** of the served folder, with `..`, as an absolute path or through a link,
  ends the request with 501 and names the path. This holds for the folder `read_dir` opens, for
  both paths of `fs::copy` and `fs::hard_link`, for `fs::set_permissions`, for `fs::canonicalize`
  and for the path of a new link.
- **A link that leads out** ends the request with 501 when a page reads it, with `fs::read_link`,
  `fs::symlink_metadata` or `DirEntry::metadata`. Native Rust would describe the link, but its text
  is a path outside the folder that the page could not use. A page can make a link only to a place
  inside the folder: a link whose target leads out is not made, and the request ends with 501 and
  names the target. A target that does not resolve yet, for example a file that will be written
  later, is allowed, and the border is checked again whenever the link is used. While the interface
  for programs is on, a page cannot make or move a link at all, see the section above.
- **`read_dir` lists names.** It gives every name of a folder, a link that leads out among them,
  because the name lies in the folder and native Rust gives it too. Reading what the link leads to
  ends with 501 as above.
- **While the interface for programs is on,** a listing that reaches a name the interface may not
  read, a name that starts with a dot or a link to such a name, ends the request with 501 and names
  the entry, as reading that file would. Leaving the entry out would be a result that native Rust
  does not give. When the server serves one file, the folder of that file cannot be listed, and
  `fs::canonicalize` gives only the path of that file. `getcwd` answers in every mode: the served
  folder is no file, and the operation `about` of the interface names it already.

The test of the borders asks 17 more paths that must end with 501, checks afterwards that the mode of
the file outside is unchanged and that no link, hard link or copy was made, and asks ten paths
inside that must answer. The test of the interface lists a folder with `.env` in it and asks for the
canonical path of `.env`, both 501, lists a visible folder, and with one served file lists the
folder of that file, which is 501 as well.

### A wait for a file lock has a limit

0.1.8 noted in its log when a request waited for a lock, and then waited as long as it took. A lock
that another program held for good kept a thread of the server for good, and a page that locked the
same file twice through two `File`s waited forever, as the native program would hang. Two questions
had to be decided: whether a wait counts against the limits of a request, and what the client sees
when a wait ends.

- **A wait counts no steps.** The budget of a page is counted in steps, calls and memory, and
  waiting is no work. Counting time as steps would make the answer of a page depend on the speed of
  another program.
- **A wait has a limit in time instead:** 30 seconds, or `--lock-limit` from 1 to 3600 seconds.
  The default is the default of a preparation, and below the 60 seconds after which common tools
  give up. A request that gets the lock before goes on as before.
- **The client sees a named error.** At the limit the request ends with 500 and
  `X-Rusterpret-Error: runtime`, as at the step limit. The message names the file and the limit,
  `the program waited 30 seconds for a lock of the file "…", the longest a request waits for one`,
  followed by the name of the option, and the log says
  `… gave up waiting for a file lock after 30 seconds`. A native program would
  still wait. A wait without an end is no answer a browser can show, and the limit ends it with a
  message that names it instead of a result.
- **A lock the page holds itself** through another `File` of the same file is answered with 501
  at once, with the message
  `a lock of the file "…", which the program holds through another descriptor, so that it waits forever in a single thread`.
  A second lock of a `Mutex` the page holds is answered in the same way. The interpreter knows which descriptors share a lock, so a lock taken again through a
  copy made with `try_clone` changes the lock it holds, as natively.

The standard library has no wait for a lock with a limit. A thread blocked in `flock` cannot be
woken without a signal, which the program cannot send without `unsafe`, and a thread left behind
would hold the descriptor until the lock is free. So the interpreter tries again, after 1 ms, then
after twice as long each time up to 16 ms. A request that waits may get a released lock up to 16 ms
later than a native program, and its wait does not show in `/proc/locks`, where a native waiter
appears. The test of two stores at the same time read `/proc/locks` on Linux in addition to the log
since 0.1.8, and now reads the log alone, as it always did on a Mac.

A new test holds a lock with a server started with `--lock-limit 1`: the request ends after one
second with 500 and the message, the log shows both lines, a request whose lock is released while it
waits answers 200, a page that locks one file twice answers 501 in less than a second, and a page
that locks a file and then its copy made with `try_clone` answers 200.

### 0.1.8 on a Mac

The agent "Rusterpret Debugger" checked 0.1.8 on 2026-12-03 on a MacBook of the owner, which printed
`Mac17,6` as its model, `Apple M5 Max` as its processor, 18 logical processors, 68,719,476,736 bytes
(64 GiB) of memory and macOS 27.0.1 (build `26A434`) on `arm64`. It ran on its battery, at 100
percent, and the load average of the last minute was between 2.94 and 3.54 at the four readings
before and after the steps. Every time below is a single observation on that machine and no
measurement, so none of them is in [`BENCHMARKS.md`](BENCHMARKS.md).

First, from 10:31 to 10:39, the candidate `6d79c1b`, whose code is the code of 0.1.8:
`git diff 6d79c1b v0.1.8 -- src tests` is empty, and the tag adds the version number and two lines
of `measure.py`, the early check of the port described under "Verification of 0.1.8".

- **The tests:** `cargo test` ended with exit code 0: 80 passed, none failed, the benchmark and
  the measurement `endurance` ignored, in 110.94 seconds. The two tests that failed with 0.1.7 on
  this MacBook passed.
- **The spelling of an address:** in the test of the list of pages all 19 addresses that must
  answer 404 did, among them `/UP` and `/UP.RS` for the file `UP.RS`, `/HELLO`, `/sub/PAGE`,
  `/a/SELF/x.txt` through a link and `/2024/PLAIN.txt`. `/Hello`, `/2024/plain.txt` and
  `/a/self/x.txt` answered 200. The name `cafe\u{301}.txt`, with the accent as a character of its
  own as the folder holds it, answered 200 as `/cafe%CC%81.txt` and 404 as `/caf%C3%A9.txt`, with
  the accent in one character. So the check of 0.1.8 holds on the file system of this Mac, which
  does not tell upper from lower case.
- **Two stores at the same time:** the log of the server showed two lines
  `/vorgaenge waits for a file lock` before the two answers `303` for A-101 and A-103. Both cases
  were there after the restart, the form for A-102 was answered with 500 while the folder was
  read-only, and with 303 once it was writable again. The Mac has no `/proc/locks`, so the test saw
  the wait in the log alone.
- **`measure.py` of the candidate with a port in use:** the agent held the port with a server of its
  own. `install --runs 1` ended with exit code 1 and the message that the port is taken, but only
  after 325 seconds: 300 seconds of waiting for a load below 0.9 (the load was 3.11 at the start and
  3.58 at the end of the wait), then rustup, the toolchain and the build. This is the finding of the
  check of 0.1.8 on Linux again, which the tag corrects.
- **`measure.py` with a free port:** `install --runs 1 --load 50 --starts 1 --calls 1 --changes 1`
  printed its wait, waited 0 seconds at a load of 3.27 and ended with exit code 0. All nine answers
  were checked and were 200. `report` ended with exit code 0, and its table of waits, one wait that
  reached the threshold, agrees with `waits.tsv`.
- **A side effect:** before the tests the agent ran `rustup toolchain list` in the checkout. After
  it the pinned toolchain was in `~/.rustup` of the account on the Mac, installed at 10:32, because
  rustup installs the toolchain that a `rust-toolchain.toml` names when a command of it runs in that
  folder. The tests themselves ran with a private copy of the toolchain.

Then, from 10:45 to 10:51, the published version, the tag `v0.1.8` (`29df9ba`, which points to the
commit `b1f996b`):

- **The installer of the README,** downloaded from the tag on GitHub and identical byte for byte
  with `install.sh` of the tag, run with `/bin/zsh -f` under `env -i` with an empty `HOME`,
  `RUSTUP_HOME` and `CARGO_HOME` inside it, `PATH=/usr/bin:/bin:/usr/sbin:/sbin`, `SHELL=/bin/zsh`
  and a `TMPDIR` of its own: it installed rustup, the toolchain and `rusterpret` 0.1.8, the build
  in 9.53 seconds, and ended with exit code 0 and `Rusterpret 0.1.8 is installed.` after 27.74
  seconds. rustup said that `HOME` is not the home folder of the user and went on, as on Linux.
- **The first page:** `rusterpret serve hello.rs` printed its address 7.52 seconds after the start,
  with the preparation of the standard library, and answered `42` with 200 after 7.67 seconds.
  After `6 * 7` was changed to `6 * 8`, the same address answered `48` with 200 from the same
  process, which held the same port.
- **The tests of the tag:** `cargo test` in a clean clone ended with exit code 0: 80 passed, none
  failed, two ignored, in 112.97 seconds.
- **The early check of the port:** with the port held by a server of the agent, `measure.py` with
  the phase `install` ended with exit code 1 and the message that names the port, after 0.25
  seconds, and after 0.20 seconds in a second run, both times before the wait for a quiet machine
  and before anything was installed. Its results folder held only `log.txt` with that message. The
  first driver of this step also expected the private home folder to stay empty, which failed
  because the Python of macOS writes a cache there. That was a fault of the driver, and the second
  run checked what the step asks for.

Still open on a Mac: the benchmark against 0.1.7 on a quiet Mac, which the owner frees for it, and the
owner's own repetition of the steps under "Checking a Mac by hand" in `CONTRIBUTING.md`.

### Tests

84 tests, four more than in 0.1.8:

- `the_working_folder_of_a_page_is_the_served_folder_also_beyond_512_bytes` serves a folder whose
  path has more than 512 bytes and compares `current_dir` and `path::absolute` with its canonical
  path.
- `a_file_lock_ends_a_request_at_its_limit_and_a_lock_the_page_holds_itself_is_reported`,
  `remove_dir_all_removes_only_the_link_when_a_folder_is_swapped_for_one_before_it_is_opened` and
  `remove_dir_all_works_on_in_the_open_folder_when_it_is_swapped_for_a_link_after_it_was_opened`
  are described above.

Five tests check more: `files_answer_like_native_rust` with 32 cases instead of 22,
`a_page_reaches_files_only_inside_its_folder` with the new calls at the border and a listing that
gives what the test lists itself instead of 501, `a_page_reaches_no_hidden_file_while_the_interface_is_on`
with listings, canonical paths, a link a page may not make, a link of the person it may not move
but may read, and a file it may move, `command_line_rejects_bad_invocations` with three wrong
uses of `--lock-limit`, and `rust_outside_the_scope_is_reported` with
`std::env::set_current_dir` instead of `fs::read_dir` as the call that is not supported. One checks
less: `cases_stored_at_the_same_time_survive_a_restart_and_a_failed_write` sees the wait in the log
alone, without `/proc/locks`.

One page of the review of 0.1.3 answers like the native program for one more input:
`pages/d05-runtime-services.rs` asks `std::env::current_dir().is_ok()`, which 0.1.8 answered with
501 and 0.1.9 answers with `true`, as natively. The number of its differing inputs in
`Review::DIFFERENT` went down from 9 to 8 because 0.1.9 gets this input right, not because a check
was loosened. The regular test runs every seventeenth page of the review; the deep run of
`testctl.py full` found the changed number.

### Measured

The numbers were measured on the Linux test machine with `measure.py`, three runs each, except the
phase `pause` with 15 starts per line and the phase `pages` with one run per version, on
2026-12-03 between 12:32 and 13:01, after the same start of the machine as the numbers of 0.1.1 to
0.1.8, on the commit `1e71aea`. The benchmark, the first starts and the phases `pause` and `pages`
ran in turn against `rusterpret` 0.1.8 as installed from crates.io. For the four ways of the
interface and for a fresh installation the numbers of 0.1.8 are those of its own section, measured
two days before. The measurement `endurance` and the phases `written` and `long` were not run: the
preparation and the analysis processes did not change, and `written` and `long` were not run for
0.1.8 either. Other processes used 0.03 to 0.17 processors during every run that
counts them. The numbers are in [`BENCHMARKS.md`](BENCHMARKS.md) with their method.

- **A fresh installation on Linux** takes 42 to 45 seconds of one-time setup, against 39 to 43 for
  0.1.8, which depends on the network. After it, the first request after a start of the server
  takes 30.0 to 30.4 ms for `examples/calculator.rs` and 47.3 to 48.4 ms for the page and module of
  `examples/vorgaenge`, an unchanged request 0.28 to 0.29 ms and 0.50 to 0.51 ms, and the first
  request after a change 6.2 to 6.4 ms and 22.2 to 22.4 ms, counted from the end of the save, with a
  client in Python.
- **Pages answer as fast as in 0.1.8.** The requests of the benchmark, the start, `fib(27)`, the
  step limit and storing a case take as long as in 0.1.8, with 190.1 to 191.8 million steps per
  second against 188.6 to 192.0 million. Ten of the eleven ordinary pages overlap, all with the same
  steps except `system.rs`, whose `HashMap` starts from random bytes. `collections.rs` lay higher in
  every run of the benchmark, 1.062 to 1.105 ms against 1.036 to 1.051 ms; side by side both
  versions took the same time.
- **The candidate `703bb68` was slower, and the cause is corrected.** On it `fib(27)` took 35.0 to
  35.5 ms against 33.3 to 34.3 ms for 0.1.8, and the step limit came 2.7 to 7.2 percent later. Side
  by side, with both versions built in the same way, `fib(27)` took 35.2 to 35.4 ms against 31.4 to
  32.3 ms, 35.1 to 35.5 ms with `#[inline(never)]` on the function that answers calls of the system,
  and 31.4 to 31.8 ms once `Fault::Waited` had one field instead of two. `Fault` kept its 32 bytes,
  but with two fields the compiler kept the kind of the error in a niche of an 8-byte field instead
  of a tag of its own, and every instruction checks it. On `1e71aea` `fib(27)` takes 33.33 to 33.60
  ms against 33.28 to 33.85 ms.
- **The four ways of the interface** take as long as in the section of 0.1.8 or less: 14 of the 16
  medians overlap, two lie lower.
- **The program is 4.2 percent larger:** 1,424,224 bytes instead of 1,366,728, and 1,424,248
  bytes with the check of the layout of `Fault` that the final code adds. The first start
  with an empty cache folder takes 13.98 to 14.73 s until the address is printed, against 14.10 to
  14.60 s.

### Verification of 0.1.9

- 84 tests in `tests/acceptance.rs`, all on Linux. 83 of them start the real program and talk to
  it over HTTP or over its standard input, one keeps the six languages and the installer in step.
  The tests that changed for 0.1.9 ran with the standard library of macOS interpreted on Linux as
  well.
- Every new case was run against the candidate it corrects: case 29 of `files.rs` fails on
  `8d5a0c0` with the finding of the independent check, case 30 on `b4a3307`, case 31 on `0be9066`,
  and the test of a folder swapped after it was opened finds the target of the link empty when the
  binding is taken out. Taking `fstatat`, `fclonefileat`, `fcopyfile`, `readdir64`, `copy_file_range`
  or `sendfile64` out of the table of calls makes `files.rs` end with 501 at the case that needs it.
  A variant of `Fault` with two fields fails to compile.
- Independent checks by the agent "Rusterpret Debugger" over real HTTP on the Linux machine, with a
  build of its own and an empty cache folder for every server:
  - `8d5a0c0`: not passed. Cases 22 to 29 of `files.rs` equal the native program byte for byte,
    with 168 entries of `stat`, 7 targets of links and 140 hashes; all 25 paths out of the folder
    end with 501 and change nothing outside; hidden entries with `--api` and a single served file
    behave as described; the limit of a lock ends after 2.001 s with 500 and both lines of the log,
    a lock released before answers 200 after 0.403 s, the lock held twice answers 501 after 1.2 ms,
    and no descriptor and no lock is left. Not passed: `DirEntry::metadata` after the folder was
    renamed (see "A folder that changes while it is open").
  - `b4a3307`: not passed. The case of `DirEntry` equals the native program. `read_dir` on a link to
    a file and on a dangling link ended with 501 where `8d5a0c0` had answered as natively, and the
    last step of `remove_dir_all` used a path that was only checked.
  - `0be9066`: case 30 and the rules for links with and without `--api` passed, as did the 25 paths
    out of the folder, the limit of a lock, the storage example and the addresses. In the code the
    agent found that a step of `remove_dir_all` could take a listing the page had opened before.
  - `9ec5b14`: passed. Case 31 in all four forms, two calls one after the other with a listing
    open, a first call that failed with `PermissionDenied` and a second that removed the right tree,
    case 30, the rules for links and the 25 paths out of the folder. In the code the agent asked
    for the mark of a call to be unique across calls, which `703bb68` does.
  - `c83b156`, the code of the release: passed. 44 answers of `files.rs` with the inputs 0 to 31 and
    of the agent's own pages for `DirEntry`, for listings held open and for `remove_dir_all`, all
    200 and equal byte for byte to the native programs; the limit of a lock after 2.001 s with 500,
    its body and the three lines the log wrote for that request equal byte for byte to those of
    `9ec5b14`, a lock released before answered with 200 after 0.402 s, the lock held twice with 501
    after 1.2 ms, and afterwards the same descriptors as before and no lock left; the 25 paths out
    of the folder with 501 and nothing changed outside; links made and moved with and without
    `--api`; hidden entries and a single served file; the storage example with two forms that
    waited, a restart and a failed write; 19 addresses in another spelling with 404; and the test of
    the documents. Read in the code and the build only: the mark of a call taken from older
    listings, and the layout of `Fault`.
- The agent "Rusterpret Debugger" checked `c83b156` on the MacBook with Apple M5 Max on 2026-12-03
  between 13:28 and 13:36, on battery. `cargo test`: 83 passed, 1 failed, 2 ignored. The test that
  failed was the one of a folder swapped after it was opened, which expected the answer of Linux;
  the Mac answered 501 at the folder `baum/a/tief`, as its code says, and the test stopped before it
  checked the folders. The test is changed for that (see "A folder that changes while it is open").
  Ten comparisons of `files.rs` with the inputs 22 to 31 over HTTP, each with a server of its own,
  gave the same bytes as the native program on the Mac and the same files, names, kinds, modes,
  contents, hard links and targets of links. A lock held by another process ended the request after
  2.008 s with 500, `X-Rusterpret-Error: runtime` and the message; a lock released while the request
  waited answered 200; the lock held twice answered 501 after 1.1 ms; shared locks and a copy made
  with `try_clone` answered 200. Both lines of the log were there.
- `uv run --no-project testctl.py full` passed on an isolated copy of commit `e036d9f`, whose code
  is the published code, with `RUSTERPRET_REFERENCE` set. Executed: format and lint of the program
  and of the fuzz package, the 84 tests, the same tests with the standard library of macOS
  interpreted on Linux (83 passed, one left out with its reason), the check with the official
  TypeScript client for MCP (33 checks over each transport), the deep random run with the new seed
  1796302578 and 20,000 rounds, which runs every page of the review of 0.1.3, three minutes of
  fuzzing for each of the four targets (nothing found in that budget) and `cargo package`. Taken
  over from an earlier run: nothing. Skipped: Miri and Loom, because the script found no `unsafe`,
  no atomics and no `UnsafeCell` in `src/`. Incomplete: nothing. No schedule is set up, and the run
  says so. A first run of `full` on `c83b156` had found the changed number of the review page
  `d05-runtime-services.rs` described under "Tests".
- The changed test of a folder swapped after it was opened, in `e036d9f`, was not run on a Mac: the
  Mac was offline when 0.1.9 was published. Its check there is the first item of the next version.
- The measurements ran with `measure.py` on `1e71aea`, as described above.
- Every command of the table "What was actually run" in the README was run on the final code and
  gave the result the table names, also the form sent through the HTTP API, which no script of the
  table covers and which was run by hand. One line was not repeated: opening a page in a browser,
  because the browser of that machine may not open local addresses.

### Publication of 0.1.9

Published on 2026-12-03: the commit `75cfd9b` with the tag `v0.1.9` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.9 on crates.io. Everything was pushed and published from the Linux machine. The Mac was offline at that time, so the changed test of a late swap did not run there before the publication (see "Verification of 0.1.9").

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.9 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 9.3 seconds, the build 7.7 seconds. The first start of the installed command took 17.2 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. It also served `examples/vorgaenge/` from a fresh clone: A-101 and A-103 for `/vorgaenge?status=offen`. The installed command has 1,422,912 bytes, 1,336 fewer than the build in the checkout. That was not looked into.
- The new calls with the installed command: a page in a new folder copied a file, listed its folder and asked for its working folder, and answered `5 ["a.txt", "b.txt"] true`. Started with `--lock-limit 1`, a page whose lock another process held answered after 1.04 seconds with 500, `X-Rusterpret-Error: runtime` and `the program waited 1 second for a lock of the file "daten/sperre"`, the log showed `/warten waits for a file lock` and `/warten gave up waiting for a file lock after 1 second`, and once the lock was released the same page answered `gesperrt`.
- An update: the same line, run for a directory that held `rusterpret` 0.1.8, replaced it with 0.1.9 in 8.1 seconds. The first start after it prepared the standard library again and printed its address after 14.9 seconds, and it served `hello.rs` with `42`. The folder of 0.1.8 stayed in the cache folder next to the new one, with 101 MB and 101 MB.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.9. 30.4 seconds in total, 7.8 seconds for the build. The installer of rustup reported again that the home directory was not the one of the user, and went on. A new bash in that home directory found `rusterpret`, whose first start took 14.4 seconds, and `hello.rs` answered `42`, then `48`.
- A fresh clone of the repository, at `75cfd9b` with the tag `v0.1.9`, passed `cargo test` with 84 tests.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine.

### Not supported yet in 0.1.9

Everything listed for 0.1.8 still applies, except "0.1.8 is not checked on a Mac yet", which the
check of 0.1.8 above answers. In addition:

- **The final tests of 0.1.9 have not run on a Mac.** The agent "Rusterpret Debugger" checked
  `c83b156`, whose program code is the code of 0.1.9, on the MacBook with Apple M5 Max: 83 tests passed, 1
  failed and 2 were ignored, and the test that failed expected an answer that holds on Linux only.
  The changed test of `e036d9f` has not run on a Mac, which was offline when 0.1.9 was published.
  What happens to the files after a folder is swapped late on macOS is shown in the code and by the
  way without `/proc` run on Linux, not by a run on a Mac.
- **Changing the working folder and the times of a file:** `std::env::set_current_dir` (`chdir`),
  `File::set_modified` and `File::set_times` (`futimens`) are answered with 501.
- **`copy_file_range` and `sendfile` with positions of their own** are answered with 501. The
  standard library never passes them.
- **`fs::copy` on macOS copies no extended attributes and no access control lists.** A page cannot
  read them with the standard library.
- **A wait for a lock** may get a released lock up to 16 ms later than a native program.
- **The border is checked at a path, then the path is used.** Without the interface for
  programs, a page that makes its own links and times two requests against each other could swap
  a folder for such a link between the check and the use. With the interface on, a page can make
  and move no links. `remove_dir_all` and `DirEntry` work through open folders and are not
  affected.
- **On macOS `remove_dir_all` answers a folder swapped after it was opened with 501,** where native
  Rust goes on removing through the descriptor. A folder is listed by its path there, because there
  is no `/proc/self/fd`, and a listing whose path no longer leads to the open folder ends with 501.
  Nothing is removed in the wrong place.
- **A file without an extension takes the address of a page of the same name.** A test of this
  version wrote its data into a file `doppelt` next to the page `doppelt.rs`, and from then on
  `/doppelt` delivered the empty file instead of running the page. Which of the two answers is a
  decision still to be made.

### Mistakes and what they taught in 0.1.9

- **A comparison without a change between two calls.** `files.rs` compared every new call with
  native Rust, but no case renamed or replaced a folder between listing it and asking an entry, and
  the first candidate kept a path where the library keeps a descriptor. The independent check found
  it. Rule: where native Rust holds a descriptor, a case changes what the path names between two
  calls and compares the result.
- **Reading the library without the flags it is prepared with.** The plan for `fs::remove_dir_all`
  came from the code of the library for Linux, which takes `openat` and `unlinkat`. The library is
  prepared for interpretation with `--cfg miri`, and with it the function takes the portable way,
  which is not protected against a swapped folder. The first candidate announced the function as
  working because the test without a change passed. Rule: a path through the standard library is
  read with the `cfg` of the preparation, `miri` included, a call is shown to be reached by taking
  it out of the table and seeing the test end with 501, and where the way differs from the native
  one, a test disturbs it where the two ways differ.
- **A check at a path where native Rust binds to an open folder.** The correction `b4a3307` made
  sure before every step of `remove_dir_all` that the path still led to the open folder, and then
  used the path. A check and a use are two steps, and a folder swapped between them is not seen. The
  independent check found it by reading the code. Rule: where native Rust works relative to an open
  folder, the interpreter calls the system relative to an open folder too, and a check of a path is
  only the answer where no such call exists, with 501 when it fails.
- **A handle taken by its path.** The first binding of `remove_dir_all` looked for the open folder of
  a step by the path of the step, and found a folder the page had opened earlier under that path.
  Rule: an open folder that stands in for a step of the library belongs to that call of the library,
  and it is found by the call and its level, never by a path alone.
- **An expectation of Linux in a test for both systems.** The test of a folder swapped after it was
  opened expected the answer of Linux, where the interpreter lists a folder through `/proc`. On a
  Mac it lists by path and answers 501, as the code says, and the test failed on its check of the
  answer before it checked the folders, so the run on the Mac showed neither that nothing was
  removed in the wrong place nor the contrary. Rule: a test that touches a way that differs between
  the systems derives its expectation from what it sees, checks the state before the answer, and
  prints the state when it fails.
- **A correction of an error path checked only against its own case.** `b4a3307` answered a
  failed `opendir` on a link with 501, for the swap it was written for, and also for a link to a
  file and a dangling link that never changed, where native Rust gives an error a page handles.
  `8d5a0c0` had answered both right. Rule: a change of an error path runs the cases of that error
  that have nothing to do with the change, before the case it was written for.
- **A field in a variant of an error that slowed every instruction.** `Fault::Waited(String, u64)`
  kept the size of the error of an instruction, but changed where the compiler keeps its kind, and
  `fib(27)` took 9 to 13 percent longer side by side, 2 to 7 percent in the benchmark. The benchmark
  against the previous version showed it, a comparison of programs built in the same way narrowed
  it down to the change of `Fault`, and `offset_of!` showed the moved field. Rule: what every
  instruction returns keeps its layout, `Fault::LAID_OUT` checks it when the program is compiled,
  and a slower line of the benchmark is followed to its cause before the release.
- **Test data at the address of its own page.** A page of a test wrote its data into a file with
  the name of the page and no extension, and the next request got that file instead of the page.
  Rule: the data of a page in a test have an extension or live in a folder of their own.

## 0.1.8 (2026-12-01)

0.1.8 changes what the check of 0.1.7 on a Mac found. An address now finds a file only in the
spelling its folder holds, so that on the file system of a Mac, which does not tell upper from
lower case, `/UP` should no longer reach the page `UP.RS`, and the list of pages and the answers
should agree there as they do on Linux. A request that finds a file lock held says so in the log of
the server, so the test of two stores at the same time sees the wait in the log and needs
`/proc/locks` of Linux no longer. Both are checked on Linux; on a Mac they are not checked yet.
`measure.py` says what it waits for and how long it waited, takes the threshold of the load as an
option, checks the port before it starts a server and shows why a server ended. This section also
records what the agent "Rusterpret Debugger" found when it checked 0.1.7 on a MacBook with Apple
M5 Max. The operations of the interface for programs are unchanged. 0.1.8 was developed and tested
on Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### An address in its exact spelling

On the Mac the test of the list of pages got 400 instead of 404 for `/UP`. The server looked for
`UP.rs`, the file system of the Mac found `UP.RS`, and the server prepared it, although the list
of pages names that file without an address, because `.RS` is not the extension of a page. In the
same way `/INDEX` would have found `index.rs`, `/sub/PAGE` the page `sub/page.rs`, and an
address with an accented letter in the other of its two forms the file with the first. The source
of a page was never delivered.

Now every part of an address has to be spelled as the folder holds it:

- The server compares the canonical path of the file it found with the address. Where they are the
  same, nothing more is read. On macOS that is enough: `realpath` replaces every part that is not a
  link by the name the file system keeps, which it asks with `getattrlist` (in Apple's source of
  the C library, `stdlib/FreeBSD/realpath.c`, with the comment that this "matters on
  case-insensitive filesystems").
- On Linux `realpath` keeps the spelling of the request, so a folder that does not tell upper from
  lower case would not show the difference. For every part of the address the server asks whether
  the name with upper and lower case letters swapped exists. On an ordinary file system of Linux it
  does not, and nothing more is read.
- Where the canonical path differs, because a link lies on the way or the spelling is another, and
  where the swapped name exists or the name has no letter, the server reads the folders on the way
  and accepts the address only if every part is one of their entries, byte for byte.
- The redirect from `/blog` to `/blog/` needs the exact spelling of the folder too.

The list of pages takes its addresses through the same function, so it and the answers cannot
differ. What this costs was measured on Linux with 0.1.7 and 0.1.8 side by side, 2,000 requests
per address in turn, twice (`research/2026-12-01-spelling`, and `BENCHMARKS.md`): at most 10 µs
more for a page or a file, 13 to 14 µs more for a file through a link, and 0.32 to 0.33 ms more
for a page reached through a link to a folder of 1,000 files, which is read on the way. Reading a
folder at every request would have cost 10 µs for 14 entries and 240 µs for 1,000 in the median
(`folders.rs` there), so it is read only where the canonical path cannot show the spelling.

On Linux the difference cannot be shown: the test passes with 0.1.7 too. A folder that does not
tell upper from lower case could not be made on the Linux machine, which refuses unprivileged
namespaces and FUSE to its runner. Only a check on a Mac can show it, and "Verification of 0.1.8"
says how far that check has come.

### A request that waits for a file lock

A page locks a file with `File::lock`. When another request or another program holds the lock,
the server now tries once without waiting, writes `/vorgaenge waits for a file lock` (with the
address of the request) to its log, and then waits as before. The page sees no difference: the
attempt that does not wait changes nothing when it fails, and the page goes on when it holds the
lock. The log shows why a request does not answer, which was invisible before, because a lock has
no time limit.

The test of two stores at the same time used to read `/proc/locks` to see that both requests wait
for the lock the test holds. macOS has no `/proc`, so the test failed there. It now waits for two
such lines of the log on every system, then checks that no answer has arrived and nothing is
stored, and reads `/proc/locks` in addition where it exists. Run against 0.1.7, which writes no such
line, the test fails after 60 seconds with "the server never logged
`/vorgaenge waits for a file lock`".

### `measure.py` says what it waits for

On the Mac the phase `install` waited 5 minutes before its first run and a minute before each
further one without printing anything, because the load average of a Mac in use is often above
0.9, and a server that ended before its address gave no reason. Now:

- Before every wait for a quiet machine a line names the purpose, the threshold, the load and the
  longest wait, and after it a line says how long it waited and whether the threshold was reached.
  `--load` sets the threshold, 0.9 by default.
- Every wait is a line of `waits.tsv` in the results folder, and the phase `report` shows a table
  of the waits and every one that did not reach the threshold.
- The port is checked before the first phase and again before every server starts. A port in use
  ends the measurement with a message that names it.
- A server that ends before it prints its address is reported with its exit code and the last 20
  lines of its standard output and of its standard error.

### 0.1.7 on a Mac

The agent "Rusterpret Debugger" checked 0.1.7 on 2026-12-01 on a MacBook with Apple M5 Max,
18 logical processors, 64 GiB of memory and macOS 27.0.1, on mains power, under shared load: in
49 readings, one a minute from 17:09 to 17:57, while the candidate was checked, the load average of
the last minute was between 2.83 and 7.29, never below the threshold of 0.9 of `measure.py`. The
owner ran `cargo test` of a candidate of 0.1.7 on a Mac of the owner with Apple
Silicon, with the result named in the changelog of 0.1.7.

- **The installer of the README**, from the tag `v0.1.7` on GitHub, in an empty home folder with
  only `HOME`, `PATH` and `SHELL`: it installed rustup, the toolchain and `rusterpret` 0.1.7 in
  142.36 seconds and ended with `Rusterpret 0.1.7 is installed.` The first start took 8.55 seconds
  until the address. `hello.rs` answered `42`, and `48` after `6 * 7` was changed to `6 * 8`, from
  the same process, without a restart.
- **The tests of the tag `v0.1.7`:** 80 run, 78 passed, 2 failed, 2 ignored. The two failures are
  those this version addresses: `/proc/locks` and `/UP`. The test of the documents passed.
- **The storage example** on the candidate `9396fd0`, whose code is that of 0.1.7: two forms for
  A-101 one after the other both answered `303` with `Location: /vorgaenge?erledigt=A-101`, the
  file held `A-101` once, A-101 was done after a stop with SIGINT and a new start, and with the
  folder read-only the form for A-102 answered 500 with `Permission denied (os error 13)` while the
  file and the list stayed as they were. Two requests at the same lock were not tried there.
- **Three fresh installations measured** with the phase `install` on the same candidate: 13,299
  answers, all checked and all 200. The numbers are in [`BENCHMARKS.md`](BENCHMARKS.md).
- **0.1.6 does not run most pages on a Mac.** In all nine attempts of the benchmark against 0.1.6
  its server answered the test program `system.rs` with 501, because 0.1.6 does not answer
  `CCRandomGenerateBytes`, which the standard library of macOS calls for the keys of every
  `HashMap` with `RandomState`. 0.1.7 answers it, and its benchmark ran through. So the benchmark
  of 0.1.7 against 0.1.6 could not be compared on the Mac. The next comparison there is 0.1.8
  against 0.1.7, on a quiet Mac.

### Tests

80 tests, as in 0.1.7. Two of them check more:

- `pages_lists_what_answers_and_follows_no_link_to_a_folder` has three more files, `Hello.rs`,
  `cafe\u{301}.txt` with the accent as a character of its own, and `2024/plain.txt`, and asks 17 more
  addresses that must answer 404 because they spell a file or folder otherwise than the folder
  holds it, among them `/up`, `/hello`, `/readme`, `/SUB/page`, `/sub/PAGE`, `/SUB`,
  `/a/SELF/x.txt` through a link and `/caf%C3%A9.txt` with the accent in one character. `/Hello`,
  `/cafe%CC%81.txt`, `/2024/plain.txt` and `/a/self/x.txt` through a link must answer. On Linux the
  test passes with 0.1.7 too, because the file system there tells upper from lower case.
- `cases_stored_at_the_same_time_survive_a_restart_and_a_failed_write` waits for two lines
  `/vorgaenge waits for a file lock` in the log before it releases the lock, and reads
  `/proc/locks` only where it exists.
- The new parts of `measure.py` ran once in a trial on Linux: a port held by another program, a
  server started for a file that does not exist, and waits with a threshold of 100 and of 0.01.
  The agent "Rusterpret Debugger" ran them again on its own (see "Verification of 0.1.8").

### Measured

The numbers were measured on the Linux test machine with `measure.py`, three runs each, except the
phase `pause` with 15 starts per line and the phase `pages` with one run per version, on
2026-12-01 between 23:01 and 23:58, after the same start of the machine as the numbers of 0.1.1 to
0.1.7. The benchmark, the first starts and the phases `pause` and `pages` ran in turn against
`rusterpret` 0.1.7 as installed from crates.io. For the four ways of the interface and for the
measurement `endurance` the numbers of 0.1.7 are those of its own section, measured eight hours
before. Other processes used 0.03 to 0.06 processors during every run that counts them. The cost of
the check of the spelling was measured afterwards with a program of its own, 0.1.7 and 0.1.8 side
by side. The numbers are in [`BENCHMARKS.md`](BENCHMARKS.md) with their method.

- **A fresh installation on Linux** takes 39 to 43 seconds of one-time setup, against 41 to 44 for
  0.1.7, which depends on the network. After it, the first request after a start of the server
  takes 29.3 to 30.1 ms for `examples/calculator.rs` and 47.1 to 47.5 ms for the page and module of
  `examples/vorgaenge`, an unchanged request 0.28 to 0.29 ms and 0.39 to 0.51 ms, and the first
  request after a change 5.9 to 6.3 ms and 22.2 to 22.6 ms, counted from the end of the save, with
  a client in Python.
- **Pages answer as fast as in 0.1.7.** The requests of the benchmark, the start, `fib(27)`, the
  step limit and storing a case take as long as in 0.1.7, except one line named below. The
  preparations of `endurance`, measured eight hours apart, take as long or up to 1.7 percent
  longer, and the memory is the same. `math.rs` and `integers.rs` were 1.5 to 4.5 percent faster in
  every run, with the same steps.
- **The check of the spelling costs at most 0.010 ms** for a page or a file, 0.013 to 0.014 ms
  for a file through a link, and 0.32 to 0.33 ms for a page through a link to a folder of 1,000
  files. The list of the storage example lay 0.02 to 0.03 ms higher in every run of the benchmark;
  side by side it took as long as in 0.1.7.
- **MCP over standard input** took 0.102 to 0.107 ms for an unchanged small page, against 0.085 to
  0.089 ms in the section of 0.1.7, measured eight hours before. Side by side the two versions took
  the same time.
- **The program is 0.5 percent larger:** 1,366,728 bytes instead of 1,359,824. The first start
  with an empty cache folder takes 14.60 to 14.80 s until the address is printed, 0.0 to 0.4 s
  more than 0.1.7 in each pair.

### Verification of 0.1.8

- 80 tests in `tests/acceptance.rs`, all on Linux. 79 of them start the real program and talk to
  it over HTTP or over its standard input, one keeps the six languages and the installer in step.
- The two changed tests ran against 0.1.7 too: the test of the store fails there after 60 seconds,
  because 0.1.7 writes no line when a request waits for a lock, and the test of the list of pages
  passes there, because the file system of the Linux machine tells upper from lower case.
- `uv run --no-project testctl.py full` passed on an isolated copy of commit `39cb19e`, whose code
  is the published code, with `RUSTERPRET_REFERENCE` set. Executed: format and lint of the program
  and of the fuzz package, the 80 tests, the same tests with the standard library of macOS
  interpreted on Linux (79 passed, one left out with its reason), the check with the official
  TypeScript client for MCP (33 checks over each transport), the deep random run with the new seed
  1796166105 and 20,000 rounds, three minutes of fuzzing for each of the four targets (nothing found
  in that budget) and `cargo package`. Taken over from an earlier run: nothing. Skipped: Miri and
  Loom, because the script found no `unsafe`, no atomics and no `UnsafeCell` in `src/`. Incomplete:
  nothing. No schedule is set up, and the run says so.
- An independent check by the agent "Rusterpret Debugger" over real HTTP on the Linux machine,
  with a build of its own of `39cb19e`, whose code is the published code, and an empty cache folder
  for every server: the first page of the README, `42` and `48` from the same process; two forms
  for the store sent while the agent held the lock itself, which logged two lines
  `/vorgaenge waits for a file lock`, sent no byte before the lock was released, then answered
  `303` and stored both cases once, and a third form that added nothing; eight addresses in another
  spelling of a file, a folder or a link, all 404, the right spellings and the links answered, and
  every address of `pages` answered; and the three new parts of `measure.py`: a taken port, a
  server that ends before its address, and a threshold of the load with its report. All six points
  passed. One finding: a taken port was reported only after five minutes and 28 seconds, after the wait for a
  quiet machine, the toolchain and the build, because the port was checked before every server
  only. `measure.py` checks it before the first phase now and stops at once; no code of the program
  changed for it. The first start of a fresh installation of `39cb19e` with an empty cache folder
  took 14.90 s there until the address, 14.89 s of it the preparation of the standard library.
- Not checked on a Mac yet: `cargo test` and the new parts of `measure.py` of the candidate
  `c524216`, which is `6d79c1b` with the earlier check of the port, are to be run there by the
  agent "Rusterpret Debugger" once the owner frees the Mac. On Linux the test of the list of pages
  passes with 0.1.7 too, so whether `/UP` answers 404 on a Mac now is not shown by any run yet.
- The measurements ran with `measure.py` on the code that is published, as described above.
- Every command of the table "What was actually run" in the README was run on the final code, with
  the packaged crate installed outside the checkout, and gave the result the table names. The first
  start of the installed command took 15.9 s there, while `testctl.py full` ran beside it. One line
  was not repeated: opening a page in a browser, because the browser of that machine may not open
  local addresses.
- Not run: anything on Windows, a real browser, an assistant product connected to the MCP server,
  the phases `written` and `long` of `measure.py`, a measurement of several hours, more than four
  clients at once, a folder on Linux that does not tell upper from lower case, and the benchmark on
  a quiet Mac.

### Publication of 0.1.8

Published on 2026-12-02: the commit `b1f996b` with the tag `v0.1.8` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.8 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.8 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 10.2 seconds, the build 8.7 seconds. The first start of the installed command took 17.5 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. It also served `examples/vorgaenge/` from a fresh clone: A-101 and A-103 for `/vorgaenge?status=offen`. The installed command has 1,366,816 bytes, 88 more than the build in the checkout. That was not looked into.
- Storing with the installed command, on a copy of `examples/ablage/` from the fresh clone: while the check held the lock of the store itself, two forms for A-101 and A-103 were sent. The log of the server showed two lines `/vorgaenge waits for a file lock`, and no answer came before the lock was released. Then both were answered with `303 See Other` and their `Location`, and both cases were stored once. A third form for A-101 was answered with `303` and added nothing.
- The official TypeScript client for MCP, with the installed command on a copy of `examples/site`: eleven tools, three prompts, the files of the folder as resources, and `42` from the tool `run` for `/double` with `x=21`; with a port, the same, and `42` from `curl` while the client was connected.
- An update: the same line, run for a directory that held `rusterpret` 0.1.7, replaced it with 0.1.8 in 7.8 seconds. The first start after it prepared the standard library again and printed its address after 14.8 seconds, and it served `hello.rs` with `42`. The folder of 0.1.7 stayed in the cache folder next to the new one, with 101 MB and 101 MB.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.8. 31.0 seconds in total, 7.7 seconds for the build. The installer of rustup reported again that the home directory was not the one of the user, and went on. A new bash in that home directory found `rusterpret`, whose first start took 15.0 seconds, and `hello.rs` answered `42`, then `48`.
- A fresh clone of the repository, at `b1f996b` with the tag `v0.1.8`, passed `cargo test` with 80 tests.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine. 0.1.8 is not checked on a Mac yet; the agent "Rusterpret Debugger" runs the candidate `c524216` there once the owner frees the Mac.

### Not supported yet in 0.1.8

Everything listed for 0.1.7 still applies, except "Checked on a Mac only by its tests", "An address
on a file system that ignores case" and "One test needs Linux", which the first item below
replaces. For the second platform:

- **0.1.8 is not checked on a Mac yet.** 0.1.7 was checked there by hand. Whether `/UP` answers 404
  on a Mac now, whether the test of two stores passes there, and how fast 0.1.8 is on a quiet Mac
  against 0.1.7, is not known until a run on a Mac shows it.
- **The spelling of an address where no check reached it.** On Linux a folder that does not tell
  upper from lower case takes the way that reads the folders. That way ran on Linux only for names
  without a letter and for links, because no such folder could be made there. A file system of the
  Mac on which `getattrlist` does not give the name the folder holds, and a file system that
  ignores the form of accented letters but not case, were not tried.
- **An address through a link reads the folders on its way.** For a link to a folder of 1,000
  files that took 0.32 to 0.33 ms more per request on the Linux machine.

### Mistakes and what they taught in 0.1.8

- **A test that held only on its own file system.** The test of the list of pages asked `/UP` and
  passed on Linux in every version, because the file systems there tell upper from lower case. The
  server relied on that without saying so, and the first run on a Mac showed it. Rule: where the
  server turns a name into a file, it compares the name it found with the one it was asked for,
  and the test asks the spellings another file system would accept.
- **A machine named without its own output.** The changelog of 0.1.7 named the Mac of the owner's
  run a MacBook with Apple M5, although no output of that Mac said so, and a message before had
  named a Mac Studio. Which Mac it was is not known, so it is now called a Mac of the owner with
  Apple Silicon. Rule: a machine is named from what it printed itself, as `sysctl -n hw.model`,
  and otherwise only as far as that is known.
- **A wait without a line.** `measure.py` waited up to five minutes for a quiet machine without
  printing anything, and on a Mac in use that looked like a hang. Rule: a wait that can take longer
  than a few seconds says what it waits for and how long at most, and afterwards how long it took.
- **A check that came too late.** The first correction of `measure.py` checked the port before
  every server, and the phase `install` starts its first server after the toolchain and the build,
  so a taken port showed after more than five minutes. The independent check found it. Rule: what
  can be checked before the long work is checked before it, also when it is checked again later.

## 0.1.7 (2026-12-01)

0.1.7 prepares the second platform and measures the first. The standard library of macOS on Apple
Silicon can be interpreted on Linux now: a switch makes the server prepare the library of
`aarch64-apple-darwin` and analyse every page for that target, and the deep test runs run the
tests that way. What that library asks of the system is answered: its calls for files, its random
numbers, its mutex and the semaphore that parks a thread, and the NEON reductions that `is_ascii`
uses. `Instant` follows a clock of its own that never goes back. `measure.py` measures a fresh
installation step by step, from rustup to the first request after a change, and keeps every
answer. On Linux all of this ran for this version. On a Mac the owner ran the tests of a
candidate by hand, and all passed except three, named under "Verification of 0.1.7". The rest of
the check on a Mac is open, with the steps in `CONTRIBUTING.md`, and its result goes into a later
version.
The operations of the interface for programs are unchanged. 0.1.7 was developed and tested on Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### The standard library of macOS, interpreted on Linux

With `RUSTERPRET_TARGET=aarch64-apple-darwin` the server prepares the standard library for that
target, in a folder of its own in the cache folder whose name ends with
`-for-aarch64-apple-darwin`, and the analysis processes analyse every page for it. The MIR the
interpreter then runs is the MIR of macOS: other functions of the C library, other constants, other
layouts, and the NEON paths of `core`. It runs on Linux, so what the system answers comes from
Linux, translated where the two number things differently. That is not a check of macOS. It finds
what the library of macOS reaches before a Mac is at hand, and every call it found is now answered.
The switch is for tests. Without it nothing changes.

The calls the library of macOS made, and what the interpreter does for them:

- `CCRandomGenerateBytes` and `getentropy`: random bytes, from the same source as `getrandom` on
  Linux, for the keys of `HashMap`.
- `pthread_mutex_lock`, `pthread_mutex_trylock` and `pthread_mutex_unlock`, with `init`, `destroy`
  and the attributes, which do nothing: the `Mutex` of the library on macOS. A request runs on one
  thread, so the interpreter records which mutexes are held. `trylock` of a held one answers
  `EBUSY`, and a second `lock` of a held one, which would wait forever, ends the request with 501.
- `dispatch_semaphore_create`, `dispatch_semaphore_wait`, `dispatch_semaphore_signal`,
  `dispatch_time` and `dispatch_release`: how the library parks a thread on macOS. The count is kept
  in the memory of the request. A wait without a time limit at a count of zero, which no other thread
  could end, ends the request with 501, and a wait with a limit answers that the time ran out.
- `__error` and `strerror_r`: the place of `errno` and the text of an error, as `__errno_location`
  and `__xpg_strerror_r` on Linux. The text is asked of the host with the host's number.
- `_tlv_atexit`: the destructors of thread-local values, as `__cxa_thread_atexit_impl` on Linux.
- `pthread_threadid_np`: the number of the thread, the process number, as on Linux.
- `simd_reduce_max` and `simd_reduce_min` over integer lanes are translated into code, because
  `vmaxvq_u8` of NEON in `is_ascii` uses them.

### Files on macOS

The fifteen calls for files that 0.1.6 answers are those of Linux. On macOS the standard library
opens a file with `open`, asks for its data with `fstat`, `stat` and `lstat` and `struct stat`
instead of `statx`, moves with `lseek`, cuts with `ftruncate`, and makes `sync_all` and
`sync_data` durable with `fcntl` and `F_FULLFSYNC` (51). These are entries of the host table now,
next to the calls of Linux, and `struct stat` is written field by field as macOS lays it out,
with the time of birth. The draft of these calls was written in the worktree of the branch of the
platform and never built. It was built and checked for this version.

The two systems number things differently, and the interpreter translates at the border:

- The flags of `open` and the commands of `fcntl` are read with the numbers of the target and
  translated to those of the host: `O_CREAT` is `0x200` on macOS and `0o100` on Linux,
  `F_DUPFD_CLOEXEC` is 67 and 1030. A flag the host has no equivalent for ends the request with 501
  and names the flags.
- An error of the host is told to the page with the number the target gives it: `EWOULDBLOCK` is
  35 on macOS and 11 on Linux, `ENOTEMPTY` 66 and 39. Thirteen numbers are translated, those of
  errors of the calls for files that the two systems number differently, taken from libc 0.2.191,
  which the standard library of the pinned toolchain uses. `strerror_r` translates the number back
  before it asks the host for the text.
- The target is read once per process, not at every request.

On a Mac the host and the target are the same and nothing is translated: the flags of `open` go to
the system as the page gave them, as on Linux for Linux, so a flag outside the table, such as
`O_LARGEFILE`, is passed on as in 0.1.6. Interpreted for macOS on
Linux, the 22 cases of `files.rs` answer like the native program on Linux, after the error numbers
in its output are changed to those of macOS. With `F_FULLFSYNC` taken out of the table, the same test
ends at the input 10 with 501, so the call is reached.

### The key of the thread library

`pthread_key_t` has four bytes on Linux and eight on macOS, and `pthread_key_create` wrote four. A
key whose variable was not zero before the call kept the upper four bytes of what was there, a
wrong value without an error. The notes of the branch of the platform recorded it, and it is
corrected for this version: the key is written in the width of the target. `process.rs` starts its
keys at the largest value and says whether they are small, as they are natively, and with the old
width the library of macOS interpreted on Linux answers `false` where native Rust answers `true`.
On Linux nothing changes.

### `Instant` with a clock of its own

`clock_gettime` answered every clock with the system time, so an `Instant` followed the clock of the
wall and could go back when the clock was set. Only `CLOCK_REALTIME`, number 0 on Linux and on
macOS, reads the system time now. Every other clock counts from the start of the request, from one
day on, so that an `Instant` can be moved back by up to a day, as natively on a machine that has run
for a day.

### A fresh installation, measured

The roadmap asks for figures to compare: the installation from a fresh environment, and apart from
each other the first request after the start of the server, the first request after an edit and
repeated requests of the prepared page, with the one-time setup reported separately. The phase
`install` of `measure.py` does that. The agent "Rusterpret Debugger" reviewed its first version
before any number was taken from it and found five things that would have made its numbers
impossible to recompute:

- It built the program and started the older version before it began, which warmed the caches and
  needed a second program. It also handed the server the environment of the session, in which
  `RUSTERPRET_TARGET` or `RUSTERPRET_GATE` could have been set. The phase now builds nothing, and
  every step and the server get the cleaned environment.
- It did not look at the answers: the first and the unchanged requests threw the body away, and the
  "change" was a comment, so the old and the new body were both `16`. Every answer is now checked
  for its status, its version, how it was prepared and its body, every change is a new value, and
  every answer is a line of a raw file.
- The first start included the preparation of the standard library, and the time of a reload began
  before the file was written. Both are now apart.
- The median was the upper of the two middle values, the p95 method was not named, and the toolchain
  was fixed in the script and missing from the report. The median is `statistics.median` now, the
  report names the method of the p95, `rustc -vV`, the commit and the source of the examples.
- On a system without `/proc`, as macOS, the script would have ended at the first other process: an
  attribute and a method had the same name. That is corrected, and a probe ran the path that macOS
  takes on Linux.

### Tests

80 tests, two more than 0.1.6:

- `reductions_over_vector_lanes_answer_like_native_rust` runs `tests/programs/lanes.rs`, which
  reduces vectors of six integer types with `vmaxvq` and `vminvq` on `aarch64` and with iterators
  elsewhere, and asks `is_ascii`. Interpreted for `aarch64-apple-darwin` on Linux it agrees with the
  native run on x86_64 on every sample.
- `instant_follows_a_clock_of_its_own_like_native_rust` compares with native Rust that an `Instant`
  is not the system time, that it does not go back over many readings, and that it can be moved back
  by a minute. With the old clock the first answer differs.
- Changed: `files_answer_like_native_rust` changes the error numbers of the native output to those
  of macOS when the switch names a target of Apple. `files.rs` also opens a file with
  `O_LARGEFILE` on Linux on x86_64 in its case 17. `process.rs` starts the keys of the thread
  library at the largest value and says whether they are small.
- `testctl.py` has a new area, `foreign-target`, in `nightly` and `full`: all tests with
  `RUSTERPRET_TARGET=aarch64-apple-darwin`. One test is left out with its reason, because it
  compares vector code of x86_64 with the native run on x86_64. The test that names the call for
  listing a folder ran there too once `open` was answered, and is no longer left out.

### Measured

The numbers were measured on the Linux test machine with `measure.py`, three runs each, except the
phase `pause` with 15 starts per line and the phase `pages` with one run per version, after the
same start of the machine as the numbers of 0.1.1 to 0.1.6. The benchmark, the first starts and the
phases `pause` and `pages` ran in turn against `rusterpret` 0.1.6 as installed from crates.io. For
the four ways of the interface and for the measurement `endurance` the numbers of 0.1.6 are those of
its own section, measured the day before. Other processes used 0.02 to 0.04 processors during every
run that counts them. One comparison was measured afterwards with a program of its own: the request
on a reused version, side by side. The numbers are in [`BENCHMARKS.md`](BENCHMARKS.md) with their
method.

- **A fresh installation on Linux** takes 41 to 44 seconds of one-time setup: rustup in 0.7 s,
  the toolchain of 1.5 GB in 19 to 22 s, `cargo install` in 6.6 to 6.7 s, and the standard library
  in 14.2 to 14.5 s at the first start. The first request after it takes 106 to 111 ms.
- **Working with the installed command:** after a start of the server with the prepared library,
  the first request takes 29.3 to 29.7 ms for `examples/calculator.rs` and 46.9 to 47.2 ms for the
  page and module of `examples/vorgaenge`. An unchanged request takes 0.27 to 0.29 ms and 0.37 to
  0.50 ms, the first request after a change 6.0 to 6.2 ms and 22.0 to 22.7 ms, counted from the end
  of the save, with a client in Python.
- **Pages answer as fast as in 0.1.6.** A request after an edit, `fib(27)`, the step limit, the
  start, the store and the four ways of the interface take as long as in 0.1.6, the preparations of
  `endurance` as long or slightly less, and the memory is the same. One line was higher in every run
  of the benchmark, a request on a reused version of a 7-line page, 0.161 to 0.204 ms against 0.142
  to 0.160 ms. Side by side, in four rounds of 5,000 requests, 0.1.7 was slower in two rounds and
  faster in two.
- **Three test programs were faster in every run,** with the same steps: `math.rs` by 2.2 to 5.5
  percent, `integers.rs` by 0.4 to 2.0 percent and `abstractions.rs` by 0.2 to 12.1 percent. 0.1.7
  changed nothing they execute.
- **The program is 1.6 percent larger:** 1,359,824 bytes instead of 1,338,992, built in 6.58
  seconds instead of 6.46. The first start with an empty cache folder takes 14.57 to 14.74 s until
  the address is printed, as before.

### Verification of 0.1.7

- 80 tests in `tests/acceptance.rs`, all on Linux. 79 of them start the real program and talk to
  it over HTTP or over its standard input, one keeps the six languages and the installer in step.
- New and changed tests against 0.1.6: the two new tests and the changes listed above. All of them
  compare with native Rust: `lanes.rs` and `instant.rs` with the same functions called
  natively, `files.rs` and `process.rs` with native programs of their own.
- `uv run --no-project testctl.py full` passed on an isolated copy of commit `4086c12`, whose code
  is the published code, with `RUSTERPRET_REFERENCE` set. Executed: format and lint of the program
  and of the fuzz package, the 80 tests, the same tests with the standard library of macOS
  interpreted on Linux (79 passed, one left out with its reason), the check with the
  official TypeScript client for MCP (33 checks over each transport), the deep random run with
  the new seed 1796141905 and 20,000 rounds,
  three minutes of fuzzing for each of the four targets (nothing found in that budget) and
  `cargo package`. Taken over from an earlier run: nothing. Skipped: Miri and Loom, because the
  script found no `unsafe`, no atomics and no `UnsafeCell` in `src/`. Incomplete: nothing. No
  schedule is set up, and the run says so.
- An independent check by the agent "Rusterpret Debugger" over real HTTP, with a build of its own
  on `0db80f3`, whose code is the published code: a fresh installation from empty `CARGO_HOME` and
  `RUSTUP_HOME`, the first page of the README, an edit of the module of `examples/vorgaenge` with a
  type error and its correction, reused versions and a restart, the store of `examples/ablage` with
  two forms held at the lock, a repeated form, a restart, a read-only folder and `--api`, the same
  store with the standard library of macOS interpreted on Linux, `WouldBlock` with the number 35
  for macOS and 11 for Linux, and 20 lines of the raw files of the phase `install`, from which it
  computed the median and the p95 of one row again. All seven criteria passed.
- The measurements ran with `measure.py` on the code that is published, as described above.
- Every command of the table "What was actually run" in the README was run on the final code, with
  the packaged crate installed outside the checkout, and gave the result the table names. The first
  start of the installed command took 17.8 s there, while `testctl.py full` ran beside it. One line
  was not repeated: opening a page in a browser, because the browser of that machine may not open
  local addresses.
- On a Mac the owner ran `cargo test` of the candidate `9396fd0`, whose code is the published code,
  on a Mac of the owner with Apple Silicon: 82 tests, 77 passed, 3 failed, 2 ignored.
  `cases_stored_at_the_same_time_survive_a_restart_and_a_failed_write` reads `/proc/locks`, which
  macOS does not have. `documents_and_installer_stay_in_step` failed because that commit lay in the
  middle of a round of translations, as it does on Linux. And
  `pages_lists_what_answers_and_follows_no_link_to_a_folder` got 400 instead of 404 for `/UP`,
  because the file system of the Mac does not tell upper from lower case (see "Not supported yet").
  The corrections come in 0.1.8.
- Not run: the rest of the check on a Mac, anything on Windows, a real browser, an assistant
  product connected to the MCP server, the phases `written` and `long` of `measure.py`, a
  measurement of several hours, more than four clients at once, a store on a disk without moving
  parts or on a network file system.

### Publication of 0.1.7

Published on 2026-12-01: the commit `5131bab` with the tag `v0.1.7` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.7 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.7 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 9.2 seconds, the build 7.4 seconds. The first start of the installed command took 15.3 seconds until the address was printed, with the preparation of the standard library. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. It also served `examples/vorgaenge/` from a fresh clone: A-101 and A-103 for `/vorgaenge?status=offen`. The installed command has 1,359,928 bytes, 104 more than the build in the checkout. That was not looked into.
- Storing with the installed command: on a copy of `examples/ablage/` it answered the form for A-101 with `303 See Other` and `Location: /vorgaenge?erledigt=A-101`, wrote `A-101` into `.daten/erledigt.txt`, and showed A-101 as done after it was stopped with SIGINT and started again. With `.daten` read-only, the form for A-102 was answered with 500 and `Permission denied (os error 13)`, and the list and the file stayed as they were. Started with `--api`, the same form was answered with 501.
- An update: the same line, run for a directory that held `rusterpret` 0.1.6, replaced it with 0.1.7 in 7.9 seconds. The first start after it prepared the standard library again and printed its address after 15.4 seconds, and it served `hello.rs` with `42`. The folder of 0.1.6 stayed in the cache folder next to the new one, with 101 MB and 101 MB.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.7. 29.2 seconds in total, 7.6 seconds for the build. The installer of rustup reported again that the home directory was not the one of the user, and went on. A new bash in that home directory found `rusterpret`, and `hello.rs` answered `42`, then `48`.
- A fresh clone of the repository, at `5131bab` with the tag `v0.1.7`, passed `cargo test` with 80 tests.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine. The interface for programs did not change in 0.1.7 and was not tried with the installed command. On the Mac the owner runs the installer as the next step of the check by hand.

### Not supported yet in 0.1.7

Everything listed for 0.1.6 still applies, except "Only Linux": the calls of macOS for files are
answered now, and checked as this section says. For the second platform:

- **Checked on a Mac only by its tests.** The calls of macOS are checked with its standard
  library interpreted on Linux, and the owner ran the tests of a candidate on a Mac, of which three
  failed. How fast a Mac is, and whether the installer works there, are open until the owner
  reports the rest of the check.
- **An address on a file system that ignores case.** On a Mac, whose file system does not tell
  upper from lower case by default, the address `/UP` finds the page `UP.RS`, which the list of
  pages names without an address, and in the same way `/INDEX` would find `index.rs`. The source of
  a page is still never delivered.
- **Thirteen error numbers are translated** between Linux and macOS, those of the calls for files
  that the two systems number differently. Another number passes as it is, which matters only when
  the library of macOS is interpreted on Linux.
- **One test needs Linux:** the test of two stores at the same time reads `/proc/locks` to see that
  both requests wait for the lock. macOS has no `/proc`.

### Mistakes and what they taught in 0.1.7

- **A draft that was never built.** The calls of macOS for files were written on 2026-11-30 in the
  worktree of the branch of the platform and left there, not committed and not compiled, when that
  session ended. They were found because the notes of that session were read before any work began,
  the rule of 0.1.0. Built for the first time, the draft compiled, and the first run of the files of
  macOS on Linux found its first fault at once: the error number was translated for the page, but
  its text was asked of Linux with the number of macOS, so `ENOTEMPTY` read "Object is remote".
  Rule: a number that crosses from one system to the other is translated in both directions, and
  the comparison shows the number and the text.
- **A measurement that did not look at its answers.** The first version of the phase `install`
  timed requests, threw the bodies away and changed a comment, so a wrong body would have been
  timed as if it were right. The review by the agent "Rusterpret Debugger" found it before any
  number was taken from the phase. Rule: a measurement checks every answer it times,
  keeps it as a raw line, and a change it times changes a value.
- **A path for another system that never ran.** The fallback of `measure.py` for systems without
  `/proc` would have ended at the first other process, because an attribute and a method had the
  same name. It was written for the Mac and never run. Rule: a path written for another platform is
  run once on this one, simulated, before it is described as working.
- **The same mistake again, the same day.** The options that make a trial of the phase `install`
  smaller set an attribute `starts`, and `starts` is also a phase. The trial ran only `install`, so
  the release measurement was the first run to ask for the phase `starts`, and it ended there with a
  `TypeError` after `benchmarks` and `pause`, which it had kept. The counts have other names now,
  the remaining phases ran again from the start of `starts`, and `measure.py` checks before it
  begins that every phase it is asked for is a method. Rule: a mistake that was just corrected in
  one place is searched for in the whole file, and a check that finds it runs before the long work.
- **A translation that changed Linux.** The first version of the table of flags translated every
  `open`, also on Linux for Linux, so a flag outside the table that 0.1.6 passed on would have
  ended the request with 501. It was found by reading the change again before the measurement, and
  case 17 of `files.rs` now opens a file with such a flag. Rule: a translation between two systems
  does nothing when they are the same system.
- **A width read from one platform.** The key of the thread library was written with the width
  of Linux. The tests passed with the library of macOS because their keys started at zero. Rule: a
  value the interpreter writes for the system has the width of the target, and a test starts the
  memory it is written to with something other than zero.

## 0.1.6 (2026-11-30)

0.1.6 lets a page keep what it is sent. A page reads and writes files with `std::fs` below the
folder the server serves, and what it wrote is there at the next request and after a restart of
the server. `examples/ablage/` marks cases as done with a form and keeps them in a file. Two clients
that send at the same time both get their confirmation only once their case is stored, a form sent
twice stores its case once, the list shows both cases after the server was killed and started
again, and a write that fails is answered with its reason while the list stored before stays
readable. 0.1.6 also corrects what a request gets when it arrives while its page is being prepared
and a module of the page has just been saved, and the 503 at the limit of a preparation now says how
long the request waited for a free analysis process. The operations of the interface for programs
are unchanged. 0.1.6 was developed and tested on Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04)
and has not been run on a Mac or on Windows.

### What was missing for storage

0.1.5 processed a form and kept nothing. The smallest page that stores a case showed what was
missing: `std::fs::write` ended at its first call of the C library, `open64`, with 501. Nothing else
was missing for the example. Creating the folder, the lock, the new file, the rename and `sync_all`
are ordinary functions of the standard library, and the interpreter runs the library from its MIR.
What it did not have were the calls the library makes to the system for files.

Three other ways were considered and not taken:

- **A store of Rusterpret's own,** a function a page calls with a key and a value. A page that uses
  it no longer compiles natively, and every page of the tests is compared with the same file built
  by `rustc`.
- **A database such as SQLite.** It is a library written in C, and the interpreter does not run
  foreign code.
- **A value kept in the server between two requests.** It is gone at a restart, and a `static`
  starts with its initial value in every request.

So 0.1.6 answers the calls the standard library makes for files, and the format of the data, the
lock and what a case is stay in the Rust code of the page.

### Files in a page

The interpreter answers 15 functions of the C library that `std::fs` calls on Linux: `open64`,
`read`, `write`, `close`, `fsync`, `fdatasync`, `flock`, `lseek64`, `ftruncate64`, `statx`, `mkdir`,
`rmdir`, `unlink`, `rename`, and `fcntl` for what the library asks of it. It answers them with the
same operations of the server's own standard library, so an error has the code and the text the
system gives, as in a native program. What a page can use with them:

- `fs::read`, `fs::read_to_string`, `fs::write`, `File::open`, `File::create`, `File::create_new`,
  `OpenOptions` with `append`, `truncate`, `create` and reading and writing together, `Read`,
  `Write` and `Seek` on a file, `BufReader` and `BufWriter`, `set_len`, `try_clone`
- `fs::metadata` and `File::metadata`: the length, the kind, the permissions and the times
- `fs::create_dir`, `fs::create_dir_all`, `fs::remove_file`, `fs::remove_dir`, `fs::rename`
- `sync_all` and `sync_data`, of a file and of a folder
- `File::lock`, `lock_shared`, `try_lock`, `try_lock_shared` and `unlock`

A request has its own table of open files. The numbers start at 3, as in a new process, at most
1,021 files are open at once, and every file still open is closed when the request ends, also after
a panic or at a limit. A lock the request holds ends with it.

**A page reaches the files below its folder.** A relative path starts at the folder the server
serves, also for a page in a subfolder, or at the folder of the file when the server serves one
file. A path that leads out of it, with `..`, as an absolute path or through a symbolic link,
ends the request with 501, as everything else the interpreter does not run, and the answer names
the path:

```text
rusterpret: runtime error in `run`: the program reached the file "../outside.txt", which lies outside the served folder: a page reaches only files below its folder
```

A path inside the folder is resolved as the system resolves it: before each `..` the folder reached
so far is looked up, so `missing/../file` is not found and `file.txt/` is not a folder, as in a
native program. A symbolic link inside the folder is followed, also one whose target does not exist
yet, as long as the target lies inside the folder. A file that is neither a regular file nor a
folder, such as a named pipe, is reported with 501 when the page opens it.

The server delivers no file whose path has a part that starts with a dot, so a page keeps its data
in a folder such as `.daten`, which a browser cannot fetch.

### Files while the interface is on

While the interface for programs is on, with `--api` or with `rusterpret mcp`, a page is compiled
only from files the interface itself can read: the served file alone when the server serves one
file, otherwise the files below the folder whose names and folders do not start with a dot. That
rule of 0.1.2 keeps a program that writes pages from reading what the person never showed it, such
as `.env` or `.git`. A running page that reads files could have gone around it, so the same rule now
holds for `std::fs`: while the interface is on, a path with a part that starts with a dot ends the
request with 501:

```text
rusterpret: runtime error in `run`: the program reached the file ".env", which the interface for programs may not read: while that interface is on, a page reaches only the files the interface reaches, the served file alone or the files below the served folder whose names and folders do not start with a dot
```

When the server serves one file, the interface reads that file alone, and while it is on a running
page reaches that file alone as well, not the other files of its folder. `examples/ablage` keeps its
data in `.daten` and stores with `rusterpret serve`. With the interface on it answers a form with
that 501. A page that is to store through the interface too keeps its data in a folder without a
dot, which the server then also delivers to a browser. Without the interface a page reaches every
file below the folder.

### The example: cases that stay done

`examples/ablage/` has two files. `vorgaenge.rs` lists three cases at `/vorgaenge`, each open one
with a button "Erledigt", and stores a case in `pub fn post`. `speicher.rs` keeps the numbers of the
cases that are done in `.daten/erledigt.txt`, one per line. Storing a case:

1. `create_dir_all(".daten")`, then `File::lock` on `.daten/sperre`. A second request waits here
   until the first has finished.
2. Read the list. If the case is in it, stop: a form sent twice stores nothing a second time.
3. Write the whole list into a new file `.daten/erledigt.txt.neu`, `sync_all` it, and `rename` it
   over the list. Then `sync_all` of the folder, so that the rename is on the disk.
4. Only then does `post` return `303 See Other` with `Location: /vorgaenge?erledigt=A-101`. The
   server sends an answer when the function has returned, so the browser gets the confirmation after
   the case is stored.

Reading needs no lock. The rename replaces the list in one step, so a reader sees the old list or
the new one, never a part. If a step fails, `post` answers 500 with the reason, and the list that
was stored stays as it was, because it is only ever replaced by a complete new one.

The lock is needed because the server runs every request on a thread of its own, each with its own
interpreter. Two requests that store at the same time would both read the old list, and the second
rename would drop the case of the first. A lock taken with `flock` belongs to an open file, so two
requests of the same server exclude each other as two processes would.

### A request after the change of a module

New content of a page is prepared once. Requests that arrive during the preparation wait for it and
share its result (`X-Rusterpret-Prepared: shared`). Whether a request could wait for a running
preparation was decided by the text of the page alone. The result also depends on the modules and
included files of the page, and a reused result is checked against them, but a shared one was not.
The review of 0.1.4 found it: the analysis of a page `a.rs` with `mod shared;` was held, `shared.rs`
was saved with `2` instead of `1`, and a request sent after the save got `1`, version 1, `shared`.
Only the request after that one got `2`. 0.1.4 and 0.1.5 have this fault.

When the preparation ends, a waiting request now checks the files its result was built from. If one
of them changed, the request does not take the result and asks for the page again: the first of the
waiting requests starts one new preparation, and the others wait for it. A request checks this once,
because the preparation it then waits for began after the request arrived, so its result is never
older than the request. The request that started the first preparation still gets its result,
because it arrived before the save. A failure of the compiler process still reaches every waiting
request without a new preparation, because such a result records no files.

### The message at the limit of a preparation

The limit of a preparation, 30 seconds or `--analysis-limit`, covers the wait for a free analysis
process and the analysis together, and at most four analyses run at the same time. When the limit
was reached, the 503 said that the analysis of the page took longer than the limit, also for a page
that had waited 2.6 of 3 seconds for a free process. The review of 0.1.4 found that too. The 503 now
names both parts, for example
`p4.rs was not prepared within the limit of 3 s: 2624 ms went to waiting for a free analysis process and 381 ms to the analysis, which was stopped`.
If the limit has passed by the time a process becomes free, the page is not analysed, the process
goes back to the pool instead of being stopped, and the 503 says that no analysis process became
free within the limit. No test has reached that last message yet: in the test, a process became free
before the limit every time. The README said in two places that the limit is the time of one
analysis; it now names the wait as well.

### Tests

78 tests, six more than 0.1.5:

- `cases_stored_at_the_same_time_survive_a_restart_and_a_failed_write` serves `examples/ablage/` and
  compiles it into the test program. The test holds the lock of the store itself, sends `A-101` and
  `A-103` at the same time and waits until `/proc/locks` shows both requests of the server waiting
  for that lock. Neither has an answer then, and nothing is stored. When the test releases the lock,
  both get 303, and each client finds its case in the file at the moment its answer arrives. Then
  come the confirmation, the same form again (303, and the file keeps two lines), the server killed
  and started again on the same port with the same folder, the list without a parameter (A-101 and
  A-103 done, A-102 open), the folder of the data made read-only and A-102 sent (500 with
  `Permission denied (os error 13)` and without `X-Rusterpret-Error`, the list readable and the file
  unchanged), and A-102 sent again once the folder is writable, which stores it. Every answer is
  compared with what the same functions return natively for a folder of their own.
- `files_answer_like_native_rust` runs `tests/programs/files.rs`, 22 cases with files, as a native
  program in a folder of its own and as a page, twice in a row, and compares the text: folders,
  reading and writing, missing files, `create_new`, appending, renaming, removing, metadata, locks,
  seeking and `set_len`, `sync_all` of a file and of a folder, 200,000 bytes, buffered lines, a
  folder read as a file, `try_clone`, writing to a file opened for reading, invalid UTF-8, `..` and
  a slash at the end. Results, the kinds of the errors, their codes and their texts agree.
- `a_page_reaches_files_only_inside_its_folder` reads and writes outside the folder through `..`, an
  absolute path, a symbolic link and a link to a missing file, and expects 501 with the path every
  time and the file outside unchanged. Inside the folder it writes with `..`, with an absolute path
  and through a link to a missing file, and expects 501 for a named pipe. It also checks that
  `fs::read_dir` is reported as not supported.
- `a_page_reaches_no_hidden_file_while_the_interface_is_on` starts the server with `--api` and
  expects 501 with the reason for a form to `examples/ablage` and for reading `.env`, and nothing
  created. A page that keeps its data in `daten/` stores a case through `run` of the HTTP API with
  a form, and the file and the list show it. A server for one file with `--api` answers a page that
  reads the file beside it with 501, and a page that reads itself with its text.
- `request_after_a_module_change_never_gets_the_older_module` holds the analysis of `a.rs` at the
  gate, saves `shared.rs`, sends three requests and checks that all three get `2` in version 2, one
  `fresh` and two `shared`, and that the request after them gets `reused`. With the code of 0.1.4 it
  fails.
- `a_saved_waker_resumes_a_pending_future_like_native_rust`: a future answers its first `poll` with
  `Pending` and keeps the waker, the page wakes it once and polls again. Natively and interpreted
  the page returns `first=Pending before=0 after=1 second=Ready(42)`.
- Changed: `rust_outside_the_scope_is_reported` used reading a file as its example of a call that is
  not supported. It uses `fs::read_dir` now. `waiting_for_an_analysis_process_counts_against_the_limit`
  holds four pages at the gate before it requests the fifth, as the review did, and checks that the
  503 of the fifth names at least one second of waiting or says that no process became free.
  `analysis_that_never_ends_is_stopped_at_the_limit` checks the new message.
  `a_form_is_posted_redirected_and_confirmed_like_native_rust` expects the new sentence of
  `examples/formular`, which no longer says that this version stores nothing.
- The benchmark has three new lines for the store. An older program, which cannot store, leaves
  them out.

### Measured

The numbers were measured on the Linux test machine with `measure.py`, three runs each, except
the phase `pause` with 15 starts per line and the phase `pages` with one run per version, after the
same start of the machine as the numbers of 0.1.1 to 0.1.5. The benchmark, the first starts and
the phases `pause` and `pages` ran in turn against `rusterpret` 0.1.5 as installed from crates.io.
For the four ways of the interface and for the measurement `endurance` the numbers of 0.1.5 are
those of its own section, measured the same day three hours earlier. Other processes used 0.02 to
0.07 processors during every run. Two comparisons were measured afterwards with programs of their
own: the native time of storing, and `math.rs` and the start side by side. The numbers are in
[`BENCHMARKS.md`](BENCHMARKS.md) with their method.

- **Storing a case takes 66.4 to 67.1 ms, and natively 67.1 ms.** The same `speicher.rs` compiled
  with `rustc -C opt-level=3` and called in a folder on the same disk needs as long, because the
  two `sync_all` wait for a hard disk that turns. A form for a case that is stored already takes
  0.47 to 0.50 ms, the list 0.40 to 0.43 ms.
- **Pages answer as fast as in 0.1.5.** A request after an edit takes 6.37 to 6.61 ms against 6.43
  to 6.54 ms for a 7-line page and 36.65 to 37.18 ms against 36.29 to 36.84 ms for 196 lines, the
  four ways of the interface take as long as before or less, and `fib(27)` and the step limit as
  long as before.
- **Three of the eleven test programs are slower in every run:** `math.rs` by 4.1 to 7.1 percent and
  `integers.rs` by 1.1 to 3.5 percent with the same steps, and `system.rs` by 0.8 to 3.2 percent.
  None of them opens a file. `math.rs` was measured again side by side: the same source of 0.1.5
  built in a checkout was already 2.6 to 4.0 percent slower than the installed 0.1.5, and 0.1.6 lay
  1.5 to 4.3 percent above that build. A trial that moved the code for files out of the function
  that answers the calls of the library was slower still and was not taken over.
- **The process start lies about 0.46 ms higher in the benchmark,** 7.24 to 7.39 ms against 6.79
  to 6.93 ms. Started side by side, without the steps the benchmark takes before every start, both
  take as long, 6.37 to 6.52 ms against 6.34 to 6.48 ms. The difference in the benchmark is not
  explained.
- **Memory is the same** in `endurance`: the server held 45.2 to 46.0 MiB with four clients, and
  all processes together reached 593 MiB against 598 MiB. With 24 pages the server is the same to
  0.1 MiB. In the benchmark the server held 1.7 to 1.9 MiB less than the one of 0.1.5.
- **The program is 1.4 percent larger:** 1,338,992 bytes instead of 1,321,072, built in 6.46
  seconds instead of 6.37. The first start prepares the standard library in 14.44 to 14.74 s, as
  before.

### Verification of 0.1.6

- 78 tests in `tests/acceptance.rs`, all on Linux. 77 of them start the real program and talk to
  it over HTTP or over its standard input, one keeps the six languages and the installer in step.
- New and changed tests against 0.1.5: the six new ones and the four changed ones listed above.
  Three of the new ones compare with native Rust: the stores of `examples/ablage` with the same
  functions called in the test process, the 22 cases of `files.rs` with a native program of their
  own, and the waker with the same function called natively.
- `uv run --no-project testctl.py full` passed on an isolated copy of commit `00af3ca`, whose code
  is the published code, with `RUSTERPRET_REFERENCE` set. Executed: format and lint of the program
  and of the fuzz package, the 78 tests, the check with the official TypeScript client for MCP (33
  checks over each transport), the deep random run with the new seed 1796070099 and 20,000 rounds,
  three minutes of fuzzing for each of the four targets (nothing found in that budget) and
  `cargo package`. Taken over from an earlier run: nothing. Skipped: Miri and Loom, because the
  script found no `unsafe`, no atomics and no `UnsafeCell` in `src/`. Incomplete: nothing. No
  schedule is set up, and the run says so.
- An independent check by a second session, the agent "Rusterpret Debugger", over real HTTP with a
  build of its own: on `c1418e0` the six criteria of the acceptance and three more passed. After
  the corrections it checked `f095aaf`, whose code is the published code: two forms at the same
  time held at the lock with two waiting requests in `/proc/locks`, both confirmed only once
  stored, a repeated form, a kill and a restart, the list without a parameter, a failed write, the
  limits of the folder, the hidden files and the single served file while the interface is on, and
  no file descriptor or lock left after the requests. All passed.
- The measurements ran with `measure.py` on the code that is published, as described above.
- Every command of the table "What was actually run" in the README was run on the final code, with
  the packaged crate installed outside the checkout, among them `examples/ablage` with `curl`:
  stored, stopped with Ctrl+C, started again, a read-only folder, and the same folder with `--api`.
  One line was not repeated: opening a page in a browser. The browser of that machine may not open
  local addresses, so the forms were sent by `curl` and by the tests, which send what a browser
  sends, but not by a browser.
- Not run: anything on macOS, anything on Windows, a real browser, an assistant product connected
  to the MCP server, the phases `written` and `long` of `measure.py`, a measurement of several
  hours, more than four clients at once, a store on a disk without moving parts or on a network
  file system.

### Publication of 0.1.6

Published on 2026-11-30: the commit `e4a8895` with the tag `v0.1.6` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.6 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.6 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 8.2 seconds, the build 7.2 seconds. The first start of the installed command prepared the standard library in 14.7 seconds. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. It also served `examples/vorgaenge/` from a fresh clone: A-101 and A-103 for `/vorgaenge?status=offen`. The installed command has 1,343,264 bytes, 4,272 more than the build in the checkout. The packaged crate, built from a folder of the checkout, has the size of the checkout build, so the difference comes from building in cargo's folder of downloaded crates; for 0.1.5 it was 120 bytes. It was not looked into further.
- Storing with the installed command: on a copy of `examples/ablage/` it answered the form for A-101 with `303 See Other` and `Location: /vorgaenge?erledigt=A-101`, wrote `A-101` into `.daten/erledigt.txt`, and showed A-101 as done after it was stopped with SIGINT and started again. With `.daten` read-only, the form for A-102 was answered with 500 and `Permission denied (os error 13)`, and the list and the file stayed as they were. Started with `--api`, the same form was answered with 501 and the reason, and nothing was written.
- The interface of the installed command: started as `rusterpret mcp` on a copy of `examples/site`, it answered the official TypeScript client for MCP with eleven tools, three prompts and the files of the folder, and `run` returned `42` for `/double` with `x=21`. Started with `--port`, the tool `about` named the address, and `curl` got `42` there while the client was connected.
- An update: the same line, run for a directory that held `rusterpret` 0.1.5, replaced it with 0.1.6 in 7.4 seconds. The first start after it prepared the standard library again, in 14.6 seconds, and served `hello.rs` with `42`. The folder of 0.1.5 stayed in the cache folder next to the new one, with 101 MB and 101 MB.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.6. 28 seconds in total, 7.1 seconds for the build. The installer of rustup reported again that the home directory was not the one of the user, and went on. A new bash in that home directory found `rusterpret`, and `hello.rs` answered `42`, then `48`.
- A fresh clone of the repository, at `e4a8895` with the tag `v0.1.6`, passed `cargo test` with 78 tests.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine. The same check on a Mac was not run: a Mac runner is in prospect for 0.1.7.

### Not supported yet in 0.1.6

Everything listed for 0.1.5 still applies, except that a page can keep data now. For files:

- **Not answered yet,** and reported with 501 and the name of the function: listing a folder
  (`fs::read_dir`), `fs::copy`, `fs::canonicalize`, the current directory, setting permissions,
  creating links, and standard input.
- **Nothing outside the folder,** also not through a link and also not to look at a link that leads
  out with `fs::symlink_metadata`.
- **Only Linux.** On macOS the standard library calls other functions for files (`open`, `fstat`,
  `lseek`), and 0.1.6 answers only the ones it calls on Linux.
- **A lock has no time limit.** A request waits for a lock as long as another one holds it, and
  waiting counts no steps, so the step limit does not end it. A page that takes the same lock twice
  waits forever, as a native program does, and keeps its thread of the server. The same holds for a
  lock held by another program of the machine.
- **The data are files of the folder.** The server neither backs them up nor changes their format
  when the page changes.

### Mistakes and what they taught in 0.1.6

- **A refusal that looked like an answer.** The first version answered a path outside the folder
  with "permission denied". A program can handle that error, and native Rust gives another one: the
  page of the review that reads `/definitely/not/here` gets `NotFound` natively. It was found when
  the pages of the review that use files were run again, before anything was committed as finished.
  Such a path now ends the request with 501. Rule: where Rusterpret deliberately does less than
  native Rust, the request ends with the reason, and it never answers with a value native Rust would
  not give.
- **A promise of the README was read after the code was written.** Files for pages were written,
  tested and committed once before the section of the README about what a page can read while the
  interface is on was read again. It promised that a program which writes pages through the
  interface cannot read files with a leading dot, and the new calls broke that promise for the time
  a page runs. It was found while the README was brought up to date, before the version was measured
  or published. A translator found a second case while checking that sentence: with one served file
  the interface reads that file alone, but a running page reached every file without a dot in the
  folder of the file, which for a file in the home folder is the home folder. It was corrected
  before the version was published, and the measurement was started again. Rule: a new capability of
  a running page is checked against every sentence of the documents about what a page can reach,
  before its first commit.
- **A path resolved by its text.** The same first version resolved `..` by removing the part before
  it, so `missing/../file` was written where native Rust finds nothing, and a slash at the end was
  dropped. It was found while the reasons were written down for this changelog, and a review of
  that version by a second session found a third case: a link to a missing file outside the folder
  was answered with `NotFound` instead of being reported. Rule: what the system decides about a
  path is asked of the system, step by step, and every such rule gets a case in the comparison with
  native Rust.
- **One question with two answers.** Whether a prepared result still fits a request was decided in
  two places: for a reused result by the text of the page and the files it was built from, for a
  shared result by the text alone. The second place was written later and took over only half of the
  first. Rule: where a cache decides in more than one place whether content is the same, every place
  uses the same check, and a test changes a file the page depends on while a preparation is running.
- **A test lost a line of the log.** The first version of the test for the module waited for three
  log lines of one kind and then for two of another. The helper that reads the log drops every line
  that does not match. In the first run of the whole suite a line of the second kind came between two
  of the first and was dropped, and the test failed. It now waits only for the two lines it needs.
  Rule: a test waits for log lines of several threads in one search, never in two rounds with a
  helper that drops what it skips.

## 0.1.5 (2026-11-30)

0.1.5 lets a page answer an HTML form. A developer writes a `.rs` page with a button, the browser
sends the form with `POST` to the same address, the page answers with its own status and a
`Location`, and the browser follows to a confirmation. Changing the page and reloading shows the new
code in the running server, as for every other page. Pages that only have `pub fn run` answer as
before. The interface for programs sends a form too: `run` and `evaluate` take `form`, and
`describe` reports the form of a page. 0.1.5 was developed and tested on Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04) and has not been run on a
Mac or on Windows.

### A page answers a form

The interface was derived from the page a developer would write, `examples/formular/vorgang.rs`.
That page shows a case with a button "Erledigt" when it is asked with `GET`, takes the number of the
case from the form, answers `303 See Other` with `Location: /vorgang?erledigt=A-101`, and shows a
confirmation at that address. It needed three things, and 0.1.5 adds exactly these:

- **`pub fn post`.** Next to `run`, a page may declare `pub fn post`, which answers a `POST` to its
  address. Its parameters are read by name from the form, with the same types and the same rules as
  the parameters of `run`, which are read from the address. Which function runs tells the page the
  method, so the page reads it without a parameter for it. A private `fn post` stays an ordinary
  function of the page.
- **`Option<&str>` as a parameter.** The page shows the form without `erledigt` and the
  confirmation with it, at the same address. A parameter of this type is `None` when the value is
  missing instead of being answered with 400.
- **A page answer.** A function may return a struct with the fields `status: u16`,
  `location: Option<String>` and `body: String`, in any order and under any name. The server sends
  the status, a `Location` when there is one, and the body as HTML. These are types of the standard
  library, so the same file still compiles natively and the tests compare it with native Rust.

The translation reads the layout of these types from the compiler: where the fields of the struct
lie, and how `None` is written in an `Option<&str>` and an `Option<String>`. Nothing about the
layout is assumed. A struct with other fields or other types, or a layout the server cannot read
this way, is refused when the page is prepared, with the rule in the message.

### A form only from its own address

A form changes things, from the next version on, data. So the server takes a form only when `Host`
names its own address, `127.0.0.1:<port>` or `localhost:<port>`, when an `Origin`, if the browser
sends one, names the same, and when `Sec-Fetch-Site` is not `cross-site` or `same-site`. Otherwise it
answers 403. Another website open in the same browser therefore cannot send a form to a page, and a
name that resolves to the machine through someone else's DNS cannot either. The rule is the one the
interface for programs has used since 0.1.2, and both use the same code now.

### Limits of a form

The server checked the limits it had before it read a body: 4 MiB for the interface for programs,
5 seconds for a stalled connection, 400 for a body that ends before its `Content-Length`, 400 for
`Transfer-Encoding`. A form is limited further, because nobody has to prove who they are to send one:

- **64 KiB.** A larger `Content-Length` is answered with 413 before a byte of the body is read.
- **`application/x-www-form-urlencoded` only.** Other types, also `multipart/form-data`, are
  answered with 415. A `POST` without a body and without a type is an empty form.
- **Decoding** follows the query of an address: `+` is a space, `%XX` a byte, and the result has to
  be UTF-8. A field given twice, a field that is not valid UTF-8 and a missing field are answered
  with 400 and the name of the field.
- **The answer of the page is checked.** Its status has to be one of 17 that the server knows how to
  name, a `Location` has to be a path on this server that starts with a single `/` and holds only
  visible ASCII characters, and a status from 300 to 399 needs one. A page that answers otherwise
  gets 500 with the reason, as for a runtime error.

### A form through MCP and the HTTP API

What a person does in the browser, a program does through the interface. `run` takes `form`, an
object of fields by name. With it the page is asked with `POST`, `pub fn post` answers, and the
result carries the status and the headers, among them `Location`, as every result of `run` does.
`evaluate` takes `form` for a source text that is not on disk, and `describe` reports the
parameters of `post` under `form`. It is the same in the HTTP API, in MCP over HTTP and in MCP over
standard input, and a test compares the three.

- **The answer is the one of the page.** The interface does not follow a redirect. A program reads
  `Location` and asks for it with `get`.
- **The same limits apply.** A form of more than 64 KiB is answered with 413, a page without
  `pub fn post` and a file with 405, a missing field with 400. The form is not checked a second
  time for its origin: over HTTP the interface has checked the request already, with its token
  and its own check of `Host` and `Origin`, and over standard input the request comes from the
  program that started the server.
- **`arguments` and `form` exclude each other,** because `post` reads only the form.

### Pages that were there

A page with `pub fn run` and query parameters answers as before, and the tests that compare such
pages with native Rust run unchanged. Three answers changed on purpose:

- **A `POST` to a page** used to be answered with 405 before anything else was looked at. Now it is
  a form. Sent from another host it is answered with 403, sent without the type of a form with 415,
  and sent to a page without `pub fn post` with 405 and `Allow: GET`, as before.
- **Another method than `GET` and `POST`** is answered with 405 and `Allow: GET, POST`.
- **A `POST` to the interface for programs while it is off** is answered with 405, as before, and
  its body is not read.

### Tests

72 tests, two more than 0.1.4:

- `a_form_is_posted_redirected_and_confirmed_like_native_rust` serves `examples/formular/` and
  compiles `vorgang.rs` into the test program. It compares the status, the `Location`, the type and
  the body of `GET /vorgang`, of the `POST`, of the confirmation the redirect leads to and of a
  reload of it, of an unknown case and of four wrong numbers with what the same functions return
  natively, and checks in the log that the reload sent no form. It also sends a number written
  with `%2D`, a form without the number, a number given twice, asks `describe` and `run` of the
  interface, sends the form through `run` of the interface and compares the answer with the one
  over HTTP, asks an old page with a query, and edits `vorgang.rs` while the server runs.
- `form_values_and_bodies_have_defined_limits` does the same with `tests/programs/form.rs`, whose
  answer struct has its fields in another order: decoding of `+`, of `%XX` and of UTF-8, a missing
  `Option<&str>`, an integer and a `bool` from a form, 400 for every kind of wrong field, 500 for a
  status the server does not send, for a `Location` that leads elsewhere and for a redirect
  without one. It sends forms from another origin, from the origin `null`, with
  `Sec-Fetch-Site: cross-site`, to another host and without `Host` (403 each), of three other
  types (415), without a type (415), of 65,537 bytes
  (413), of exactly 65,536 bytes (201), a body that ends early (400), one that stalls (408) and one
  in chunks (400), a form to a page without `pub fn post`, to a page with a private `fn post`, to
  a file and to no page, and a `PUT`.
- `mcp_over_http_agrees_with_stdio_and_with_the_api` sends ten more calls through the three ways
  and compares them: `describe` of a page with a form, a form that is answered with 303, one with
  characters that have to be encoded, an empty one, forms to a page without `pub fn post`, to a
  file and to no page, `arguments` together with `form`, a `form` that is no object, and a form to
  an address of the interface itself. `mcp_results_fit_the_schemas_the_tools_announce` checks the
  results of `describe`, `run` and `evaluate` with a form against their schemas and against what
  the functions return natively. The check with the official TypeScript client for MCP writes a
  page with `pub fn post`, sends it a form and expects 303 with the `Location`: 33 checks over each
  transport.
- `http_edges_are_answered` now expects 403 for a `POST` with a foreign `Host` and 405 for one with
  the right `Host`, `api_is_closed_without_its_switch_its_token_and_its_own_origin` 415 for a large
  unlabelled `POST` to a page, which is still not read, and `rust_outside_the_scope_is_reported` the
  new text of the rule for an entry point.

### Measured

All numbers were measured on the Linux test machine with `measure.py`, three runs each, except
the phase `pause` with 15 starts per line and the phase `pages` with one run per version, after the
same start of the machine as the numbers of 0.1.1 to 0.1.4. The benchmark, the first starts and
the phases `pause` and `pages` ran in turn against `rusterpret` 0.1.4 as installed from crates.io.
For the four ways of the interface and for the measurement `endurance` the numbers of 0.1.4 are
those of its own section, measured the same day about four hours earlier. A check of another session ran
on the machine for about a minute at 17:00; `measure.py` repeated the two runs it disturbed. The
numbers are in [`BENCHMARKS.md`](BENCHMARKS.md) with their method. None of the measured pages has
`pub fn post`: the numbers show what forms cost the pages that were there.

- **Pages answer as fast as in 0.1.4.** A request after an edit takes 6.34 to 6.54 ms against 6.33
  to 6.55 ms for a 7-line page and 36.35 to 36.86 ms against 36.49 to 36.69 ms for 196 lines, and
  the eleven test programs take as long as before.
- **One run of the benchmark of 0.1.5 was slower in everything that only computes,** 174.2 million
  steps per second against 182.0 to 184.3 million in every other run of both versions. A direct
  comparison afterwards, both programs asked in turn, gave the same `fib(27)` for both, 34.51 and
  34.52 ms against 34.62 and 34.40 ms. The interpreter did not change.
- **Two numbers of the interface lie higher, against those of 0.1.4 measured four hours earlier:**
  an unchanged call of the small page through the three ways of the interface, by 0.002 to 0.017
  ms, and a change of the large page as a browser asks, through the HTTP API and through MCP over
  HTTP, by 0.2 to 0.5 ms. The benchmark, which measured both versions in turn, shows no
  difference for a change.
- **Memory is the same** for the server, 45.1 to 45.5 MiB with four clients, and with 24 pages.
  All processes together with four clients reached 598 MiB against 574 MiB, because more analysis
  processes were near their highest size, 140 MiB in both versions, at the same reading.
- **The program is 2 percent larger:** 1,321,072 bytes instead of 1,291,024, built in 6.4 seconds
  instead of 6.1. The first start prepares the standard library in 14.53 to 14.75 s, as before.

### Verification of 0.1.5

- 72 tests in `tests/acceptance.rs`, all on Linux. 71 of them start the real program and talk to
  it over HTTP or over its standard input, one keeps the six languages and the installer in step.
- New and extended tests against 0.1.4: the two new ones and the five extended ones listed above.
  The two new ones compile the form pages into the test program and compare every answer with
  what the same functions return natively.
- `uv run --no-project testctl.py full` passed on the final state, on an isolated copy, with
  `RUSTERPRET_REFERENCE` set. Executed: format and lint of the program and of the fuzz package,
  the 72 tests, the check with the official TypeScript client (33 checks over each transport),
  the deep random run with a new seed, three minutes of fuzzing for each of the four targets
  (nothing found in that budget) and `cargo package`. Taken over from an earlier run: nothing.
  Skipped: Miri and Loom, because the script found no `unsafe`, no atomics and no `UnsafeCell` in
  `src/`. Incomplete: nothing. No schedule is set up, and the run says so.
- The measurements ran with `measure.py` on the code that is published, as described above.
- Every command of the table "What was actually run" in the README was run on the final code, with
  the packaged crate installed outside the checkout, among them the form of `examples/formular/`
  with `curl` and through the HTTP API. One line was not repeated: opening a page in a browser.
  The browser of that machine may not open local addresses, so the form was sent by `curl` and by
  the tests, which send what a browser sends, but not by a browser.
- Not run: anything on macOS, anything on Windows, a real browser, an assistant product connected
  to the MCP server, the phases `written` and `long` of `measure.py`, a measurement of several
  hours, more than four clients at once.

### Publication of 0.1.5

Published on 2026-11-30: the commit `6e1049b` with the tag `v0.1.5` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.5 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.5 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 9.2 seconds, the build 8.2 seconds. The first start of the installed command prepared the standard library in 15.4 seconds. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. It also served `examples/vorgaenge/`: A-101 and A-103 for `/vorgaenge?status=offen`. The installed command has 1,321,192 bytes, a little more than the build in the checkout, because the paths compiled into it are longer.
- The forms of the installed command: on a copy of `examples/formular/` it answered `/vorgang` with the form, the form with `303 See Other` and `Location: /vorgang?erledigt=A-101`, the confirmation twice, `id=B-7` and a form without the number with 400, and a form from `http://example.com` with 403. A text changed in `vorgang.rs` showed at the next request.
- The interface of the installed command: started as `rusterpret mcp` on a copy of `examples/site`, it answered the official TypeScript client for MCP with eleven tools, three prompts and the files of the folder, and `run` returned `42` for `/double` with `x=21`. Started with `--port`, the tool `about` named the address, and `curl` got `42` there while the client was connected.
- An update: the same line, run for a directory that held `rusterpret` 0.1.4, replaced it with 0.1.5 in 7.1 seconds. The first start after it prepared the standard library again, in 14.8 seconds. The folder of 0.1.4 stayed in the cache folder next to the new one, with 101 MB and 101 MB.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.5. 29 seconds in total, 6.8 seconds for the build. The installer of rustup reported again that the home directory was not the one of the user, and went on. A new bash in that home directory found `rusterpret`, and `hello.rs` answered `42`, then `48`.
- A fresh clone of the repository passed `cargo test` with 72 tests.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine. The same check on a Mac is not possible at present: there is no Mac for this project.

### Not supported yet in 0.1.5

Everything listed for 0.1.4 still applies. For forms:

- **Nothing is stored.** A page keeps nothing between two requests, so a form is processed and
  its result is gone after the answer. Storage that outlives a request and a restart of the server
  is the next step.
- **No files and no `multipart/form-data`,** no cookies and no other headers than `Location`.
- **`Option` only around `&str`.** An optional integer or `bool` is not supported yet.

### Mistakes and what they taught in 0.1.5

- **A new name collided with an old page.** The first form of `post` took every function of that
  name at the top of a page as the entry point of a form. A page from before 0.1.5 with a helper
  `fn post`, a word as ordinary as "a blog post", would then have been refused when it was
  prepared. It was found while the change was read once more against the rule that pages that were
  there answer as before, and before anything was committed as finished. Only `pub fn post` is an
  entry point now, and a test keeps a page with a private `fn post`. Rule: a name the server starts
  to look for is checked against the pages that may already use it, and a test holds one.

## 0.1.4 (2026-11-30)

0.1.4 makes the first request after an edit faster and answers more of what a process asks the
system. The analysis process sends the translated library functions of a page to the server once
instead of with every preparation, and an edit of the smallest page is answered in 6.3 to 6.6 ms
instead of 10.0 to 10.2 ms. `std::process::exit`, `std::process::id()`, `is_terminal()` and the
texts of errors of the system work, and a page that starts a thread is told so by name. A new
catalogue compares 22,400 calls with native Rust, and a fourth fuzz target compares the values
of parameters with how Rust reads them. Writing it showed that an unsigned parameter took `-0`.
The interface for programs is unchanged. 0.1.4 was developed and tested on Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04) and has not been run on a Mac or on Windows.

### Kept library functions are sent once

An analysis process keeps the library functions it has translated, so that the next preparation of
a page does not translate them again. Until 0.1.3 every prepared page still carried all of them to
the server: the analysis process copied them, sent them through the pipe, and the server read them
again, 973 functions at every preparation of the smallest page. The measurement of 0.1.3 gave
about 0.004 ms for each of them.

Now the analysis process sends them the first time a page is prepared, and afterwards only the
ones it has added. The server keeps what it holds of each page, and the interpreter finds a
function either there or among the functions of the preparation. Both sides count: the server
says with every job how many it holds for the page from that analysis process, and the analysis
process sends from there only when its own count is the same. Otherwise it sends everything, as
before. That happens when another analysis process prepares the page, when the analysis process
has forgotten the page (it keeps 16), and when it started over because its library functions
outgrew their limit. So that the first case stays rare, the server gives a page to the analysis
process that holds its functions whenever that one is free, and to another one only when it is
busy. A page with its own global allocator keeps nothing and sends its functions
every time. The log line of a preparation says how many were sent, for example
`ready, 973 library functions kept, 1 translated, 974 sent` the first time and
`ready, 974 library functions kept, 0 translated, 0 sent` after an edit.

The measurement confirms the cause found for 0.1.3: an edit of the 7-line page takes 6.33 to 6.57
ms instead of 10.04 to 10.17 ms, 3.5 to 3.8 ms less, and the 973 kept functions were expected to
cost 3.9 ms. The interpreter, which now finds a function in two lists, is as fast as before.

### A page that ends the process

`std::process::exit` was answered with 501, because the library asks the C library where the
variable `errno` of the thread is before it ends the process. The interpreter now answers that,
and the end of the process itself: the library flushes standard output, the destructors of
thread-local values run, as the C library runs them at `exit`, and the request is answered with
500 and `the program ended the process with exit code 3`. What the page printed is in the log as
usual. A test compares five cases with the native program, among them one where a destructor of
a thread-local value prints after `exit`.

### Services of the system

- **The place of `errno`.** Every request has one, four bytes on its heap, zero at first.
  `io::Error::last_os_error()` works.
- **The text of an error of the system.** Showing an `io::Error` that holds a number of the
  system, as `io::Error::from_raw_os_error(2)` does, asks the C library for its text. The
  interpreter asks the C library of the server, through the standard library of the server, so
  the page reads `No such file or directory (os error 2)` as a native program on the same
  machine does. The text is not written into the interpreter.
- **`strlen`**, which the library calls to read such a text.
- **`std::process::id()`** answers the process number of the server. The page runs in that
  process, and a panic message already names it as the number of the thread. A native program
  answers its own.
- **`is_terminal()`** answers `false` for standard input, standard output and standard error.
  What a page prints goes to the log of the server, not to a terminal.
- **Foreign functions are also found by the name they are linked under.** The library declares
  the place of `errno` as `errno_location` and links it as `__errno_location`, the text of an
  error as `strerror_r` linked as `__xpg_strerror_r`.

### The start of a thread is named

A page that starts a thread was answered with 501 and the name `getenv`, because the library
reads the variable `RUST_MIN_STACK` before it starts the thread. Now `std::thread::spawn`,
`thread::Builder::spawn` and `std::thread::scope` end with
`the program reached the start of a thread, which is not supported yet`.

### An unsigned parameter refuses a minus sign

`?count=-0` for a parameter `count: u8` was taken as zero. Rust itself refuses the text:
`"-0".parse::<u8>()` is an error, because an unsigned type takes no sign but `+`. The answer is
now 400, as for `-1`. It was found while the oracle of the new fuzz target was being written.

### A catalogue of calls

What the arithmetic got in 0.1.0, the calls now have. `tests/programs/calls.rs` holds 20 kinds of
call, from a direct call through function pointers made from functions and from closures,
closures behind `impl Fn`, `&dyn Fn`, `&mut dyn FnMut`, `Box<dyn FnOnce>` and `Rc<dyn Fn>`,
methods of a trait with static dispatch, through `&dyn`, `Box<dyn>` and `Rc<dyn>`, on a type
of size zero, after a conversion to the second supertrait and with `self: Box<Self>`, to a
`#[track_caller]` function and a function pointer in a struct and in an array. Each is called
with ten lists of arguments: one value; two values; a value of size zero before two values; `()`
between two values; two values between a `u128`, an `f32` and a `char`; an array of 96 bytes
between two values; a `&str`, a reference and a value; a slice between two values; a `Box`, a
value and a value of size zero; and a tuple of two values with an `i8`. Each list is filled with
28 types, from `()` and every integer size through floats, `char`, tuples with padding, structs,
enums with data, arrays, `&str`, `String`, `Vec`, `Box`, `Rc<str>`, slices, `Option` with a niche and `Result`. With four
values for each, that is 22,400 cases, and each is compared with the same file compiled into the
test process. The regular run takes every 29th, the deep run all of them, which takes 45 seconds.
All 22,400 agree. 0.1.2 cannot run the file at all, because it refuses `Rc<dyn Trait>` when the
page is prepared. The published 0.1.3 was asked for 120 cases chosen at random and answered all
of them like native Rust.

### A fourth fuzz target

The target `inputs` takes the value of a parameter from a query and compares how the interpreter
reads it with how Rust reads it: `str::parse` for the eight integer types up to 64 bits and for
`bool`, and the text unchanged. It also checks that percent-encoding a value and reading it back
gives the value. The other three targets reach the values of a query only through the request
line.

### Tests

70 tests, five more than 0.1.3:

- `kept_library_functions_are_sent_once_per_page_and_analysis_process` prepares a page, edits it,
  prepares 16 more pages so that the analysis process forgets the first, edits the first again,
  and turns the last into a page with its own global allocator and back. It reads from the log
  how many library functions each preparation sent, and checks every answer.
- `a_page_returns_to_the_analysis_process_that_keeps_its_functions` holds the first analysis
  process at the gate while a second page is prepared, so that two analysis processes each keep
  one page, and then edits both pages in turn six times. Every edit has to send no library
  function.
- `the_process_number_is_the_server_and_no_output_is_a_terminal`.
- `a_page_that_ends_the_process_prints_what_the_native_program_prints` compiles
  `tests/programs/exit.rs` natively, runs it for five values and compares the exit code and the
  output with the answer and the output of the page.
- `catalogue_of_calls_answers_like_native_rust` runs the catalogue above.
- `library_functions_are_translated_once_per_analysis_process` also checks how many functions each
  preparation sent, `rust_outside_the_scope_is_reported` expects the new message for a thread
  started with `spawn` and with `scope`, and `parameters_are_taken_from_the_address_by_name`
  expects 400 for `-0` as a `u8` and accepts `+2`.
- In the files of the review, `pages/d03-io-errors.rs` now agrees with the native program for all
  19 inputs, `pages/d02-environment.rs` differs for 4 instead of 5 and `pages/e02-output-more.rs`
  for 2 instead of 3. 141 of the 170 files agree for every input.

### Measured

All numbers were measured on the Linux test machine while it was quiet, with `measure.py`, three
runs each, except the phase `pause` with 15 starts per line and the phase `pages` with one run
per version, after the same start of the machine as the numbers of 0.1.1 to 0.1.3. The benchmark,
the first starts and the phases `pause` and `pages` ran in turn against `rusterpret` 0.1.3 as
installed from crates.io. For the four ways of the interface and for the measurement
`endurance` the numbers of 0.1.3 are those of its own section, measured the evening before.
Other processes used 0.02 to 0.03 processors during the runs. The numbers are in [`BENCHMARKS.md`](BENCHMARKS.md) with their method.

- **A request after an edit takes 3.4 to 5.2 ms less:** 6.33 to 6.57 ms against 10.04 to 10.17
  ms for a 7-line page, 7.99 to 8.22 ms against 11.60 to 12.00 ms for 59 lines, 36.13 to 36.40
  ms against 40.89 to 41.28 ms for a program of 196 lines, and 25.09 to 25.21 ms against 28.88
  to 29.30 ms for the page with a module. Through the HTTP API and MCP it is the same.
- **Preparations in the measurement `endurance` take 9 to 14 percent less:** 36.2 ms against
  40.8 to 41.5 ms with one client on a quiet machine, 102 to 104 ms against 114 to 116 ms on a
  busy machine.
- **The interpreter is as fast as in 0.1.3.** `fib(27)` takes 34.21 to 34.97 ms against 34.14 to
  34.73 ms, and an unchanged request, the first request of a fresh process and the eleven test
  programs take as long as before.
- **The server takes less memory:** 45 to 46 MiB with four clients against 51 to 57 MiB, all
  processes together 517 to 574 MiB against 616 to 674 MiB. With 24 pages it takes as much as
  before, about 3 MiB for each, because every page still gets its own copy of the kept functions
  the first time.
- **The program is 3 percent larger:** 1,291,024 bytes instead of 1,254,856, built in 6.1
  seconds instead of 5.8. The first start prepares the standard library in 14.16 to 14.66 s, as
  before.
- **Nothing became clearly slower.** The first request of a fresh process lay higher in the
  benchmark, 34.81 to 36.15 ms against 34.41 to 35.24 ms. It was measured again directly, 100
  starts of each program in turn, three times, and the medians were the same within 0.11 ms.
  The 95th percentile of the start until the port is open lies higher, 7.8 to 10.0 ms against
  7.2 to 7.5 ms, while the medians overlap, 6.58 to 6.93 ms against 6.60 to 6.71 ms. The start
  of the server did not change in 0.1.4, and this was not looked into further. An unchanged call
  of the large page lies 0.002 to 0.005 ms higher through three of the four ways, against
  numbers of 0.1.3 that were measured the evening before.

### Verification of 0.1.4

- 70 tests in `tests/acceptance.rs`, all on Linux. 69 of them start the real program and talk to
  it over HTTP or over its standard input, one keeps the six languages and the installer in step.
- New tests against 0.1.3: the five listed above. One compares with a native program that the
  test builds with `rustc`, one with 22,400 cases of a file compiled into the test program.
- `uv run --no-project testctl.py full` passed on the final state, on an isolated copy, with
  `RUSTERPRET_REFERENCE` set. Executed: format and lint of the program and of the fuzz package,
  the 70 tests, the check with the official TypeScript client over both transports, the deep
  random run with a new seed (every case of the catalogues of arithmetic and of calls, every one
  of the compiler's 70 files, every one of the 170 files of the review with its 19 inputs, and
  20,000 rounds each for the other comparisons and for random requests, nothing found in that
  budget), three minutes of fuzzing for each of the four targets (nothing found in that budget)
  and `cargo package`. Taken over from an earlier run: nothing. Skipped: Miri and Loom, because
  the script found no `unsafe`, no atomics and no `UnsafeCell` in `src/`. Incomplete: nothing.
  No schedule is set up, and the run says so.
- The measurements ran with `measure.py` on the code that is published: the benchmark three times
  against the installed 0.1.3 and three times against 0.1.4, in turn, the first request after a
  pause with 15 starts per line, the first start three times per version, three runs of the
  phase `interface`, three runs of the measurement `endurance` and one run of the phase `pages`
  per version. Every number the documents quote for 0.1.4 comes from these runs, except the
  direct comparison of the first request, which says how it was measured.
- Every command of the table "What was actually run" in the README was run on the final code, with
  the packaged crate installed outside the checkout. One line was not repeated: opening a page in
  a browser. The browser of that machine may not open local addresses.
- Not run: anything on macOS, anything on Windows, an assistant product connected to the MCP
  server, the phases `written` and `long` of `measure.py`, a measurement of several hours, more
  than four clients at once.

### Publication of 0.1.4

Published on 2026-11-30: the commit `e604164` with the tag `v0.1.4` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.4 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.4 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 7.4 seconds, the build 6.6 seconds. The first start of the installed command prepared the standard library in 14.7 seconds. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. It also served `examples/vorgaenge/`: A-101 and A-103 for `/vorgaenge?status=offen`. The installed command has 1,291,176 bytes, a little more than the build in the checkout, because the paths compiled into it are longer.
- The interface of the installed command: started as `rusterpret mcp` on a copy of `examples/site`, it answered the official TypeScript client for MCP with eleven tools, three prompts and the files of the folder, and `run` returned `42` for `/double` with `x=21`. Started with `--port`, the tool `about` named the address, and `curl` got `42` there while the client was connected.
- An update: the same line, run for a directory that held `rusterpret` 0.1.3, replaced it with 0.1.4 in 6.7 seconds. The first start after it prepared the standard library again, in 14.4 seconds. The folder of 0.1.3 stayed in the cache folder next to the new one, with 101 MB and 101 MB.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.4. 29 seconds in total, 6.7 seconds for the build. The installer of rustup reported again that the home directory was not the one of the user, and went on. A new bash in that home directory found `rusterpret`, and `hello.rs` answered `42`, then `48`.
- A fresh clone of the repository passed `cargo test` with 70 tests.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine. The same check on a Mac is not possible at present: there is no Mac for this project.

### Not supported yet in 0.1.4

Everything listed for 0.1.3 still applies, except `std::process::exit`, `std::process::id()`,
`is_terminal()`, the text of an error of the system and `io::Error::last_os_error()`.

### Mistakes and what they taught in 0.1.4

- **A change that every foreign function goes through was checked with the case it was made for.**
  Finding foreign functions by the name they are linked under made `__errno_location` work, and
  the test for it passed. It also made every panic end with 501, because the function that
  reports a panic is linked under another name. The next test with a panic showed it before
  anything was committed as finished. The name of the link is now tried first and the name of the
  item after it. Rule: a change on a way that all calls of one kind take is followed by the whole
  suite before the next step, not by the test of the new case.
- **A range compared on other readings, and a sentence about one way said of all.** The first
  draft of the measured numbers compared all processes of 0.1.4 after 20,004 preparations with
  those of 0.1.3 over every reading from 4,004 on, and gave the difference of the browser's way
  as that of every way. The translators found both while they checked the numbers against the
  tables. Rule: a range quoted against another one comes from the same readings, and a sentence
  about several rows of a table is checked against every row.

## 0.1.3 (2026-11-30)

0.1.3 corrects the interpreter. Several of its errors returned wrong results without any
message. The two worst: a closure that was used as a function pointer got its arguments shifted
by one place, and a trait object that was converted to its second supertrait called the wrong
method. Both are in every version since 0.0.3, which was checked by running 0.0.3, 0.1.0, 0.1.1
and 0.1.2. The first was found by accident, while a smaller fault from the list of open work was
being corrected, and it led to a review of how the interpreter calls functions and how a request
ends. That review found more: panic messages that named the wrong line, ordinary library calls
such as `collect::<Result<Vec<_>, _>>()` and `text.contains("fox")` that were answered with 501,
a global allocator of the page that was never called, and values on the stack that were not
aligned. The interface for programs is unchanged. 0.1.3 was developed and tested on Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04) and has not been run on a Mac or on Windows.

### A closure used as a function pointer returned a wrong result

```rust
pub fn run(x: i32) -> i32 {
    let first: fn(i32, i32) -> i32 = |a, b| a * 10 + b;
    let second: fn(i32) -> i32 = |a| a + 1;
    first(x, 3) * 1000 + second(x)
}
```

Native Rust answers `53006` for `x=5` and `73008` for `x=7`. Rusterpret 0.1.2 answered `30004`
for both, with status 200.

- **The cause.** The interpreter handed the arguments of a call to the called function by
  position. A closure that captures nothing is a value of size zero, and the function the compiler
  makes for it takes that value as its first parameter. A call through a function pointer does
  not pass it. So the first argument landed in the place of the empty value, every other argument
  one place too early, and the last parameter was never written. The function read there what an
  earlier call had left on the stack, or zero on a fresh stack.
- **The correction.** A value of size zero takes no place in a call, on the side of the caller
  and on the side of the called function, as in the calling convention of Rust itself. That holds
  for every call: direct, through a pointer, through a trait object, and with the arguments of a
  closure that the compiler passes as a tuple.
- **Who was affected.** Every program that converts a closure into a function pointer: a table of
  `fn` values written as closures, a callback parameter of type `fn(...)` that is given a
  closure, and `thread_local!`, because the standard library keeps the access function of every
  thread-local value as exactly such a pointer. That is how it was found: a page with two
  thread-local values ended with `invalid memory access at address 0x1`, and the `1` was the
  value of the first one, read as a pointer by the second.
- **Why no test had seen it.** The tests of function pointers used function items, `fn name`,
  and never a closure. The README said of its table of the language that every row is covered
  by a test that compares with native Rust. That was true of every row and not of every form a
  row has.

### A trait object converted to its second supertrait called the wrong method

```rust
trait Named {
    fn name(&self) -> String;
}

trait Measured {
    fn size(&self) -> i32;
}

trait Figure: Named + Measured {}

struct Disc(i32);

impl Named for Disc {
    fn name(&self) -> String {
        String::from("disc")
    }
}

impl Measured for Disc {
    fn size(&self) -> i32 {
        self.0
    }
}

impl Figure for Disc {}

pub fn run(x: i32) -> i32 {
    let figure: &dyn Figure = &Disc(x);
    let measured: &dyn Measured = figure;
    measured.size()
}
```

Native Rust answers `x`. Rusterpret 0.1.2 answered `4` for 5, 7 and 21, with status 200.

- **The cause.** A trait object carries a pointer to the table of its methods. The table of
  `Figure` begins like the table of its first supertrait, so a conversion to `Named` can keep the
  pointer. For every other supertrait the table of `Figure` holds a pointer to a table of its
  own, and the conversion has to load it. The interpreter kept the old pointer in every case, so
  `size` was looked up in the place where the table of `Figure` has `name`.
- **The correction.** The conversion asks the compiler in which place of the table the pointer
  for the supertrait lies and loads it from there, as the compiler's own code generation does.
  It was found by reading that code after the first error, not by a failing page.
- **Who was affected.** Every program that converts a trait object to a supertrait other than
  the first one, with `&dyn`, `Box<dyn>` or another pointer. The conversion has been part of
  stable Rust since 1.86.

### `Box<dyn FnOnce>` can be called

A boxed closure of the kind `FnOnce` ended with status 500 and `invalid memory access`, with a
closure that captures something and with one that does not. Calling it moves a value of unknown
size out of the box, and the interpreter passed that value as if it had a size. Such a value is
now passed as what it is in compiled Rust, a pointer to it together with its table of methods.

### `Rc<dyn Trait>`, `Arc<dyn Trait>` and `Rc<[T]>`

Turning an `Rc` or an `Arc` of a value into one of a trait object or of a slice was answered
with 501. In the pinned toolchain the pointer inside them is a pattern type, a pointer that is
never null, and the conversion did not look through it. It does now. `Box<dyn Trait>` and
references were not affected.

### Panic messages named the wrong line

```rust
            value
                .or(None)
                .unwrap()
```

For a call written as a method, the interpreter took the place where the whole expression
begins as the place of the call, and the compiler takes the place of the method name. In one line
that moves the column. In a chain over several lines it names another line: with these three
lines as lines 27 to 29 of a file and `value` being `None`, native Rust reports `29:18` and
Rusterpret 0.1.2 reported `27:13`. Every `unwrap`, `expect`, `borrow_mut` and
`Location::caller()` behind a method call was affected. The interpreter now takes the place the
code generation of the compiler takes.

Two more errors with the place of the caller:

- **A `#[track_caller]` method called through a trait object** ended with status 500 and
  `invalid memory access`. Indexing a `&dyn Index<usize, Output = u32>` out of its bounds was
  enough, because `Index::index` carries that attribute. The caller did not pass its place in a
  call through a table of methods.
- **`#[track_caller]` on `run` itself** was answered with `internal interpreter error`. Nothing
  in the program calls `run`, so it now gets the place of its own definition, as a function does
  that is called through a pointer.

### Constructors of the library as functions

`Some`, `Ok`, `Err`, `Wrapping`, `Reverse` and the other constructors of types from the library,
used as a function value as in `.map(Some)`, were answered with 501 and "for which the compiler
has no MIR". The library does that itself in ordinary code, so these were answered with 501 too:
`collect::<Result<Vec<_>, _>>()`, `collect::<Option<Vec<_>>>()`, `.cycle().skip(n)` and
`.chain(..).nth(n)`, the last two only when they skip far enough. The compiler keeps the body of
a constructor in the form it uses for evaluation at compile time, and the interpreter now takes
it from there. Constructors of the page's own types had worked.

### Searching in text reached vector instructions

`text.contains("fox")` was answered with 501 and the name `simd_splat` when the pattern had 2 to
32 bytes and the text at least 15 bytes more than the pattern, and `is_ascii()` with 501 and
`simd_or` from 64 bytes on. On x86_64 the library searches such texts with vector instructions,
also in the form in which Rusterpret prepares it. The interpreter now carries out the vector
operations the library uses, one lane after the other: the arithmetic
and bitwise operations, the comparisons, `simd_splat`, `simd_bitmask`, `simd_shuffle`,
`simd_select`, `simd_cast`, the reductions with and, or and xor, the saturating addition and
subtraction, and reading and writing one lane. With them `find`, `rfind`, `matches`, `split` and
`replace` with a text pattern work on long texts, and so do 22 functions of
`std::arch::x86_64` for SSE2 that the test program calls. Vector operations beyond these, on
floating point numbers for example, are still answered with 501.

### A global allocator of the page was never called

A page with `#[global_allocator]` ran with the allocator of the interpreter, and a counting
allocator counted nothing: native Rust answers `1` for one `Box::new`, Rusterpret 0.1.2 answered
`0`. The interpreter now calls the allocator of the page for every allocation, and that allocator
can pass the work on to `std::alloc::System`. Such a page is prepared without the kept library
functions, because those were translated for the allocator of the interpreter, so its
preparation takes longer.

### Values aligned to more than 16 bytes on the stack

A local value of a type with `#[repr(align(128))]` lay at an address that was not a multiple of
128: native Rust answers `0` for the remainder, Rusterpret 0.1.2 answered `32` or `96`. On the
heap and in a `static` the address was right. A function with such a value now gets its part of
the stack at an address that fits, up to 4096 bytes. Above that the page is answered with 501.

### Thread-local values with a destructor

A `thread_local!` whose type has a destructor, a `RefCell<Vec<T>>` or a `RefCell<String>` for
example, was answered with 501 and the name `pthread_key_create`, when the error with the
function pointer did not end the page first. The standard library registers the destructor of
such a value with the C library, through `__cxa_thread_atexit_impl`, and where that function is
missing with a key of the thread library, which is what the 501 named. The interpreter now takes
the first call itself: it keeps the registered destructors and runs them when the request ends,
the last registered first, which is the order of the C library at the end of the main thread.
Thread-local values without a destructor had worked before.

### A request starts and ends like a process

Every request runs in memory of its own, like a program that is started for it. What the
runtime of the standard library does around `main` was missing around `run`:

- **Before `run`** the library notes which thread is the main thread, the first statement of
  `std::rt::init`. The interpreter now calls the two functions of that statement,
  `thread::current_id` and `thread::main_thread::set`. A panic message begins with
  `thread 'main'` as in a native program, where it said `thread '<unnamed>'` before.
- **After `run`** the library runs `std::rt::cleanup`, which writes out what is left in the buffer
  of standard output. The interpreter now calls it when `run` has returned and when a panic has
  left `run`, the two cases in which a native program does. After that it runs the destructors of
  the thread-local values. **What a page prints without a line feed at its end is no longer
  lost**, which the review of 0.1.2 had found.
- **The value of a panic that leaves `run` is dropped**, with its destructor, before the cleanup,
  as the runtime does with a panic that leaves `main`. It was never dropped before.
- **Not after an abort**, as in a native program, and not when the interpreter itself stops a
  page, at a limit or at something it cannot run. What stood in the buffer then is not written.
- **`std::thread::current()` works** and names the thread `main` with the `ThreadId` 1, as in a
  native program. It was answered with 501. The library allocates the handle of a thread with
  the allocator of the system and registers its cleanup with a key of the thread library, and
  both are calls to the C library. The interpreter now takes `malloc`, `calloc`, `realloc`,
  `free` and `posix_memalign` itself, on its own heap, with the size of a block kept in front
  of it, and `pthread_key_create`, `pthread_setspecific` and `pthread_getspecific`. So
  `std::alloc::System` can be used in a page as well. The destructor of a key is never run:
  a native program does not run it at the end of its main thread either, which the test
  program shows.
- **The price.** Every request executes 439 steps of the library around the page, 75 before it
  and 364 after it. `doubled.rs`, the smallest page of the benchmark, has 447 steps where it
  had 8. What that costs in time is under "Measured". The functions that run around a page are
  private to the library and are found by their path. An analysis process looks for them once
  and keeps them with the translated library functions.

### Smaller corrections

- **A caught panic no longer keeps memory.** For the answer to a panic that leaves the page the
  interpreter writes the message of every panic into a text of its own, and it never freed that
  text, which takes about twice the length of the message. After 20 caught panics with a message
  of 10,000 bytes, 402,040 bytes were still allocated, and a page that caught 5,000 of them
  ended at the limit of the heap, where native Rust returns. The text is now freed as soon as
  the interpreter has read it.
- **`std::env::args()` and `std::env::vars()` are answered with 501.** They returned nothing, as
  if the page were a process without arguments and without an environment, where a native
  program has at least its own name. Asking for one variable with `std::env::var` was answered
  with 501 before, and the three now behave alike.
- **`Backtrace::capture()` returns a backtrace with the status `Disabled`**, as a native program
  does when neither `RUST_LIB_BACKTRACE` nor `RUST_BACKTRACE` is set. It was answered with 501,
  because the library asks for the first of these variables, and the interpreter answered only
  for the second. It now says of both that they are not set.
- **`fetch_max`, `fetch_min` and `fetch_nand` of the atomic types**, `std::hint::spin_loop()` and
  `std::thread::yield_now()` work. They were answered with 501.

### Two checks against this kind of error

The first error stayed hidden because nothing compared the two sides of a call, and because the
parameter that was never written often read zero. Two things now stand against that:

- **The number of arguments is checked.** When a page is prepared, every direct call in it is
  compared with the function it calls, and a call through a pointer is compared when it happens.
  A difference ends the preparation or the request with `internal interpreter error` instead of
  running on. With the old way of passing arguments put back in for a trial, the page above
  answered `a call through a pointer with the wrong number of arguments` instead of `30004`.
  Foreign functions with a variable number of arguments, of which the library calls one, are
  the exception.
- **The tests run with marked memory.** When the environment variable `RUSTERPRET_MARK` is set,
  every byte of the stack and of the heap that the program has not written holds `0xA5` instead
  of zero, so a value that is read without having been written is not plausible by accident. The
  tests set it for every server they start. Without it the memory is zero, as before, and one test
  checks both.

### Tests

65 tests, nine more than 0.1.2:

- `closures_as_function_pointers_and_thread_locals_answer_like_native_rust` runs
  `tests/programs/pointers.rs` for 128 fixed and 100 seeded random values of `x` and compares
  every answer with the same file compiled natively: closures as function pointers with no, one,
  two and three arguments of different sizes, with a tuple, with zero-sized arguments in every
  position, function pointers in a struct, in an array, in a static and as the result of a
  function, a function pointer and a function item passed where a closure is expected,
  `Box<dyn Fn>`, `Box<dyn FnOnce>` with and without captured values, a list of boxed closures called
  through a `Box<dyn FnMut>`, `&dyn Fn`, `Rc<dyn Fn>`, `Arc<dyn Fn>`, `Rc<dyn Trait>`, `Rc<[T]>`,
  a trait object converted to its first and to its second supertrait as a reference and as a box,
  values aligned to 64 and to 4096 bytes on the stack, on the heap and as arguments, and four
  thread-local values, two of them with a destructor.
- `caller_locations_and_constructors_as_functions_answer_like_native_rust` does the same with
  `tests/programs/callers.rs`: the line and the column of `Location::caller()` behind method
  calls in one line and in a chain over several lines, behind a function pointer and behind
  trait objects with and without `#[track_caller]`, an index out of bounds through
  `&dyn Index`, `#[track_caller]` on `run`, the constructors `Some`, `Ok`, `Wrapping`, `Reverse`
  and `ControlFlow::Break` as functions, `collect` into `Result` and into `Option`,
  `cycle().skip(n)`, `chain(..).nth(n)`, and `fetch_max`, `fetch_min` and `fetch_nand`.
- `searches_in_text_and_vectors_of_the_processor_answer_like_native_rust` does the same with
  `tests/programs/text.rs`: ten patterns in a text of 113 bytes and in three times that text
  with `contains`, `find`, `rfind`, `matches` and `split`, `is_ascii` on six texts and slices
  on both sides of 64 bytes, and 22 functions of `std::arch::x86_64` on vectors of 16 bytes.
- `a_page_prints_what_the_native_program_prints_until_its_end` compiles
  `tests/programs/printing.rs` to a native program with a `main` that calls `run`, starts it for
  each of 21 cases with its standard output and its standard error in one file, and compares the
  exit code and that file with the status, the answer and the output of the page. Among the
  cases: output without a line feed, after a line, longer than the buffer, mixed with standard
  error, with a lock that is never given back, through a `BufWriter`, flushed by the page, around a
  caught panic, from a destructor, before a panic that leaves the page with and without a
  message, from the destructors of thread-local values in both orders of registration and
  after a panic, an `unwrap` at the end of a chain over three lines, a panic inside a generic
  function of the library, and a panic whose value has a destructor. The comparison leaves out
  two things that differ by nature: the number in parentheses after the name of the thread in
  a panic message, and the line `note: run with RUST_BACKTRACE=1`, which the interpreter does
  not print.
- `a_page_is_the_main_thread_of_a_process_with_the_allocator_of_the_system` compares
  `tests/programs/process.rs` with the native program in the same way, in 7 cases: the name and
  the `ThreadId` of the current thread, two keys of the thread library with a destructor that must
  not run, blocks of six sizes and alignments from `std::alloc::System`, allocated, zeroed,
  enlarged, reduced and given back, and a panic after the handle of the thread was made.
- `a_global_allocator_of_the_page_is_called_like_in_the_native_program` compares
  `tests/programs/allocator.rs` with the native program in 8 cases: how often the allocator of
  the page is asked to allocate, to allocate zeroed memory, to resize and to free, and for how
  many bytes, while a `Box`, a growing `Vec`, a zeroed buffer, texts, a list of texts and an
  `Rc` are made and dropped, and how many blocks are left after 20 caught panics.
- The test of what is not supported, `rust_outside_the_scope_is_reported`,
  now also expects 501 for `std::env::args()` and for `std::env::vars()`, and the status
  `Disabled` from `Backtrace::capture()`.
- `memory_nobody_wrote_is_marked_in_the_tests_and_zero_otherwise` reads memory that was just
  allocated, with and without `RUSTERPRET_MARK`.
- `a_value_aligned_beyond_a_page_on_the_stack_is_reported` expects 501 for a local value
  aligned to 8192 bytes.
- `pages_of_the_review_answer_like_native_rust_where_they_did` runs the 170 files of the review
  described below, which are in `tests/review/`. It compiles each to a native program, runs it
  and the page with 19 inputs, and compares how both end, what they return and what they print.
  For 140 files every input has to agree. For the other 30 the test holds how many inputs
  differ, and fails when that number changes in either direction. The regular run takes every
  seventeenth file, the deep run all of them, which takes 17 minutes.

### An independent review of calls and of the end of a request

After the first corrections a reviewer who had not written the interpreter attacked the built
program, as before 0.1.2, this time not at the interface but at the language. The reviewer had
a tool that compiles a page to a native program, runs it, runs the same page through the
interpreter and compares how both end, what they return and what they print. In 94 pages on
every way to call a function, on the shapes of arguments and results, on the order of
evaluation and of destructors, on thread-local values and on the end of a request, the reviewer
found eleven differences:

| Found | Kind | In 0.1.3 |
| --- | --- | --- |
| the place of a method call in `Location::caller()` and in panic messages | wrong result | corrected |
| a global allocator of the page is never called | wrong result | corrected |
| values aligned to more than 16 bytes on the stack | wrong result | corrected |
| a `#[track_caller]` method through a trait object | status 500 for valid Rust | corrected |
| `#[track_caller]` on `run` | status 500 for valid Rust | corrected |
| the value of a panic that leaves the page is not dropped | missing output | corrected |
| the path of the library in a panic message | other text | stays, see below |
| constructors of the library as functions | 501 | corrected |
| vector operations inside the library | 501 | corrected for what the library uses in text |
| the crate of a page is called `rusterpret_source` in `type_name` and `module_path!` | other text | stays, see below |
| the output of a page in an answer of the interface ends after 1 MiB | by design | stays, `printed_bytes` gives the whole length |

The two errors that the developer had found before the review, the closure as a function
pointer and the conversion to the second supertrait, the reviewer was told about, with the
instruction to test their surroundings hard. Nothing more was found there. What the review
reached and the interpreter still refuses with 501 is in the list of what is not supported.

In a second pass the reviewer left the calls and wrote what a page would contain: 34 programs
of 100 to 250 lines, among them a table of records, a template engine, a reader and a writer
for JSON, a converter from Markdown, a calendar, money with rounding, text layout with Unicode,
a search index and a small regular expression, each with 12 inputs. 403 of these comparisons
agreed with native Rust and 5 ended at the limit of steps. Then the methods of the library
followed, with long inputs: searching in texts of up to 1,000 bytes, the classification of
every character up to `0x40000`, the family of `sort` for up to 1,500 elements, the
collections against a model, about 70 iterators at 12 positions each, the formatting and
parsing of integers and of about 4,000 floating point numbers. Of the pages of the first pass,
78 ran again, with 1,705 comparisons that agreed. This pass found:

| Found | Kind | In 0.1.3 |
| --- | --- | --- |
| a caught panic keeps the memory of its message | status 500 after many panics | corrected |
| `std::env::args()` and `std::env::vars()` return nothing | wrong result | corrected to 501 |
| `Backtrace::capture()` | 501 | corrected |
| a `HashMap` with a fixed hasher is walked in another order | other result where Rust specifies none | stays, see below |
| `Backtrace::force_capture()` has the status `Unsupported` | other result | stays, see below |
| a global allocator of the page sees more allocations for a panic | other result | stays, see below |
| the text of a `TypeId` of a library type | other text | stays, see below |
| the path of the library in a panic message has two forms in a native program | other text | stays, see below |

The pages of both passes and the smallest program for every difference are in the repository,
in `tests/review/`, and a test runs them from now on. The tool of the reviewer and the result
of a run are in `research/2026-11-29-review/`. Run once more on the code that is published,
with 19 inputs for each of the 170 files, 2,931 of 3,230 comparisons agree. `results.md` in
that folder lists the 299 that do not, with the reason for each: 69 are answered with 501, 85 show
what stays different (the path of the library, the name of the crate, the table of a
`HashMap`, a forced backtrace, the text of a `TypeId`), 76 count the allocations of a panic or
of a `HashMap`, 41 return or print more than the interface gives back in one answer, 27 end at
the limit of steps, and one cannot be compared.

### Measured

All numbers were measured on the Linux test machine while it was quiet, with `measure.py`, in turn
against `rusterpret` 0.1.2 as installed from crates.io, three runs each, after the same start of
the machine as the numbers of 0.1.1 and 0.1.2. Other processes used 0.02 to 0.05 processors
during the runs. The numbers are in [`BENCHMARKS.md`](BENCHMARKS.md) with their method.

- **The interpreter is as fast as in 0.1.2.** `fib(27)` takes 33.19 to 33.83 ms against 33.36 to
  33.44 ms.
- **An unchanged request takes 0.006 to 0.021 ms longer,** through the browser's way, the HTTP
  API and MCP alike: 0.377 to 0.378 ms against 0.370 to 0.371 ms for a small page through the
  API. That is the price of the 439 steps around every page.
- **A request after an edit takes 0.1 to 1.1 ms longer:** 9.98 to 10.07 ms against 9.68 to 9.89
  ms for a 7-line page, and 41.15 to 41.21 ms against 40.40 to 40.80 ms for a program of 196
  lines. One cause was looked for and found: a prepared page carries every kept library
  function from the analysis process to the server, and 0.1.3 keeps 973 from the start where
  0.1.2 kept 924. A direct comparison gave about 0.004 ms for each kept function, in both
  versions, which is 0.2 ms for the 49 more. That explains the small pages. For the larger ones
  it explains a part, and the rest was not isolated. It is not corrected in this version. It
  is the first item of the open work.
- **The first request of a freshly started server takes 34.6 to 34.9 ms against 33.5 to 34.3
  ms,** for the same reason.
- **A request that the step limit stops takes 520 to 525 ms against 512 to 516 ms.** The cause
  was not isolated.
- **Memory is a little higher.** With four clients the server takes 51 to 57 MiB against 45 to 56
  MiB, and all processes together 616 to 674 MiB against 574 to 653 MiB.
- **The program is 3 percent larger:** 1,254,856 bytes instead of 1,213,016, built in 5.8 seconds
  instead of 5.6. The first start prepares the standard library in 13.70 to 14.55 s, as before.
- **A first series** of the benchmark alone had run in the afternoon, on an earlier state. It
  showed both costs, and after it the analysis process was changed to look for the functions
  around a page once instead of at every preparation. That did not remove the second cost.

### Verification of 0.1.3

- 65 tests in `tests/acceptance.rs`, all on Linux. 64 of them start the real program and talk to
  it over HTTP or over its standard input, one keeps the six languages and the installer in step
  and refuses a placeholder left in a document.
- New tests against 0.1.2: the nine listed above. Four of them compare with a native program
  that the test builds with `rustc`, three with the same file compiled into the test program.
- `uv run --no-project testctl.py full` passed on the final state, on an isolated copy, with
  `RUSTERPRET_REFERENCE` set. Executed: format and lint of the program and of the fuzz package,
  the 65 tests, the check with the official TypeScript client (32 checks over each transport),
  the deep random run with a new seed (every case of the catalogue of arithmetic, every one of
  the compiler's 70 files, every one of the 170 files of the review with its 19 inputs, and
  20,000 rounds each for the other comparisons and for random requests, nothing found in that
  budget), three minutes of fuzzing for each of the three targets (nothing found in that
  budget) and `cargo package`. Taken over from an earlier run: nothing. Skipped: Miri and Loom,
  because the script found no `unsafe`, no atomics and no `UnsafeCell` in `src/`. Incomplete:
  nothing. No schedule is set up, and the run says so.
- The review described above: two passes by a reviewer who had not written the code, with the
  built program and a tool that compares with native Rust. The program has not changed since
  the build the reviewer ran last.
- The measurements ran with `measure.py` on the code that is published: the benchmark three times
  against the installed 0.1.2 and three times against 0.1.3, in turn, the first request after a
  pause with 15 starts per line, the first start three times per version, three runs of the
  phase `interface` and three runs of the measurement `endurance`. Every number the documents
  quote for 0.1.3 comes from these runs, except the numbers they call those of the first series
  and of the direct comparison of kept library functions.
- Every command of the table "What was actually run" in the README was run on the final code, with
  the packaged crate installed outside the checkout. One line was not repeated: opening a page in
  a browser. The browser of that machine may not open local addresses.
- Not run: anything on macOS, anything on Windows, an assistant product connected to the MCP
  server, a client of the revision `2026-07-28` that somebody else wrote, the phases `written`,
  `pages` and `long` of `measure.py`, a measurement of several hours, more than four clients at
  once.

### Publication of 0.1.3

Published on 2026-11-30: the commit `19c4e2f` with the tag `v0.1.3` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.3 on crates.io. Everything was pushed and published from the Linux machine. The version was ready in the evening of 2026-11-29, and its full test run passed then. The release waited until the next day because the developer could not work in between, and the full test run was repeated on the commit that was published.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.3 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 8.6 seconds, the build 7.6 seconds. The first start of the installed command prepared the standard library in 19.7 seconds, while other work was running on the machine. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. It also served `examples/vorgaenge/`: A-101 and A-103 for `/vorgaenge?status=offen`. The installed command has 1,254,872 bytes, a little more than the build in the checkout, because the paths compiled into it are longer.
- The interface of the installed command: started as `rusterpret mcp` on a copy of `examples/site`, it answered the official TypeScript client for MCP with eleven tools, three prompts and the files of the folder, and `run` returned `42` for `/double` with `x=21`. Started with `--port`, the tool `about` named the address, and `curl` got `42` there while the client was connected.
- An update: the same line, run for a directory that held `rusterpret` 0.1.2, replaced it with 0.1.3 in 6.6 seconds. The first start after it prepared the standard library again, in 14.8 seconds. The folder of 0.1.2 stayed in the cache folder next to the new one, with 101 MB and 101 MB.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.3. 54 seconds in total, 6.5 seconds for the build. The installer of rustup reported again that the home directory was not the one of the user, and went on. A new bash in that home directory found `rusterpret`, and `hello.rs` answered `42`, then `48`.
- A fresh clone of the repository passed `cargo test` with 65 tests.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine. The same check on a Mac is not possible at present: there is no Mac for this project.

### Not supported yet in 0.1.3

Everything listed for 0.1.2 still applies, except the lost output without a line feed and, of
the vector operations, the ones named above. Found while this version was made, and not
corrected in it:

- **`std::process::exit` is answered with 501.** The output is flushed before, as in a native
  program, but what the request should answer when a page ends the process is not decided.
- **What stood in the buffer of standard output when the interpreter stopped a page is not
  written.**
- **A panic message has no line about `RUST_BACKTRACE`,** and the number in parentheses after
  the name of the thread is the process number of the server.
- **The crate of a page is called `rusterpret_source`.** `std::any::type_name` and
  `module_path!` show that name, where a native build shows the name of the file.
- **`Backtrace::force_capture()` returns a backtrace with the status `Unsupported`**, where a
  native program captures one.
- **A `HashMap` with a fixed hasher is walked in another order than in a native program,** and
  takes another amount of memory. The library is prepared in the form it has for Miri, and in
  that form the table of a `HashMap` is laid out without vector instructions. Rust does not
  specify the order, and with the default hasher it differs from run to run anyway.
- **A global allocator of the page sees more allocations for a panic,** six where a native
  program makes three: the interpreter writes the message into a text for its own answer.
- **The number in the text of a `TypeId`** of a type from the library, as `{:?}` shows it, is
  another one than in a native program, because the library is prepared in another form than
  the one that is distributed.
- **A panic inside the library always names the file in the folder of the toolchain.** A native
  program does that for library code that is compiled together with the program, which are the
  generic and the inline functions, and names
  `/rustc/5f4effd579500175af844241eb179e756190f1e7/library/…` for code that was compiled with
  the library. `Vec::swap_remove` with an index that is too large is a case of the second kind.
  Preparing the library with rewritten paths was tried and taken back, because it turns the
  difference around: then the generic functions differ.
- **Reached by the review and answered with 501:** `Condvar` and `Barrier`, which wait in the
  system, `std::thread::available_parallelism()`, `std::process::id()`, reading standard input,
  `is_terminal()`, the text of an error of the system (showing an `io::Error` made with
  `from_raw_os_error`, and `io::Error::last_os_error()`), `async` closures, and vector
  operations other than the ones named above.
- **Reached by the second pass of the review and answered with 501:** `std::thread::sleep`
  for more than nothing, `env::current_dir()`, `env::temp_dir()`, `env::set_var`,
  `env::current_exe()`, `thread::park_timeout`, `Path::exists()`, the name of a host in
  `to_socket_addrs`, and `Command`.
- **A value on the stack can be aligned to 4096 bytes at most.**

### Mistakes and what they taught in 0.1.3

- **A row was tested in the form that came to mind.** Function pointers were tested with function
  items, boxed closures with `Fn`, shared pointers without trait objects, thread-local values
  without a destructor, conversions to a supertrait with one supertrait. Each of these has a
  second form that the language treats differently, and each second form was broken. Two of them
  returned wrong results. Rule: a feature is tested in every form the language has for it, taken
  from the reference and not from memory, as the arithmetic was in 0.1.0. The calls are the next
  catalogue.
- **An honest 501 can still be a hole in the middle of ordinary code.** `text.contains("fox")`
  and `collect::<Result<Vec<_>, _>>()` were refused correctly, with the name of what was
  missing, and in no version had a test asked for them, because the test programs used short
  texts and never collected into a `Result`. Rule: the test programs are not only written by
  the developer. A reviewer who is told to write the Rust a page would contain finds the calls
  the developer does not make.
- **The program of the reviewer was replaced while the reviewer worked.** The developer copied
  a newer build over it twice during the second pass without a word, and four findings stopped
  reproducing in the middle of the reviewer's work. The reviewer noticed the time of the file
  and ran everything again. Rule: the program under review is replaced between two passes, or
  with a message to the reviewer that names the time.
- **A translation written from what the type looks like.** The conversion of a trait object kept
  the pointer to the table because both types are trait objects. The compiler's own code for the
  same conversion is short and says when that is right. Rule: where the interpreter does
  what the code generation of the compiler does, that code is read first, at the pinned commit.
- **A wrong answer that looked right on a clean stack.** The parameter that was never written
  read zero as long as nothing had used the stack before, and zero was often the right value. The
  error showed only when an earlier call had left something else there. Rule: the tests run with
  memory that is marked instead of zeroed, so that reading what nobody wrote cannot give a
  plausible value.
- **The claim was larger than the proof.** The README said every row of its table is covered by a
  comparison with native Rust. A row with one tested form is not covered. The sentence now says
  what is compared.

## 0.1.2 (2026-11-29)

0.1.2 gives Rusterpret an interface for programs: an MCP server and an HTTP API. What a person does
with Rusterpret by hand, an assistant or a script can now do as well. The interpreter and the part
of the language it runs are those of 0.1.1. It was developed and tested on Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04) and has not been run on a Mac or on Windows.

### Eleven operations

| Operation | What a person does by hand instead |
| --- | --- |
| `about` | read the first lines the server prints |
| `pages` | look into the folder |
| `describe` | open the page and read the diagnostic, or read the signature of `run` |
| `run` | open the address of a page with values in the query |
| `get` | open any address |
| `evaluate` | save a file, open it and delete it again |
| `read` | open a file in the editor |
| `write` | save a file in the editor, or copy a picture into the folder |
| `move` | rename or move a file |
| `remove` | delete a file or an empty folder |
| `log` | read the terminal the server runs in |

- **One implementation, three ways in.** The HTTP API, MCP over standard input and MCP over HTTP
  call the same function for every operation, and a page is run through the function that answers
  a browser's request. A test makes the same calls through all three ways and compares the
  results.
- **A page that fails is a result.** `run`, `get` and `evaluate` return the status a browser gets,
  with the diagnostic or the message of the panic in the body. Only what the interface itself
  refuses is an error, with one of five kinds: `invalid`, `unauthorized`, `denied`, `missing` and
  `failed`.
- **`describe` says what a page takes.** It prepares the page as a request would and returns the
  parameters of `run` with their Rust types and an example value each, what `run` returns, the
  files the page was built from, and the compiler's diagnostic when it does not compile.
- **`evaluate` runs source that is not on disk.** The text is analysed by an analysis process like
  a page, its modules are read from the served folder, and nothing of it is kept.
- **`read` and `write` carry any file.** Text travels as text. A file that is not plain text
  travels in base64, and `encoding` says which of the two it is.
- **`log` returns what the terminal shows.** The server now keeps the last 2,000 lines of its log,
  512 KiB of text at most, in a ring that is laid out once when the server starts.
  A caller that passes the number of the last line it saw gets only what came after it. A line of
  more than 1,024 bytes is cut and ends with its whole length, so a page that prints much cannot
  fill the memory of the server.
- **Files stay inside the served folder.** A path that leaves it, a name that starts with a dot
  and a link that leads outside are refused. `move` replaces nothing, and `remove` takes one file
  or one empty folder, so no single call destroys more than one file. When one file is served
  instead of a folder, only this file can be read and written.

### The MCP server

- **`rusterpret mcp <folder>`** speaks MCP over standard input and standard output, which is how a
  client starts a local server. Nothing listens on a port. The log goes to standard error.
- **`rusterpret mcp <folder> --port <port>`** serves the site to a browser as well, so a person
  watches the pages an assistant writes. `about` returns the address.
- **Tools.** The eleven operations, each with an input schema and an output schema. A result comes
  as `structuredContent` and as the same JSON in a text block. A refused operation is a result
  with `isError` and no `structuredContent`, because the output schema describes the successful
  result and a client checks against it.
- **Resources.** Every file of the served folder under its `file://` address, and one template
  for a file by its path.
- **Prompts.** `new-page`, `fix-page` and `explain-page` lead an assistant through the tools. A
  test checks that every tool and every member of a result a prompt names exists.
- **Two generations of the protocol.** A request whose `_meta` names the revision `2026-07-28` is
  answered without a handshake, with `resultType`, caching hints and the identity of the server.
  Every other request is answered as the revisions with `initialize` expect: `2025-11-25`,
  `2025-06-18`, `2025-03-26` and `2024-11-05`.
- **Over HTTP** the same server answers at `/.rusterpret/mcp`, with one JSON answer for each
  `POST` that asks for one, and status 202 without a body for the others. The headers `MCP-Protocol-Version`, `Mcp-Method` and `Mcp-Name` of the newer revision
  must agree with the body.
- **Not there:** notifications, `subscriptions/listen` and `resources/subscribe`, sampling,
  elicitation, completion and tasks. A client learns of a changed file when it asks again.

### The HTTP API

- **`--api` switches it on.** Without the switch every address below `/.rusterpret/` answers as
  before: with 404 for `GET` and 405 for every other method.
- **A token is needed.** `RUSTERPRET_TOKEN` sets it. Without the variable Rusterpret reads 16
  bytes from the random source of the system at every start and prints them as the token.
- **`GET` or `POST`.** An operation that changes nothing takes a query or a JSON object. An
  operation that changes files takes `POST` only. `GET /.rusterpret/api` lists the operations
  with their schemas.
- **Requests have a body now.** The server reads a body of up to 4 MiB for an address of the
  interface, and only after the request has passed the checks for the token, the host and the
  origin. Without `--api` no body is read at all, and a page still takes `GET` only.
- **What an answer carries is bounded.** A body and the text a page printed are cut at 1,048,576
  bytes, `read` refuses a longer file, and `write` takes as much as `read` returns. The server
  keeps a line of its log up to 1,024 bytes.

### Who can reach the interface

The server listens on `127.0.0.1` only, as before. A web page that is open in a browser on the same
computer can send requests to that address, so the interface over HTTP answers only a request that
carries the token, is addressed to `127.0.0.1` or `localhost` with the server's port, and names no
other origin. The comparison of the token does not stop at the first byte that differs. MCP over
standard input needs none of this: only the process that started Rusterpret holds its input.

### A page reads nothing outside the folder while the interface is on

Rust source can take in other files and the environment while it is compiled, with
`include_str!`, `include_bytes!`, `#[path]` and `option_env!`. A program that writes pages through
the interface could have read any file of the user with it, and the variables of the server's
environment, among them the token. While the interface is on, with `--api` or with
`rusterpret mcp`:

- **The analysis reads only what the interface can read:** files inside the served folder whose
  names do not start with a dot, and when one file is served, that file alone. Every other file,
  also behind a link inside the folder, is refused with a reason, and the compiler reports that
  it could not read it. A path is brought into its plain form first, so `..` cannot be used to
  ask whether a folder exists somewhere else. The sources of the standard library stay readable,
  because diagnostics quote them.
- **The analysis processes start with an empty environment.**
- **Without the interface nothing changes.** `rusterpret serve` without `--api` compiles pages as
  before.
- **Test.** One test asks for a file outside the folder in six ways and for a hidden file in five,
  through the API, through a page written by the API and through MCP, with a folder and with a
  single file, and checks that the content never appears. It also checks that the same page
  answers with the content when the interface is off.

### JSON, written by hand

Rusterpret has no dependencies, so it reads and writes JSON itself. The reader is strict: it
refuses a name that occurs twice in an object, half a surrogate pair, a number that JSON does not
allow and more than 64 nested levels. A number is kept as the text it was written with and never
becomes a float, so a value for a page's parameter arrives as the caller wrote it.

### Tests

- **Ten new tests,** 56 in all: the operations over the API, the closed interface (switch,
  token, `Host`, `Origin`, method, media type, a body that is not read), moving and removing, MCP
  over standard input in both generations, MCP over HTTP against standard input and the API,
  every result against the output schema its tool announces, the prompts, `mcp` with a port, the
  files and variables a page asks for when it is compiled, and the list of pages with links in a
  circle, names that answer nowhere and pages whose file is gone.
- **The results are checked against the schemas by a second reader.** The test has a JSON reader
  and a schema check of its own, so the program's reader is not what judges the program's output.
- **Two more fuzz targets.** `json`: what the JSON reader reads is written and read again to the
  same value, and base64 and percent-encoding return what was put in. `message`: whole MCP
  messages and whole requests to the HTTP interface run against a site in the temporary folder,
  with reading, writing, moving and removing carried out. After every input the files outside the
  site and the hidden files in it must be what they were, and every answer must be one line of
  valid JSON.
- **The official client.** `tests/reference/check.mjs` drives the server with the TypeScript SDK
  for MCP, version 1.32.2, over both transports: 32 checks each. That client checks every result
  against the tool's output schema with a validator of its own. The SDK is not part of the
  repository, so `testctl.py` runs this area where it is installed and reports it as skipped
  elsewhere.

### An independent review before publication

Before 0.1.2 was published, a second reviewer who had not written the code read it and attacked
the built program: as a web page in the browser, as a client without the token, and as a client
that has it. The access checks held. Fourteen points were found. All of them are corrected, and
each has a test:

| Found | Corrected |
| --- | --- |
| Through `evaluate`, `include_str!(".env")` returned a hidden file of the folder, and with one served file, every file of the folder around it | the analysis reads only what `read` returns |
| `pages` and the list of resources did not end when links in the folder led in a circle | a folder that is a link is listed and not entered |
| The server kept the prepared program of every page for ever, also of pages that were removed | a prepared program is given up when its file is gone. `about` says how many are held |
| A name that starts with `@` made the compiler read a file of arguments | such a name reaches the compiler as `./@…` |
| `describe` and `pages` named files in a form `read` refuses: absolute paths, the name from the command line, a name without its folder | they name files as `read` takes them |
| The answer to a body that is too large did not arrive when the client really sent the body | the server reads up to 8 MiB of what it does not use before it closes, and answers `Expect: 100-continue` |
| `..` behind a folder outside the site told whether that folder exists | a path is brought into its plain form before anything is asked of the file system |
| A link in the folder to a hidden file opened that file for `read` and `write` | the name a link leads to is checked like the name that was asked for |
| The analysis kept four variables of the environment | it keeps none |
| A body cut at 1,048,576 bytes in the middle of a character came in base64 | the cut is made at the character before |
| `read` returned a megabyte of zero bytes as six megabytes of text, which `write` refused | text with such control characters comes in base64 |
| `pages` named addresses that do not answer, for `UP.RS` and for a program beside a file of the same name | every address is asked of the same code that answers a request. A file without one has none |
| The revision `2025-03-26` was offered, and its arrays of messages were refused | arrays are answered |
| A header value with a tab was dropped without a word | a tab is part of a value |

The fuzz target `message` then found one more error, in its own check: it expected one answer
where an array of messages gets an array of answers. The input is kept as a seed and as a case of
the tests.

The corrected program went back to the reviewer, who confirmed the fourteen corrections and found
eight smaller points, most of them in the corrections themselves:

- **An array of messages could ask for an answer of any size.** An array now carries 16 messages
  at most.
- **A refused file stayed refused.** A page that had asked for a file it may not read kept its
  diagnostic when the file became readable. Such a page is now prepared again by every request.
- **A misleading diagnostic.** With one served file, `mod helper;` was answered with the advice to
  create a file that exists. The diagnostic now ends with the files that were not read.
- **`pages` named no address for a file whose full name answers,** for `twin.html` beside a file
  `twin`. It now tries the short address and then the full one.
- **A message of the revision `2026-07-28` in an array skipped the comparison with the headers.**
  That revision has no arrays, so such a message is refused there.
- **`move` could turn a link so that it led outside,** and nothing could touch it afterwards.
  `move` moves no links now, and `remove` deletes a link itself wherever it leads.
- **The analysis could read every file of the toolchain,** not only the sources of the standard
  library. Now it is those sources alone.
- **What a page prints without a line feed at its end is lost.** This is older than the
  interface and is not corrected in 0.1.2. It is listed under the known limits.

A third pass confirmed these corrections and found two things more. The line that names the files
the compiler was not shown also appeared for a mistyped file name, because the compiler looks one
folder up for a suggestion: the line now says what happened and not why the page fails. And a
notification of the revision `2026-07-28` in an array was answered, which a notification never
is.

### Measured

All numbers were measured on the Linux test machine while it was quiet, with `measure.py`, in turn
against `rusterpret` 0.1.1 as installed from crates.io, three runs each, after the same start of
the machine as the numbers of 0.1.1. Other processes used 0.02 to 0.06 processors during the runs.
The numbers are in [`BENCHMARKS.md`](BENCHMARKS.md) with their method.

- **A request takes as long as in 0.1.1.** The first request of a freshly started server takes
  33.7 to 34.4 ms against 33.5 to 34.1 ms, a request after an edit 9.4 to 9.9 ms for a 7-line
  page and 40.2 to 41.1 ms for a program of 196 lines.
- **`fib(27)` came out 1 to 3 percent slower,** 33.73 to 33.85 ms against 32.91 to 33.40 ms, and
  the page with a module 0.1 to 0.7 ms. The interpreter is the same source, and the cause was
  not isolated. A first series with another build of 0.1.2 had not shown it for `fib(27)`.
- **A call through the interface costs little more than a browser's request:** 0.02 to 0.08 ms
  more through the HTTP API, 0.05 to 0.11 ms more through MCP over HTTP. MCP over standard input
  is the fastest way, with 0.08 to 0.10 ms for a small page, because no connection is opened.
- **A change through the interface costs about what it costs by hand.** `write` and `run`
  together take 9.3 to 10.7 ms for a small page and 41.3 to 42.3 ms for 196 lines. Saving the
  file and asking as a browser takes 10.2 ms and 41.0 to 41.2 ms.
- **Memory is where it was,** after the first series had shown the server at 75 to 80 MiB with
  four clients (see the mistakes below). In the published form the server takes 45 to 56 MiB
  there, against 46 to 54 MiB in 0.1.1, and all processes together 574 to 653 MiB against 592 to
  644 MiB.
- **The program is 30 percent larger:** 1,213,016 bytes instead of 934,160, built in 5.6 seconds
  instead of 3.9. The first start prepares the standard library in 14.13 to 14.63 s, as before.

### Verification of 0.1.2

- 56 tests in `tests/acceptance.rs`, all on Linux. 55 of them start the real program and talk to
  it over HTTP or over its standard input, one keeps the six languages and the installer in step
  and refuses a placeholder left in a document. The comparisons with native Rust are those of
  0.1.0.
- New tests against 0.1.1: the ten tests of the interface listed above. Where a test of the
  interface runs a page, it compares the answer with the same file compiled natively, as the tests
  of pages do.
- `uv run --no-project testctl.py full` passed on the final state, on an isolated copy, with
  `RUSTERPRET_REFERENCE` set. Executed: format and lint of the program and of the fuzz package,
  the 56 tests, the check with the official TypeScript client (32 checks over each transport), the
  deep random run with a new seed (every case of the catalogue of arithmetic, every one of the
  compiler's 70 files, and 20,000 rounds each for the other comparisons and for random requests,
  nothing found in that budget), three minutes of fuzzing for each of the three targets (nothing
  found in that budget) and `cargo package`. Taken over from an earlier run: nothing. Skipped:
  Miri and Loom, because the script found no `unsafe`, no atomics and no `UnsafeCell` in `src/`.
  Incomplete: nothing. No schedule is set up, and the run says so.
- The review described above: three passes by a reviewer who had not written the code, with the
  built program. After the third pass the program changed in two places, the wording of one line
  of a diagnostic and the answer to a notification in an array, and both have a test.
- The measurements ran with `measure.py` on the code that is published: the benchmark three times
  against the installed 0.1.1 and three times against 0.1.2, in turn, three runs of the
  measurement `endurance`, the first start three times per version, the first request after a
  pause with 15 starts per line, and three runs of the phase `interface`. Every number the
  documents quote for 0.1.2 comes from these runs, except the numbers they call those of the
  first series and of the short run of the phase `long` that compared the memory of the server.
- Every command of the table "What was actually run" in the README was run on the final code, with
  the packaged crate installed outside the checkout. One line was not repeated: opening a page in
  a browser. The browser of that machine may not open local addresses.
- Not run: anything on macOS, anything on Windows, an assistant product connected to the MCP
  server, a client of the revision `2026-07-28` that somebody else wrote, the phases `written`
  and `pages` of `measure.py` and its phase `long` over more than 8,000 preparations, a
  measurement of several hours, more than four clients at once.

### Publication of 0.1.2

Published on 2026-11-29: the commit `1236962` with the tag `v0.1.2` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.2 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.2 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 7.4 seconds, the build 6.0 seconds. The first start of the installed command prepared the standard library in 15.5 seconds, while other work was running on the machine. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. It also served `examples/vorgaenge/`: A-101 and A-103 for `/vorgaenge?status=offen`. The installed command has 1,213,952 bytes, a little more than the build in the checkout, because the paths compiled into it are longer.
- The interface of the installed command: started as `rusterpret mcp` on a copy of `examples/site`, it answered the official TypeScript client for MCP with eleven tools, three prompts and the files of the folder, and `run` returned `42` for `/double` with `x=21`. Started with `--port`, the tool `about` named the address, and `curl` got `42` there while the client was connected.
- An update: the same line, run for a directory that held `rusterpret` 0.1.1, replaced it with 0.1.2 in 6.3 seconds. The first start after it prepared the standard library again, in 14.9 seconds. The folder of 0.1.1 stayed in the cache folder next to the new one, with 101 MB and 101 MB.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.2. 27 seconds in total, 6.1 seconds for the build. The installer of rustup reported again that the home directory was not the one of the user, and went on. A new bash in that home directory found `rusterpret`, and `hello.rs` answered `42`, then `48`.
- A fresh clone of the repository passed `cargo test` with 56 tests.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine. The same check on a Mac is not possible at present: there is no Mac for this project.

### Not supported yet in 0.1.2

Everything listed for 0.1.1 still applies. 0.1.2 adds nothing to the language. For the interface:

- **What a page prints without a line feed at its end is lost,** unless the page flushes its
  standard output. The review of the interface found it, and it holds for the log of the server
  as well.
- **No assistant was connected.** The MCP server was checked by its own tests and by the official
  TypeScript client, which speaks the revision `2025-11-25`. No assistant product was tried, and
  no foreign client that speaks `2026-07-28` was available.
- **No notifications.** The server tells no client that a file changed.
- **A page takes `GET` only,** so the interface has no way to send a body to a page.
- **Long lists are cut.** `pages` and the resources list at most 5,000 files and say when there
  are more. There is no way to ask for the rest.

### Mistakes and what they taught in 0.1.2

- **A log that held the memory of the request threads.** The first form of the log kept every
  line as a small allocation of its own, made in the thread that answered the request. These
  allocations live long, and they lay between the large short ones of the same thread, so the
  allocator could give nothing of that memory back. With four clients the server took 75 to 80
  MiB instead of 46 to 54 MiB, which is 21 to 34 MiB more. The measurement `endurance` showed
  it, a run without the kept lines confirmed the cause, and the log is now a ring that is laid
  out once. The rule of 0.1.1 held: what a version makes worse is looked at before it is
  published. Rule added: what lives long is not allocated piece by piece on the way of a
  request.
- **Three runs in one file.** The phase of `measure.py` for the interface was tried with one run
  and then changed to three. A loop variable had the name of the variable that named the result
  file, so every run was written to the same file and two of three were lost. The phase ran
  again. Rule: a measurement script runs once in its final form before the quiet window is
  spent on it.
- **A border that was written and tested by the same person.** The rule that a page reads nothing
  outside the folder was written with a test that asked for a file outside in six ways, and all
  six were refused. A hidden file inside the folder was not among them, although the operation
  `read` refuses exactly that. The reviewer asked for `.env` first. Rule: code that takes input
  from a program is attacked by somebody who did not write it, before it is published, and a
  border is tested against everything the neighbouring border refuses.
- **A status code the client could not read.** The first version answered every JSON-RPC error
  over HTTP with status 400. The official client reads an error only from an answer with status
  200 and reported a broken connection instead of "unknown tool". The own tests had passed,
  because they expected what the program did. Rule: a protocol is checked with an implementation
  somebody else wrote before it is published.
- **A check that compared the order of names.** The check of the capabilities compared two JSON
  objects as text and failed although both held the same members. Rule: a check compares what the
  protocol defines, and the order of the members of an object is not part of it.
- **An output schema changes what an error may carry.** With the schemas, a refused operation
  could no longer return its reason as `structuredContent`: the client checks that member against
  the schema of the successful result and would have rejected every refusal. That was found by
  reading the client's source before the schemas were written, not by a failing test.

## 0.1.1 (2026-11-29)

0.1.1 hardens 0.1.0 and runs the same part of the language. It takes back the one thing 0.1.0 had
made slower, the first request of a freshly started server, it brings the scripts of the
measurements into the repository, and it corrects a hint of the installer. It was developed and
tested on Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04) and has not been run on a Mac or on
Windows.

### The first request no longer waits for the library functions of a panic

Since 0.1.0 every analysis process translates the library functions of a panic when it starts,
about 900 of them, so that every page can start from them. That took about 80 ms, and a request
that arrived at the moment the server had opened its port waited for it: 112 to 116 ms instead of
the 34 to 35 ms of 0.0.3, in the measurement of 0.1.0.

An analysis process now writes these translated functions into the cache folder, next to the
prepared standard library, and the next analysis process reads them instead of translating them.

- **The file belongs to one program and one library.** Its name holds a hash of the `rusterpret`
  program that wrote it, and it lies in the folder of the library it was translated from. Another
  build of the program does not read it.
- **A damaged file costs nothing but time.** The file ends with a hash of its content. A file
  whose hash does not fit is ignored, the functions are translated as before, and the file is
  replaced. It is written under another name first and then renamed, so no process reads a
  half-written file.
- **The three newest files are kept,** so builds that follow each other during development do not
  fill the folder.
- **What it costs.** The translation at the start had also been the first work of the compiler in
  that process. Without it, the first preparation of an analysis process takes 25.9 to 26.7 ms
  instead of 22.1 to 24.4 ms when the request comes 0.2 seconds or more after the start. Only that
  one preparation is affected.
- **Test.** A test starts a server on a cache folder of its own and checks that the file appears,
  that a second server reads it and does not write it again, and that a damaged file and a file
  with one changed byte are replaced. The page of the test catches panics, so the functions that
  were read are the ones that run.

### The measurements are in the repository

The numbers of 0.1.0 were measured with scripts that lay outside the repository. `measure.py` puts
them together: it runs the benchmark in turn against an older program, sets the state of the page
cache before every run, adds up what the other processes of the machine use, and measures the
first start, the first request after a pause, the memory with many pages and over 100,000
preparations. Its last phase prints the lowest and the highest value of the runs, which are the
lines of the tables in [`BENCHMARKS.md`](BENCHMARKS.md). `CONTRIBUTING.md` describes every phase
with its duration. The numbers of 0.1.1 were measured with `measure.py` itself.

### The installer names the right folder

Run with `--root <folder>`, the installer ended with the hint to add `~/.cargo/bin` to the PATH,
although the command had gone to `<folder>/bin`. The installation check of 0.1.0 found that. The
hint now names the folder that was asked for.

### Measured

All numbers were measured on the Linux test machine while it was quiet, with `measure.py`, in turn
against `rusterpret` 0.1.0 as installed from crates.io, three runs each, after the same start of
the machine as the numbers of 0.1.0. Other processes used 0.03 to 0.08 processors during the runs.
The numbers are in [`BENCHMARKS.md`](BENCHMARKS.md) with their method.

- **The first request of a freshly started server takes 33.5 to 33.8 ms instead of 114.5 to 115.5
  ms.** That is the time of 0.0.3 again, which was 34.3 to 35.1 ms.
- **A request that arrives 0.2 seconds or more after the start takes 25.9 to 26.7 ms instead of
  22.1 to 24.4 ms,** because it is now the first work of the compiler in the analysis process.
- **A fresh analysis process needs 86 to 94 ms for its first preparation of a 196-line program
  instead of 156 to 158 ms,** and it takes 30 MiB instead of 123 to 124 MiB until then.
- **A request after an edit takes as long as in 0.1.0:** 9.8 to 9.9 ms for a 7-line page, 40.8 to
  41.3 ms for a program of 196 lines and 28.7 to 29.1 ms for a page with a module.
- **Interpreting has the same source, and two programs came out slower.** `fib(27)` takes 33.3 to
  33.5 ms, as in 0.1.0. `integers.rs` and `math.rs`, the two test programs that calculate most,
  lie 0.3 to 2.7 percent above 0.1.0 in two of three runs and 8.7 to 11.8 percent in the third.
  The installed 0.1.0 and the build of 0.1.1 in the checkout are different builds, and the build
  of 0.1.0 in the checkout had been as far above its installed build as the two ordinary runs
  are. The one slow run of each program is not explained.
- **On a busy machine,** with every one of the 32 processors kept busy, a preparation of the
  196-line program takes 113 to 116 ms instead of 41 to 42 ms, and the slowest of 4,500 took 160
  ms.
- **Memory with four clients is where it was:** the server and its four analysis processes
  together took 592 to 644 MiB over 20,004 preparations, against 587 to 658 MiB in 0.1.0. With
  one client the analysis process had 121 to 142 MiB instead of 126.3 to 126.5 MiB. It does not
  grow, and why its size now moves was not looked into.
- **The first start prepares the standard library in 14.15 to 14.62 s,** as before. The binary
  takes 934,160 bytes instead of 902,376, and the file in the cache folder 716,455 bytes.

### Verification of 0.1.1

- 46 tests in `tests/acceptance.rs`, all on Linux. 45 of them run against the real server over real
  HTTP, one keeps the six languages and the installer in step and refuses a placeholder left in a
  document. The new test is the one for the file in the cache folder. The comparisons with native
  Rust are those of 0.1.0.
- `uv run --no-project testctl.py full` passed on the final state, on an isolated copy. Executed:
  format and lint of the program and of the fuzz package, the 46 tests, the deep random run with a
  new seed (every case of the catalogue of arithmetic, every one of the compiler's 70 files, and
  20,000 rounds each for the other comparisons and for random requests, nothing found in that
  budget), three minutes of fuzzing of the HTTP parser (nothing found in that budget) and
  `cargo package`. Taken over from an earlier run: nothing. Skipped: Miri and Loom, because the
  script found no `unsafe`, no atomics and no `UnsafeCell` in `src/`. Incomplete: nothing. No
  schedule is set up, and the run says so.
- The measurements ran with `measure.py` on the code that is published: the benchmark three times
  against the installed 0.1.0 and three times against 0.1.1, in turn, three more runs with a
  library that was just written, three runs of the measurement `endurance`, the first start three
  times per version, and the first request after a pause with 15 starts per line. Every number
  the documents quote for 0.1.1 comes from these runs. A first series had been measured before
  the file got the hash of its content. It is not quoted.
- Every command of the table "What was actually run" in the README was run on the final code, with
  the packaged crate installed outside the checkout. One line was not repeated: opening a page in a
  browser. The browser of that machine may not open local addresses.
- Not run: anything on macOS, anything on Windows, the phases `pages` and `long` of `measure.py`
  (the memory with 24 pages and over 100,000 preparations, last measured for 0.1.0), a measurement
  of several hours, more than four clients at once, and fuzzing of anything but the HTTP parser.

### Publication of 0.1.1

Published on 2026-11-29: the commit `dc3f250` with the tag `v0.1.1` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.1 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.1 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 5.2 seconds, the build 4.4 seconds. With `--root` the installer now ends with the folder the command went to. The first start of the installed command prepared the standard library in 14.8 seconds, while other work was running on the machine. Before publication it had taken 14.15 to 14.62 seconds in the three measured starts and 14.71 seconds with the packaged crate, and the README gives both as one range. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. It also served `examples/vorgaenge/`: A-101 and A-103 for `/vorgaenge?status=offen`. The installed command has 934,376 bytes, a little more than the build in the checkout, because the paths compiled into it are longer. After the first start the cache folder held the prepared library and the file of the translated library functions.
- An update: the same line, run for a directory that held `rusterpret` 0.1.0, replaced it with 0.1.1 in 4.8 seconds. The first start after it prepared the standard library again, in 14.8 seconds. The folder of 0.1.0 stayed in the cache folder next to the new one, with 100 MB and 101 MB.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.1. 27 seconds in total, 4.4 seconds for the build. The installer of rustup reported again that the home directory was not the one of the user, and went on. Without `--root` the installer ends with the hint to add `~/.cargo/bin` to the PATH, which is where the command went. A new bash in that home directory found `rusterpret`, and `hello.rs` answered `42`, then `48`.
- A fresh clone of the repository passed `cargo test` with 46 tests.

Apart from cargo's own store of downloaded crates, nothing outside the directories of this check was changed on the machine. The same check on a Mac is not possible at present: there is no Mac for this project.

### Not supported yet in 0.1.1

Everything listed for 0.1.0 still applies. 0.1.1 adds nothing to the language.

### Mistakes and what they taught in 0.1.1

- **Numbers from scripts nobody else has.** The measurements of 0.1.0 came from scripts in a
  temporary folder, and the working document described what they did in words. The document also
  says that nothing of the project is kept outside the repository. Rule: a script that produces a
  published number is committed before the number is published.
- **Made slower with open eyes, and not fixed before publication.** 0.1.0 was published with a
  first request three times as slow as in 0.0.3. The changelog said so, and the open work named
  the way out. The way out took an hour, a few hours after the publication. Rule: before a
  version is published, everything it makes slower is looked at once more for a correction that
  fits into the same version.
- **A version number the owner had not expected.** 0.1.0 followed 0.0.3, because the rule in
  force let the developer give a new minor number when a milestone of the roadmap was reached.
  The owner had expected 0.0.4 and called the jump wrong. A published number cannot be taken
  back, so 0.1.0 stays. Rule: every release takes the next patch number, without a gap, and a new
  minor number needs the owner's approval in so many words.

## 0.1.0 (2026-11-29)

0.1.0 was developed and tested on Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04). It has not been
run on a Mac or on Windows.

0.1.0 is the first version with a minor number. The roadmap gives such a number when a series has
passed its proof, and with this version two have: the base of 0.0.x is hardened, and the arithmetic
of 0.1.x is proven against native Rust. Two sessions worked on it at the same time, each on a branch
of its own: one on the hardening and on the proof, the other on unwinding and on a faster
preparation. The branches were put together, and everything below was tested and measured on the
combined code.

### The arithmetic is proven

The series 0.1.x of the roadmap asks for a catalogue of edge values per type and a native reference
with the same overflow checks.

- **A catalogue of 25,456 cases.** `tests/programs/arithmetic.rs` holds the twelve integer types with
  28 groups of operations on 8 × 8 edge values, negation and absolute value of the signed types,
  casts from every integer type, `f32` and `f64` with ten groups on 12 × 12 edge values including
  NaN, the infinities and both zeros, and characters, booleans, compound assignments, shifts by other
  types, `Wrapping`, `Saturating` and `NonZero`. In 2,952 of the cases native Rust panics, with
  twelve different messages (the overflow of an operator, division by zero, `MIN / -1`, a shift
  that is too wide, the logarithm of zero), and there the message must be the same. No case
  differs.
- **The catalogue finds real errors.** An earlier form of it with 24,624 cases was also run against
  the working tree of the afternoon of 2026-11-28, before the corrections for `f32` and the
  mathematical functions that 0.0.3 contains. There it reported 1,218 deviations in 22 groups, so
  it would have found those errors too.
- **The compiler's own test files.** `tests/suite/numbers-arithmetic` holds the 70 Rust files of
  `tests/ui/numbers-arithmetic` of the compiler at the pinned commit, unchanged. A test compiles each
  one natively with the flags of the interpreter (edition 2024, overflow checks and debug assertions
  on), runs it, and asks Rusterpret for the same file with an entry point appended. Both must end the
  same way: with success, with the same panic at the same line and column, or with a diagnostic. 66
  of the 70 agree. The other four are listed in the test with what Rusterpret answers, which is
  status 501 for each of them: two start threads, one uses `f16` and `f128`, one uses the fast-math
  intrinsics. None of them is a wrong result.
- **On 0.0.3 only 59 agreed.** Six files need the crate `test` for its `black_box`, and the prepared
  standard library did not contain that crate. It does now. One file needs `catch_unwind`, which
  works since this version.
- **How often they run.** The regular test runs every 29th case of the catalogue and every seventh
  file. The deep run, `random-deep` of `testctl.py`, runs all of them.

Every version prepares a standard library of its own at its first start, so 0.1.0 does that once
after an update, as a new installation does. The folder of an older version stays in the cache
folder until it is deleted by hand.

What the number 0.1.0 says: the arithmetic of the stable language on the pinned compiler behaves
like native Rust wherever it was compared, with the same overflow checks, on Linux on x86_64. What
it leaves open: nothing was run on macOS or Windows, `f16`, `f128` and the fast-math intrinsics are
answered with 501, and arithmetic inside threads is not part of it, because threads are not.

### An analysis that never ends is stopped

Until now a request waited for its analysis for as long as the analysis took. An analysis process
that hung kept its requests for ever.

- **A limit.** A preparation may take 30 seconds, or what `--analysis-limit <seconds>` says, from 1
  to 3600. The time counts from the moment the request asks for an analysis process, so the wait for
  a free one is part of it.
- **After the limit** the analysis process is killed and replaced. The request that waited and every
  request that waited with it get the same answer: status 503 of the kind `compiler`, with the limit
  and the option that changes it. The result is not kept, so the next request tries again with a new
  analysis process. Pages that are prepared keep answering the whole time.
- **Without `unsafe`.** The exchange with the analysis process runs in a scoped thread, and the
  thread of the request waits on a channel with a timeout. A measurement of the session that built
  it found no cost of that thread in a preparation. It is in [`BENCHMARKS.md`](BENCHMARKS.md).
- **Why 30 seconds.** The slowest preparation measured took 1.04 seconds: the first one of a fresh
  analysis process, with the prepared library not in the page cache. With every processor of the
  machine busy, the slowest preparation of a program of 196 lines took 158 ms. 30 seconds is more
  than 28 times the first and more than 180 times the second, and less than the 60 seconds after
  which common tools give up on a request.
- **Tests.** Two tests hold analyses at the gate. In the first, requests join the held analysis of
  one page while a prepared page keeps answering. In the second, five pages ask for four analysis
  processes, so the fifth waits for a process first, and all five end at the limit.

### Smaller hardening

- **The port is opened before the standard library is prepared.** At the very first start the server
  prepared the standard library for about 15 seconds and only then tried the port, so a port in use
  was reported after those 15 seconds. A test starts the server with an empty cache folder on a
  taken port. The test failed after 14.7 seconds before the change and passes in 0.1 seconds.
- **A server ends with the test that started it.** A test that was killed left its server and the
  analysis processes behind. With `RUSTERPRET_TETHER` set, the server reads its standard input in a
  thread and ends when the input closes. The tests start every server that way. Without the variable
  a closed input changes nothing, and a test checks that as well.
- **The load of a measurement ends with its test.** The measurement `endurance` keeps every
  processor busy with a process each. They now look for their parent in every round. A killed test
  had left 32 of them running.

### The HTTP parser is fuzzed, and two errors of the redirect are corrected

The package `fuzz/` holds a libFuzzer target that includes `src/main.rs`. The type `Fuzz`, which
exists only when the program is built for fuzzing, parses the request line, resolves the address
against a small site with hidden files, a file outside the folder and links that lead out, and
builds the answer. A fixed list says which files may be chosen, so the check does not repeat the
logic it checks. A redirect has to stay on the server, and no line of the head may hold a control
character. `cargo-fuzz` is not needed: the target is built with cargo and the coverage flags of the
compiler. The fuzz package is not part of the published crate, which still has no dependencies.

The first find came after about 40,000 inputs. It was the two errors the changelog of 0.0.3 lists as
known, both present since 0.0.1: a line feed in the address reached the `Location` header of a
folder redirect as a header line of its own, and `//blog` was redirected to `//blog/`, which a
browser reads as the name of a host.

**Fix.** The parser refuses a request line with a control character, with another version than
`HTTP/1.0` and `HTTP/1.1` or with an empty method, and answers 400. A redirect starts with exactly
one slash. Every header value loses its control characters in one place, whatever its origin.

**Tests.** Three seeds for the fuzzer, eight request lines that must be answered with 400, two
redirects, and a page whose file name holds a line feed.

**A second find was an error of the fuzz target itself.** In a run of `full` on the finished
documents, after 37 million inputs in all, the fuzzer asked for `/sub/page.html`. In its site a
program `page.rs` stands next to that file. The program answers at `/sub/page`, and the file is
still delivered under its own name. That is how it has been since 0.0.1, and a test requires it.
The fixed list of the fuzz target did not allow it, so the fuzzer reported a file that must not be
chosen. The list was corrected, the input is kept as two seeds, as the fuzzer wrote it and as a
complete request, and the README says in a sentence of its own what happens to such a file.

### A panic unwinds

Until now a panic ended the request at once: destructors did not run, and `catch_unwind` ran its
closure but could not catch. Now a panic unwinds as in native Rust.

- **The library's own panic handling runs.** The interpreter still takes the message from the
  library's `PanicInfo`, for the answer of a panic that nothing catches. Then it hands the panic to
  the library's handler: the hook runs (the default one prints the message, which goes to the log of
  the server), and the panic runtime starts the unwinding.
- **The interpreter carries the unwinding out.** The cleanup blocks of the MIR are translated like
  every other block. Every call that can unwind returns to a place of its own, and a function keeps
  a table from those places to their cleanup. Unwinding leaves frame after frame until one has an
  entry, runs its cleanup and goes on, until `catch_unwind` takes the panic or the page is left.
- **What works:** `catch_unwind`, `resume_unwind`, `panic_any`, payloads of type `&str`, `String` and
  any other type, destructors in the native order, `std::thread::panicking()` inside a destructor,
  `set_hook` and `take_hook`. A panic in a destructor during unwinding aborts the request, as it
  aborts a native program.
- **A panic that nothing catches answers as before,** with status 500 and the message, after its
  destructors have run.
- **The main loop of the interpreter did not change.** Starting, continuing and catching a panic
  are host calls, not new kinds of instruction, and the table of landing places is outside the
  instructions. 0.0.3 had shown that one more kind of instruction costs 10 percent.
- **Tests.** `tests/programs/unwinding.rs` ends a nested call in six ways (a panic with a text, with
  a formatted text, with a number as payload, an index out of bounds, an overflow, a return), with
  destructors on the way that record whether they run during unwinding, and with a panic that is
  caught and thrown again. It is compared with native Rust for 128 fixed inputs and 100 seeded
  random inputs. Three more pages check a panic that nothing catches (the destructor runs, the hook
  writes its line to the log), a panic inside a destructor during unwinding (the request is
  aborted) and a hook set by the page.

What the interpreter provides itself for this, and why:

| Operation | Why it cannot come from library MIR | Checked by |
| --- | --- | --- |
| The start of unwinding (`_Unwind_RaiseException`) | the unwinder is a foreign library that walks machine frames | `unwinding.rs`, compared with native Rust |
| `gettid`, through `syscall` | an operating system call, answered with the process number of the server. The default hook prints it | the test of a panic that nothing catches reads the line of the hook in the log |
| `getenv` for `RUST_BACKTRACE` | an operating system call. The interpreter answers that the variable is not set. Every other variable still ends the request with 501 | the same test, and a page that reads another variable |
| The size and the frames of a backtrace (`miri_backtrace_size`, `miri_get_backtrace`) | the library is prepared with `--cfg miri` and so asks Miri for a backtrace. Rusterpret answers in its place, with an empty backtrace | the test with a panic inside a destructor |

A function that the library only declares and defines in another of its crates, such as
`__rust_start_panic`, is connected with its definition, as a linker would do. The default hook adds
two notes about backtraces to its text. Rusterpret has no backtrace, so the notes are left out of
the log.

### Library functions are translated once

Every preparation translated the library functions a page reaches again, although they are the same
from one preparation to the next. In 0.0.3, for a program of 196 lines, that was 547 of 581
functions and 24 of 55 ms. An analysis process now keeps the translation of every library function
whose instance names no type of the page, with the constants and statics it uses, and the next
preparation of that page starts from this stock. A program is still sent to the server whole. The
request for the 196-line program became 15 to 16 ms faster, not 24: finding the kept functions and
handing them to the program costs a part of what is saved.

- **Per page.** A stock for all pages together made every program carry every kept function: after
  ten different programs under one name it held 3,138 functions, and the smallest page was prepared
  3 ms slower. So each page has a stock of its own, for the sixteen pages an analysis process
  prepared last.
- **A seed.** With unwinding, every page needs about 900 library functions for a panic. An analysis
  process prepares a small page when it starts and uses the result as the beginning of every stock.
- **Visible in the log.** A preparation says how many library functions were kept and how many were
  translated, and a test reads it.
- **Measured and not adopted:** the compiler's incremental mode (`-Cincremental`). It saves the type
  check, 10 ms of a 196-line program, only when no line before the edit moves, and it costs 4 to
  5 ms for writing its state on every preparation.

### Deep tests run on an isolated copy

`testctl.py` runs `nightly` and `full` on a snapshot of the working tree, tracked and untracked
files, checked out as a git worktree in `.teststatus/deep`. An edit during a long run does not reach
it, and a result belongs to a commit only when the working tree was clean. In every run the script
searches `src/` for `unsafe`, atomics and `UnsafeCell` and reports that Miri and Loom still have
nothing to check, it checks format and lint of the fuzz package, and it reports whether a schedule
is active. `nightly` and `full` fuzz the HTTP parser for three minutes and add the inputs to a
corpus that is kept. No schedule is active: the runs start when someone starts them.

### Measured

All numbers were measured on the Linux test machine while it was quiet, after the same start of the
machine as the numbers of 0.0.3, and they are in [`BENCHMARKS.md`](BENCHMARKS.md) with their method.
The benchmark ran in turn against the installed 0.0.3 and against the new build, three runs each. A
script started every run, dropped the prepared libraries from the page cache before it and added up
what all other processes of the machine used during it: 0.03 to 0.04 processors.

- **The first request after an edit of a small page takes half as long.** 9.8 to 10.0 ms instead of
  19.1 to 19.4 ms for a 7-line page. Its 95th percentile is 10.5 to 11.1 ms, so the first target of
  the roadmap, 15 ms, is met for small pages. A program of 196 lines takes 40.8 to 41.7 ms instead
  of 56.6 to 56.8 ms, and a page with a module 29.6 to 30.1 ms instead of 33.7 to 33.8 ms. Both
  still miss the target.
- **The very first request became slower.** A request that arrives at the moment the server has
  opened its port takes 112 to 116 ms instead of 34 to 35 ms, because an analysis process now
  translates the library functions of a panic when it starts. A request that arrives 0.2 seconds
  later takes 22 ms, against 31 ms in 0.0.3.
- **Interpreting did not change.** `fib(27)` takes 32.7 to 34.0 ms, a prepared 7-line page 0.15 to
  0.17 ms and an ordinary prepared page 0.2 to 1.0 ms, as in 0.0.3. Every program but the smallest
  executes 1.2 to 1.9 percent more steps, because a call with something to clean up is followed by
  one more step.
- **The page cache decides up to 3.7 ms of every preparation.** A preparation is 0.5 to 3.7 ms
  slower when the analysis processes were the first to touch the prepared library than when its
  files were written or read as a whole before. The comparison shows the slower state for both
  versions. The numbers in the section of 0.0.3 lie between the two.
- **On a busy machine,** with every one of the 32 processors kept busy, a preparation of the
  196-line program takes 114 to 115 ms instead of 42 ms, and the slowest of 4,500 took 158 ms.
- **Memory stays inside a band.** One page edited 5,000 times leaves the server at 34.5 MiB and
  its analysis process at 126.5 MiB. With four clients on four pages, the server and its four
  analysis processes together had between 613 and 660 MiB over 100,000 preparations, without a
  trend. 0.0.3 had 527 to 610 MiB in the first 20,000 of the same run, so most of that memory is
  the compiler's.
- **A prepared page costs more memory than before.** The server keeps 2.8 MiB for every prepared
  page instead of 1.2 MiB, because every program now carries the library functions of a panic. An
  analysis process holds 25 to 60 MiB more of its own than in 0.0.3, for the library functions it
  keeps.
- **The first start prepares the standard library in 14.3 to 14.5 s,** as before. The library takes
  100 MB instead of 98 MB and the binary 902,376 bytes instead of 757,920.

### Verification of 0.1.0

- 45 tests in `tests/acceptance.rs`, all on Linux. 44 of them run against the real server over real
  HTTP, one keeps the six languages and the installer in step and refuses a placeholder left in a
  document. Eleven test programs are compiled natively into the test and interpreted, each for 128
  fixed inputs and 100 seeded random inputs, including the inputs where native Rust panics:
  `unwinding.rs` is the new one. The catalogue of arithmetic and the compiler's 70 files are two
  more comparisons with native Rust, and `exotic.rs` and `hook.rs` have fixed expectations.
- New tests against 0.0.3: the catalogue, the compiler's files, an analysis that never ends, the
  wait for an analysis process, a server whose starter is gone, a taken port at the first start,
  the request lines that are refused and the redirects, library functions kept across edits and
  pages, caught panics with their destructors, and a page that reads the environment or starts a
  thread.
- `uv run --no-project testctl.py full` passed on the final state, on an isolated copy. Executed:
  format and lint of the program and of the fuzz package, the 45 tests, the deep random run with a
  new seed (every case of the catalogue, every one of the 70 files, and 20,000 rounds each for the
  other comparisons and for random requests, nothing found in that budget), three minutes of
  fuzzing of the HTTP parser (nothing found in that budget) and `cargo package`. Taken over from an
  earlier run: nothing. Skipped: Miri and Loom, because the script found no `unsafe`, no atomics
  and no `UnsafeCell` in `src/`. Incomplete: nothing. No schedule is set up, and the run says so.
- Two earlier runs of `full` failed. The first, before the documents were written, failed in the
  deep random run: it found the entry of the list of differing files that unwinding had made wrong
  (see the mistakes below). The second, on the finished documents, failed in the fuzzer, which had
  found the error in the list of its own target that is described above. The regular tests passed
  both times. Between the second and the last run only that list, two seeds and the documents
  changed, and the program that was built is the same, byte for byte, as the one that was measured.
- The benchmark ran three times against 0.0.3 and three times against 0.1.0, in turn, on the code
  that is published. Nine more runs measured the states of the page cache, three runs the
  measurement `endurance`, and two scripts the memory over 100,000 preparations and with 24 pages.
  The first start with an empty cache folder was measured three times per version, and the first
  request after a pause with 15 starts per line. Every number the documents quote for 0.1.0 comes
  from these runs.
- Every command of the table "What was actually run" in the README was run on the final code, with
  the packaged crate installed outside the checkout. One line was not repeated: opening a page in a
  browser. The browser of that machine may not open local addresses.
- Not run: anything on macOS, anything on Windows, a measurement of several hours, more than four
  clients at once, and fuzzing of anything but the HTTP parser.

### Publication of 0.1.0

Published on 2026-11-29: the commit `1b03fe3` with the tag `v0.1.0` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.1.0 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a user runs it, outside the checkout, on Linux:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.1.0 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 5.6 seconds, the build 4.2 seconds. The first start of the installed command prepared the standard library in 14.6 seconds, a little more than the 14.3 to 14.5 seconds measured before publication. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. It also served `examples/vorgaenge/`: A-101 and A-103 for `/vorgaenge?status=offen`. The installed command has 902,496 bytes, a little more than the build in the checkout, because the paths compiled into it are longer. With `--root` the installer still ends with the hint to add `~/.cargo/bin` to the PATH, which names the wrong folder in that case.
- An update: the same line, run for a directory that held `rusterpret` 0.0.3, replaced it with 0.1.0 in 4.7 seconds. The first start after it prepared the standard library again, in 14.6 seconds. The folder of 0.0.3 stayed in the cache folder next to the new one, with 98 MB and 100 MB.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.1.0. 50 seconds in total, 4.4 seconds for the build. The installer of rustup reported that the home directory was not the one of the user, which is exactly what the simulation does, and went on. A new bash in that home directory found `rusterpret`, and `hello.rs` answered `42`, then `48`.
- A fresh clone of the repository passed `cargo test` with 45 tests.

Nothing outside the directories of this check was changed on the machine. The same check on a Mac is not possible at present: there is no Mac for this project.

### Not supported yet in 0.1.0

- A backtrace for a panic.
- Files, directories, the environment, processes and sockets. Reaching one of them answers 501.
- Threads. Atomics, `Mutex`, `OnceLock` and `Arc` work on the one thread a request has. A page that
  starts a thread is answered with 501 and the name `getenv`, because that is the first foreign
  function the library reaches on its way to a thread.
- `async` closures and a runtime from a crate. `async fn`, `.await` and futures written by hand work
  with an executor written in the page, as `waiting.rs` shows.
- State between requests. Every request starts with fresh memory, so a `static` has its initial value
  again. A native server would keep it.
- Crates other than the standard library. Build scripts and procedural macros with them.
- Foreign functions other than the ones in the tables of this changelog, inline assembly, SIMD,
  `f16`, `f128` and the fast-math intrinsics.
- Detection of undefined behaviour. The library's own checks for unsafe preconditions are off.
- Text written with `print!` without a line end at the end of a request is lost.
- A clock that never goes back. `Instant` is answered from the system time.
- macOS and Windows. Nothing of 0.1.0 has run on either.

### Mistakes and what they taught in 0.1.0

- **Asked for quiet, then made noise.** For the measurements of 0.0.3 the other session of the
  project was asked to start nothing heavy. An hour later the same session that had asked ran
  builds and tests for twenty minutes while the other one measured, and asked only afterwards. A
  whole series of the other session had to be repeated. Rule: before anything that computes, look
  whether a measurement is running and ask, also for a build of a few seconds and a test on one
  thread.
- **One name, two functions.** The stock of translated library functions was keyed by the symbol
  name. A function that the library only declares and the function that defines it have the same
  symbol name, on purpose, so the panic handler was found under the key of its own declaration and
  called itself until the depth limit. Rule: a key that stands for an identity is checked against
  the pairs that share it by design.
- **A stock for everybody.** The first form of the stock was one per analysis process. It grew with
  every page, and every program carried all of it. Rule: what is kept is measured with many
  different pages, not with the one page of the benchmark.
- **A list of exceptions that outlived its reason.** The list of the compiler's files that do not
  end like the native programs named one file that needs `catch_unwind`. Unwinding arrived on the
  other branch, and the regular test stayed green, because it runs every seventh file and that file
  is not one of them. Rule: when a capability arrives, the lists of what is known to differ are run
  in full, before anything is written about the result.
- **"By hand" in a table of checks.** The first text for unwinding said that the line of the panic
  hook in the log was checked by hand, and the answers for a page that reads the environment and
  for one that starts a thread were only run for the README. The rule of 0.0.3 says that a sentence
  that promises a behaviour has a test. All three are tests now. Rule, sharper: "by hand" in a list
  of checks is a task, not a check.
- **A placeholder in a committed document.** The working document was committed with a placeholder
  where a number was still to be measured, and the session that wrote it went quiet before the
  measurement. Rule: a number that is not measured yet is written as a sentence that says so. The
  test of the documents now refuses a placeholder that was left in one of them.
- **Two sessions, one version.** One session had prepared 0.1.0 and stopped with two files changed
  and not committed. The other one took the changes over as a commit of their own, with a message
  that says where they come from, and built the release from both. Rule: a session commits what it
  has before it starts a long measurement, so that what it leaves behind is a commit and not a
  working tree.
- **A comparison in the wrong profile.** Two comparison tests were run with `--release` and failed:
  the native reference had wrapped where the interpreter panicked with an overflow, because the
  release profile has no overflow checks. Nothing was wrong with the interpreter. Rule: the tests
  run in the profile the working document names, and the working document now says why.
- **An oracle that contradicted a test.** The list of the fuzz target that says which files may be
  delivered was written from an idea of what "hidden" means. A test of 0.0.1 says what it means,
  and it says something else. It took 37 million inputs until the fuzzer asked for the one file
  on which the two differ, an hour before the planned publication. Rule: the oracle of a fuzz
  target is compared with the existing tests of the same behaviour before it runs.
- **A wait that found itself.** The measurements were to start when a fuzzing run of another
  project on the same machine had ended. The command that waited looked for a process by a part
  of its command line, and that part was in the command line of the waiting command too, so it
  would have waited for ever. It was noticed after ten minutes, before the other run ended. This
  is the fourth mistake of this kind in the project. Rule: a command never finds processes by a
  text that its own command line contains.
- **A command that ended its own shell.** A leftover measurement was ended by a part of its command
  line. The pattern also matched the shell that ran the command. The shell ended with it, and the
  steps after it never ran. The rule existed for servers and was not applied to tests. Rule: a
  process is ended by its number, and the number comes from a search that cannot find itself.
- **Processes that outlived their test.** The measurement keeps every processor busy with 32 small
  processes. When the test was ended from outside, they kept running, and the next measurement would
  have run on a busy machine without saying so. A server whose test was ended from outside stayed in
  the same way. Now each of the load processes checks that its parent still exists. And the tests
  hold the standard input of the server they start: with `RUSTERPRET_TETHER` set, the server ends
  when that input closes, which happens as soon as the test is gone, however it ended. A test covers
  both, a tied server and one that keeps serving after its input closed.
- **A copied file carried another change.** A change was checked on a separate copy of the last
  commit. One whole file was copied there from the shared folder, and it brought along a version
  number that another session had just raised. The check failed for the wrong reason. Rule: a change
  goes to a test copy as a patch of its own lines, never as a copy of a file.
- **Two columns that depended on the neighbours.** The table of the memory measurement first had a
  column for the proportional size of the process tree and then one for its private size. Both
  changed with what other processes on the machine did, although the measured processes did the same
  work: between two readings the first fell from 169 to 120 MiB, and the second rose from 64 to 108
  MiB. Both count pages of the compiler library, and whether such a page counts as shared depends on
  who else has the file open. The column now holds the anonymous memory, which the measured
  processes allocated themselves.
- **A lead that was the page cache.** The first comparison of the hardening branch alone, which
  changes nothing in a preparation, showed it two milliseconds faster than 0.0.3 in every
  preparation, in three runs out of three. It was not the branch. The library of one build had been
  written minutes before and the library of the other read back from the disk after a restart, and
  Linux serves the two differently. A fresh copy of either library made both builds equally fast,
  and dropping a library from the page cache made its build slow. Rule: before two builds are
  compared, their prepared libraries are brought into the same state, and a difference that has no
  cause in the code is taken apart before it is written down.
- **Documents written twice.** The session that hardened the base had drafted its part of the
  changelog and of the benchmarks, in all six languages, outside the repository. The session that
  put the branches together read the commits and not those drafts. It wrote the documents anew, had
  them translated anew, and found the drafts an hour before publication. Five of the lessons above,
  two facts about the catalogue and one measurement were taken over from them at that point. Rule:
  what a session prepares for a version is committed on its branch, also when it is not finished,
  and a session that takes work over reads the notes of the other one first.

## 0.0.3 (2026-11-28)

0.0.3 was developed and tested on Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04). It has not been
run on a Mac, and since the day of its publication the Linux machine holds the only working copy of
the project.

0.0.3 is the step from a tiny part of the language to ordinary Rust. A function with its own data
types, modules and library code is taken over unchanged: structs, enums, `match`, references, moves
and destructors, arrays, slices, `Vec`, `String`, `Option`, `Result` and `?`, generics, traits and
trait objects, closures, iterators and `for`, `async fn` and `.await`, all integer types, floats and
`char`, `format!` in full.
The interpreter of 0.0.1 and 0.0.2 was replaced, not extended.

### A new interpreter core

The interpreter of 0.0.2 knew ten kinds of typed values and one error came from exactly that: one
type with two representations. The new core has no typed values at all. Memory is one block of bytes
per request, and a value is the bytes the compiler says it is.

- **Layouts come from the compiler.** Size, alignment, field offsets, the tag of an enum and its
  niches are asked from `layout_of`, never decided by Rusterpret. `Option<&T>` is one pointer, as in
  native Rust, because the same code computes it.
- **Functions are translated per instance.** Starting at `run`, every function that can be reached
  is translated with its generic arguments filled in, as native compilation does. Calls of trait
  methods are resolved by the compiler. Calls through `dyn` read the function from the vtable, which
  is the compiler's own vtable, copied into the memory image.
- **Memory is flat.** A null page, then constants, statics and vtables, then the stack, then the
  heap. A pointer is an address into that block, a reference to a local variable is the address of
  its slot in the frame. Every access is checked against the block as a whole, so no program can
  touch the memory of the server. Access through a wild pointer inside the block is not detected:
  undefined behaviour is not diagnosed.
- **Instructions work on slots.** Operands are offsets into the current frame or into the constants,
  so most operations need no pointer arithmetic at run time.

### The standard library runs from its own MIR

`Vec`, `String`, `format!`, iterators, sorting, `BTreeMap`, `HashMap`, `Rc`, `RefCell` and number
parsing are not copies made for the interpreter. They are the standard library, interpreted.

The standard library that ships with a toolchain carries MIR only for generic and inline functions.
So Rusterpret prepares its own once: at the first start it builds the standard library from the
`rust-src` component with `cargo check -Zbuild-std`, with `-Zalways-encode-mir` so that every
function keeps its MIR, and with `--cfg miri` so that the library avoids processor-specific code. No
machine code is generated. The dependencies of the standard library are taken from the copies inside
`rust-src`, so the step needs no network. On the Linux test machine it takes about 15 seconds and
98 MB in the cache folder (`~/.cache/rusterpret`, or `RUSTERPRET_CACHE`). It happens before the
server answers its first request, never during a request.

What the interpreter provides itself, and why:

| Operation | Why it cannot come from library MIR | Checked against native Rust by |
| --- | --- | --- |
| Allocation (`__rust_alloc`, `__rust_dealloc`, `__rust_realloc`, zeroed) | the allocator is a foreign function behind the library | every test program that uses `Vec` or `String` |
| The end of a panic (`panic_impl`) | the handler belongs to the runtime. The message is still produced by library code: the interpreter calls `to_string` on the library's own `PanicInfo` | messages of overflow, division, index, `unwrap`, `expect`, `assert_eq!`, `unreachable!` |
| Compiler intrinsics, about 60 of them (sizes, pointer offsets, bit counting, saturating arithmetic, atomics on one thread, `write_bytes`, `copy`) | they have no body by definition | `numbers.rs`, `collections.rs`, `shapes.rs` |
| Mathematical functions, 33 of them, each for `f64` and for `f32` (`sqrt`, `floor`, `pow`, `sin`, `mul_add`, `powi` and the others) | the library calls the C library or a routine of the compiler for them | `math.rs`: every one of them for both widths, compared bit for bit |
| Random bytes for `HashMap` (`getrandom`) | an operating system call | `system.rs`, which fills a `HashMap` and a `HashSet` |
| `write` on standard output and standard error | an operating system call. The text of `println!` goes to the log of the server | the parameter test reads the log |
| `clock_gettime` | an operating system call. Both clocks of the library are answered from the system time, so `Instant` goes back when the clock of the machine is set back | `clock.rs`, and a test that compares the seconds a page reads with the clock of the test |

Everything else that would leave the program, such as opening a file, reading the environment or
starting a thread, ends the request with status 501 and names the function that was reached.

### Panics are the library's own

An overflow no longer has a message written by Rusterpret. The check in the MIR calls the same
library function as in a native debug build, and the request ends with what that function says:

```console
$ curl 'http://127.0.0.1:8787/?x=2000000000'
rusterpret: runtime error in `double`: panicked at hello.rs:2:5:
attempt to multiply with overflow
```

The tests compare this message with the message of the natively compiled program, for every input
where native Rust panics. A panic ends the request. It is not unwound: destructors do not run after a
panic, and `catch_unwind` runs its closure but cannot catch.

### Parameters by name

`run` takes its parameters from the address by their names. Integers of every width up to 64 bits,
`bool` and `&str` are accepted. A missing parameter, a value outside the range of its type and a
value given twice are answered with 400 and a sentence that names the parameter and, for a missing
one, an example with the address of the page itself. A parameter the page does not take is ignored.
`run` may return any integer type, `String` or `&'static str`.

### Several files

A page may declare modules (`mod records;`) and include files (`include_str!`). The analysis process
reads them itself and reports every file it read and every file it looked for and did not find, each
with a hash of its content. Before a prepared page is reused, these are compared with the disk. So:

- an edit of a shared module prepares every page that uses it again, and no other page
- a module file that was missing and now exists is found: the compiler had looked for `later.rs` and
  `later/mod.rs`, both are remembered as missing, and the page is prepared again when one appears
- an included text file is tracked in the same way

### The first practical acceptance

`examples/vorgaenge/` is a small site: the page `vorgaenge.rs` and the module `records.rs` with three
records and a filter function. The test serves it, asks `/vorgaenge?status=offen` and expects exactly
A-101 and A-103, character for character what the natively compiled page returns. Then it changes
A-103 to done in `records.rs` while the server runs, and the next request shows A-101 alone. Then it
writes a type error into the module, expects the compiler's diagnostic with the name of the module
file, repairs it and expects 200 again, all against one server process.

### A logo

Rusterpret has a logo: a red gear around the letter R, with a terminal prompt inside the letter. The
file is `docs/logo.png`, 512 × 512 pixels with a transparent background, and it stands at the top of
the README in all six languages. GitHub shows it from the repository. crates.io has no logo of its own
for a crate: it shows the README of a published version and loads the picture from the repository.
The page of 0.0.2 is fixed, so the logo appears on crates.io with 0.0.3.

### What the tests before publication found

The first complete state of 0.0.3 passed its 32 tests. Before publication every operation the
interpreter provides itself was compared with native Rust, not only the ones a test program happened
to use, and requests were measured with ordinary pages, not only with the smallest one. That found
five errors and one slow path. Three of the errors gave wrong answers with status 200.

- **`f64::powf` was wrong.** `2.0_f64.powf(10.0)` answered `2.000000473111868` instead of `1024`.
  The compiler's operation is called `powf` for every width. The interpreter read the `f` at the end
  of that name as the mark of `f32` and calculated on the lower four bytes of both numbers.
- **Mathematical functions on `f32` were wrong.** `2.0_f32.sqrt()` answered `0`, `(-2.0_f32).abs()`
  answered `-2` and `2.0_f32.sin()` answered `2`. The names `sqrt`, `fabs`, `sin` and the others
  carry no width, and the interpreter took eight bytes for them.
- **`round_ties_even`, `mul_add`, `powi`, `acosh`, `asinh` and `abs_sub` ended the request with
  501.** The library reaches the C functions `roundeven`, `fma`, `__powidf2`, `acosh`, `asinh` and
  `fdim` for them, and the interpreter did not provide these.
- **`checked_ilog2` and `checked_ilog10` on `u128` ended the request with an internal error.** They
  use an `Option` of a 128-bit number that cannot be zero. Its empty case is stored in the number
  itself, and the interpreter read that mark with at most eight bytes.
- **`f16` and `f128` were calculated as `f64`.** Both types are unstable and listed as not
  supported, but a page can switch them on with `#![feature(f16, f128)]`. A mathematical function,
  a negation or a conversion of such a number then answered a wrong number with status 200, where
  the README promises that what cannot be run is reported.

**Fix.** The width of a mathematical operation comes from the type of its argument, never from its
name. The six missing functions are provided. The mark of an empty case is read in its full width.
That last correction was first written as a new instruction of the interpreter, and the benchmark
showed every program 10 percent slower with it. It is now built from instructions that already
existed. Mathematical functions, negations and conversions of `f16` and `f128` end the request with
501, as their arithmetic already did.

**Tests.** Five test programs and six tests are new, and each of the first four programs runs for 128
fixed inputs and 100 seeded random inputs:

- `tests/programs/math.rs` calls every mathematical function for `f64` and for `f32` and compares
  the bits of 96 results per width, and with them arithmetic, comparisons, conversions, output and
  parsing of floats.
- `tests/programs/integers.rs` runs 58 operations on each of the twelve integer types, 12 more on
  the signed ones, 8 more on the unsigned ones and 23 on 128-bit numbers with both halves in use.
  The functions are generated with `macro_rules!` inside the page.
- `tests/programs/details.rs` covers parts of the language the README names and no test program
  had used: patterns with `@`, slice patterns, `while let`, closures passed as `FnOnce`, `where`
  clauses, `isize`, `const fn`, `VecDeque` and text functions.
- `tests/programs/clock.rs` uses `Instant` and `SystemTime`. A test also reads the seconds from a
  page and expects them between two readings of its own clock.
- `tests/programs/exotic.rs` runs 17 operations on `f16` and `f128` for seven inputs each. Every
  answer must be status 501 or the number native Rust calculates.
- A test serves nested module folders in both forms and a page in a subfolder with a module of its
  own, and edits each module.

### Requests keep their memory

The memory of a request is one block, and 0.0.3 keeps finished blocks for the next request instead
of asking the system for a new block every time. The measurement that justified this used the
7-line page, which never allocates. A table of ordinary pages, added to the benchmark before
publication, showed that those pages did not profit: a page that builds text grows its block, a
grown block counted as too large to keep, and it was given back to the system. Every such request
paid about 0.3 ms for a new block. A block now has room for 1 MiB of heap from the start, and a
block that grew further is cut back instead of given away. The page of the acceptance example went
from 0.58 ms to 0.28 to 0.30 ms. The numbers before and after are in
[`BENCHMARKS.md`](BENCHMARKS.md).

### Measured

All numbers were measured on the Linux test machine while it was quiet, in series of three runs, and
they are in [`BENCHMARKS.md`](BENCHMARKS.md) with their method. The machine was restarted with a new
kernel on the day of the measurement, and the same 0.0.2 then needed 19 to 29 percent longer for a
preparation than before. So 0.0.2 was measured again, and the comparison is between two builds after
the same start of the machine.

- **Interpreting became faster.** `fib(27)` takes 34.1 to 35.9 ms instead of 80.5 to 80.9 ms, 178 to
  187 million steps per second instead of 95.
- **Preparing became slower.** The first request after an edit takes 18.0 to 18.3 ms for a 7-line
  page instead of 5.8 to 6.1 ms, 32.4 to 32.7 ms for the acceptance example with its module and 54.9
  to 55.4 ms for a program of 196 lines. Every preparation now also translates the library functions
  the page reaches, and they are translated again each time. The first target of the roadmap, a
  95th percentile of 15 ms, is missed. Keeping translated library functions is the next work.
- **A prepared page answers in 0.13 to 0.15 ms** when it is the 7-line page, as before, and in 0.2
  to 1.0 ms when it is one of the ordinary pages of the test programs.
- **Against native Rust** `fib(27)` is 57 to 66 times slower and the ordinary pages about 100 to 250
  times. An earlier state of this text and of the benchmarks said 29 to 30 times for `fib(27)`. That
  number came from a native measurement on a processor that had lowered its clock, and it was wrong.
- **The first start prepares the standard library in 14.4 to 14.6 s,** once per installation.

### Verification of 0.0.3

- 38 tests in `tests/acceptance.rs`, all on Linux. 37 of them run against the real server over real
  HTTP, one keeps the six languages and the installer in step. Ten test programs are compiled
  natively into the test and interpreted (`numbers.rs`, `shapes.rs`, `collections.rs`,
  `abstractions.rs`, `system.rs`, `waiting.rs`, `details.rs`, `integers.rs`, `math.rs`, `clock.rs`).
  Each is compared for 128 fixed inputs and 100 seeded random inputs, including the inputs where
  native Rust panics: there the message must be the same. An eleventh program, `exotic.rs`, checks
  the operations on `f16` and `f128`.
- New tests against 0.0.2: the acceptance above, a shared module with a missing module file and an
  included file, nested module folders, parameters by name with their seven kinds of refusal, the
  text of `println!` in the log, the clock, floats of unusual width, and the comparisons of the ten
  programs.
- The tests of 0.0.2 for the cache and for a failing compiler process pass unchanged.
- `uv run --no-project testctl.py full` passed on the final code. Executed: format, lint, the 38
  tests, the deep random run with a new seed (20,000 rounds each for the comparisons with native
  Rust and for random requests, nothing found in that budget) and `cargo package`. Taken over from
  an earlier run: nothing. Skipped: Miri (the program has no `unsafe` and needs the compiler
  library, sockets and child processes), fuzzing (`cargo-fuzz` is not installed) and Loom (no
  synchronisation written by hand). Incomplete: nothing.
- The benchmark ran three times while the machine was quiet, and three more times on the published
  binary after the last change. Every number the documents quote for 0.0.3 comes from those six
  runs, and 0.0.2 was measured again on the same evening.
- Every command of the table "What was actually run" in the README was run on the final code, with
  the packaged crate installed outside the checkout. One line was not repeated: opening a page in a
  browser. The browser of that machine may not open local addresses.
- Not run: anything on macOS, anything on Windows, no case from the compiler's own test suite, no
  fuzzing of this version (`cargo-fuzz` is not installed, and the fuzzer belongs to the next
  version), and no measurement of the analysis processes over many preparations.

### Publication of 0.0.3

Published on 2026-11-28: the commit `1b63aea` with the tag `v0.0.3` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.0.3 on crates.io. It is the first version published without a separate approval of the owner, who lifted that step on the same day. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a new user runs it, outside the checkout, on Linux:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.0.3 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 4.5 seconds, the build 3.7 seconds. The first start of the installed command prepared the standard library in 14.6 seconds. It then served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. It also served `examples/vorgaenge/`: A-101 and A-103 for `/vorgaenge?status=offen`. The installed command has 758,008 bytes, a little more than the build in the checkout, because the paths compiled into it are longer.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain with the sources of the standard library (1.5 GB), which rustup made the default, then `rusterpret` 0.0.3. 27 seconds in total, 3.9 seconds for the build. The installer of rustup reported that the home directory was not the one of the user, which is exactly what the simulation does, and went on. A new bash in that home directory found `rusterpret`, and `hello.rs` answered `42`, then `48`.
- A fresh clone of the repository passed `cargo test` with 38 tests.

Nothing on the machine was replaced. The same check on a Mac is not possible at present: there is no Mac for this project.

### Not supported yet in 0.0.3

- Unwinding. A panic ends the request, `catch_unwind` cannot catch, destructors do not run after a
  panic.
- Files, directories, the environment, processes and sockets. Reaching one of them answers 501.
- Threads. Atomics, `Mutex`, `OnceLock` and `Arc` work on the one thread a request has.
- `async` closures and a runtime from a crate. `async fn`, `.await` and futures written by hand work
  with an executor written in the page, as `waiting.rs` shows.
- State between requests. Every request starts with fresh memory, so a `static` has its initial value
  again. A native server would keep it.
- Crates other than the standard library. Build scripts and procedural macros with them.
- Foreign functions other than the ones in the table above, inline assembly, SIMD, `f16`, `f128`.
- Detection of undefined behaviour. The library's own checks for unsafe preconditions are off.
- Text written with `print!` without a line end at the end of a request is lost.
- A clock that never goes back. `Instant` is answered from the system time.
- macOS. Nothing of 0.0.3 has run on a Mac.

### Known errors in 0.0.3

Two errors in the redirect of a folder address were found after the code of 0.0.3 had been measured,
in the work on the next version, which fuzzes the HTTP parser. The fuzzer is not part of 0.0.3. Both
errors exist since 0.0.1, both were reproduced with 0.0.3, and the next version corrects them. The
server listens on `127.0.0.1` only.

- **A line feed in the address reaches the `Location` header.** A request for a folder without its
  final `/` is answered with a redirect that repeats the address. If the address holds a raw line
  feed, the rest of it becomes a header line of its own: the request line
  `GET /blog?a<LF>Injected:1 HTTP/1.1` is answered with `Location: /blog/?a` and a following line
  `Injected:1`. A browser cannot send that address, because it writes `%0A` for a line feed. A
  program that writes the request itself can.
- **`//blog` is redirected to `//blog/`** when `blog` is a folder of the site, and a browser reads
  `//blog/` as the name of a host.

### Mistakes and what they taught in 0.0.3

- **A name remembered instead of read.** `String` was looked up as a diagnostic item, as the trait
  `ToString` is. It is a language item. Every page answered that the standard library had no
  `String::as_str`. The rule already existed: compiler interfaces are read, not remembered. It holds
  for the attributes inside the library as well.
- **The same wrong command a second time.** A leftover server was again ended by a part of its
  command line, one hour after the rule against it was written down. Rule, sharper: the scripts that
  start a server for a check keep its process number and end exactly that.
- **A variable that was set for one command only.** A check started the server without the cache
  folder of the tests, and the server began to prepare the standard library in the home folder. Rule:
  what a check needs in its environment is set in the script that starts the server, not on the line
  before.
- **A constant that was meant to be shared.** A `const` of type `OnceLock` is copied at every use, so
  nothing was ever shared. The compiler warned. The clock now needs no shared state at all.
- **A width read from a name.** The wrong results of `powf` and of the functions on `f32` came from
  one line that took the size of a number from the name of the operation. The rule had been written
  down for layouts and was not applied here. Rule: a size comes from the type, and a name is never
  read for something the type states.
- **Listed as not compared, and left that way.** This changelog said that the mathematical functions
  other than `floor` and `sqrt` were not compared with native Rust yet. The sentence was true, and
  the version was waiting for publication with it. Comparing them took an hour and found three
  errors. Rule: what the interpreter provides itself is compared with native Rust before a version is
  published. A sentence that says it is not compared is a task, not a description.
- **A promise without a test.** The README says that whatever Rusterpret cannot run is reported and
  never run wrongly. For `f16` and `f128` no test checked that sentence, and three kinds of operation
  calculated wrong numbers. Rule: a sentence of the README that promises a behaviour has a test.
- **An optimisation measured only on the case it was made for.** The reuse of request memory was
  checked with the smallest page, and it worked only for that kind of page. Rule: a measurement that
  justifies an optimisation uses ordinary pages.
- **A comparison with a number measured on a slow clock.** The benchmark timed the native `fib(27)`
  thirty times directly after waiting for the server. The processor had lowered its clock, the
  native run took 1.1 ms instead of 0.6 ms, and the factor against native Rust came out as 29 to 30.
  It is 57 to 66. Rule: native code is timed after it has run for a while, and a derived number
  that looks good is checked against the two numbers it comes from.
- **Two versions compared across a restart.** The machine was restarted with a new kernel at 17:40.
  The same 0.0.2 then needed 19 to 29 percent longer for a preparation than before the restart. Rule: two versions are compared only when both were measured after the same start of the
  machine, and the older one is measured again.
- **Measurements disturbed by the project's own second session.** Three benchmark runs took place
  while another session of the project loaded all 32 processors for a measurement of its own. They
  were discarded. Rule: a script starts a run only when the load is low and records the load before
  and after it, and the sessions announce heavy runs to each other.
- **A check script that left its server behind.** A script for the commands of the README started
  the server, and left without ending it when a step in between failed. The next check would have
  talked to the old server. Rule: such a script ends its server on every way out.

## 0.0.2 (2026-11-28)

0.0.2 makes the path of 0.0.1 correct and reliable. It fixes a wrong answer, lets pages be prepared
independently of each other and moves the compiler into a process of its own, so that a failing
compiler no longer ends the server. The supported part of the language is the same as in 0.0.1. The
work on the language itself is the next version.

0.0.2 was developed and tested on Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04). 0.0.1 had only
been run on one Mac, and 0.0.2 has not been run on a Mac yet.

### A pair of a number and a flag has one representation

A review of 0.0.1 named a concrete suspicion: the interpreter might confuse an ordinary tuple of type
`(i32, bool)` with the internal result of a checked calculation. The suspicion was right. This program
is valid Rust and returns `21` for `x = 21` when it is compiled natively:

```rust
fn wert(paar: (i32, bool)) -> i32 {
    paar.0
}

pub fn run(x: i32) -> i32 {
    wert((x, true))
}
```

Rusterpret 0.0.1 answered `/?x=21` with HTTP 500:

```console
$ curl 'http://127.0.0.1:8787/?x=21'
rusterpret: runtime error in `wert`: internal interpreter error: result read from a non-checked local
```

**Cause.** In MIR a checked `+`, `-` or `*` has the type `(i32, bool)`: the result and the overflow
flag. The interpreter kept such a value in a compact form of its own and every other tuple as a group
on its heap. The translation decided from the type alone how a field is read, so `paar.0` on a
`(i32, bool)` always expected the compact form, while `(x, true)` had built a group. One type had two
representations and the reader knew only one of them.

**Fix.** The type decides the representation and nothing else does. Every `(i32, bool)` is the compact
pair, whether a calculation or an ordinary tuple expression produced it. The names in the code follow:
the value is a `Pair`, its fields are read as `Number` and `Flag`.

**Test.** The program above is `tests/programs/pair.rs`, unchanged, compiled natively and interpreted.
Three more programs cover the second field with `true`, `false` and a computed flag across a function
boundary, a real checked `x + 1` next to an ordinary pair (it overflows at `i32::MAX` natively and in
Rusterpret), and pairs as a local variable, as a copy, as a return value, behind a reference and nested
in another tuple. The test failed before the fix and passes after it. No test of 0.0.1 contained a
tuple of type `(i32, bool)`.

### Pages no longer wait for each other

In 0.0.1 one lock protected the whole cache, and it was held while the compiler analysed a file. While
`a.rs` was being analysed, a request for the already prepared `b.rs` had to wait.

- **Each page has its own slot.** The lock of the whole cache is held only to find the slot. The lock
  of a slot is held only to read the file and compare it. No lock is held during the analysis.
- **Requests for the same new content share one preparation.** A request that finds its content
  already being prepared waits for that preparation and gets its result. Such an answer carries
  `X-Rusterpret-Prepared: shared`, and the log names the version the request waits for.
- **An older result never replaces a newer one.** Every preparation gets its number at the moment the
  file is read, under the lock of its page. A finished preparation is kept only if its number is
  higher than the number of the one that is kept. An older preparation that finishes late still
  answers the requests that wait for it, and changes nothing else.

**How it is tested.** A fixed waiting time would prove nothing, so the tests stop the analysis at an
exact point. When the environment variable `RUSTERPRET_GATE` holds an address, every analysis connects
to it after type checking, says which page it analyses and waits for the answer. The test is the other
end: it knows that `a.rs` is inside the compiler, sends real requests to `b.rs`, a static file, a
missing page and a third page that needs its own analysis, and only then lets `a.rs` continue. The
order test holds an older preparation, lets a newer one finish and releases the older one last. With
the comparison of the numbers removed that test fails, which was tried once. The gate exists for the
tests and does nothing when the variable is not set.

### The compiler runs in a process of its own

0.0.1 ran the compiler inside the server process and caught its panics with `catch_unwind`. That
catches only panics that unwind the stack. An abort, a stack overflow, a failed allocation or a signal
would have ended the whole server.

The analysis now runs in a separate, long-lived process: the same program, started by the server with
`--worker`. The server sends the name and the content of a file and receives either the translated
program or a report. One analysis process is started together with the server, more are started when
several pages are analysed at the same time, at most four. The interpreter stays in the server
process, so a request for a prepared page never touches the analysis process.

What is proven by tests, each with real requests:

| What happens during the analysis | Answer to the waiting request | Afterwards |
| --- | --- | --- |
| The compiler reports an error in the file | 500 with the diagnostic, `X-Rusterpret-Error: diagnostic` | the answer is kept until the file changes |
| The file is valid Rust outside the supported part | 501 with position and construct, `X-Rusterpret-Error: unsupported` | the answer is kept until the file changes |
| The compiler panics and unwinds | 503, `X-Rusterpret-Error: compiler` | that process is retired, the next request starts a new one and is served |
| The analysis process aborts inside the compiler (`abort`, signal 6) | 503 with the exit status, `X-Rusterpret-Error: compiler` | the next request starts a new process and is served |
| The analysis process is killed from outside (signal 9) | 503 with the exit status, `X-Rusterpret-Error: compiler` | the next request starts a new process and is served |
| The analysis process dies while it is idle | at most one request gets the 503 | the next request is served |
| The program fails while it runs (overflow, a limit) | 500 with function and cause, `X-Rusterpret-Error: runtime` | nothing to repair, the prepared program is kept |

Prepared pages keep answering through all of this. A failure of the compiler process is not kept: the
same content is analysed again by the next request, because the failure may have had nothing to do
with the file.

**Not guaranteed.** An analysis that never ends is not stopped. The request that started it waits, and
so do requests for the same content. Other pages are served. A fault inside the interpreter itself
would end the thread of that one request without an answer. The limits for steps, call depth and
memory exist so that a program cannot cause that.

**The cost, measured.** On the Linux test machine the first request after an edit of the 7-line
program took 6.1 to 6.3 ms (median of 300, three runs) with the compiler inside the server, and 4.7 to
4.9 ms with the separate process. Sending the file and receiving the program costs less than what is
saved by analysing on a thread that stays, instead of on a new thread for every connection. The very
first request after the server started became slower, 13.2 to 14.0 ms instead of 8.4 to 8.6 ms,
because the analysis process is still loading the compiler library at that moment. All numbers are in
[`BENCHMARKS.md`](BENCHMARKS.md).

### The installer on Linux

0.0.1 was installed on a Mac only, and the installer knew one thing about the system: on macOS it
stops before any download when the Command Line Tools of Xcode are missing, because without them
nothing can be linked. On Linux the same problem has another name. Rust links with the C compiler
`cc`, and a fresh system does not always have one. The build would then fail after the download of
the toolchain. The installer now checks for `cc` on Linux first and names the package to install.
The toolchain needs 1.4 GB on Linux and 1.0 GB on macOS, and the installer and the README say so.

### Verification of 0.0.2

- 29 tests in `tests/acceptance.rs`, all on Linux. 28 of them run against the real server over real
  HTTP, one keeps the six languages and the installer in step. Six tests are new: pairs compared
  with native Rust, a prepared page that answers while another page is in the compiler, one shared
  preparation for several requests, an older preparation that finishes after a newer one, the three
  ways an analysis process can fail, and an analysis process killed while idle.
- The three kinds of failure that are kept or answered at once (`diagnostic`, `unsupported`,
  `runtime`) are checked by their header in the tests that already existed for them.
- `uv run --no-project testctl.py full` passed on the final code: format, lint, the tests, the deep
  random run with a new seed (20,000 rounds each for the comparison with native Rust and for random
  requests, nothing found in that budget) and `cargo package`.
- The benchmark ran three times on the final code. Every number the documents quote for 0.0.2 comes
  from those runs.
- Every command of the table "What was actually run" in the README was run on the Linux machine,
  with the packaged crate installed outside the checkout. One line was not repeated: opening a page
  in a browser. The browser of that machine may not open local addresses.
- Not run: anything on macOS, and anything on Windows.

### Publication of 0.0.2

Published on 2026-11-28 after the owner's approval: the commit `c424a05` with the tag `v0.0.2` in the repository https://github.com/LEVOGNE/rusterpret, the release for that tag, and the crate `rusterpret` 0.0.2 on crates.io. Everything was pushed and published from the Linux machine.

Afterwards the installation was run the way a new user runs it, outside the checkout, on Linux:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.0.2 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 2.9 seconds, the build 2.4 seconds. The installed command served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. It also served `examples/site/`: the start page with `21 doubled is 42.`, and `42` for `/double?x=21`.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain (1.4 GB), which rustup made the default, then `rusterpret` 0.0.2. 21 seconds in total, 2.5 seconds for the build. The installer of rustup reported that the home directory was not the one of the user, which is exactly what the simulation does, and went on. A new bash in that home directory found `rusterpret`, and `hello.rs` answered `42`, then `48`.
- Before the release the installer was also run with no C compiler in its path. It stopped before any download and named the package to install.
- A fresh clone of the repository passed `cargo test` with 29 tests.

Nothing on the machine was replaced. The same check on a Mac is open.

### Known limits of 0.0.2

- The language is the one of 0.0.1. Everything in "Known limits" of 0.0.1 below still holds.
- An analysis that never ends is not stopped.
- Each analysis process holds the compiler in memory. One reading showed 198 MiB for one process, and
  up to four can exist. Whether a process grows over many preparations is not measured.
- A page whose `run` takes `x` names the example `/?x=7` when `x` is missing, also when the page has
  another address, such as `/double`.

### Mistakes and what they taught in 0.0.2

- **One type, two representations.** The pair error above came from an optimisation: a compact value
  for the result of checked arithmetic, next to the general tuple. Rule: the representation of a value
  follows from its type alone. Where two representations of one type seem useful, every place that
  reads the value must be shown to accept both, by a test.
- **A test waited for an analysis that never started.** The first version of the test
  for a failing compiler process restored the same file content between its rounds. The server
  rightly reused the kept result, no analysis started, and the test waited for one. Rule: a test that
  needs a fresh preparation must change the content, because the cache works by content.
- **A command that ends processes by their command line ended the shell that ran it.** While the
  release was checked, a leftover server was to be ended with `pkill -f` and a part of its path. The
  shell that ran the command carried the same text in its own command line and was ended too. Rule:
  end a process by its number, which is known from the moment it was started.
- **A background command hid the process it started.** The check for `hello.rs` started the server
  at the end of a chain of commands joined with `&&` and put the whole chain into the background.
  The number the shell gave back belonged to the chain, not to the server. The server stayed alive
  on its port, the next check could not open the port, and its requests were answered by the old
  server with the old file. The answers looked plausible and were wrong. Rule: put the server alone
  into the background, and let every check read the first line of the server log to see which file
  it serves.

## 0.0.1 (2026-11-28)

The first complete path: a real `.rs` file goes through the Rust compiler front end, becomes MIR, is
translated into Rusterpret's own instructions, is executed by Rusterpret's own interpreter and answers
over HTTP. The file can be edited while the server runs. A folder of such files is a small website:
pages written in Rust that answer with HTML, next to ordinary files.

The name joins Rust and interpret. Before the choice, crates.io and GitHub were checked: `rusti`,
`irust` and `rustint` are taken, `rusterpret` was free on both.

### Pages and sites

- `rusterpret serve <folder>` serves a folder as a website. Every `.rs` file is a page: `/` is
  `index.rs`, `/about` is `about.rs`, `/blog/` is `blog/index.rs`. Where there is no `.rs` file, the
  `.html` file of the same name answers. Every other file is delivered as it is, with a content type
  that follows its extension. Without a target the current folder is served, and the word `serve` may
  be left out.
- `run` may return `String` or `&str`. The text is sent as `text/html; charset=utf-8`, so a page
  written in Rust answers with HTML. An `i32` is still sent as plain text.
- The supported language grew by text and what pages need: `&str` and `String`, `String::new`,
  `String::from`, `push_str`, `as_str`, `clone`, `to_owned`, `to_string` on `i32`, `bool` and text,
  `+ &str`, `==` and `!=` on text, `format!` with `{}`, named (`{x}`) and numbered (`{0}`) arguments
  and `{{ }}`, tuples, references to local variables and `*`.
- Each page is prepared and cached on its own. An edit of one page leaves the others untouched.
- `examples/site/` is a small site: a start page in Rust built with `format!`, a page that returns a
  number, a static HTML page, an icon and a web manifest.

**The address names the page, not the file.** `/about`, not `/about.rs`. A `.rs` file is never
delivered as a file, in no spelling (`.RS`, `.r%73`), so the source of a page cannot be read through
the server. The 404 for `/about.rs` names the right address.

**A program wins over an HTML file of the same name.** Both exist for a while when a static page
becomes a Rust page. The answer then carries `X-Rusterpret-Hidden` with the hidden file, and the log
says which file takes precedence, so the shadowing is visible.

**Only what lies visibly inside the folder is delivered.** Every path is decoded, resolved with
`canonicalize` and must still lie inside the folder. Names that start with a dot (`.env`, `.git`) are
refused at every level, as are backslashes and NUL bytes. A symbolic link that leads out of the folder
or to a `.rs` file is not followed.

**A folder address without a slash is redirected.** `/blog` answers 301 to `/blog/`, with the query
kept, so that relative links inside `blog/index.html` stay inside the folder.

**Files are streamed.** A file is sent from its open handle with its length and is not read into
memory first. A test sends a file of 24 MiB.

**HTML gets its own content security policy.** Text from a page and `.html` files are sent with
`default-src 'self'; frame-ancestors 'none'`: a page may load styles, scripts and images from the same
server and nothing else, and no other site can frame it. Every other answer keeps `default-src 'none'`.

**`format!` is read from the compiler's own template.** At the pinned commit `format!` becomes a call
of `Arguments::new` with a byte-encoded template: pieces of literal text with their length (one byte up
to 127, two bytes beyond), markers for the next argument and for an argument by number, and an end
byte. Rusterpret decodes that template once while the file is prepared and fills it in at run time.
Everything else (`{:?}`, `{:x}`, width, precision, alignment) is reported with its position.

**Text has a memory limit.** Text and tuples of one request count against 64 MiB, plus a fixed cost per
piece. A page that doubles a text in an endless loop ends with
`memory limit of 64 MiB for text and tuples exceeded`, and the server stays available.

### Installation in one command

The README asked for two commands: Rust's own installer, then Rusterpret's. The owner asked for a single line. `install.sh` now does both:

- If `rustup` is missing, the script runs the official installer from rustup.rs unattended: `sh -s -- -y --default-toolchain none`. Without a default toolchain only the pinned nightly is downloaded, not an additional stable one. rustup adds `~/.cargo/bin` to the PATH of new terminals, as it always does. rustup's default profile is left alone.
- On macOS the script first checks `xcode-select -p`. Every Rust program needs the system linker from the Command Line Tools. Without them `cargo install` would fail only after the 1 GB download. Now the script stops at once and names `xcode-select --install`.
- If rustup still cannot be found after its installer ran (no network, for example), the script stops with a clear message instead of failing later at `rustup: not found`.
- The README starts with one command. The two commands for typing it yourself remain, and the system linker is listed under the requirements.

Checked before publication:

- Without the Command Line Tools (simulated by an `xcode-select` that fails): the script stopped with exit code 1 before downloading anything and created no file.
- Without Rust, in an empty home directory: rustup installed itself, then the pinned toolchain (1.0 GB), and made that toolchain the default, as rustup does when no default is set. The README says so, together with `rustup default stable` to change it. A sentence about what an installer leaves behind is only written after the installer was run in an empty home directory.

The run of the published version from crates.io is recorded under "Publication".

### What 0.0.1 does

- `rusterpret serve <folder>` serves a folder as a website, `rusterpret serve <file.rs>` serves one
  Rust source file, both on `127.0.0.1`, port `8787` by default. `--port 0` lets the system choose a
  free port.
- With one file, `GET /` calls `pub fn run()` of that file. With a folder, the address chooses the
  page. A returned `i32` is sent as plain text, returned text as HTML.
- If the entry point is `pub fn run(x: i32)`, the value comes from the address: `GET /?x=7`. With one
  file, `/run` is a second name for `/`.
- Parsing, type checking and borrow checking are done by the real compiler front end, in process,
  through `rustc_driver`. The compiler's diagnostics are returned unchanged.
- Supported language: functions (also nested and recursive), `i32`, `bool`, literals, `const` items,
  local variables with `mut` and shadowing, `+`, `-`, `*`, the six comparisons, `&&`, `||`, `if`/`else`,
  early `return`, direct calls to non-generic functions of the same file, and for pages text, tuples,
  references and `format!` (see "Pages and sites").
- Also working and tested, because they produce the same MIR operations: `while`, `loop` with `break`,
  `match` on `i32` and `bool`, functions without a return value.
- `i32` overflow is a runtime error that names the function, the operation and both operands.
- Valid Rust outside this part is reported with line, column and construct (HTTP 501) instead of
  being executed wrongly.
- The content of a page file is compared on every request. Only new content is prepared. Prepared
  instructions are reused for all following requests. Failures are remembered the same way.
- Each request is limited to 10,000,000 interpreter steps, 1,000 nested calls and 64 MiB of text and
  tuples.
- Response headers `X-Rusterpret-Version`, `X-Rusterpret-Prepared` (`fresh` or `reused`),
  `X-Rusterpret-Steps` and `X-Rusterpret-Hidden` show what happened.
- `install.sh` installs the pinned toolchain and the `rusterpret` command with one line.
- README, changelog and benchmarks exist in six languages: English, German, Spanish, French, Turkish
  and Arabic.
- Licensed under `MIT OR Apache-2.0`.

### Acceptance

All points were shown with real HTTP calls against the release build started by
`cargo run --release -- serve ./examples/calculator.rs`. The server process was the same from the first
to the last call. At that time the example took its value from the address (`run(x: i32)`, `x * 2`) and
was called as `/run?x=`. That program is kept as `tests/programs/doubled.rs`.

| Step | Request | Answer |
| --- | --- | --- |
| Original file, `x * 2` | `/run?x=7` | `14` |
| | `/run?x=-1` | `0` |
| File changed to `x * 3` while the server runs | `/run?x=7` | `21`, version 2, `fresh` |
| | `/run?x=8` | `24`, version 2, `reused` |
| File changed to `x * true` | `/run?x=7` | HTTP 500 with `error[E0277]: cannot multiply i32 by bool`, version 3 |
| File corrected to `x * 2` | `/run?x=7` | `14`, version 4, no restart |
| Invalid `x` | `/run?x=abc`, `/run?x=2147483648`, `/run?` | HTTP 400 each |

The server log of that session shows one preparation per file content: version 1 in 6 ms, version 2
in 3 ms, version 3 (rejected) in 8 ms, version 4 in 3 ms.

### First use in a browser, and what it changed

The first person to use Rusterpret in a browser edited the example to `x * 4` and got `32` for `x=8`.
Two things followed from that session.

**The address became `/` and the value moved into the file.** Typing `/run?x=...` is not the rhythm
Rusterpret is after. The example now reads `pub fn run() -> i32` with `let x = 8;` inside, and the
address is the bare `http://127.0.0.1:8787/`. Shown with real calls:

| Step | Request | Answer |
| --- | --- | --- |
| Example as shipped (`let x = 8;`, `x * 4`) | `/` | `32` |
| `let x = 8;` changed to `let x = 9;` | `/` | `36` |
| Entry point changed to `run(x: i32)` | `/?x=7`, `/?x=-1` | `28`, `0` |
| | `/` | HTTP 400, `Parameter x is missing: run takes x: i32` |
| | `/?x=2000000000` | HTTP 500, `i32 overflow: 2000000000 * 4 does not fit in i32` |
| | `/run?x=7` | `28` |

**Unused browser connections were treated as broken requests.** See "Mistakes" below.

The example was then set back to `x * 2`, so the shipped `examples/calculator.rs` answers `16`, and `18`
with `let x = 9;`.

### Decisions before publication

**Installing must be as easy as it is for the scripting languages.** Rusterpret needs an exact nightly
toolchain with two extra components, and nobody should have to know that. `install.sh` does it in one
line: it installs that toolchain next to whatever Rust is already there and builds the command. The
README starts with the installation and a first page, not with the internals. What remains is one
honest prerequisite, Rust's own installer `rustup`, and about 1 GB for the toolchain. A version that
needs no Rust on the machine at all would have to ship the compiler libraries itself. That is not part
of 0.0.1.

**The installer names its version and its toolchain.** `install.sh` installs `rusterpret@0.0.1` with
`nightly-2026-11-14`, not "the newest". A newer version of the crate may need a newer toolchain, and
the two must never drift apart. A test compares both values with `Cargo.toml` and
`rust-toolchain.toml`.

**Six languages, kept in step by a test.** The public documents are written in English and maintained
in German, Spanish, French, Turkish and Arabic under `docs/<language>/`. Translations go stale silently,
so a test compares every translation with the English original: the same code blocks byte for byte,
the same headings by level and count, the same number of table rows. An edit to one language fails
the test until the others follow. The program's own messages stay English in 0.0.1, as do the
compiler's diagnostics.

**One English document for everyone who wants to test or contribute.** The working notes of the first
day (project notes, test plan, task list, lessons) became `CONTRIBUTING.md`. The mistakes and their
rules stay in this changelog. Nothing is kept only on the author's machine: the repository and the
working folder are the same.

**Dual licence `MIT OR Apache-2.0`.** It is the licence of Rust itself and of most of its ecosystem.
Users choose: MIT is short and compatible with almost everything, Apache-2.0 adds an explicit patent
grant.

**English names in the example.** The example folder, its file and its function were called `beispiele/rechner.rs` and `doppelt` during the first day and were renamed to `examples/calculator.rs` and `double` before publication. The commands and outputs in this changelog show the new names. Cargo would treat files in `examples/` as programs of their own, so `autoexamples = false` is set.

### Architecture decisions

**The compiler front end is linked, not called.** Rusterpret is a `rustc_private` program. It calls
`rustc_driver::compiler_entrypoint` with its own `Callbacks`, lets the compiler run until analysis is
finished and then stops it (`Compilation::Stop`). No code generation, no linker, no output files. This
is what makes a preparation cost 2 to 4 ms instead of the seconds a build takes.

**MIR after borrow checking, without optimisations.** Rusterpret reads `optimized_mir` with
`-Zmir-opt-level=0`. This MIR has passed type checking and borrow checking and is still a direct image
of the source, so the interpreter performs every operation itself and nothing is folded away by the
compiler. `-Coverflow-checks=on` is fixed, so arithmetic has the semantics of a debug build no matter
how Rusterpret itself was built.

**An own small representation.** MIR is translated once into `Program`, `Function`, `Block`, `Assign`,
`Rvalue`, `Terminator` and `Operand`. It has no lifetimes and no reference into the compiler, so it
outlives the compiler session and is shared between requests. It knows exactly what 0.0.1 supports:
`Use`, checked arithmetic, comparison, tuples, borrows of local variables, `Goto`, `Switch`, `Call`,
`Assert`, `Return`, `Unreachable`. A call goes either to a function of the same file or to one of a
fixed set of library functions for text and formatting. Literal texts and `format!` templates are kept
in tables of the program, text created at run time lives in the machine of the request.

**Checked arithmetic follows MIR exactly.** The compiler turns `x * 2` into a multiplication that
yields a pair of result and overflow flag, followed by an assertion on the flag. Rusterpret keeps that
shape: `Value::Checked(i32, bool)`, operands that read the result or the flag, and an `Assert`
terminator that carries the operation and both operands for the error message. The runtime error is
therefore raised at the same place where native Rust would panic.

**The interpreter has an explicit call stack.** One `Frame` per call with function, current block,
base of its locals and the place where the caller wants the result. All locals of all frames live in
one vector. A call extends it and a return truncates it, so a call only allocates when the vector has to grow.
The interpreter never recurses on the host stack, so deep recursion in user code cannot overflow
the server's stack.

**Limits are counted per basic block.** A step is one assignment or one terminator. The counter is
increased once per block by the number of its assignments plus one and compared once. The depth limit
is checked when a frame is pushed.

**Change detection compares content, not time stamps.** Every request reads the file and compares the
text with the prepared text. Time stamps can be equal for different contents and different for equal
contents. The file is small and reading it is far cheaper than a request.

**The compiler receives exactly the text that was compared.** A custom `FileLoader` hands the compiler
the snapshot that was read for the comparison. Otherwise the file could change between comparing and
compiling, and the cache would hold instructions that do not match its remembered text.

**Exactly one source file per page is enforced, not assumed.** The same loader refuses every other file. `mod
other;` and `include!` therefore fail with the message `rusterpret 0.0.1 reads exactly one source file`.
Without this, a second file could change without the server noticing.

**One cache slot per page file, and failures are cached too.** `Workshop` holds the newest prepared
content of every page file behind one mutex. A file that does not compile or is not supported is stored
like a program, so a broken file is not analysed again on every reload. The mutex is held during
preparation, so parallel requests for new content prepare it once. Requests interpret outside the
lock.

**Unsupported Rust is found during translation.** Every MIR statement, value, operand, terminator and
local type that Rusterpret does not know produces a finding with a source position. Each finding has a
weight. A division produces helper checks at the same position, and they would otherwise appear as
separate, confusing findings. The heavier finding ("division") hides the lighter ones at the same
position. Everything that comes out of a macro or a desugaring is reported once as that macro or
construct, at the place where the user wrote it.

**Item kinds are checked as well.** Structs, enums, traits, impls, modules, statics, macros and
closures are reported even if `run` never uses them, so the limits of the version are visible at once.

**The entry point decides whether the address carries a value.** `run()` needs nothing, `run(x: i32)`
needs `?x=`. An `x` that is present must always be a valid `i32`, and that is checked before the file
is looked at, so a malformed `x` is a 400 even while the file is broken. Whether a missing `x` is an
error is only known after the file was prepared. An `x` given to a `run()` without parameter is
ignored.

**HTTP is written by hand on `std::net`.** Rusterpret handles HTTP itself, as the goal requires, and has
no dependency from crates.io. One thread per connection, read and write timeouts of 5 seconds, a
request head of at most 8 KiB, `Connection: close`. After answering, the server closes its sending
side and drains what the client still sends, so that an early error answer (for example 431) is not
lost to a connection reset.

**Status codes separate causes.** 301 for a folder address without a slash, 400 for a bad `x`, 404
for an address without a page or file, 500 for a file that does not compile and for runtime errors, 501
for valid Rust that this version cannot run.

**One file per concern.** The whole program is `src/main.rs`, the whole test suite is
`tests/acceptance.rs`. Structure comes from types: `Machine`, `Lowering`, `Frontend`, `Workshop`,
`Site`, `MediaType`, `Request`, `Response`, `Server`, `Cli`. The code has no comments. Names carry the meaning.

**The benchmark lives next to the tests.** It needs the same server harness. A separate benchmark
target would have duplicated it. It is an ignored test and only runs when asked for.

### Toolchain

- Pinned to `nightly-2026-11-14` (rustc 1.102.0-nightly, commit `5f4effd57`, 2026-11-13) in
  `rust-toolchain.toml`, profile `minimal`, components `rustc-dev`, `llvm-tools`, `rustfmt`, `clippy`.
- `rustc-dev` provides the compiler crates. `llvm-tools` was tested to be required: without it the
  build fails at link time with `ld: library 'LLVM' not found`.
- `build.rs` asks the compiler for its sysroot and adds its `lib` directory as an rpath, so the
  program finds `librustc_driver` without environment variables, also when started without cargo and
  when installed.
- The compiler interfaces were read from the compiler sources at exactly the pinned commit, not from
  memory. That mattered: at this commit the driver entry point is `compiler_entrypoint` (not
  `run_compiler`), `Rvalue::Use` carries a second field, `TerminatorKind::Goto` carries loop hints,
  the diagnostic emitter is `AnnotateSnippetEmitter` writing into an `AutoStream`, and `DefKind` has
  no `InlineConst`.
- Calling the compiler many times in one process works. 2,000 preparations in a row showed no memory
  growth worth naming (see `BENCHMARKS.md`).

### Security

- The server binds to `127.0.0.1` only.
- All answers carry `X-Content-Type-Options: nosniff`, `Cache-Control: no-store` and
  `Referrer-Policy: no-referrer`, set in one place. Numbers, compiler diagnostics, error messages and
  echoed input are `text/plain` with `Content-Security-Policy: default-src 'none'; frame-ancestors
  'none'`, so a browser cannot interpret them as markup. Only text returned by a page and `.html` files
  are HTML, with `default-src 'self'; frame-ancestors 'none'`.
- Request heads are limited in size and time. Request lines are stripped of control characters before
  they are written to the log.
- User code cannot block the server: step limit, depth limit, no host recursion.
- User code cannot make the server read other files: one-file loader per page.
- The server delivers only files that lie inside the served folder, never `.rs` sources, never names
  that start with a dot and never the target of a link out of the folder (see "Pages and sites").
- A crash inside the compiler is caught and answered as an error, so the server keeps running. This
  path is implemented but not covered by a test, because there is no reliable way to make the compiler
  crash on purpose.
- Rusterpret contains no `unsafe` code.

### Verification

- 23 tests in `tests/acceptance.rs`. 22 of them run against the real server over real HTTP, one keeps
  the six languages and the installer in step.
- Results are compared with natively executed Rust. The example and six test programs are compiled
  into the test program (`#[path]` modules) and interpreted by Rusterpret from the same text. Both must
  agree for -150 to 150, for edge values around `i32::MIN`, `i32::MAX` and the overflow boundary, and
  for seeded random inputs. Where native Rust panics with an overflow, Rusterpret must answer with an
  overflow error.
- Pages that return text are compared with native Rust character by character: `tests/programs/page.rs`
  for -20 to 20, edge values and seeded random inputs, a table of 20,000 rows built with `format!`, a
  page that returns `&'static str`, and the memory limit.
- Folders: addresses of pages, HTML files and other files with their content types and policies,
  redirects, a file of 24 MiB, 18 addresses that must answer 404 (sources in every spelling, hidden
  files, links out of the folder, `..` encoded in several ways, NUL, backslash), pages cached
  separately, a page removed and restored, an edited HTML file, and a broken page whose diagnostic does
  not reveal the folder's location on disk.
- Further tests: the root address with and without parameter, live edit and reuse, type error and
  recovery, borrow error, 18 invalid forms of `x`, 22 kinds of unsupported Rust with their exact
  messages, second source files, both limits, HTTP edge cases, a slow client, a silent client, random
  and malformed requests, parallel requests before and after an edit, an unreadable file, the command
  line.
- Every test first checks that the program under test is not older than `src/main.rs`.
- `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` are clean.
- `testctl.py` records which checks ran on which state of the inputs. See `CONTRIBUTING.md`.

### Publication

Published on 2026-11-28 after the owner's approval: the repository https://github.com/LEVOGNE/rusterpret with the tag `v0.0.1`, and the crate `rusterpret` 0.0.1 on crates.io.

Afterwards the installation was run the way a new user runs it, outside the checkout:

- The one-line installer from the README, fetched from GitHub, installed `rusterpret` 0.0.1 from crates.io into an empty directory (`--root`). The toolchain was already on the machine. The whole run took 7 seconds, the build 5.4 seconds. The installed command served a new `hello.rs`: `42`, and `48` after changing `6 * 7` to `6 * 8`. It also served `examples/site/`: the start page with `21 doubled is 42.`, and `42` for `/double?x=21`.
- On a machine without Rust, simulated by an empty home directory and a minimal environment: the same line installed rustup 1.29.3, then the toolchain (1.0 GB), which rustup made the default, then `rusterpret` 0.0.1. 113 seconds in total, most of it the download, 6.1 seconds for the build. A new zsh in that home directory found `rusterpret`, and `hello.rs` answered `42`, then `48`.
- A fresh clone of the repository, whose history starts with this version, passed `cargo test` with 23 tests.

Nothing on the machine was replaced.

### Mistakes and what they taught

- **Tests ran against a stale program, and cargo said nothing.** `cargo package` verifies the crate
  by building a copy under `target/package/`. With the pinned nightly's cargo, that build shares its
  place in the target directory with the normal build of the program. Afterwards cargo watched the
  untouched copy instead of `src/main.rs` and reported the program as `Fresh` after every edit. The
  next test run started the old program, and almost every test failed with answers of the old version.
  Had the edit been smaller, tests could have passed against code that was no longer there. It was
  reproduced on purpose: `cargo package`, `touch src/main.rs`, `cargo build -v` prints `Fresh`. With
  `cargo package --target-dir target/verify` it prints `Dirty` and rebuilds. Rules: package
  verification always gets its own target directory, also for `cargo publish`. And every test refuses
  to start a program that is older than its source.
- **Unused browser connections were treated as broken requests.** Browsers open a second connection
  in advance and often never use it. After 5 seconds Rusterpret answered it with 408 and wrote
  `unreadable request -> 408 Request Timeout` to its log, once per page load. No test had covered a
  connection that sends nothing, because `curl` never does that. It was found in the log of the first
  browser session, reproduced by a test and fixed: a connection that never sends a byte is closed
  silently. A request that was started and not finished still gets 408. Rule: test what browsers do,
  not only what `curl` does.
- **The fix for silent connections broke an expectation of the random test, and the deep run found
  it.** With a fresh seed the random test produced a completely empty request in round 261. Since the
  fix above such a connection is closed without an answer, and the test still expected one. With the
  fixed seed of the normal test run this request never occurs, so only the deep run with fresh seeds
  could find it. The expectation was corrected and the run repeated with the same seed.
- **A cause was written down after a single measurement.** One benchmark run showed half the time
  for a reused request, directly after the test client had been corrected, and the difference was
  attributed to the client. Five further runs disproved it. Rule: a cause is written down only after it
  was reproduced, and a benchmark claim needs several runs. See the last section of `BENCHMARKS.md`.
- **The test client closed the connection first.** It shut down its sending side right after the
  request. Every connection then left a client port in `TIME_WAIT` for 30 seconds. The first deep run
  of `testctl.py` (80,000 requests) used up all 16,384 ephemeral ports and failed with `Can't assign
  requested address`. The server was not at fault. Rule: a test client behaves like a browser and lets
  the server close first. It only closes its sending side for requests that are incomplete on purpose.
- **The random request test could have failed on a correct answer.** It accepted only 200, 400, 404,
  405 and 431. A random query can be a valid large number, and then an overflow error (500) is the
  right answer. It did not happen in the runs so far, and the test now accepts it.
- **Expected values computed by hand were wrong.** The first anchors for the scope test program were
  calculated in the head and three of four were wrong, while Rusterpret was right. Rule: expected values
  in tests come from native Rust, and fixed anchors are asserted against native Rust as well.
- **`curl --retry` repeats on HTTP 500.** A runtime error appeared six times in a transcript, which
  looked like a server bug and was the client retrying. Rule: no `--retry` when the expected answer is
  an error.
- **A finding pointed to line 1, column 1.** The string constant inside `assert!` has no usable
  position of its own. Rule: findings use the position of the surrounding statement, never the
  position stored in a constant.
- **Tests ran against binaries built in another folder.** After the project folder was moved,
  `cargo test` reused test binaries built in the old folder. They carry `CARGO_MANIFEST_DIR` and
  `CARGO_TARGET_TMPDIR` of the old path, did not find `README.md` and created the old folder again for
  their temporary files. Rule: after moving a checkout, run `cargo clean` before the tests.
- **Compiler interfaces drift between nightlies.** Several names differed from what earlier versions
  of the compiler had. Rule: read the sources of the pinned commit before writing against them, and
  pin the exact date.
- **A finished feature was missing from every document.** Pages and sites were complete and tested in the working tree, but neither the README nor the changelog mentioned them, and the README still said strings were not supported. It was noticed only while the release was being prepared. Rule: a feature is finished when the changelog and the README describe it, in all six languages, not when its tests pass.
- **The documents quoted numbers of an older interpreter.** The README and the known limits still said 25 to 28 ms until the step limit and 65 to 75 times slower than native, measured before text and tuples made the values larger. The new runs showed 28 ms and 75 to 76 times. Rule: when the interpreter changes, the benchmark is run again before a release, and every number the documents quote is checked against it.

### Known limits

- One entry point per page with at most one parameter, `x: i32`. A page answers only with the value
  `run` returns: no own status codes, headers or cookies, and no forms, because only `GET` is
  accepted.
- No background watcher. A file is checked when a request arrives.
- Only the newest content of each page is cached.
- One thread per connection, no keep-alive, no TLS. A development server for one machine.
- Tested on macOS 27 on Apple Silicon only.
- Installing needs the exact nightly toolchain with `rustc-dev` and `llvm-tools`, about 1.0 GB.
- The interpreter is not optimised. `fib(27)` is 75 to 76 times slower than optimised native Rust.
- All measurements were taken on a machine that was in use. A run on a quiet machine is open.
