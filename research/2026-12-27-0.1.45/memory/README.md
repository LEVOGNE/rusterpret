# The memory of the analysis processes over many preparations (M1)

Run on 2026-12-27 from 17:28 to 22:15 on the Linux test machine with `m1.py`, which calls the phase
`long` of `measure.py`: four clients on four pages, each preparation an edit of a page of 196 lines.
The programs are 0.1.42, 0.1.43 and 0.1.44 as installed (0.1.42 and 0.1.43 from crates.io, 0.1.44 by
the one-line installer). Each file is the table of one run, read after every 4,000 preparations;
`runs.tsv` has the order and the times, `beside.tsv` the builds that ran beside five of the runs.
The times of these runs do not count: the machine was not quiet (a run of another user held one
processor the whole evening, and during the first nine runs the one who measured built and tested
beside them).

- `run-1` to `run-3`: 20,000 preparations, the three versions in turn.
- `quiet-1`, `quiet-3`, `quiet-5`, `loaded-2`, `loaded-4`: the same, without any work beside and
  with one fixed build beside (`cargo test --release --locked --no-run` from an empty target folder,
  started 45 s into the run).
- `long-0.1.44`, `long-again-0.1.42` to `long-again-0.1.44`: 100,000 preparations.
- `half-million-0.1.44`: 500,000 preparations.
- `arenas-1`, `arenas-4`, `arenas-2-…`, `arenas-1-…`: 100,000 preparations with 0.1.44, the server
  started with `MALLOC_ARENA_MAX` set to that number.

What they show is in the changelog and the benchmarks.
