The checks behind 0.1.19, 2026-12-16

mutate.py      ten changes of src/main.rs, each built and run against the tests named with it.
mutations.txt  its output on the state of the branch lockfile-0.1.19: nine red. lock-always-written
               stays green: no test reaches a lockfile cargo leaves as it is after the frozen call
               named it stale.
Memory with a configuration of cargo of 400 MiB (sparse file, one run each, by hand, debug build,
fresh cache): before the limit the peak of the server was 1,230 MB and a second request took 2.5 s;
with the limit of 16 MiB the peak is 32 MB and a second request takes under 1 ms.
