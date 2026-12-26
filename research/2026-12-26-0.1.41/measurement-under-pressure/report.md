waits for a quiet machine (12 waits, threshold 0.90)
| waits | threshold reached | not reached | waited in all s | longest wait s |
| ---: | ---: | ---: | ---: | ---: |
| 12 | 0 | 12 | 960 | 300 |
not reached: benchmark-older-1 attempt 1 at 2026-12-26 12:12:46, waited 300 s, load 2.41
not reached: benchmark-1 attempt 1 at 2026-12-26 12:16:31, waited 60 s, load 1.66
not reached: benchmark-older-2 attempt 1 at 2026-12-26 12:19:48, waited 60 s, load 1.98
not reached: benchmark-2 attempt 1 at 2026-12-26 12:23:17, waited 60 s, load 1.59
not reached: benchmark-older-3 attempt 1 at 2026-12-26 12:26:37, waited 60 s, load 1.59
not reached: benchmark-3 attempt 1 at 2026-12-26 12:30:05, waited 60 s, load 3.56
not reached: crates-1 at 2026-12-26 12:34:04, waited 60 s, load 2.62
not reached: crates-2 at 2026-12-26 12:35:12, waited 60 s, load 2.26
not reached: crates-3 at 2026-12-26 12:36:19, waited 60 s, load 2.31
not reached: instances-1 at 2026-12-26 12:37:26, waited 60 s, load 2.21
not reached: instances-2 at 2026-12-26 12:38:36, waited 60 s, load 2.26
not reached: instances-3 at 2026-12-26 12:39:46, waited 60 s, load 2.14

the older program against this one, libraries dropped (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 6.917 to 6.997 | 7.660 to 11.367 | 6.957 to 7.094 | 7.827 to 10.442 | 8.306 to 81.773 |
| first request of a fresh process (includes first preparation) | 20 | 36.049 to 37.556 | 48.926 to 50.612 | 35.254 to 35.891 | 37.749 to 59.295 | 895.954 to 1653.876 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.147 to 0.198 | 0.181 to 0.223 | 0.169 to 0.182 | 0.221 to 0.246 | 0.494 to 1.103 |
| request after an edit, 7-line program | 300 | 6.229 to 6.305 | 8.925 to 9.374 | 6.146 to 6.223 | 7.192 to 9.218 | 26.672 to 150.037 |
| request after an edit, 59-line program | 300 | 7.851 to 8.020 | 8.775 to 10.376 | 7.905 to 8.104 | 8.935 to 11.254 | 12.179 to 59.822 |
| request after an edit, type error (diagnostic) | 300 | 10.390 to 10.648 | 13.710 to 14.866 | 10.472 to 10.543 | 12.977 to 15.384 | 98.172 to 208.822 |
| request fib(27) interpreted | 30 | 31.258 to 31.627 | 32.412 to 33.679 | 31.302 to 31.817 | 33.108 to 34.488 | 33.166 to 45.934 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.577 to 0.603 | 0.597 to 0.612 | 0.573 to 0.632 | 0.587 to 0.668 | 0.600 to 0.682 |
| request stopped by the step limit (100,000,000 steps) | 10 | 482.519 to 491.702 | 494.629 to 534.813 | 472.963 to 491.730 | 492.743 to 500.573 | 492.743 to 500.573 |
| request after an edit, 196-line program | 300 | 35.588 to 35.919 | 46.752 to 48.629 | 35.513 to 35.815 | 47.568 to 49.943 | 208.637 to 274.697 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.710 to 25.016 | 32.897 to 81.562 | 24.758 to 24.919 | 34.300 to 34.659 | 289.568 to 537.313 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 167.165 to 211.928 | 199.733 to 268.426 | 133.283 to 233.704 | 156.012 to 437.192 | 332.848 to 1387.530 |
| form for a case that is stored already: lock and read | 300 | 0.402 to 0.441 | 0.762 to 0.806 | 0.413 to 0.446 | 0.545 to 0.771 | 1.153 to 1.332 |
| list read from the store (examples/ablage) | 300 | 0.380 to 0.415 | 0.431 to 0.449 | 0.375 to 0.392 | 0.429 to 0.661 | 0.672 to 0.722 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.167 to 0.181 | 0.168 to 0.172 | 0.204 to 0.229 | 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.447 to 0.451 | 0.443 to 0.474 | 0.500 to 0.534 | 1.95 to 1.96 |
| shapes.rs | 169 | 26525 | 26525 | 0.373 to 0.411 | 0.374 to 0.449 | 0.441 to 0.607 | 1.64 to 1.67 |
| collections.rs | 127 | 130905 | 130905 | 1.021 to 1.028 | 1.036 to 1.080 | 1.074 to 1.215 | 5.38 to 5.49 |
| abstractions.rs | 196 | 25672 | 25672 | 0.377 to 0.385 | 0.372 to 0.409 | 0.442 to 0.536 | 1.35 to 1.37 |
| system.rs | 101 | 39818 to 39949 | 39824 to 39922 | 0.480 to 0.504 | 0.481 to 0.518 | 0.543 to 0.848 | 1.26 to 1.31 |
| waiting.rs | 49 | 4980 | 4980 | 0.219 to 0.257 | 0.219 to 0.250 | 0.321 to 0.369 | 0.34 to 0.35 |
| details.rs | 212 | 83337 | 83337 | 0.816 to 0.845 | 0.807 to 0.827 | 0.855 to 0.973 | 4.58 to 4.60 |
| math.rs | 189 | 392548 | 392548 | 3.224 to 3.332 | 3.172 to 3.272 | 3.387 to 4.387 | 25.68 to 26.52 |
| integers.rs | 214 | 1148961 | 1148961 | 8.369 to 8.589 | 8.371 to 8.487 | 9.131 to 9.840 | 83.68 to 84.88 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.335 to 0.371 | 0.331 to 0.342 | 0.395 to 0.551 | 0.50 to 0.51 |
