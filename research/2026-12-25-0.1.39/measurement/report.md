waits for a quiet machine (12 waits, threshold 0.90)
| waits | threshold reached | not reached | waited in all s | longest wait s |
| ---: | ---: | ---: | ---: | ---: |
| 12 | 12 | 0 | 185 | 35 |

the older program against this one, libraries dropped (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.127 to 7.586 | 7.726 to 10.107 | 7.029 to 7.614 | 7.871 to 10.873 | 11.277 to 12.957 |
| first request of a fresh process (includes first preparation) | 20 | 37.561 to 38.710 | 40.800 to 60.001 | 37.694 to 39.608 | 51.813 to 62.215 | 1183.020 to 1258.437 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.160 to 0.163 | 0.194 to 0.223 | 0.149 to 0.181 | 0.177 to 0.230 | 0.477 to 0.791 |
| request after an edit, 7-line program | 300 | 6.284 to 6.349 | 7.318 to 8.985 | 6.179 to 6.246 | 8.392 to 9.215 | 14.806 to 31.647 |
| request after an edit, 59-line program | 300 | 7.790 to 8.033 | 8.583 to 9.089 | 7.934 to 7.973 | 9.000 to 10.945 | 12.387 to 37.411 |
| request after an edit, type error (diagnostic) | 300 | 10.397 to 10.475 | 11.384 to 14.649 | 10.381 to 10.471 | 11.826 to 15.251 | 22.278 to 37.917 |
| request fib(27) interpreted | 30 | 31.762 to 31.955 | 32.996 to 33.581 | 31.993 to 32.148 | 32.905 to 38.998 | 33.166 to 42.324 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.523 to 0.556 | 0.532 to 0.564 | 0.535 to 0.547 | 0.545 to 0.564 | 0.564 to 0.972 |
| request stopped by the step limit (100,000,000 steps) | 10 | 479.142 to 485.841 | 489.443 to 500.221 | 481.632 to 494.895 | 500.155 to 523.376 | 500.155 to 523.376 |
| request after an edit, 196-line program | 300 | 35.289 to 35.610 | 43.203 to 47.128 | 35.655 to 36.062 | 45.438 to 48.703 | 54.270 to 57.390 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.771 to 24.943 | 33.921 to 34.040 | 24.786 to 24.819 | 33.597 to 34.239 | 35.551 to 37.549 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 77.749 to 78.125 | 78.873 to 78.996 | 67.697 to 78.084 | 78.898 to 79.050 | 100.873 to 112.320 |
| form for a case that is stored already: lock and read | 300 | 0.425 to 0.438 | 0.739 to 0.778 | 0.421 to 0.436 | 0.754 to 0.770 | 1.068 to 1.285 |
| list read from the store (examples/ablage) | 300 | 0.373 to 0.395 | 0.404 to 0.667 | 0.376 to 0.442 | 0.412 to 0.679 | 0.457 to 0.738 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.147 to 0.180 | 0.148 to 0.168 | 0.170 to 0.217 | 0.03 to 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.436 to 0.463 | 0.435 to 0.457 | 0.496 to 0.513 | 1.92 to 1.97 |
| shapes.rs | 169 | 26525 | 26525 | 0.374 to 0.378 | 0.365 to 0.376 | 0.417 to 0.612 | 1.64 to 1.66 |
| collections.rs | 127 | 130905 | 130905 | 1.033 to 1.035 | 1.031 to 1.061 | 1.106 to 1.185 | 5.46 to 5.52 |
| abstractions.rs | 196 | 25672 | 25672 | 0.383 to 0.392 | 0.377 to 0.381 | 0.420 to 0.623 | 1.35 to 1.40 |
| system.rs | 101 | 39824 to 39848 | 39775 to 39862 | 0.481 to 0.490 | 0.482 to 0.519 | 0.543 to 0.590 | 1.25 to 1.33 |
| waiting.rs | 49 | 4980 | 4980 | 0.204 to 0.238 | 0.226 to 0.250 | 0.251 to 0.345 | 0.32 to 0.33 |
| details.rs | 212 | 83337 | 83337 | 0.811 to 0.835 | 0.799 to 0.849 | 0.829 to 0.983 | 4.66 to 4.73 |
| math.rs | 189 | 392548 | 392548 | 3.259 to 3.310 | 3.196 to 3.244 | 3.362 to 4.415 | 25.63 to 25.81 |
| integers.rs | 214 | 1148961 | 1148961 | 8.588 to 8.660 | 8.657 to 9.127 | 9.809 to 10.248 | 79.42 to 84.34 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.339 to 0.340 | 0.339 to 0.366 | 0.419 to 0.580 | 0.51 to 0.52 |
