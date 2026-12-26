# Statements about macOS in the English documents, and what backs them

Read on 2026-12-26 in the worktree `wt36`, branch `dev-0.1.42`, commit `6e00004e`. Nothing was run,
built or changed.

## Scope and method

- `README.md` was read in full (2068 lines). `CHANGELOG.md` was read in full for 0.1.42 down to
  0.1.20 (lines 1 to 2420). Older sections were searched by the keywords macOS, Mac, darwin, dyld,
  APFS, zsh, case, launchd. For 0.1.7 and 0.1.8 a narrower pattern was used, so a statement there
  may be missing.
- "R" is a line of `README.md`, "CL" a line of `CHANGELOG.md`. Line numbers are those of the commit
  above.
- Class A: the text names a run on a Mac or an archive under `research/`. All 46 Mac paths the two
  documents cite exist in the worktree. Numbers inside the archives were only spot-checked; where a
  spot check was made, the row says so.
- Class B: no run on a Mac is named and none was found. This includes statements the text itself
  marks as "read", "interpreted on Linux" or "not run on a Mac": they are honest, but they are still
  statements about macOS without a Mac run.
- Class C: unclear, with the reason.
- "Interpreted on Linux with the standard library of `aarch64-apple-darwin`" is not counted as a run
  on a Mac.
- The inventory used for test names is
  `research/2026-12-26-0.1.41/mac-published/Inventar.tsv` (529 tests: 365 run in full, 13 in part,
  115 left out, 35 ignored, 1 failed; counted from the file).

## Class B: no run on a Mac

| # | Place | Claim (shortened) | Class | What would show it |
|---|---|---|---|---|
| B1 | R1612–1617, "Command line", `--analysis-memory` | "on macOS, which has no limit of address space to set, the option is taken and bounds nothing, which the start says in a line and `about` shows as `analysis_memory_enforced`" | B | The 0.1.42 path has not run on a Mac. CL22 says so itself ("Not run by the one who wrote it … the Mac runs it. The run takes the place of this sentence before the tag"). Job: on the Mac, on the candidate, `rusterpret serve <folder> --analysis-memory 4096`, expecting a running server and the line at the start; `rusterpret about` expecting `analysis_memory_enforced: false`; and the tests `a_limit_of_memory_bounds_an_analysis_process_and_the_server_keeps_serving` and `the_limit_of_memory_of_an_analysis_is_shown_through_the_interface`. In the 0.1.41 inventory the first failed and the second was left out, so the field of `about` has never been checked on macOS. |
| B2 | CL20–26, 0.1.42 | The correction (no probe and no shell on macOS, a line at the start), `analysis_memory_enforced` false on macOS, the expectations of the two tests on macOS | B | Same job as B1. CL35 is a placeholder for the result. |
| B3 | CL110, 0.1.41 "Verification" | "the limit of memory is not enforced there (P31)" | B, stale | Contradicted by CL71 and CL112 of the same file (the server ended at the start with exit 2). Proposal: strike it or replace it with the sentence of CL112. |
| B4 | R847; CL2227, CL2277–2280 (0.1.20) | `env!` and `option_env!` for the two variables of `DYLD`, on macOS `DYLD_FALLBACK_LIBRARY_PATH`, answer 501 | B | CL2892–2898 (0.1.18): cargo was seen naming the variable in the Mac run of 0.1.17, but "the four ran on Linux, also with the standard library of macOS interpreted, and not on a Mac". No hit for DYLD in `research/2026-12-17-0.1.20/mac-*`. Job: a page with `option_env!("DYLD_FALLBACK_LIBRARY_PATH")` on a Mac, expecting 501; the name of the test of 0.1.20 was not found by me. Or the wording "not run on macOS". |
| B5 | R963; CL3093–3094 (0.1.17) | "On macOS `__mod_init_func` and `__mod_term_func` are refused" | B | CL3093 says the list "is not checked on a Mac yet". The only hit in a Mac archive is `research/2026-12-22-0.1.30/mac-published/logs/harness.diff`, where the checker's harness removed that case. In the 0.1.41 inventory `a_function_the_loader_runs_before_or_after_main_is_refused_in_a_page_a_local_library_and_a_crate_from_crates_io` is "run, left out". Job: that test in full on a Mac, or a page with `#[link_section = "__DATA,__mod_init_func"]`, expecting 501. |
| B6 | R1698, "Requirements in detail" | The cache folder is `~/Library/Caches/rusterpret` on macOS | B | No hit for `Library/Caches` under `research/`. The Mac runs may have used it without recording it; not found. Job: `rusterpret serve <folder>` without `RUSTERPRET_CACHE`, then `ls ~/Library/Caches/rusterpret`. |
| B7 | R1949–1951; CL4201 | With the interface the server does not start when the cache folder lies inside the served folder (the home folder served on a Mac) | B | CL4160–4163 lists the start check of the cache folder on a file system that folds case as still to be checked. Job: `rusterpret serve ~ --api` on a Mac, expecting exit 2 and the sentence. |
| B8 | R2005–2012; CL498, CL540 | On APFS `.Cargo/config.toml` is cargo's own configuration; behind the interface the protection is shown by the rule of names alone; the test of 23 spellings has not run on a Mac | B, marked in the text | The text already says "not run". Job: the test of the 23 spellings on APFS (the checking agent declined it once); its name was not looked up. |
| B9 | R2013–2018; R130, R1881 | The swap tests have not run on macOS | B, marked in the text | Inventory 0.1.41: `behind_the_interface_an_included_file_swapped_for_a_link_before_cargo_reads_it_is_refused`, the test that starts to include outside, and both `remove_dir_all_…swapped…` tests are "left out". Job: these four on a Mac with the switch for the isolation probe on. |
| B10 | CL144 (0.1.40) | "Without `/proc`, on macOS, an analysis process is still counted as another" (`measure.py`) | B | Nothing about it in `research/2026-12-25-0.1.40/mac-published/measurement/`. Job: `measure.py` on a Mac with an analysis running, and the count it prints. Or "not run on macOS". |
| B11 | CL6235–6242, CL6689 (0.1.9) | `fs::copy` on macOS copies no extended attributes and no access control lists | B | CL6214–6215: "The rows of macOS were checked with the standard library of macOS interpreted on Linux, not on a Mac". Later suites on a Mac passed file tests, but no test of extended attributes on a Mac was found. The README does not carry the claim. Job: on a Mac `xattr -w k v a; ` a page that calls `fs::copy("a","b")`; `xattr -l b`, beside the native program. |
| B12 | CL1183, CL1199 | A named pipe or a device as a module on macOS, and a named pipe as a module without the interface | B, marked in the text | The text says "not checked on a Mac". Inventory 0.1.41: `a_module_that_is_a_named_pipe_a_socket_or_a_device_is_refused_at_once` is "run, in part" (the socket part ran, see A19). Job: the same test with the kinds `fifo` and device switched on. |
| B13 | CONTRIBUTING l.491 and P4 (l.3314); CL1369, CL1468, CL1632 | 21 tests are ignored outside Linux (3, 15 of 0.1.23, 2 of 0.1.25, 1 of 0.1.26): the border of the served folder, the routing of compiler and cargo, the swap of a manifest | B, marked in the text | "have never run there; nothing in them is known to depend on Linux". What R608–629 and R1870–1881 promise about the border of the served folder is therefore not shown on macOS. Job: lift the `ignore` on a Mac for one run (`cargo test -- --ignored` with the 21 names) and record which pass. |
| B14 | CL1780 (0.1.24) | Two mutations (a name in another case) stay green, "which only a file system that folds the case can show" | B, marked in the text | Job: the two mutations on APFS. |
| B15 | CL5679–5682 (0.1.10) | A chain of links is followed up to 40 on a Mac too, where the kernel stops after 32 | B, marked in the text ("read, not run") | Job: a chain of 33 links on a Mac, the page beside the native program (native gives `FilesystemLoop`). |
| B16 | R970–972 (second half, see C3) | Since 0.1.18 `pthread` and `dl` are no longer refused for an Apple target, `util` stays refused (CL2792–2795) | B | "Checked with the standard library of macOS interpreted on Linux". In the 0.1.41 inventory the two tests of native libraries ran in full on the Mac, which may cover it; whether their Mac branch names `pthread` and `dl` was not checked by me. |

## Class C: unclear

| # | Place | Claim (shortened) | Class | Reason |
|---|---|---|---|---|
| C1 | R901; CL5723 (0.1.10) | "on macOS it gives `remove_dir_all` the native result when a folder is swapped" | C | The path through `/.vol` was shown on the MacBook on `8445d13` (CL5829–5857: `Err(NotADirectory)`, as natively). The swap tests themselves have never run on a Mac since 0.1.11 (R130, R1881; inventory 0.1.41 "left out"). The sentence is backed for 0.1.10, not for the present code. |
| C2 | R1874–1877 | Without `/proc/self/fd` and without `/.vol` the answer is 501 | C | `/.vol` was tried on the APFS volume of the MacBook (CL5669–5670, CL5845). The 501 branch needs a volume without `/.vol`; the text says a volume of another file system on a Mac was not tried. |
| C3 | R970–972 | "On macOS the rule for native libraries also refuses `util`, `pthread` and `dl`, which a Mac would link; that was seen interpreted on Linux only." | C | Contradicts CL2792–2795 (0.1.18): `pthread` and `dl` are no longer refused for an Apple target, and the debugger saw the three refusals of 0.1.17 on a Mac. The README sentence looks stale in both halves. |
| C4 | R723–727; CL51 | A variable `DYLD_*` under `[env]` is refused with 501 and starts nothing | C | The refusal by name is backed: `research/2026-12-26-0.1.41/mac-published/env.jsonl` holds `DYLD_INSERT_LIBRARIES` and `DYLD_LIBRARY_PATH` (4 lines each), and `a_variable_of_a_loader_or_a_shell_under_env_of_a_project_is_refused_and_starts_nothing` ran in full. That a library would be loaded, or is not, was "not run on macOS" (CL112); the README has no such note. The test with a real library is Linux only and not in the Mac inventory. |
| C5 | R98–99, R2049 | The first start takes "about 15 seconds" | C | The number is not tied to a platform and is the Linux one. Single readings on the Mac exist in the changelog: 7.6 s (0.1.29), 8.576 s (0.1.36), 13.868 s (0.1.37), 8.966 s (0.1.38), 8.3 s (0.1.39, 0.1.41), 8.7 s (0.1.40). |
| C6 | R105–109; CL10068 | The installer checks the Command Line Tools on a Mac and stops when they are missing | C | With the tools present the installer ran on a Mac many times (0.0.1, 0.1.7, 0.1.8, 0.1.37 to 0.1.41). A run on a Mac without the tools: not found. `xcode-select` appears in the Mac archives of 0.1.38 and 0.1.39 only as copies of `install.sh` and assertions on it. |
| C7 | R47–66 | Codex and Claude Code on the MacBook: first start 14.9 s and 12.1 s | C | The run is named and `research/2026-12-04-clients/mac-acceptance.txt` exists (146 lines). My search for "14.9 s" and "12.1 s" in that file found nothing; the numbers may stand there in another form. Not found. |

## Class A: the text names a run on a Mac

| # | Place | Claim (shortened) | Class | Evidence |
|---|---|---|---|---|
| A1 | R121–221, "Install" | History of installs on a Mac, 0.1.7 to 0.1.35 (0.0.1 without an archive) | A | Each names its run; paths exist. |
| A2 | R386–388; CL6472–6473 | `/About` in another spelling on a Mac | A | Mac check of 0.1.8 and 0.1.9. |
| A3 | R589–593; CL5502–5523, CL5621 | 35 cases on a Mac; macOS follows a link before the trailing slash | A | 36 native calls with a trailing slash on the MacBook. |
| A4 | R934 | File operations checked with the storage example and the tests of 0.1.8 to 0.1.10 on a Mac | A | Named runs. |
| A5 | R1272–1276 | Claude Code 2.1.336 on the MacBook installed the plugin, 11 tools | A | 2026-12-04, named. |
| A6 | R1697; CL9938, CL10343 | 1.0 GB for the toolchain on macOS | A | Run of 0.0.1 on a Mac; text only, no archive. |
| A7 | R1700 | Tested platforms; which versions ran on a Mac | A | Names the versions and commits. |
| A8 | R1779, R1792, R1934 | Browser steps last run with 0.0.1 on a Mac; the playground page in Chromium 158 on macOS 27.0.1, commit `aa1e014` | A | Named. |
| A9 | R1922 | The interface with Codex CLI 0.174.0 and Claude Code 2.1.336 on a Mac (0.1.14) | A | Named. |
| A10 | R2002–2004; CL512, CL540 | Names on APFS, twelve cases, `m/A` | A | Named run. |
| A11 | CL15, CL19, CL71, CL112 (0.1.41) | `--analysis-memory` on macOS ended the server at the start, exit 2, "ulimit: virtual memory: cannot modify limit: Invalid argument" | A | `research/2026-12-26-0.1.41/mac-published/`; the counts 365/13/115/35/1 match the inventory. |
| A12 | CL456, CL473–474 | The installer ended with exit 1 at the self-update of rustup | A | Named run. |
| A13 | CL576, CL628, CL645; CL823, CL855, CL871 | Pruning on APFS; the locks of the system | A | Named runs. |
| A14 | CL712, CL729 | APFS answers `EILSEQ` for names that are not UTF-8 | A | Named. |
| A15 | CL929, CL945 | `/tmp` and `/private/tmp` | A | Named. |
| A16 | CL1008, CL1024, CL1028 | `.ctors` is no section name on macOS, `__DATA,.ctors` answers 200; files whose names collide by case | A | Named. |
| A17 | CL1584, CL1599 | The environment of the compiler without `DYLD_…` | A | Named. |
| A18 | CL1630, CL1686, CL1699–1700 | `ps` on a Mac | A | Named. |
| A19 | CL1174, CL1183 | A socket as a module answers 501 on a Mac (`EOPNOTSUPP` 102), 3.76 ms and 3.72 ms | A | Commit `d3e909d`. |
| A20 | CL2611 | The guard under `/bin/sh` of macOS, Bash 3.2.57 | A | Named. |
| A21 | CL6477 | "The Mac has no `/proc/locks`" | A | Mac check of 0.1.8. |
| A22 | CL6497–6498; CL10343 | `install.sh` ran under `/bin/zsh -f` with `env -i`; a new zsh found `rusterpret` (0.0.1) | A | Named. |
| A23 | CL174, CL258–260, CL304–386, CL499, CL538, CL557, CL748–802, CL1090–1106, CL1274–1301, CL1391–1393, CL1489–1505, CL1733, CL1749–1868, CL2028–2090, CL2248–2250, CL2319–2360 | Results of the checks of the published versions 0.1.20 to 0.1.40 on a Mac | A | Each names its archive under `research/`; paths exist, contents not compared line by line. |

## Not found

- `renamex_np`: in neither document.
- `launchd`: in neither document.
- `zsh`: not in `README.md` and not in `install.sh`; in the changelog only the two places of A22.
- `flock`: only in lists of Linux calls (CL6438, CL7341, CL7419); R1882–1884 speaks of
  `/proc/locks`, which is Linux. No statement about `flock` on macOS.
- Extended attributes: not in `README.md`; in the changelog only B11.

## Count

| Class | Rows |
|---|---|
| A | 23 (A23 gathers the result paragraphs of about twenty versions) |
| B | 16, of which 7 are already marked in the text as not run (B8, B9, B12, B13, B14, B15, and B1 through CL22) |
| C | 7 |

## Proposals for class B

| # | Wording or job |
|---|---|
| B1, B2 | Job before the tag: the Mac run of the candidate described in B1. Until then the README sentence needs "not run on macOS". |
| B3 | Strike the sentence in CL110. |
| B4 | "On macOS the name is `DYLD_FALLBACK_LIBRARY_PATH`; the refusal was not run on macOS." Or the page with `option_env!`. |
| B5 | "not run on macOS", or the loader test in full. |
| B6 | Job: one start without `RUSTERPRET_CACHE` and `ls`. Cheap, so run it. |
| B7 | Job: `rusterpret serve ~ --api`, exit 2. |
| B8, B9, B12, B13, B14, B15 | The wording is already there. Jobs as in the table when the checking agent has the switches on. |
| B10 | "not run on macOS", or one run of `measure.py`. |
| B11 | Add to CL6689 "not run on macOS", or the `xattr` job. |
| B16 | Correct R970–972 to the state of 0.1.18 and say "the two that are allowed were seen interpreted on Linux only", or look up in the Mac suite of 0.1.41 whether the two tests of native libraries cover `pthread` and `dl`. |
