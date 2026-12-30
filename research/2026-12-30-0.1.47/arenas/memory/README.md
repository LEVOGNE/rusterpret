# The memory of the analysis processes with two arenas and with no bound

Run on 2026-12-30 from 11:02 to 12:39 on the Linux test machine with `m1.py`, which calls the phase
`long` of `measure.py`: four clients on four pages, each preparation an edit of a page of 196 lines,
100,000 preparations per run, read after every 4,000. The program is 0.1.46 as installed by the
one-line installer (2,839,256 bytes). `MALLOC_ARENA_MAX` was set for the server and so inherited by
the analysis processes: none, 2, 2, none, in this order (`runs.tsv`). Each `…-0.1.46.txt` is the
table of one run, each `…-log.txt` the log of `measure.py`.

The times of these runs do not count: another user's work held the load of the machine at 17 to
28 at the ends of the runs.

A first run without a bound, from 10:35, was stopped and is not here: it ran from a working tree
whose `target/tmp` was being deleted beside it, and `measure.py` keeps its cache there.

