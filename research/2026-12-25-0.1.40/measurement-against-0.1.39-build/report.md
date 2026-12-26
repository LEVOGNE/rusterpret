waits for a quiet machine (38 waits, threshold 0.90)
| waits | threshold reached | not reached | waited in all s | longest wait s |
| ---: | ---: | ---: | ---: | ---: |
| 38 | 38 | 0 | 1120 | 185 |

the older program against this one, libraries dropped (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.019 to 7.049 | 7.827 to 7.840 | 7.042 to 7.219 | 7.967 to 8.006 | 8.059 to 10.120 |
| first request of a fresh process (includes first preparation) | 20 | 37.140 to 39.416 | 47.076 to 59.883 | 36.040 to 46.635 | 49.816 to 59.186 | 806.532 to 843.521 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.163 to 0.183 | 0.215 to 0.227 | 0.159 to 0.207 | 0.209 to 0.262 | 0.359 to 0.915 |
| request after an edit, 7-line program | 300 | 6.153 to 6.313 | 7.138 to 8.637 | 6.229 to 6.333 | 6.976 to 8.897 | 32.454 to 39.039 |
| request after an edit, 59-line program | 300 | 7.936 to 8.083 | 9.190 to 11.022 | 7.912 to 8.060 | 9.032 to 11.495 | 34.307 to 39.463 |
| request after an edit, type error (diagnostic) | 300 | 10.352 to 10.613 | 11.123 to 15.514 | 10.316 to 10.501 | 11.000 to 11.784 | 34.283 to 46.620 |
| request fib(27) interpreted | 30 | 31.692 to 32.241 | 32.830 to 36.758 | 31.089 to 31.117 | 32.559 to 32.773 | 32.588 to 37.526 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.522 to 0.580 | 0.529 to 0.587 | 0.542 to 0.546 | 0.551 to 0.580 | 0.559 to 0.592 |
| request stopped by the step limit (100,000,000 steps) | 10 | 486.391 to 491.181 | 493.962 to 506.474 | 472.841 to 477.433 | 484.453 to 490.227 | 484.453 to 490.227 |
| request after an edit, 196-line program | 300 | 35.883 to 36.007 | 47.265 to 49.326 | 35.720 to 35.817 | 43.931 to 49.109 | 51.374 to 55.078 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.629 to 24.805 | 33.080 to 33.883 | 24.552 to 24.939 | 32.611 to 34.918 | 36.817 to 41.237 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 67.156 to 78.110 | 78.979 to 79.062 | 77.784 to 78.124 | 78.990 to 79.306 | 90.026 to 123.217 |
| form for a case that is stored already: lock and read | 300 | 0.415 to 0.457 | 0.743 to 0.777 | 0.419 to 0.443 | 0.524 to 0.791 | 1.222 to 1.357 |
| list read from the store (examples/ablage) | 300 | 0.391 to 0.441 | 0.460 to 0.675 | 0.392 to 0.425 | 0.413 to 0.660 | 0.697 to 0.754 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.148 to 0.183 | 0.167 to 0.211 | 0.225 to 0.267 | 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.444 to 0.537 | 0.447 to 0.455 | 0.488 to 0.542 | 1.78 to 1.83 |
| shapes.rs | 169 | 26525 | 26525 | 0.368 to 0.374 | 0.365 to 0.374 | 0.428 to 0.608 | 1.55 to 1.65 |
| collections.rs | 127 | 130905 | 130905 | 1.020 to 1.029 | 1.021 to 1.065 | 1.053 to 1.169 | 5.04 to 5.30 |
| abstractions.rs | 196 | 25672 | 25672 | 0.381 to 0.411 | 0.381 to 0.420 | 0.488 to 0.638 | 1.24 to 1.26 |
| system.rs | 101 | 39771 to 39915 | 39692 to 39852 | 0.480 to 0.487 | 0.495 to 0.519 | 0.563 to 0.837 | 1.23 to 1.24 |
| waiting.rs | 49 | 4980 | 4980 | 0.225 to 0.257 | 0.217 to 0.256 | 0.255 to 0.318 | 0.30 to 0.33 |
| details.rs | 212 | 83337 | 83337 | 0.790 to 0.825 | 0.807 to 0.852 | 0.839 to 0.989 | 4.19 to 4.41 |
| math.rs | 189 | 392548 | 392548 | 3.115 to 3.219 | 3.232 to 3.250 | 3.457 to 4.349 | 24.89 to 26.23 |
| integers.rs | 214 | 1148961 | 1148961 | 8.435 to 8.616 | 8.570 to 8.643 | 9.600 to 9.998 | 78.59 to 86.65 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.316 to 0.340 | 0.329 to 0.360 | 0.380 to 0.550 | 0.52 to 0.54 |

this program: library dropped against written (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.042 to 7.219 | 7.967 to 8.006 | 6.949 to 7.145 | 8.049 to 9.276 | 8.093 to 11.367 |
| first request of a fresh process (includes first preparation) | 20 | 36.040 to 46.635 | 49.816 to 59.186 | 34.151 to 36.416 | 43.879 to 55.422 | 116.680 to 119.353 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.159 to 0.207 | 0.209 to 0.262 | 0.168 to 0.186 | 0.221 to 0.235 | 0.379 to 0.467 |
| request after an edit, 7-line program | 300 | 6.229 to 6.333 | 6.976 to 8.897 | 5.457 to 5.515 | 6.529 to 8.367 | 10.831 to 35.205 |
| request after an edit, 59-line program | 300 | 7.912 to 8.060 | 9.032 to 11.495 | 7.082 to 7.268 | 7.822 to 9.537 | 35.186 to 40.950 |
| request after an edit, type error (diagnostic) | 300 | 10.316 to 10.501 | 11.000 to 11.784 | 8.840 to 8.946 | 10.054 to 11.860 | 28.454 to 42.857 |
| request fib(27) interpreted | 30 | 31.089 to 31.117 | 32.559 to 32.773 | 31.393 to 31.934 | 33.292 to 35.078 | 34.587 to 39.002 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.542 to 0.546 | 0.551 to 0.580 | 0.537 to 0.563 | 0.552 to 0.570 | 0.575 to 0.614 |
| request stopped by the step limit (100,000,000 steps) | 10 | 472.841 to 477.433 | 484.453 to 490.227 | 478.278 to 488.422 | 488.088 to 498.698 | 488.088 to 498.698 |
| request after an edit, 196-line program | 300 | 35.720 to 35.817 | 43.931 to 49.109 | 33.063 to 33.135 | 40.463 to 43.708 | 50.347 to 52.549 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.552 to 24.939 | 32.611 to 34.918 | 22.298 to 22.510 | 30.674 to 31.948 | 33.831 to 256.754 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 77.784 to 78.124 | 78.990 to 79.306 | 78.103 to 78.134 | 78.999 to 79.301 | 434.291 to 1197.022 |
| form for a case that is stored already: lock and read | 300 | 0.419 to 0.443 | 0.524 to 0.791 | 0.420 to 0.450 | 0.704 to 0.777 | 1.057 to 1.318 |
| list read from the store (examples/ablage) | 300 | 0.392 to 0.425 | 0.413 to 0.660 | 0.393 to 0.428 | 0.480 to 0.674 | 0.720 to 0.791 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.167 to 0.211 | 0.146 to 0.167 | 0.165 to 0.192 | 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.447 to 0.455 | 0.451 to 0.476 | 0.502 to 0.530 | 1.86 to 1.93 |
| shapes.rs | 169 | 26525 | 26525 | 0.365 to 0.374 | 0.355 to 0.415 | 0.391 to 0.601 | 1.62 to 1.75 |
| collections.rs | 127 | 130905 | 130905 | 1.021 to 1.065 | 1.011 to 1.031 | 1.042 to 1.186 | 5.15 to 5.49 |
| abstractions.rs | 196 | 25672 | 25672 | 0.381 to 0.420 | 0.378 to 0.415 | 0.460 to 0.635 | 1.28 to 1.41 |
| system.rs | 101 | 39692 to 39852 | 39692 to 39927 | 0.495 to 0.519 | 0.484 to 0.489 | 0.524 to 0.633 | 1.24 to 1.31 |
| waiting.rs | 49 | 4980 | 4980 | 0.217 to 0.256 | 0.222 to 0.263 | 0.294 to 0.326 | 0.31 to 0.34 |
| details.rs | 212 | 83337 | 83337 | 0.807 to 0.852 | 0.826 to 0.854 | 0.937 to 0.987 | 4.22 to 4.49 |
| math.rs | 189 | 392548 | 392548 | 3.232 to 3.250 | 3.235 to 3.272 | 3.984 to 4.061 | 24.73 to 26.76 |
| integers.rs | 214 | 1148961 | 1148961 | 8.570 to 8.643 | 8.550 to 8.577 | 9.702 to 9.804 | 79.20 to 83.40 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.329 to 0.360 | 0.338 to 0.341 | 0.394 to 0.559 | 0.50 to 0.53 |

this program: library dropped against dropped and read (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.042 to 7.219 | 7.967 to 8.006 | 6.970 to 7.515 | 10.699 to 11.414 | 11.528 to 11.768 |
| first request of a fresh process (includes first preparation) | 20 | 36.040 to 46.635 | 49.816 to 59.186 | 35.261 to 36.299 | 43.435 to 48.091 | 43.757 to 48.814 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.159 to 0.207 | 0.209 to 0.262 | 0.171 to 0.187 | 0.229 to 0.241 | 0.361 to 0.425 |
| request after an edit, 7-line program | 300 | 6.229 to 6.333 | 6.976 to 8.897 | 5.644 to 5.731 | 6.395 to 8.787 | 10.747 to 13.867 |
| request after an edit, 59-line program | 300 | 7.912 to 8.060 | 9.032 to 11.495 | 7.187 to 7.381 | 7.911 to 10.326 | 11.353 to 40.787 |
| request after an edit, type error (diagnostic) | 300 | 10.316 to 10.501 | 11.000 to 11.784 | 8.935 to 9.082 | 10.147 to 12.777 | 36.503 to 36.958 |
| request fib(27) interpreted | 30 | 31.089 to 31.117 | 32.559 to 32.773 | 31.161 to 31.503 | 32.280 to 32.488 | 33.312 to 42.216 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.542 to 0.546 | 0.551 to 0.580 | 0.536 to 0.562 | 0.542 to 0.568 | 0.569 to 0.578 |
| request stopped by the step limit (100,000,000 steps) | 10 | 472.841 to 477.433 | 484.453 to 490.227 | 472.261 to 483.494 | 489.453 to 496.600 | 489.453 to 496.600 |
| request after an edit, 196-line program | 300 | 35.720 to 35.817 | 43.931 to 49.109 | 32.992 to 33.220 | 42.244 to 43.227 | 47.006 to 50.504 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.552 to 24.939 | 32.611 to 34.918 | 22.429 to 22.565 | 28.826 to 30.363 | 32.929 to 35.690 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 77.784 to 78.124 | 78.990 to 79.306 | 78.157 to 78.179 | 79.063 to 79.681 | 99.531 to 113.383 |
| form for a case that is stored already: lock and read | 300 | 0.419 to 0.443 | 0.524 to 0.791 | 0.395 to 0.438 | 0.558 to 0.795 | 1.165 to 1.238 |
| list read from the store (examples/ablage) | 300 | 0.392 to 0.425 | 0.413 to 0.660 | 0.373 to 0.390 | 0.433 to 0.652 | 0.707 to 0.730 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.167 to 0.211 | 0.167 to 0.195 | 0.216 to 0.228 | 0.03 to 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.447 to 0.455 | 0.447 to 0.517 | 0.488 to 0.549 | 1.82 to 1.91 |
| shapes.rs | 169 | 26525 | 26525 | 0.365 to 0.374 | 0.372 to 0.416 | 0.461 to 0.558 | 1.57 to 1.67 |
| collections.rs | 127 | 130905 | 130905 | 1.021 to 1.065 | 1.020 to 1.080 | 1.144 to 1.187 | 5.13 to 5.42 |
| abstractions.rs | 196 | 25672 | 25672 | 0.381 to 0.420 | 0.376 to 0.380 | 0.409 to 0.618 | 1.26 to 1.38 |
| system.rs | 101 | 39692 to 39852 | 39901 to 39915 | 0.495 to 0.519 | 0.479 to 0.486 | 0.526 to 0.565 | 1.19 to 1.29 |
| waiting.rs | 49 | 4980 | 4980 | 0.217 to 0.256 | 0.221 to 0.240 | 0.279 to 0.327 | 0.31 to 0.74 |
| details.rs | 212 | 83337 | 83337 | 0.807 to 0.852 | 0.808 to 0.830 | 0.852 to 0.983 | 4.23 to 4.50 |
| math.rs | 189 | 392548 | 392548 | 3.232 to 3.250 | 3.210 to 3.229 | 4.043 to 4.296 | 25.60 to 26.76 |
| integers.rs | 214 | 1148961 | 1148961 | 8.570 to 8.643 | 8.556 to 8.610 | 9.666 to 9.887 | 82.26 to 83.62 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.329 to 0.360 | 0.322 to 0.374 | 0.378 to 0.427 | 0.50 to 0.52 |

the older program: library dropped against written (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.019 to 7.049 | 7.827 to 7.840 | 6.901 to 6.977 | 7.395 to 8.041 | 7.874 to 9.932 |
| first request of a fresh process (includes first preparation) | 20 | 37.140 to 39.416 | 47.076 to 59.883 | 34.989 to 36.916 | 49.028 to 58.694 | 119.685 to 123.253 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.163 to 0.183 | 0.215 to 0.227 | 0.172 to 0.200 | 0.221 to 0.236 | 0.375 to 1.299 |
| request after an edit, 7-line program | 300 | 6.153 to 6.313 | 7.138 to 8.637 | 5.451 to 5.504 | 7.963 to 8.103 | 36.210 to 136.985 |
| request after an edit, 59-line program | 300 | 7.936 to 8.083 | 9.190 to 11.022 | 7.161 to 7.255 | 8.390 to 9.843 | 10.907 to 37.218 |
| request after an edit, type error (diagnostic) | 300 | 10.352 to 10.613 | 11.123 to 15.514 | 8.629 to 8.949 | 9.371 to 12.912 | 27.903 to 43.614 |
| request fib(27) interpreted | 30 | 31.692 to 32.241 | 32.830 to 36.758 | 31.924 to 32.385 | 33.204 to 33.588 | 33.221 to 34.076 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.522 to 0.580 | 0.529 to 0.587 | 0.534 to 0.567 | 0.537 to 0.572 | 0.566 to 1.274 |
| request stopped by the step limit (100,000,000 steps) | 10 | 486.391 to 491.181 | 493.962 to 506.474 | 478.842 to 492.929 | 498.167 to 507.554 | 498.167 to 507.554 |
| request after an edit, 196-line program | 300 | 35.883 to 36.007 | 47.265 to 49.326 | 33.214 to 33.329 | 43.539 to 44.887 | 50.510 to 57.053 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.629 to 24.805 | 33.080 to 33.883 | 22.400 to 22.554 | 31.068 to 32.339 | 33.191 to 292.171 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 67.156 to 78.110 | 78.979 to 79.062 | 78.158 to 78.165 | 79.135 to 79.453 | 100.344 to 367.469 |
| form for a case that is stored already: lock and read | 300 | 0.415 to 0.457 | 0.743 to 0.777 | 0.401 to 0.433 | 0.571 to 0.773 | 1.165 to 1.239 |
| list read from the store (examples/ablage) | 300 | 0.391 to 0.441 | 0.460 to 0.675 | 0.369 to 0.391 | 0.394 to 0.455 | 0.457 to 0.717 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.148 to 0.183 | 0.147 to 0.165 | 0.168 to 0.224 | 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.444 to 0.537 | 0.447 to 0.454 | 0.491 to 0.529 | 1.82 to 1.94 |
| shapes.rs | 169 | 26525 | 26525 | 0.368 to 0.374 | 0.366 to 0.386 | 0.433 to 0.606 | 1.61 to 1.62 |
| collections.rs | 127 | 130905 | 130905 | 1.020 to 1.029 | 1.039 to 1.076 | 1.182 to 1.215 | 5.14 to 5.28 |
| abstractions.rs | 196 | 25672 | 25672 | 0.381 to 0.411 | 0.373 to 0.382 | 0.618 to 0.631 | 1.32 to 1.37 |
| system.rs | 101 | 39771 to 39915 | 39664 to 39915 | 0.480 to 0.487 | 0.479 to 0.527 | 0.525 to 0.579 | 1.21 to 1.29 |
| waiting.rs | 49 | 4980 | 4980 | 0.225 to 0.257 | 0.230 to 0.255 | 0.275 to 0.333 | 0.34 to 0.36 |
| details.rs | 212 | 83337 | 83337 | 0.790 to 0.825 | 0.827 to 0.830 | 0.972 to 0.990 | 4.41 to 4.58 |
| math.rs | 189 | 392548 | 392548 | 3.115 to 3.219 | 3.199 to 3.243 | 4.170 to 4.483 | 25.07 to 25.79 |
| integers.rs | 214 | 1148961 | 1148961 | 8.435 to 8.616 | 8.572 to 8.650 | 9.684 to 9.989 | 82.68 to 83.98 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.316 to 0.340 | 0.319 to 0.375 | 0.359 to 0.585 | 0.51 to 0.53 |

endurance (3 runs)
| measurement | samples | lowest | median | p95 | highest |
| --- | ---: | ---: | ---: | ---: | ---: |
| first preparation of a fresh analysis process, 196-line program | 20 | 77.094 to 79.628 | 84.413 to 93.677 | 100.004 to 111.239 | 933.465 to 958.095 |
| preparation, one client, quiet machine | 300 | 32.322 to 33.567 | 35.412 to 35.491 | 43.831 to 47.456 | 54.745 to 57.418 |
| preparation, four clients on four pages, quiet machine | 1200 | 29.125 to 29.882 | 35.573 to 35.683 | 43.372 to 45.002 | 51.778 to 53.408 |
| preparation, one client, every processor busy | 300 | 59.984 to 71.056 | 100.314 to 101.676 | 111.514 to 112.927 | 117.148 to 125.528 |
| preparation, four clients on four pages, every processor busy | 1200 | 51.855 to 53.174 | 97.862 to 98.822 | 109.239 to 109.828 | 120.799 to 128.416 |

| preparations and clients | server MiB | each analysis process MiB | sum MiB | anonymous MiB |
| --- | ---: | --- | ---: | ---: |
| 0 preparations, 1 clients | 29.6 | 31.2 to 31.3 | 60.9 | 12.8 |
| 1 preparations, 1 clients | 33.5 to 33.6 | 100.5 to 100.8 | 134.1 to 134.3 | 38.6 |
| 1001 preparations, 1 clients | 34.9 to 35.0 | 122.9 to 123.9 | 157.8 to 158.8 | 61.9 to 63.1 |
| 2001 preparations, 1 clients | 35.0 to 35.1 | 123.0 to 124.0 | 158.0 to 159.1 | 62.1 to 63.3 |
| 3001 preparations, 1 clients | 35.2 to 35.3 | 123.0 to 124.1 | 158.2 to 159.3 | 62.2 to 63.6 |
| 4001 preparations, 1 clients | 35.2 to 35.3 | 123.0 to 124.1 | 158.2 to 159.3 | 62.2 to 63.6 |
| 5001 preparations, 1 clients | 35.2 to 35.3 | 123.0 to 124.1 | 158.2 to 159.4 | 62.2 to 63.6 |
| 0 preparations, 4 clients | 29.7 | 31.2 to 31.3 | 60.9 to 61.0 | 12.8 |
| 4 preparations, 4 clients | 45.0 to 45.1 | 100.3 to 100.6 | 446.8 to 447.0 | 142.9 to 143.0 |
| 4004 preparations, 4 clients | 49.8 to 53.7 | 122.6 to 155.9 | 571.2 to 636.2 | 265.9 to 330.9 |
| 8004 preparations, 4 clients | 50.1 to 52.2 | 122.6 to 162.8 | 593.5 to 641.6 | 288.1 to 336.3 |
| 12004 preparations, 4 clients | 51.5 to 53.2 | 122.6 to 157.2 | 594.7 to 637.5 | 289.3 to 332.2 |
| 16004 preparations, 4 clients | 51.7 to 52.0 | 141.0 to 158.1 | 621.9 to 638.6 | 316.5 to 333.3 |
| 20004 preparations, 4 clients | 53.1 to 55.2 | 142.2 to 163.6 | 624.8 to 646.7 | 319.6 to 341.4 |

pause.txt
| program | pause before the first request, s | starts | lowest ms | median ms | highest ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| older | 0.0 | 15 | 34.5 | 37.1 | 38.2 |
| older | 0.2 | 15 | 23.9 | 24.3 | 35.8 |
| older | 0.5 | 15 | 23.6 | 24.9 | 27.5 |
| older | 1.0 | 15 | 23.8 | 24.5 | 40.8 |
| newer | 0.0 | 15 | 33.2 | 35.0 | 45.2 |
| newer | 0.2 | 15 | 23.0 | 23.8 | 38.1 |
| newer | 0.5 | 15 | 23.1 | 24.1 | 39.5 |
| newer | 1.0 | 15 | 22.9 | 24.5 | 39.6 |

pages-older.txt
| pass | pages prepared | analysis processes | anonymous MiB of each analysis process | anonymous MiB of the server |
| ---: | ---: | ---: | --- | ---: |
| 1 | 1 | 1 | 27.2 | 7.4 |
| 1 | 2 | 1 | 40.5 | 8.0 |
| 1 | 3 | 1 | 52.7 | 10.2 |
| 1 | 4 | 1 | 55.2 | 11.1 |
| 1 | 5 | 1 | 57.6 | 12.3 |
| 1 | 6 | 1 | 62.3 | 12.5 |
| 1 | 7 | 1 | 69.8 | 14.8 |
| 1 | 8 | 1 | 75.3 | 16.4 |
| 1 | 9 | 1 | 88.6 | 20.3 |
| 1 | 10 | 1 | 90.1 | 20.9 |
| 1 | 11 | 1 | 92.2 | 21.2 |
| 1 | 12 | 1 | 97.2 | 23.0 |
| 1 | 13 | 1 | 100.2 | 23.9 |
| 1 | 14 | 1 | 102.3 | 25.2 |
| 1 | 15 | 1 | 103.9 | 25.3 |
| 1 | 16 | 1 | 106.1 | 27.6 |
| 1 | 17 | 1 | 108.1 | 29.2 |
| 1 | 18 | 1 | 112.7 | 33.3 |
| 1 | 19 | 1 | 112.7 | 33.9 |
| 1 | 20 | 1 | 113.1 | 34.3 |
| 1 | 21 | 1 | 113.2 | 36.0 |
| 1 | 22 | 1 | 113.3 | 36.9 |
| 1 | 23 | 1 | 113.4 | 38.2 |
| 1 | 24 | 1 | 113.4 | 38.3 |
| 2 | 1 | 1 | 113.4 | 39.1 |
| 2 | 2 | 1 | 113.5 | 39.1 |
| 2 | 3 | 1 | 115.4 | 40.1 |
| 2 | 4 | 1 | 116.1 | 40.2 |
| 2 | 5 | 1 | 116.1 | 40.2 |
| 2 | 6 | 1 | 116.1 | 40.2 |
| 2 | 7 | 1 | 116.3 | 40.7 |
| 2 | 8 | 1 | 116.5 | 40.7 |
| 2 | 9 | 1 | 129.8 | 42.6 |
| 2 | 10 | 1 | 129.9 | 42.6 |
| 2 | 11 | 1 | 130.0 | 42.6 |
| 2 | 12 | 1 | 130.1 | 42.6 |
| 2 | 13 | 1 | 130.1 | 42.7 |
| 2 | 14 | 1 | 130.2 | 42.7 |
| 2 | 15 | 1 | 130.2 | 42.7 |
| 2 | 16 | 1 | 130.2 | 42.7 |
| 2 | 17 | 1 | 130.2 | 42.7 |
| 2 | 18 | 1 | 131.2 | 43.0 |
| 2 | 19 | 1 | 131.2 | 43.0 |
| 2 | 20 | 1 | 131.2 | 43.0 |
| 2 | 21 | 1 | 131.2 | 43.0 |
| 2 | 22 | 1 | 131.2 | 43.1 |
| 2 | 23 | 1 | 131.2 | 43.1 |
| 2 | 24 | 1 | 131.2 | 43.1 |
| 3 | 1 | 1 | 131.2 | 43.1 |
| 3 | 2 | 1 | 131.2 | 43.1 |
| 3 | 3 | 1 | 131.2 | 43.1 |
| 3 | 4 | 1 | 131.2 | 43.1 |
| 3 | 5 | 1 | 131.2 | 43.1 |
| 3 | 6 | 1 | 131.2 | 43.1 |
| 3 | 7 | 1 | 131.6 | 43.1 |
| 3 | 8 | 1 | 131.6 | 43.1 |
| 3 | 9 | 1 | 132.8 | 43.4 |
| 3 | 10 | 1 | 132.8 | 43.4 |
| 3 | 11 | 1 | 132.8 | 43.4 |
| 3 | 12 | 1 | 132.8 | 43.4 |
| 3 | 13 | 1 | 132.8 | 43.4 |
| 3 | 14 | 1 | 132.8 | 43.4 |
| 3 | 15 | 1 | 132.8 | 43.4 |
| 3 | 16 | 1 | 132.8 | 43.4 |
| 3 | 17 | 1 | 132.8 | 43.4 |
| 3 | 18 | 1 | 133.9 | 43.5 |
| 3 | 19 | 1 | 133.9 | 43.5 |
| 3 | 20 | 1 | 133.9 | 43.5 |
| 3 | 21 | 1 | 133.9 | 43.5 |
| 3 | 22 | 1 | 133.9 | 43.5 |
| 3 | 23 | 1 | 133.9 | 43.5 |
| 3 | 24 | 1 | 133.9 | 43.5 |

pages.txt
| pass | pages prepared | analysis processes | anonymous MiB of each analysis process | anonymous MiB of the server |
| ---: | ---: | ---: | --- | ---: |
| 1 | 1 | 1 | 27.0 | 7.4 |
| 1 | 2 | 1 | 40.5 | 8.0 |
| 1 | 3 | 1 | 53.1 | 10.2 |
| 1 | 4 | 1 | 55.4 | 11.1 |
| 1 | 5 | 1 | 63.3 | 12.3 |
| 1 | 6 | 1 | 65.5 | 12.5 |
| 1 | 7 | 1 | 73.5 | 14.8 |
| 1 | 8 | 1 | 75.6 | 16.4 |
| 1 | 9 | 1 | 93.9 | 20.3 |
| 1 | 10 | 1 | 94.9 | 20.8 |
| 1 | 11 | 1 | 96.8 | 21.2 |
| 1 | 12 | 1 | 99.7 | 23.0 |
| 1 | 13 | 1 | 101.7 | 23.9 |
| 1 | 14 | 1 | 104.4 | 25.2 |
| 1 | 15 | 1 | 106.0 | 25.3 |
| 1 | 16 | 1 | 108.1 | 27.6 |
| 1 | 17 | 1 | 110.2 | 29.2 |
| 1 | 18 | 1 | 124.0 | 33.3 |
| 1 | 19 | 1 | 124.1 | 33.9 |
| 1 | 20 | 1 | 124.4 | 34.3 |
| 1 | 21 | 1 | 124.4 | 36.0 |
| 1 | 22 | 1 | 124.5 | 36.9 |
| 1 | 23 | 1 | 124.5 | 38.2 |
| 1 | 24 | 1 | 124.5 | 38.3 |
| 2 | 1 | 1 | 124.6 | 39.1 |
| 2 | 2 | 1 | 124.6 | 39.1 |
| 2 | 3 | 1 | 124.6 | 40.1 |
| 2 | 4 | 1 | 124.7 | 40.2 |
| 2 | 5 | 1 | 124.8 | 40.2 |
| 2 | 6 | 1 | 124.8 | 40.2 |
| 2 | 7 | 1 | 125.5 | 40.7 |
| 2 | 8 | 1 | 125.6 | 40.7 |
| 2 | 9 | 1 | 127.8 | 42.6 |
| 2 | 10 | 1 | 127.8 | 42.6 |
| 2 | 11 | 1 | 127.8 | 42.6 |
| 2 | 12 | 1 | 127.9 | 42.6 |
| 2 | 13 | 1 | 128.0 | 42.6 |
| 2 | 14 | 1 | 128.0 | 42.6 |
| 2 | 15 | 1 | 128.0 | 42.6 |
| 2 | 16 | 1 | 128.1 | 42.7 |
| 2 | 17 | 1 | 128.1 | 42.7 |
| 2 | 18 | 1 | 128.7 | 43.0 |
| 2 | 19 | 1 | 128.7 | 43.0 |
| 2 | 20 | 1 | 128.7 | 43.0 |
| 2 | 21 | 1 | 128.7 | 43.0 |
| 2 | 22 | 1 | 128.8 | 43.1 |
| 2 | 23 | 1 | 128.8 | 43.1 |
| 2 | 24 | 1 | 128.8 | 43.1 |
| 3 | 1 | 1 | 128.8 | 43.1 |
| 3 | 2 | 1 | 128.8 | 43.1 |
| 3 | 3 | 1 | 128.8 | 43.1 |
| 3 | 4 | 1 | 128.8 | 43.1 |
| 3 | 5 | 1 | 128.8 | 43.1 |
| 3 | 6 | 1 | 128.8 | 43.1 |
| 3 | 7 | 1 | 128.8 | 43.1 |
| 3 | 8 | 1 | 128.8 | 43.1 |
| 3 | 9 | 1 | 134.3 | 43.4 |
| 3 | 10 | 1 | 134.5 | 43.4 |
| 3 | 11 | 1 | 134.5 | 43.4 |
| 3 | 12 | 1 | 134.5 | 43.4 |
| 3 | 13 | 1 | 134.6 | 43.4 |
| 3 | 14 | 1 | 134.6 | 43.4 |
| 3 | 15 | 1 | 134.6 | 43.4 |
| 3 | 16 | 1 | 134.6 | 43.4 |
| 3 | 17 | 1 | 134.6 | 43.4 |
| 3 | 18 | 1 | 136.0 | 43.5 |
| 3 | 19 | 1 | 136.0 | 43.5 |
| 3 | 20 | 1 | 136.0 | 43.5 |
| 3 | 21 | 1 | 136.0 | 43.5 |
| 3 | 22 | 1 | 136.0 | 43.5 |
| 3 | 23 | 1 | 136.0 | 43.5 |
| 3 | 24 | 1 | 136.0 | 43.5 |

long-older.txt
| preparations | seconds | server MiB | each analysis process MiB | sum MiB | anonymous MiB of each analysis process | anonymous sum MiB |
| ---: | ---: | ---: | --- | ---: | --- | ---: |
| 4000 | 37 | 51.4 | 122.5 / 122.3 / 122.5 / 123.6 | 542.4 | 52.8 / 52.8 / 53.2 / 53.7 | 237.9 |
| 8000 | 75 | 53.9 | 141.7 / 123.2 / 122.6 / 143.5 | 585.0 | 72.0 / 53.7 / 53.2 / 73.6 | 280.4 |
| 12000 | 112 | 53.2 | 142.4 / 142.7 / 142.0 / 143.6 | 624.0 | 72.7 / 73.3 / 72.6 / 73.7 | 319.5 |
| 16000 | 148 | 49.0 | 142.4 / 142.8 / 142.1 / 143.6 | 619.9 | 72.7 / 73.3 / 72.7 / 73.7 | 315.4 |
| 20000 | 185 | 50.8 | 142.4 / 134.8 / 126.4 / 156.8 | 611.2 | 72.7 / 65.3 / 57.0 / 86.9 | 306.7 |

long.txt
| preparations | seconds | server MiB | each analysis process MiB | sum MiB | anonymous MiB of each analysis process | anonymous sum MiB |
| ---: | ---: | ---: | --- | ---: | --- | ---: |
| 4000 | 37 | 52.8 | 142.2 / 141.9 / 141.8 / 141.1 | 619.8 | 72.3 / 72.3 / 72.2 / 71.5 | 315.3 |
| 8000 | 74 | 51.5 | 124.8 / 141.9 / 141.8 / 156.0 | 616.0 | 55.0 / 72.3 / 72.2 / 86.3 | 311.5 |
| 12000 | 111 | 49.8 | 142.5 / 141.9 / 141.9 / 156.6 | 632.8 | 72.7 / 72.3 / 72.3 / 87.0 | 328.3 |
| 16000 | 148 | 53.0 | 142.5 / 141.9 / 141.9 / 150.8 | 630.2 | 72.7 / 72.4 / 72.3 / 81.2 | 325.7 |
| 20000 | 185 | 52.5 | 136.0 / 142.0 / 141.9 / 150.5 | 622.9 | 66.1 / 72.5 / 72.4 / 80.9 | 318.5 |
| 24000 | 222 | 53.9 | 142.4 / 142.3 / 142.0 / 156.3 | 637.0 | 72.6 / 72.7 / 72.4 / 86.7 | 332.5 |
| 28000 | 259 | 53.1 | 137.0 / 143.0 / 142.1 / 156.3 | 631.5 | 67.1 / 73.5 / 72.4 / 86.7 | 327.0 |
| 32000 | 296 | 53.3 | 142.5 / 143.0 / 142.1 / 156.2 | 637.2 | 72.6 / 73.5 / 72.4 / 86.6 | 332.6 |
| 36000 | 333 | 52.5 | 142.5 / 143.0 / 142.1 / 156.3 | 636.4 | 72.6 / 73.5 / 72.4 / 86.7 | 331.9 |
| 40000 | 369 | 55.9 | 142.5 / 143.0 / 142.1 / 156.2 | 639.8 | 72.7 / 73.5 / 72.5 / 86.6 | 335.3 |
| 44000 | 406 | 53.6 | 137.0 / 143.1 / 142.1 / 156.3 | 632.1 | 67.1 / 73.6 / 72.5 / 86.7 | 327.6 |
| 48000 | 444 | 55.0 | 137.0 / 143.1 / 142.1 / 156.3 | 633.6 | 67.1 / 73.6 / 72.5 / 86.7 | 329.0 |
| 52000 | 480 | 51.5 | 142.6 / 143.1 / 142.1 / 156.3 | 635.6 | 72.7 / 73.6 / 72.5 / 86.7 | 331.1 |
| 56000 | 517 | 51.9 | 142.5 / 143.2 / 142.2 / 156.3 | 636.0 | 72.6 / 73.7 / 72.5 / 86.7 | 331.5 |
| 60000 | 554 | 56.1 | 155.7 / 143.2 / 142.2 / 156.4 | 653.6 | 85.9 / 73.7 / 72.5 / 86.7 | 349.1 |
| 64000 | 591 | 55.0 | 162.3 / 143.3 / 142.2 / 156.4 | 659.1 | 92.4 / 73.8 / 72.5 / 86.8 | 354.6 |
| 68000 | 628 | 53.4 | 162.2 / 143.3 / 142.2 / 156.4 | 657.5 | 92.4 / 73.8 / 72.5 / 86.8 | 352.9 |
| 72000 | 665 | 53.4 | 162.2 / 143.3 / 142.2 / 156.4 | 657.5 | 92.3 / 73.8 / 72.5 / 86.8 | 352.9 |
| 76000 | 702 | 55.1 | 162.2 / 143.3 / 142.2 / 156.4 | 659.2 | 92.3 / 73.8 / 72.6 / 86.8 | 354.6 |
| 80000 | 739 | 52.5 | 162.2 / 162.6 / 142.2 / 156.6 | 676.2 | 92.4 / 93.1 / 72.6 / 86.9 | 371.6 |
| 84000 | 776 | 55.0 | 162.3 / 162.5 / 142.2 / 156.7 | 678.7 | 92.4 / 92.9 / 72.6 / 87.0 | 374.1 |
| 88000 | 813 | 55.2 | 162.3 / 151.0 / 142.2 / 156.7 | 667.3 | 92.4 / 81.5 / 72.6 / 87.0 | 362.7 |
| 92000 | 850 | 53.5 | 162.3 / 162.9 / 161.8 / 156.7 | 697.1 | 92.4 / 93.3 / 92.2 / 87.0 | 392.5 |
| 96000 | 886 | 53.6 | 162.3 / 162.9 / 161.7 / 156.7 | 697.1 | 92.4 / 93.4 / 92.1 / 87.0 | 392.5 |
| 100000 | 923 | 54.3 | 162.4 / 162.9 / 161.8 / 156.7 | 698.1 | 92.4 / 93.4 / 92.2 / 87.0 | 393.4 |

interface-1.txt
an unchanged page
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 2000 | 0.315 | 0.395 | 0.719 |
| api: run | /small | 8 | 2000 | 0.385 | 0.415 | 0.598 |
| mcp over http: run | /small | 8 | 2000 | 0.401 | 0.443 | 0.702 |
| mcp over stdio: run | /small | 8 | 2000 | 0.114 | 0.121 | 0.179 |
| browser: GET | /large | 196 | 2000 | 0.565 | 0.623 | 1.099 |
| api: run | /large | 196 | 2000 | 0.626 | 0.717 | 1.230 |
| mcp over http: run | /large | 196 | 2000 | 0.657 | 0.746 | 1.366 |
| mcp over stdio: run | /large | 196 | 2000 | 0.299 | 0.671 | 0.804 |

the first request after a change
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save and GET | /small | 8 | 200 | 5.934 | 7.057 | 27.302 |
| api: write and run | /small | 8 | 200 | 6.271 | 6.877 | 9.019 |
| mcp over http: write and run | /small | 8 | 200 | 6.485 | 6.863 | 8.368 |
| mcp over stdio: write and run | /small | 8 | 200 | 5.939 | 8.668 | 39.551 |
| browser: save and GET | /large | 196 | 200 | 34.463 | 45.901 | 52.649 |
| api: write and run | /large | 196 | 200 | 34.742 | 45.281 | 51.161 |
| mcp over http: write and run | /large | 196 | 200 | 34.864 | 45.042 | 440.659 |
| mcp over stdio: write and run | /large | 196 | 200 | 33.251 | 45.040 | 50.294 |

of it the save alone: the file written by the client, or the call `write` through the interface
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save | /small | 8 | 200 | 0.097 | 0.159 | 21.704 |
| api: write | /small | 8 | 200 | 0.409 | 0.540 | 0.722 |
| mcp over http: write | /small | 8 | 200 | 0.487 | 0.656 | 0.830 |
| mcp over stdio: write | /small | 8 | 200 | 0.121 | 0.203 | 33.250 |
| browser: save | /large | 196 | 200 | 0.171 | 0.251 | 0.322 |
| api: write | /large | 196 | 200 | 0.768 | 0.965 | 1.096 |
| mcp over http: write | /large | 196 | 200 | 0.799 | 1.092 | 408.134 |
| mcp over stdio: write | /large | 196 | 200 | 0.241 | 0.344 | 0.408 |

of it the request after the save
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 200 | 5.831 | 6.909 | 9.081 |
| api: run | /small | 8 | 200 | 5.853 | 6.373 | 8.673 |
| mcp over http: run | /small | 8 | 200 | 5.987 | 6.315 | 7.870 |
| mcp over stdio: run | /small | 8 | 200 | 5.810 | 8.093 | 10.754 |
| browser: GET | /large | 196 | 200 | 34.263 | 45.728 | 52.556 |
| api: run | /large | 196 | 200 | 33.947 | 44.446 | 50.386 |
| mcp over http: run | /large | 196 | 200 | 34.012 | 42.947 | 49.565 |
| mcp over stdio: run | /large | 196 | 200 | 32.977 | 44.710 | 50.038 |

pressure on the disk during the run of 57 s: some process waited for it 333 ms (some), all processes at once 330 ms (full)
the server log with the lines `prepared ... in N ms` is interface-1-server.log, the log of `rusterpret mcp` interface-1-server.mcp.log

interface-2.txt
an unchanged page
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 2000 | 0.365 | 0.393 | 0.876 |
| api: run | /small | 8 | 2000 | 0.420 | 0.469 | 0.692 |
| mcp over http: run | /small | 8 | 2000 | 0.444 | 0.504 | 0.660 |
| mcp over stdio: run | /small | 8 | 2000 | 0.114 | 0.122 | 0.189 |
| browser: GET | /large | 196 | 2000 | 0.565 | 0.605 | 1.161 |
| api: run | /large | 196 | 2000 | 0.630 | 0.725 | 1.192 |
| mcp over http: run | /large | 196 | 2000 | 0.650 | 0.736 | 1.309 |
| mcp over stdio: run | /large | 196 | 2000 | 0.297 | 0.599 | 0.697 |

the first request after a change
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save and GET | /small | 8 | 200 | 6.267 | 8.709 | 9.647 |
| api: write and run | /small | 8 | 200 | 6.557 | 6.899 | 7.642 |
| mcp over http: write and run | /small | 8 | 200 | 6.706 | 7.167 | 9.971 |
| mcp over stdio: write and run | /small | 8 | 200 | 6.145 | 8.785 | 10.750 |
| browser: save and GET | /large | 196 | 200 | 34.079 | 46.361 | 53.232 |
| api: write and run | /large | 196 | 200 | 34.407 | 46.122 | 53.797 |
| mcp over http: write and run | /large | 196 | 200 | 34.247 | 45.952 | 49.817 |
| mcp over stdio: write and run | /large | 196 | 200 | 34.013 | 44.772 | 53.509 |

of it the save alone: the file written by the client, or the call `write` through the interface
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save | /small | 8 | 200 | 0.134 | 0.206 | 0.253 |
| api: write | /small | 8 | 200 | 0.509 | 0.658 | 0.715 |
| mcp over http: write | /small | 8 | 200 | 0.553 | 0.689 | 0.788 |
| mcp over stdio: write | /small | 8 | 200 | 0.127 | 0.228 | 0.265 |
| browser: save | /large | 196 | 200 | 0.164 | 0.245 | 0.543 |
| api: write | /large | 196 | 200 | 0.749 | 0.958 | 1.094 |
| mcp over http: write | /large | 196 | 200 | 0.783 | 0.969 | 1.079 |
| mcp over stdio: write | /large | 196 | 200 | 0.243 | 0.351 | 7.297 |

of it the request after the save
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 200 | 6.122 | 8.578 | 9.524 |
| api: run | /small | 8 | 200 | 6.027 | 6.362 | 7.024 |
| mcp over http: run | /small | 8 | 200 | 6.158 | 6.585 | 9.478 |
| mcp over stdio: run | /small | 8 | 200 | 6.011 | 8.680 | 10.549 |
| browser: GET | /large | 196 | 200 | 33.891 | 46.136 | 53.081 |
| api: run | /large | 196 | 200 | 33.643 | 45.414 | 52.805 |
| mcp over http: run | /large | 196 | 200 | 33.427 | 45.262 | 49.116 |
| mcp over stdio: run | /large | 196 | 200 | 33.771 | 44.385 | 53.101 |

pressure on the disk during the run of 42 s: some process waited for it 26 ms (some), all processes at once 24 ms (full)
the server log with the lines `prepared ... in N ms` is interface-2-server.log, the log of `rusterpret mcp` interface-2-server.mcp.log

interface-3.txt
an unchanged page
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 2000 | 0.355 | 0.423 | 0.889 |
| api: run | /small | 8 | 2000 | 0.422 | 0.481 | 0.639 |
| mcp over http: run | /small | 8 | 2000 | 0.442 | 0.501 | 0.673 |
| mcp over stdio: run | /small | 8 | 2000 | 0.097 | 0.115 | 0.164 |
| browser: GET | /large | 196 | 2000 | 0.565 | 0.623 | 1.035 |
| api: run | /large | 196 | 2000 | 0.626 | 0.708 | 1.100 |
| mcp over http: run | /large | 196 | 2000 | 0.657 | 0.755 | 1.302 |
| mcp over stdio: run | /large | 196 | 2000 | 0.297 | 0.602 | 0.700 |

the first request after a change
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save and GET | /small | 8 | 200 | 6.321 | 8.783 | 15.781 |
| api: write and run | /small | 8 | 200 | 6.625 | 7.318 | 9.703 |
| mcp over http: write and run | /small | 8 | 200 | 6.700 | 7.305 | 73.363 |
| mcp over stdio: write and run | /small | 8 | 200 | 6.077 | 6.981 | 9.334 |
| browser: save and GET | /large | 196 | 200 | 34.453 | 46.441 | 53.033 |
| api: write and run | /large | 196 | 200 | 34.483 | 46.765 | 52.855 |
| mcp over http: write and run | /large | 196 | 200 | 34.478 | 45.346 | 51.982 |
| mcp over stdio: write and run | /large | 196 | 200 | 34.140 | 42.163 | 47.761 |

of it the save alone: the file written by the client, or the call `write` through the interface
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save | /small | 8 | 200 | 0.132 | 0.206 | 0.253 |
| api: write | /small | 8 | 200 | 0.524 | 0.672 | 0.801 |
| mcp over http: write | /small | 8 | 200 | 0.530 | 0.731 | 67.026 |
| mcp over stdio: write | /small | 8 | 200 | 0.118 | 0.203 | 0.261 |
| browser: save | /large | 196 | 200 | 0.167 | 0.240 | 0.575 |
| api: write | /large | 196 | 200 | 0.724 | 0.949 | 1.105 |
| mcp over http: write | /large | 196 | 200 | 0.750 | 0.961 | 1.072 |
| mcp over stdio: write | /large | 196 | 200 | 0.236 | 0.373 | 0.465 |

of it the request after the save
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 200 | 6.198 | 8.679 | 15.695 |
| api: run | /small | 8 | 200 | 6.097 | 6.761 | 9.176 |
| mcp over http: run | /small | 8 | 200 | 6.132 | 6.541 | 8.636 |
| mcp over stdio: run | /small | 8 | 200 | 5.932 | 6.822 | 9.228 |
| browser: GET | /large | 196 | 200 | 34.290 | 46.294 | 52.877 |
| api: run | /large | 196 | 200 | 33.753 | 45.894 | 52.208 |
| mcp over http: run | /large | 196 | 200 | 33.760 | 44.649 | 51.314 |
| mcp over stdio: run | /large | 196 | 200 | 33.934 | 41.791 | 47.572 |

pressure on the disk during the run of 42 s: some process waited for it 29 ms (some), all processes at once 28 ms (full)
the server log with the lines `prepared ... in N ms` is interface-3-server.log, the log of `rusterpret mcp` interface-3-server.mcp.log

playground-1.txt
machine: AMD Ryzen 9 3950X 16-Core Processor, 32 logical processors, 61 GiB, Linux 7.0.0-48-generic, x86_64
measured: target/release/rusterpret of the checkout at commit c674ffa8813ccc51c523a97422c564e7a56a3c1a
a playground for 15 sessions without a border between them: every session is a process of the user of the playground, its folder is on the disk
15 sessions are started one after another and stay; one of them is then asked 2000 times and saved 200 times, each save a new label of the button; then every session is reset
every request opens a new connection and is timed until the last byte of the answer; every answer is checked for the label it has to show and for whether it was prepared by this request
median: the sorted sample at index n // 2; p95: the sorted sample at index round(0.95 x (n - 1))

times
| measurement | page | lines | samples | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the start of a session | / | 124 | 15 | 9.753 | 12.058 | 12.193 |
| the first preview of a session | / | 124 | 15 | 65.665 | 71.050 | 80.412 |
| an unchanged preview | / | 124 | 2000 | 0.519 | 0.545 | 1.071 |
| a save until the preview shows it | / | 124 | 200 | 21.494 | 29.465 | 37.067 |
| a reset: the session ends and a new one starts | / | 124 | 15 | 12.078 | 12.927 | 13.487 |
| the first preview after a reset | / | 124 | 15 | 64.995 | 67.364 | 67.786 |
| the same page from serve: an unchanged GET | / | 124 | 2000 | 0.373 | 0.454 | 0.881 |
| the same page from serve: a save on the disk and the GET | / | 124 | 200 | 22.815 | 31.635 | 33.451 |

resident memory
| measurement | page | lines | samples | median MiB | p95 MiB | highest MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the server of a session after its first preview | / | 124 | 15 | 33.367 | 33.402 | 33.410 |
| the analysis process of a session after its first preview | / | 124 | 15 | 97.461 | 97.621 | 97.695 |
| both processes of a session after its first preview | / | 124 | 15 | 130.828 | 130.957 | 131.000 |
| both processes of a session after 200 saves | / | 124 | 1 | 162.641 | 162.641 | 162.641 |
| the playground itself with 15 sessions | / | 124 | 1 | 29.547 | 29.547 | 29.547 |

playground-2.txt
machine: AMD Ryzen 9 3950X 16-Core Processor, 32 logical processors, 61 GiB, Linux 7.0.0-48-generic, x86_64
measured: target/release/rusterpret of the checkout at commit c674ffa8813ccc51c523a97422c564e7a56a3c1a
a playground for 15 sessions without a border between them: every session is a process of the user of the playground, its folder is on the disk
15 sessions are started one after another and stay; one of them is then asked 2000 times and saved 200 times, each save a new label of the button; then every session is reset
every request opens a new connection and is timed until the last byte of the answer; every answer is checked for the label it has to show and for whether it was prepared by this request
median: the sorted sample at index n // 2; p95: the sorted sample at index round(0.95 x (n - 1))

times
| measurement | page | lines | samples | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the start of a session | / | 124 | 15 | 9.301 | 14.491 | 16.017 |
| the first preview of a session | / | 124 | 15 | 67.218 | 69.776 | 74.807 |
| an unchanged preview | / | 124 | 2000 | 0.715 | 0.744 | 1.221 |
| a save until the preview shows it | / | 124 | 200 | 21.675 | 30.572 | 34.827 |
| a reset: the session ends and a new one starts | / | 124 | 15 | 12.486 | 13.250 | 13.368 |
| the first preview after a reset | / | 124 | 15 | 67.638 | 80.026 | 84.437 |
| the same page from serve: an unchanged GET | / | 124 | 2000 | 0.435 | 0.492 | 0.788 |
| the same page from serve: a save on the disk and the GET | / | 124 | 200 | 22.690 | 28.898 | 39.596 |

resident memory
| measurement | page | lines | samples | median MiB | p95 MiB | highest MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the server of a session after its first preview | / | 124 | 15 | 33.367 | 33.418 | 33.418 |
| the analysis process of a session after its first preview | / | 124 | 15 | 97.422 | 97.590 | 97.676 |
| both processes of a session after its first preview | / | 124 | 15 | 130.812 | 130.941 | 131.055 |
| both processes of a session after 200 saves | / | 124 | 1 | 147.574 | 147.574 | 147.574 |
| the playground itself with 15 sessions | / | 124 | 1 | 29.570 | 29.570 | 29.570 |

playground-3.txt
machine: AMD Ryzen 9 3950X 16-Core Processor, 32 logical processors, 61 GiB, Linux 7.0.0-48-generic, x86_64
measured: target/release/rusterpret of the checkout at commit c674ffa8813ccc51c523a97422c564e7a56a3c1a
a playground for 15 sessions without a border between them: every session is a process of the user of the playground, its folder is on the disk
15 sessions are started one after another and stay; one of them is then asked 2000 times and saved 200 times, each save a new label of the button; then every session is reset
every request opens a new connection and is timed until the last byte of the answer; every answer is checked for the label it has to show and for whether it was prepared by this request
median: the sorted sample at index n // 2; p95: the sorted sample at index round(0.95 x (n - 1))

times
| measurement | page | lines | samples | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the start of a session | / | 124 | 15 | 9.595 | 10.416 | 12.326 |
| the first preview of a session | / | 124 | 15 | 67.992 | 76.860 | 77.083 |
| an unchanged preview | / | 124 | 2000 | 0.498 | 0.705 | 1.083 |
| a save until the preview shows it | / | 124 | 200 | 21.483 | 30.247 | 31.204 |
| a reset: the session ends and a new one starts | / | 124 | 15 | 12.264 | 13.219 | 13.277 |
| the first preview after a reset | / | 124 | 15 | 67.978 | 72.253 | 79.796 |
| the same page from serve: an unchanged GET | / | 124 | 2000 | 0.386 | 0.451 | 0.999 |
| the same page from serve: a save on the disk and the GET | / | 124 | 200 | 22.851 | 31.097 | 33.957 |

resident memory
| measurement | page | lines | samples | median MiB | p95 MiB | highest MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the server of a session after its first preview | / | 124 | 15 | 33.344 | 33.418 | 33.430 |
| the analysis process of a session after its first preview | / | 124 | 15 | 97.461 | 97.535 | 97.570 |
| both processes of a session after its first preview | / | 124 | 15 | 130.781 | 130.898 | 130.918 |
| both processes of a session after 200 saves | / | 124 | 1 | 147.918 | 147.918 | 147.918 |
| the playground itself with 15 sessions | / | 124 | 1 | 29.551 | 29.551 | 29.551 |
