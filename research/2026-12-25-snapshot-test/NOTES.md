# Why the test of the removed snapshot got no answer (C25, 2026-12-25)

`the_snapshot_is_removed_after_the_last_call_of_cargo_before_the_preparation_ends` was red in three
runs of the whole suite: 503 at the limit of 30 s (`full` on `1e8f9848`), and no answer within the
60 s its client waits (`quick` on `0a40365b`, `nightly` on `215637c8`). The log of the server ended
with `preparing the dependencies ...` each time.

The test holds the preparation at the hook `after-snapshot` and, while it holds it, looks for the
folder of the run of its server: every folder of a version in the cache folder of the tests, every
folder of a project in it, every entry of `calls`. The preparation waits for the test, the request
waits for the preparation.

| cache folder of the tests | versions | folders of projects | entries in `calls` | time of that search |
| --- | ---: | ---: | ---: | ---: |
| the tree of `nightly`, `projekte/rusterpret/.teststatus/deep` | 12 | 6,359 | 3,254 | 92 s |
| the tree of `full` of 0.1.37, `wt36/.teststatus/deep` | 8 | 9,031 | 7,409 | 307 s |

Read with `ls` on 2026-12-25 on a quiet machine (pressure on the disk below 5 percent), the folders
not read since the restart of the machine at 05:31.

The test of 0.1.37 (`215637c8`), alone, in its worktree with the cache of many runs, on the quiet
machine: `left: 0, right: 200`, the test took 391 s. First try.

Why eight runs of the suite of 0.1.38 passed: their cache was a few hours old or empty.
Why the earlier explanation ("the preparation took longer than 30 s under the load of the run") was
wrong: holding the gate for 35 s on purpose gave the same 503, which showed only that a long hold
gives a 503, not what held it.

The test now takes the folder of its server after the first request, before it holds anything, from
the folders of its own version, and lists only that folder while it holds. With the cache of the
tree of 0.1.37 linked in its place it passed in 16 s (15 s of them the first preparation of the
library of 0.1.38 there); with the snapshot left in place it is red.

## What the program reads in such a cache (2026-12-25)

Asked by the coordinator: does the start of a server grow with the folders of other projects?
`startcache.py` starts the installed command on a one-line page with a given cache folder, reads the
time until the address and until the first answer, and then times `rusterpret cache`.

| cache folder | address after | first answer after | `rusterpret cache` |
| --- | ---: | ---: | ---: |
| 0.1.38, the cache of the tests of the tree of 0.1.35, unread since the restart, with the library of 0.1.38 copied in | 0.010 s | 0.120 s | 243.0 s |
| the same again | 0.011 s | 0.048 s | 1.0 s |
| 0.1.38, a cache with its library alone | 0.011 s | 0.042 s | 0.011 s |
| 0.1.37, the cache of `full` of 0.1.37 (8 versions, 9,031 folders of projects), read an hour before | 0.011 s | 1.652 s | 388.2 s |
| 0.1.37, a cache with its library alone | 0.011 s | 1.220 s | 0.265 s |

The start does not grow with the cache; `rusterpret cache`, which adds up every folder, does (C27).
The first run of `testctl.py quick` with the prune of the cache of the tests, in the tree of 0.1.37:
`freed 2271 MB, 1231.9 s`.
