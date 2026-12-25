
waits for a quiet machine (9 waits, threshold 0.90)
| waits | threshold reached | not reached | waited in all s | longest wait s |
| ---: | ---: | ---: | ---: | ---: |
| 9 | 9 | 0 | 135 | 30 |

the older program against this one, libraries dropped (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 6.752 to 7.336 | 10.373 to 11.021 | 7.122 to 7.142 | 7.766 to 9.073 | 8.710 to 11.266 |
| first request of a fresh process (includes first preparation) | 20 | 35.607 to 37.700 | 46.288 to 51.981 | 37.050 to 49.078 | 58.654 to 59.400 | 964.046 to 1087.521 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.146 to 0.169 | 0.182 to 0.230 | 0.161 to 0.189 | 0.203 to 0.241 | 0.446 to 1.259 |
| request after an edit, 7-line program | 300 | 6.129 to 6.334 | 7.866 to 20.316 | 6.134 to 6.300 | 8.635 to 9.441 | 10.052 to 25.985 |
| request after an edit, 59-line program | 300 | 7.880 to 7.996 | 8.789 to 11.268 | 7.867 to 7.975 | 9.022 to 11.609 | 12.643 to 48.220 |
| request after an edit, type error (diagnostic) | 300 | 10.423 to 10.568 | 11.734 to 25.377 | 10.391 to 10.432 | 11.078 to 14.910 | 28.060 to 56.263 |
| request fib(27) interpreted | 30 | 31.199 to 31.603 | 32.820 to 37.698 | 30.232 to 31.088 | 31.599 to 32.729 | 32.085 to 33.188 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.633 to 0.649 | 0.647 to 0.657 | 0.662 to 0.669 | 0.667 to 0.679 | 0.681 to 0.739 |
| request stopped by the step limit (100,000,000 steps) | 10 | 468.910 to 487.772 | 494.761 to 498.330 | 475.254 to 480.590 | 482.513 to 487.034 | 482.513 to 487.034 |
| request after an edit, 196-line program | 300 | 35.474 to 35.578 | 45.376 to 46.983 | 35.376 to 35.884 | 44.233 to 49.116 | 54.729 to 55.502 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.765 to 24.943 | 33.476 to 34.668 | 24.664 to 24.818 | 31.752 to 33.239 | 36.153 to 38.507 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 67.107 to 67.132 | 78.274 to 78.911 | 67.122 to 67.154 | 78.471 to 78.576 | 80.252 to 110.660 |
| form for a case that is stored already: lock and read | 300 | 0.398 to 0.442 | 0.758 to 0.809 | 0.438 to 0.441 | 0.759 to 0.795 | 1.107 to 1.245 |
| list read from the store (examples/ablage) | 300 | 0.376 to 0.423 | 0.408 to 0.642 | 0.374 to 0.380 | 0.406 to 0.430 | 0.455 to 0.722 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.171 to 0.195 | 0.147 to 0.189 | 0.176 to 0.244 | 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.444 to 0.452 | 0.452 to 0.478 | 0.480 to 0.543 | 1.84 to 1.90 |
| shapes.rs | 169 | 26525 | 26525 | 0.360 to 0.374 | 0.373 to 0.403 | 0.448 to 0.596 | 1.58 to 1.69 |
| collections.rs | 127 | 130905 | 130905 | 1.021 to 1.099 | 1.024 to 1.077 | 1.094 to 1.227 | 5.20 to 5.47 |
| abstractions.rs | 196 | 25672 | 25672 | 0.371 to 0.426 | 0.373 to 0.381 | 0.446 to 0.618 | 1.31 to 1.37 |
| system.rs | 101 | 39852 to 39956 | 39745 to 39971 | 0.473 to 0.535 | 0.475 to 0.483 | 0.546 to 0.568 | 1.24 to 1.31 |
| waiting.rs | 49 | 4980 | 4980 | 0.217 to 0.231 | 0.220 to 0.252 | 0.266 to 0.339 | 0.31 to 0.34 |
| details.rs | 212 | 83337 | 83337 | 0.797 to 0.831 | 0.800 to 0.822 | 0.902 to 0.982 | 4.38 to 4.64 |
| math.rs | 189 | 392548 | 392548 | 3.151 to 3.276 | 3.233 to 3.275 | 3.979 to 4.199 | 25.06 to 25.76 |
| integers.rs | 214 | 1148961 | 1148961 | 8.292 to 8.742 | 8.508 to 8.539 | 9.584 to 9.905 | 83.66 to 87.12 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.329 to 0.370 | 0.319 to 0.341 | 0.371 to 0.558 | 0.49 to 0.50 |
