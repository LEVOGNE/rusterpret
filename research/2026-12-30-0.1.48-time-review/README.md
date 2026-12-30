# Probes of the reviewer for the time branch `58fa8e04` (2026-12-30)

Each page was compiled natively with `main.rs` (the page `ffi.rs` run under `taskset -c 0`) and served by the release build of the branch; `run.py` prints native and served side by side. `srv.py` is the probe of the server, `cmp.py` the comparison with `0f58aedb`. Search runs under disk pressure; times are lower bounds. The verdict went to the coordinator.
