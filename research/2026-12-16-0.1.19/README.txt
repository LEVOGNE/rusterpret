The checks behind 0.1.19, 2026-12-16

mutate.py      ten changes of src/main.rs, each built and run against the tests named with it.
mutations.txt  its output on the state of the branch lockfile-0.1.19: nine red. lock-always-written
               stays green: no test reaches a lockfile cargo leaves as it is after the frozen call
               named it stale.
large.sh       serves the project of the local library with a configuration of cargo of 400 MiB
               and prints status, time and memory of the server for three runs.
large.txt      its output for 0.1.18 and for this branch, release builds: the peak of the server's
               memory goes from about 1,258 MB to about 31 MB, a further request from 1.2 to 1.4 s
               to under 1 ms. The hand runs with debug builds before it gave 1,230 MB and 32 MB.
