
waits for a quiet machine (35 waits, threshold 0.90)
| waits | threshold reached | not reached | waited in all s | longest wait s |
| ---: | ---: | ---: | ---: | ---: |
| 35 | 32 | 3 | 1440 | 300 |
not reached: endurance-2 attempt 1 at 2026-12-24 21:59:19, waited 300 s, load 1.26
not reached: endurance-3 attempt 1 at 2026-12-24 22:09:00, waited 60 s, load 3.46
not reached: interface-1 at 2026-12-24 22:38:04, waited 60 s, load 2.15

the older program against this one, libraries dropped (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 6.928 to 7.174 | 8.019 to 10.885 | 7.410 to 7.529 | 10.661 to 11.400 | 10.827 to 32.066 |
| first request of a fresh process (includes first preparation) | 20 | 36.594 to 38.299 | 47.690 to 56.919 | 37.163 to 48.687 | 54.498 to 60.175 | 1176.766 to 1200.328 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.149 to 0.192 | 0.188 to 0.244 | 0.148 to 0.179 | 0.193 to 0.249 | 0.343 to 0.427 |
| request after an edit, 7-line program | 300 | 6.118 to 6.216 | 6.807 to 9.192 | 6.174 to 6.353 | 6.711 to 10.064 | 9.970 to 268.372 |
| request after an edit, 59-line program | 300 | 7.803 to 7.942 | 8.471 to 9.156 | 7.713 to 7.969 | 8.237 to 22.775 | 28.466 to 57.877 |
| request after an edit, type error (diagnostic) | 300 | 10.449 to 10.528 | 11.339 to 14.120 | 10.244 to 10.587 | 14.156 to 26.989 | 29.998 to 83.378 |
| request fib(27) interpreted | 30 | 36.626 to 37.695 | 37.548 to 38.658 | 31.155 to 31.647 | 32.896 to 40.685 | 34.203 to 41.861 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.532 to 0.557 | 0.537 to 0.568 | 0.548 to 0.569 | 0.552 to 0.577 | 0.569 to 0.585 |
| request stopped by the step limit (100,000,000 steps) | 10 | 568.137 to 580.722 | 574.692 to 590.688 | 476.503 to 484.981 | 486.623 to 504.963 | 486.623 to 504.963 |
| request after an edit, 196-line program | 300 | 35.471 to 35.738 | 45.541 to 48.441 | 35.253 to 35.651 | 46.940 to 48.627 | 54.304 to 58.136 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.593 to 24.770 | 33.307 to 33.936 | 24.492 to 24.638 | 33.110 to 34.033 | 37.087 to 38.789 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 67.886 to 78.123 | 78.884 to 80.250 | 67.864 to 78.121 | 78.920 to 79.050 | 100.213 to 111.425 |
| form for a case that is stored already: lock and read | 300 | 0.413 to 0.436 | 0.747 to 0.765 | 0.406 to 0.438 | 0.678 to 0.768 | 0.935 to 1.149 |
| list read from the store (examples/ablage) | 300 | 0.379 to 0.391 | 0.418 to 0.450 | 0.372 to 0.382 | 0.402 to 0.429 | 0.470 to 0.691 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.160 to 0.195 | 0.148 to 0.149 | 0.171 to 0.180 | 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.452 to 0.490 | 0.442 to 0.449 | 0.490 to 0.763 | 1.79 to 1.92 |
| shapes.rs | 169 | 26525 | 26525 | 0.370 to 0.404 | 0.365 to 0.453 | 0.444 to 0.617 | 1.56 to 1.68 |
| collections.rs | 127 | 130905 | 130905 | 1.012 to 1.015 | 1.004 to 1.051 | 1.093 to 1.184 | 5.27 to 5.46 |
| abstractions.rs | 196 | 25672 | 25672 | 0.372 to 0.379 | 0.372 to 0.378 | 0.623 to 0.634 | 1.32 to 1.37 |
| system.rs | 101 | 39664 to 39975 | 39692 to 39887 | 0.480 to 0.534 | 0.482 to 0.520 | 0.544 to 0.614 | 1.26 to 1.32 |
| waiting.rs | 49 | 4980 | 4980 | 0.232 to 0.255 | 0.229 to 0.288 | 0.282 to 0.367 | 0.34 to 0.36 |
| details.rs | 212 | 83337 | 83337 | 0.790 to 0.842 | 0.784 to 0.832 | 0.923 to 0.953 | 4.55 to 4.60 |
| math.rs | 189 | 392548 | 392548 | 3.132 to 3.175 | 3.151 to 3.168 | 3.662 to 3.842 | 25.60 to 26.53 |
| integers.rs | 214 | 1148961 | 1148961 | 8.370 to 8.494 | 8.390 to 8.526 | 9.403 to 9.821 | 80.06 to 86.11 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.321 to 0.378 | 0.330 to 0.342 | 0.545 to 0.554 | 0.49 to 0.53 |

this program: library dropped against written (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.410 to 7.529 | 10.661 to 11.400 | 6.947 to 7.100 | 7.890 to 10.564 | 10.024 to 11.119 |
| first request of a fresh process (includes first preparation) | 20 | 37.163 to 48.687 | 54.498 to 60.175 | 35.334 to 37.102 | 41.350 to 56.191 | 121.004 to 126.399 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.148 to 0.179 | 0.193 to 0.249 | 0.148 to 0.175 | 0.174 to 0.230 | 0.457 to 0.683 |
| request after an edit, 7-line program | 300 | 6.174 to 6.353 | 6.711 to 10.064 | 5.430 to 5.551 | 6.427 to 6.696 | 8.748 to 37.554 |
| request after an edit, 59-line program | 300 | 7.713 to 7.969 | 8.237 to 22.775 | 7.107 to 7.279 | 9.807 to 11.132 | 11.112 to 157.532 |
| request after an edit, type error (diagnostic) | 300 | 10.244 to 10.587 | 14.156 to 26.989 | 8.762 to 8.897 | 9.813 to 12.353 | 20.841 to 160.540 |
| request fib(27) interpreted | 30 | 31.155 to 31.647 | 32.896 to 40.685 | 31.041 to 31.499 | 32.220 to 33.971 | 32.815 to 41.039 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.548 to 0.569 | 0.552 to 0.577 | 0.524 to 0.545 | 0.539 to 0.550 | 0.541 to 0.692 |
| request stopped by the step limit (100,000,000 steps) | 10 | 476.503 to 484.981 | 486.623 to 504.963 | 479.111 to 481.881 | 491.303 to 502.709 | 491.303 to 502.709 |
| request after an edit, 196-line program | 300 | 35.253 to 35.651 | 46.940 to 48.627 | 33.077 to 33.620 | 42.561 to 45.989 | 50.301 to 103.385 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.492 to 24.638 | 33.110 to 34.033 | 22.372 to 22.497 | 32.052 to 44.831 | 34.874 to 658.449 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 67.864 to 78.121 | 78.920 to 79.050 | 78.150 to 78.168 | 79.083 to 100.771 | 201.683 to 1002.068 |
| form for a case that is stored already: lock and read | 300 | 0.406 to 0.438 | 0.678 to 0.768 | 0.398 to 0.436 | 0.570 to 0.759 | 1.101 to 1.373 |
| list read from the store (examples/ablage) | 300 | 0.372 to 0.382 | 0.402 to 0.429 | 0.374 to 0.412 | 0.419 to 0.445 | 0.712 to 0.762 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.148 to 0.149 | 0.147 to 0.172 | 0.166 to 0.224 | 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.442 to 0.449 | 0.442 to 0.474 | 0.497 to 0.555 | 1.79 to 1.90 |
| shapes.rs | 169 | 26525 | 26525 | 0.365 to 0.453 | 0.362 to 0.378 | 0.429 to 0.606 | 1.52 to 1.61 |
| collections.rs | 127 | 130905 | 130905 | 1.004 to 1.051 | 1.005 to 1.066 | 1.143 to 1.210 | 5.26 to 5.40 |
| abstractions.rs | 196 | 25672 | 25672 | 0.372 to 0.378 | 0.374 to 0.387 | 0.457 to 0.621 | 1.29 to 1.38 |
| system.rs | 101 | 39692 to 39887 | 39897 to 39923 | 0.482 to 0.520 | 0.476 to 0.500 | 0.537 to 0.861 | 1.26 to 1.28 |
| waiting.rs | 49 | 4980 | 4980 | 0.229 to 0.288 | 0.223 to 0.232 | 0.252 to 0.361 | 0.33 to 0.35 |
| details.rs | 212 | 83337 | 83337 | 0.784 to 0.832 | 0.800 to 0.843 | 0.947 to 1.005 | 4.30 to 4.44 |
| math.rs | 189 | 392548 | 392548 | 3.151 to 3.168 | 3.164 to 3.337 | 4.239 to 4.350 | 24.98 to 26.08 |
| integers.rs | 214 | 1148961 | 1148961 | 8.390 to 8.526 | 8.394 to 8.803 | 9.768 to 9.894 | 77.17 to 81.15 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.330 to 0.342 | 0.327 to 0.375 | 0.381 to 0.493 | 0.48 to 0.53 |

this program: library dropped against dropped and read (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.410 to 7.529 | 10.661 to 11.400 | 6.942 to 7.340 | 10.078 to 11.558 | 11.089 to 12.601 |
| first request of a fresh process (includes first preparation) | 20 | 37.163 to 48.687 | 54.498 to 60.175 | 36.932 to 37.337 | 43.870 to 55.431 | 49.056 to 59.677 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.148 to 0.179 | 0.193 to 0.249 | 0.147 to 0.196 | 0.179 to 0.237 | 0.396 to 0.447 |
| request after an edit, 7-line program | 300 | 6.174 to 6.353 | 6.711 to 10.064 | 5.643 to 5.801 | 8.275 to 8.753 | 40.422 to 69.784 |
| request after an edit, 59-line program | 300 | 7.713 to 7.969 | 8.237 to 22.775 | 7.115 to 7.401 | 7.790 to 11.111 | 11.274 to 58.545 |
| request after an edit, type error (diagnostic) | 300 | 10.244 to 10.587 | 14.156 to 26.989 | 9.007 to 9.073 | 9.805 to 12.485 | 45.960 to 64.908 |
| request fib(27) interpreted | 30 | 31.155 to 31.647 | 32.896 to 40.685 | 31.294 to 32.053 | 34.505 to 51.021 | 40.491 to 55.448 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.548 to 0.569 | 0.552 to 0.577 | 0.519 to 0.549 | 0.527 to 0.557 | 0.538 to 0.561 |
| request stopped by the step limit (100,000,000 steps) | 10 | 476.503 to 484.981 | 486.623 to 504.963 | 480.196 to 485.857 | 492.160 to 498.724 | 492.160 to 498.724 |
| request after an edit, 196-line program | 300 | 35.253 to 35.651 | 46.940 to 48.627 | 32.851 to 33.365 | 41.530 to 42.673 | 45.895 to 50.898 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.492 to 24.638 | 33.110 to 34.033 | 22.833 to 23.085 | 31.164 to 31.234 | 35.670 to 40.398 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 67.864 to 78.121 | 78.920 to 79.050 | 78.147 to 78.167 | 79.073 to 89.636 | 100.985 to 122.852 |
| form for a case that is stored already: lock and read | 300 | 0.406 to 0.438 | 0.678 to 0.768 | 0.398 to 0.435 | 0.540 to 0.711 | 1.263 to 1.364 |
| list read from the store (examples/ablage) | 300 | 0.372 to 0.382 | 0.402 to 0.429 | 0.373 to 0.394 | 0.444 to 0.463 | 0.706 to 0.716 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.148 to 0.149 | 0.164 to 0.180 | 0.209 to 0.242 | 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.442 to 0.449 | 0.444 to 0.452 | 0.505 to 0.760 | 1.86 to 1.89 |
| shapes.rs | 169 | 26525 | 26525 | 0.365 to 0.453 | 0.375 to 0.402 | 0.471 to 0.603 | 1.59 to 1.63 |
| collections.rs | 127 | 130905 | 130905 | 1.004 to 1.051 | 1.046 to 1.076 | 1.127 to 1.177 | 5.37 to 5.46 |
| abstractions.rs | 196 | 25672 | 25672 | 0.372 to 0.378 | 0.373 to 0.388 | 0.456 to 0.648 | 1.27 to 1.38 |
| system.rs | 101 | 39692 to 39887 | 39755 to 39940 | 0.482 to 0.520 | 0.501 to 0.510 | 0.581 to 0.602 | 1.22 to 1.31 |
| waiting.rs | 49 | 4980 | 4980 | 0.229 to 0.288 | 0.222 to 0.264 | 0.327 to 0.359 | 0.32 to 0.33 |
| details.rs | 212 | 83337 | 83337 | 0.784 to 0.832 | 0.788 to 0.845 | 0.908 to 0.965 | 4.42 to 4.45 |
| math.rs | 189 | 392548 | 392548 | 3.151 to 3.168 | 3.161 to 3.250 | 3.474 to 3.753 | 24.99 to 25.74 |
| integers.rs | 214 | 1148961 | 1148961 | 8.390 to 8.526 | 8.331 to 8.792 | 9.402 to 9.910 | 81.95 to 85.94 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.330 to 0.342 | 0.334 to 0.344 | 0.499 to 0.556 | 0.51 to 0.53 |

the older program: library dropped against written (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 6.928 to 7.174 | 8.019 to 10.885 | 6.937 to 7.320 | 7.946 to 11.097 | 10.845 to 11.372 |
| first request of a fresh process (includes first preparation) | 20 | 36.594 to 38.299 | 47.690 to 56.919 | 36.228 to 37.034 | 49.439 to 55.588 | 116.052 to 124.661 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.149 to 0.192 | 0.188 to 0.244 | 0.168 to 0.183 | 0.210 to 0.249 | 0.391 to 0.443 |
| request after an edit, 7-line program | 300 | 6.118 to 6.216 | 6.807 to 9.192 | 5.500 to 5.535 | 6.576 to 8.533 | 13.582 to 62.906 |
| request after an edit, 59-line program | 300 | 7.803 to 7.942 | 8.471 to 9.156 | 7.212 to 7.318 | 8.228 to 9.729 | 11.114 to 66.146 |
| request after an edit, type error (diagnostic) | 300 | 10.449 to 10.528 | 11.339 to 14.120 | 8.807 to 8.900 | 9.493 to 11.628 | 14.538 to 37.665 |
| request fib(27) interpreted | 30 | 36.626 to 37.695 | 37.548 to 38.658 | 36.959 to 37.305 | 38.308 to 38.633 | 38.311 to 42.174 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.532 to 0.557 | 0.537 to 0.568 | 0.515 to 0.556 | 0.522 to 0.639 | 0.559 to 1.338 |
| request stopped by the step limit (100,000,000 steps) | 10 | 568.137 to 580.722 | 574.692 to 590.688 | 558.868 to 572.202 | 576.102 to 579.195 | 576.102 to 579.195 |
| request after an edit, 196-line program | 300 | 35.471 to 35.738 | 45.541 to 48.441 | 32.791 to 33.325 | 43.111 to 45.813 | 50.135 to 51.252 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.593 to 24.770 | 33.307 to 33.936 | 22.215 to 22.506 | 30.629 to 32.102 | 33.558 to 195.121 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 67.886 to 78.123 | 78.884 to 80.250 | 78.120 to 78.151 | 79.023 to 79.106 | 112.265 to 1274.058 |
| form for a case that is stored already: lock and read | 300 | 0.413 to 0.436 | 0.747 to 0.765 | 0.397 to 0.437 | 0.506 to 0.768 | 0.920 to 1.442 |
| list read from the store (examples/ablage) | 300 | 0.379 to 0.391 | 0.418 to 0.450 | 0.371 to 0.380 | 0.400 to 0.407 | 0.676 to 0.758 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.160 to 0.195 | 0.148 to 0.176 | 0.191 to 0.227 | 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.452 to 0.490 | 0.441 to 0.496 | 0.493 to 0.541 | 1.84 to 1.90 |
| shapes.rs | 169 | 26525 | 26525 | 0.370 to 0.404 | 0.363 to 0.417 | 0.443 to 0.610 | 1.59 to 1.70 |
| collections.rs | 127 | 130905 | 130905 | 1.012 to 1.015 | 1.010 to 1.104 | 1.170 to 1.240 | 5.20 to 5.48 |
| abstractions.rs | 196 | 25672 | 25672 | 0.372 to 0.379 | 0.376 to 0.422 | 0.433 to 0.473 | 1.33 to 1.35 |
| system.rs | 101 | 39664 to 39975 | 39664 to 39962 | 0.480 to 0.534 | 0.474 to 0.486 | 0.522 to 0.561 | 1.29 to 1.32 |
| waiting.rs | 49 | 4980 | 4980 | 0.232 to 0.255 | 0.217 to 0.224 | 0.257 to 0.328 | 0.33 to 0.34 |
| details.rs | 212 | 83337 | 83337 | 0.790 to 0.842 | 0.784 to 0.815 | 0.919 to 0.966 | 4.35 to 4.67 |
| math.rs | 189 | 392548 | 392548 | 3.132 to 3.175 | 3.115 to 3.154 | 3.770 to 4.361 | 26.48 to 26.93 |
| integers.rs | 214 | 1148961 | 1148961 | 8.370 to 8.494 | 8.263 to 8.428 | 9.269 to 9.638 | 82.73 to 86.99 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.321 to 0.378 | 0.337 to 0.340 | 0.396 to 0.564 | 0.49 to 0.50 |

endurance (3 runs)
| measurement | samples | lowest | median | p95 | highest |
| --- | ---: | ---: | ---: | ---: | ---: |
| first preparation of a fresh analysis process, 196-line program | 20 | 78.344 to 79.151 | 88.656 to 93.838 | 99.006 to 114.268 | 995.555 to 1567.221 |
| preparation, one client, quiet machine | 300 | 32.198 to 32.533 | 35.018 to 35.532 | 44.323 to 47.457 | 50.804 to 55.070 |
| preparation, four clients on four pages, quiet machine | 1200 | 29.136 to 29.899 | 35.589 to 35.673 | 43.083 to 45.861 | 53.000 to 60.505 |
| preparation, one client, every processor busy | 300 | 57.494 to 74.822 | 99.872 to 99.937 | 109.051 to 112.600 | 116.773 to 133.642 |
| preparation, four clients on four pages, every processor busy | 1200 | 50.075 to 54.543 | 97.809 to 98.766 | 110.123 to 110.744 | 124.108 to 133.833 |

| preparations and clients | server MiB | each analysis process MiB | sum MiB | anonymous MiB |
| --- | ---: | --- | ---: | ---: |
| 0 preparations, 1 clients | 29.6 to 29.8 | 31.5 to 31.6 | 61.1 to 61.3 | 12.8 |
| 1 preparations, 1 clients | 33.5 to 33.7 | 100.9 | 134.4 to 134.6 | 38.5 to 38.6 |
| 1001 preparations, 1 clients | 34.9 to 35.1 | 123.0 to 123.4 | 157.9 to 158.5 | 61.8 to 62.2 |
| 2001 preparations, 1 clients | 35.1 to 35.2 | 123.3 to 142.3 | 158.4 to 177.4 | 62.3 to 81.2 |
| 3001 preparations, 1 clients | 35.2 to 35.4 | 123.3 to 142.7 | 158.5 to 178.0 | 62.5 to 81.8 |
| 4001 preparations, 1 clients | 35.2 to 35.4 | 123.3 to 142.7 | 158.5 to 178.0 | 62.5 to 81.8 |
| 5001 preparations, 1 clients | 35.2 to 35.4 | 123.5 to 142.7 | 158.7 to 178.0 | 62.6 to 81.8 |
| 0 preparations, 4 clients | 29.6 to 29.7 | 31.4 to 31.5 | 61.1 | 12.8 |
| 4 preparations, 4 clients | 45.1 to 45.2 | 100.0 to 100.9 | 446.9 to 448.4 | 142.8 to 142.9 |
| 4004 preparations, 4 clients | 52.6 to 55.8 | 123.1 to 142.8 | 584.9 to 624.8 | 278.2 to 319.8 |
| 8004 preparations, 4 clients | 52.7 to 55.2 | 123.1 to 162.6 | 604.2 to 644.0 | 297.3 to 339.0 |
| 12004 preparations, 4 clients | 52.8 to 55.3 | 123.1 to 162.6 | 605.2 to 637.8 | 298.3 to 331.2 |
| 16004 preparations, 4 clients | 53.3 to 54.9 | 128.4 to 162.6 | 620.1 to 640.4 | 313.2 to 333.8 |
| 20004 preparations, 4 clients | 51.8 to 54.7 | 128.4 to 162.6 | 625.6 to 660.7 | 318.7 to 355.5 |

pause.txt
| program | pause before the first request, s | starts | lowest ms | median ms | highest ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| older | 0.0 | 15 | 33.5 | 36.4 | 61.0 |
| older | 0.2 | 15 | 23.9 | 24.8 | 39.0 |
| older | 0.5 | 15 | 24.0 | 25.0 | 40.7 |
| older | 1.0 | 15 | 24.1 | 25.4 | 38.3 |
| newer | 0.0 | 15 | 34.2 | 36.0 | 38.3 |
| newer | 0.2 | 15 | 23.1 | 24.8 | 39.2 |
| newer | 0.5 | 15 | 24.5 | 25.2 | 26.8 |
| newer | 1.0 | 15 | 24.4 | 25.5 | 26.7 |

pages-older.txt
| pass | pages prepared | analysis processes | anonymous MiB of each analysis process | anonymous MiB of the server |
| ---: | ---: | ---: | --- | ---: |
| 1 | 1 | 1 | 27.1 | 7.4 |
| 1 | 2 | 1 | 34.1 | 8.0 |
| 1 | 3 | 1 | 51.8 | 10.2 |
| 1 | 4 | 1 | 57.7 | 11.1 |
| 1 | 5 | 1 | 63.1 | 12.3 |
| 1 | 6 | 1 | 65.1 | 12.5 |
| 1 | 7 | 1 | 72.7 | 14.8 |
| 1 | 8 | 1 | 74.9 | 16.4 |
| 1 | 9 | 1 | 93.2 | 20.3 |
| 1 | 10 | 1 | 94.7 | 20.8 |
| 1 | 11 | 1 | 96.5 | 21.2 |
| 1 | 12 | 1 | 98.8 | 23.0 |
| 1 | 13 | 1 | 100.7 | 23.9 |
| 1 | 14 | 1 | 102.8 | 25.1 |
| 1 | 15 | 1 | 104.4 | 25.3 |
| 1 | 16 | 1 | 107.0 | 27.5 |
| 1 | 17 | 1 | 109.0 | 29.1 |
| 1 | 18 | 1 | 114.1 | 33.3 |
| 1 | 19 | 1 | 114.1 | 33.9 |
| 1 | 20 | 1 | 114.1 | 34.3 |
| 1 | 21 | 1 | 114.3 | 36.0 |
| 1 | 22 | 1 | 114.4 | 36.9 |
| 1 | 23 | 1 | 114.5 | 38.2 |
| 1 | 24 | 1 | 114.5 | 38.3 |
| 2 | 1 | 1 | 114.5 | 39.1 |
| 2 | 2 | 1 | 114.9 | 39.1 |
| 2 | 3 | 1 | 115.0 | 40.1 |
| 2 | 4 | 1 | 115.2 | 40.2 |
| 2 | 5 | 1 | 115.2 | 40.2 |
| 2 | 6 | 1 | 115.2 | 40.2 |
| 2 | 7 | 1 | 115.7 | 40.7 |
| 2 | 8 | 1 | 115.8 | 40.7 |
| 2 | 9 | 1 | 129.3 | 42.6 |
| 2 | 10 | 1 | 129.3 | 42.6 |
| 2 | 11 | 1 | 129.7 | 42.6 |
| 2 | 12 | 1 | 129.8 | 42.6 |
| 2 | 13 | 1 | 129.9 | 42.6 |
| 2 | 14 | 1 | 130.0 | 42.6 |
| 2 | 15 | 1 | 130.0 | 42.6 |
| 2 | 16 | 1 | 130.0 | 42.6 |
| 2 | 17 | 1 | 130.0 | 42.7 |
| 2 | 18 | 1 | 130.3 | 43.0 |
| 2 | 19 | 1 | 130.3 | 43.0 |
| 2 | 20 | 1 | 130.3 | 43.0 |
| 2 | 21 | 1 | 130.3 | 43.0 |
| 2 | 22 | 1 | 130.3 | 43.0 |
| 2 | 23 | 1 | 130.3 | 43.0 |
| 2 | 24 | 1 | 130.3 | 43.0 |
| 3 | 1 | 1 | 130.4 | 43.1 |
| 3 | 2 | 1 | 130.4 | 43.1 |
| 3 | 3 | 1 | 130.4 | 43.1 |
| 3 | 4 | 1 | 130.4 | 43.1 |
| 3 | 5 | 1 | 130.4 | 43.1 |
| 3 | 6 | 1 | 130.4 | 43.1 |
| 3 | 7 | 1 | 130.4 | 43.1 |
| 3 | 8 | 1 | 130.4 | 43.1 |
| 3 | 9 | 1 | 131.6 | 43.4 |
| 3 | 10 | 1 | 131.6 | 43.4 |
| 3 | 11 | 1 | 131.6 | 43.4 |
| 3 | 12 | 1 | 131.6 | 43.4 |
| 3 | 13 | 1 | 131.6 | 43.4 |
| 3 | 14 | 1 | 131.6 | 43.4 |
| 3 | 15 | 1 | 131.6 | 43.4 |
| 3 | 16 | 1 | 131.7 | 43.4 |
| 3 | 17 | 1 | 131.7 | 43.4 |
| 3 | 18 | 1 | 131.7 | 43.5 |
| 3 | 19 | 1 | 131.7 | 43.5 |
| 3 | 20 | 1 | 131.7 | 43.5 |
| 3 | 21 | 1 | 131.7 | 43.5 |
| 3 | 22 | 1 | 131.7 | 43.5 |
| 3 | 23 | 1 | 131.7 | 43.5 |
| 3 | 24 | 1 | 131.7 | 43.5 |

pages.txt
| pass | pages prepared | analysis processes | anonymous MiB of each analysis process | anonymous MiB of the server |
| ---: | ---: | ---: | --- | ---: |
| 1 | 1 | 1 | 27.1 | 7.4 |
| 1 | 2 | 1 | 34.1 | 8.0 |
| 1 | 3 | 1 | 51.7 | 10.2 |
| 1 | 4 | 1 | 57.4 | 11.1 |
| 1 | 5 | 1 | 60.6 | 12.3 |
| 1 | 6 | 1 | 62.2 | 12.5 |
| 1 | 7 | 1 | 69.6 | 14.8 |
| 1 | 8 | 1 | 72.3 | 16.4 |
| 1 | 9 | 1 | 93.3 | 20.3 |
| 1 | 10 | 1 | 94.9 | 20.8 |
| 1 | 11 | 1 | 97.0 | 21.2 |
| 1 | 12 | 1 | 99.1 | 23.0 |
| 1 | 13 | 1 | 101.0 | 23.9 |
| 1 | 14 | 1 | 103.2 | 25.1 |
| 1 | 15 | 1 | 104.8 | 25.3 |
| 1 | 16 | 1 | 110.5 | 27.6 |
| 1 | 17 | 1 | 112.6 | 29.1 |
| 1 | 18 | 1 | 123.8 | 33.3 |
| 1 | 19 | 1 | 123.9 | 33.9 |
| 1 | 20 | 1 | 124.0 | 34.3 |
| 1 | 21 | 1 | 124.0 | 36.0 |
| 1 | 22 | 1 | 124.1 | 36.9 |
| 1 | 23 | 1 | 124.3 | 38.2 |
| 1 | 24 | 1 | 124.3 | 38.3 |
| 2 | 1 | 1 | 124.3 | 39.1 |
| 2 | 2 | 1 | 124.3 | 39.1 |
| 2 | 3 | 1 | 124.4 | 40.1 |
| 2 | 4 | 1 | 124.5 | 40.2 |
| 2 | 5 | 1 | 124.5 | 40.2 |
| 2 | 6 | 1 | 124.6 | 40.2 |
| 2 | 7 | 1 | 125.5 | 40.7 |
| 2 | 8 | 1 | 125.6 | 40.7 |
| 2 | 9 | 1 | 127.0 | 42.6 |
| 2 | 10 | 1 | 127.0 | 42.6 |
| 2 | 11 | 1 | 127.0 | 42.6 |
| 2 | 12 | 1 | 127.1 | 42.6 |
| 2 | 13 | 1 | 127.1 | 42.6 |
| 2 | 14 | 1 | 127.2 | 42.6 |
| 2 | 15 | 1 | 127.2 | 42.6 |
| 2 | 16 | 1 | 127.2 | 42.7 |
| 2 | 17 | 1 | 127.2 | 42.7 |
| 2 | 18 | 1 | 127.4 | 43.0 |
| 2 | 19 | 1 | 127.4 | 43.0 |
| 2 | 20 | 1 | 127.4 | 43.0 |
| 2 | 21 | 1 | 127.4 | 43.0 |
| 2 | 22 | 1 | 127.4 | 43.0 |
| 2 | 23 | 1 | 127.4 | 43.0 |
| 2 | 24 | 1 | 127.4 | 43.0 |
| 3 | 1 | 1 | 127.4 | 43.1 |
| 3 | 2 | 1 | 127.4 | 43.1 |
| 3 | 3 | 1 | 127.4 | 43.1 |
| 3 | 4 | 1 | 127.4 | 43.1 |
| 3 | 5 | 1 | 127.4 | 43.1 |
| 3 | 6 | 1 | 127.4 | 43.1 |
| 3 | 7 | 1 | 127.4 | 43.1 |
| 3 | 8 | 1 | 127.4 | 43.1 |
| 3 | 9 | 1 | 127.5 | 43.4 |
| 3 | 10 | 1 | 127.5 | 43.4 |
| 3 | 11 | 1 | 127.5 | 43.4 |
| 3 | 12 | 1 | 127.5 | 43.4 |
| 3 | 13 | 1 | 127.5 | 43.4 |
| 3 | 14 | 1 | 127.5 | 43.4 |
| 3 | 15 | 1 | 127.5 | 43.4 |
| 3 | 16 | 1 | 127.8 | 43.4 |
| 3 | 17 | 1 | 127.8 | 43.4 |
| 3 | 18 | 1 | 127.8 | 43.5 |
| 3 | 19 | 1 | 127.8 | 43.5 |
| 3 | 20 | 1 | 127.8 | 43.5 |
| 3 | 21 | 1 | 127.8 | 43.5 |
| 3 | 22 | 1 | 127.8 | 43.5 |
| 3 | 23 | 1 | 127.8 | 43.5 |
| 3 | 24 | 1 | 127.8 | 43.5 |

long-older.txt
| preparations | seconds | server MiB | each analysis process MiB | sum MiB | anonymous MiB of each analysis process | anonymous sum MiB |
| ---: | ---: | ---: | --- | ---: | --- | ---: |
| 4000 | 39 | 53.6 | 123.4 / 122.3 / 141.9 / 123.7 | 564.9 | 53.2 / 52.5 / 72.3 / 53.7 | 259.5 |
| 8000 | 77 | 52.2 | 123.4 / 122.3 / 142.0 / 143.1 | 583.0 | 53.2 / 52.6 / 72.3 / 73.0 | 277.6 |
| 12000 | 115 | 52.2 | 143.0 / 141.9 / 142.0 / 143.8 | 622.8 | 72.8 / 72.2 / 72.3 / 73.7 | 317.4 |
| 16000 | 153 | 55.5 | 128.2 / 141.9 / 142.6 / 124.1 | 592.3 | 58.0 / 72.2 / 72.9 / 54.0 | 286.9 |
| 20000 | 191 | 49.8 | 143.0 / 142.0 / 142.6 / 143.6 | 621.0 | 72.8 / 72.2 / 73.0 / 73.5 | 315.5 |

long.txt
| preparations | seconds | server MiB | each analysis process MiB | sum MiB | anonymous MiB of each analysis process | anonymous sum MiB |
| ---: | ---: | ---: | --- | ---: | --- | ---: |
| 4000 | 40 | 52.4 | 123.8 / 143.5 / 123.3 / 142.6 | 585.5 | 53.7 / 73.3 / 53.1 / 72.4 | 279.1 |
| 8000 | 80 | 50.8 | 143.5 / 143.9 / 143.5 / 142.6 | 624.3 | 73.4 / 73.8 / 73.3 / 72.4 | 317.9 |
| 12000 | 120 | 51.7 | 143.5 / 143.9 / 143.9 / 142.6 | 625.6 | 73.4 / 73.8 / 73.7 / 72.4 | 319.2 |
| 16000 | 162 | 55.1 | 143.5 / 143.9 / 144.1 / 142.9 | 629.5 | 73.4 / 73.8 / 73.8 / 72.7 | 323.0 |
| 20000 | 205 | 54.3 | 125.9 / 143.9 / 144.1 / 142.9 | 611.1 | 55.9 / 73.8 / 73.8 / 72.7 | 304.6 |
| 24000 | 247 | 53.4 | 143.7 / 143.9 / 144.1 / 142.9 | 628.0 | 73.6 / 73.8 / 73.8 / 72.7 | 321.5 |
| 28000 | 288 | 53.5 | 143.7 / 143.9 / 144.1 / 143.2 | 628.4 | 73.7 / 73.8 / 73.8 / 73.0 | 321.9 |
| 32000 | 326 | 50.2 | 143.7 / 163.5 / 144.2 / 143.2 | 644.8 | 73.7 / 93.3 / 73.9 / 73.0 | 338.3 |
| 36000 | 362 | 52.2 | 143.7 / 163.5 / 144.2 / 143.8 | 647.3 | 73.7 / 93.3 / 73.9 / 73.6 | 340.8 |
| 40000 | 399 | 53.7 | 143.7 / 163.5 / 144.2 / 143.8 | 648.9 | 73.7 / 93.4 / 73.9 / 73.6 | 342.4 |
| 44000 | 436 | 52.9 | 143.7 / 163.5 / 144.2 / 143.8 | 648.2 | 73.7 / 93.4 / 73.9 / 73.6 | 341.6 |
| 48000 | 473 | 51.8 | 143.7 / 163.6 / 144.2 / 143.8 | 647.1 | 73.6 / 93.4 / 73.9 / 73.6 | 340.5 |
| 52000 | 509 | 51.8 | 132.6 / 163.6 / 144.2 / 143.8 | 636.0 | 62.5 / 93.4 / 73.9 / 73.6 | 329.4 |
| 56000 | 546 | 53.4 | 133.7 / 163.6 / 144.2 / 143.8 | 638.8 | 63.7 / 93.4 / 73.9 / 73.6 | 332.2 |
| 60000 | 583 | 52.4 | 133.0 / 163.6 / 144.2 / 144.1 | 637.1 | 62.9 / 93.4 / 73.9 / 73.8 | 330.5 |
| 64000 | 620 | 52.6 | 143.7 / 163.6 / 144.2 / 144.2 | 648.4 | 73.7 / 93.4 / 73.9 / 73.9 | 341.7 |
| 68000 | 657 | 52.3 | 143.8 / 163.6 / 144.2 / 144.2 | 648.1 | 73.7 / 93.4 / 73.9 / 73.9 | 341.5 |
| 72000 | 694 | 51.5 | 143.8 / 163.6 / 163.7 / 144.2 | 666.7 | 73.7 / 93.4 / 93.5 / 73.9 | 360.1 |
| 76000 | 731 | 51.7 | 143.8 / 163.6 / 164.6 / 144.2 | 667.9 | 73.7 / 93.4 / 94.4 / 73.9 | 361.2 |
| 80000 | 769 | 53.2 | 143.9 / 163.7 / 152.9 / 144.2 | 657.8 | 73.8 / 93.5 / 82.6 / 73.9 | 351.2 |
| 84000 | 806 | 52.2 | 143.9 / 163.7 / 152.9 / 144.2 | 656.9 | 73.8 / 93.5 / 82.6 / 73.9 | 350.2 |
| 88000 | 843 | 53.7 | 163.4 / 163.7 / 163.7 / 144.2 | 688.7 | 93.4 / 93.5 / 93.4 / 73.9 | 382.1 |
| 92000 | 880 | 49.4 | 163.3 / 163.7 / 163.7 / 144.7 | 684.9 | 93.2 / 93.5 / 93.5 / 74.5 | 378.3 |
| 96000 | 916 | 54.4 | 148.5 / 163.7 / 163.4 / 144.7 | 674.8 | 78.4 / 93.5 / 93.2 / 74.5 | 368.1 |
| 100000 | 954 | 53.8 | 163.7 / 163.7 / 163.7 / 144.9 | 689.8 | 93.6 / 93.5 / 93.4 / 74.6 | 383.2 |

interface-1.txt
an unchanged page
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 2000 | 0.316 | 0.403 | 0.722 |
| api: run | /small | 8 | 2000 | 0.408 | 0.457 | 0.647 |
| mcp over http: run | /small | 8 | 2000 | 0.444 | 0.516 | 0.732 |
| mcp over stdio: run | /small | 8 | 2000 | 0.111 | 0.122 | 0.143 |
| browser: GET | /large | 196 | 2000 | 0.568 | 0.615 | 1.036 |
| api: run | /large | 196 | 2000 | 0.627 | 0.723 | 1.138 |
| mcp over http: run | /large | 196 | 2000 | 0.658 | 0.752 | 1.371 |
| mcp over stdio: run | /large | 196 | 2000 | 0.301 | 0.591 | 0.652 |

the first request after a change
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save and GET | /small | 8 | 200 | 6.066 | 6.936 | 112.069 |
| api: write and run | /small | 8 | 200 | 6.474 | 6.983 | 9.807 |
| mcp over http: write and run | /small | 8 | 200 | 6.614 | 7.278 | 290.145 |
| mcp over stdio: write and run | /small | 8 | 200 | 6.010 | 8.417 | 9.061 |
| browser: save and GET | /large | 196 | 200 | 33.542 | 45.551 | 51.481 |
| api: write and run | /large | 196 | 200 | 33.415 | 43.715 | 50.400 |
| mcp over http: write and run | /large | 196 | 200 | 33.237 | 44.601 | 486.566 |
| mcp over stdio: write and run | /large | 196 | 200 | 33.300 | 45.921 | 51.910 |

of it the save alone: the file written by the client, or the call `write` through the interface
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save | /small | 8 | 200 | 0.128 | 0.197 | 103.774 |
| api: write | /small | 8 | 200 | 0.504 | 0.637 | 0.721 |
| mcp over http: write | /small | 8 | 200 | 0.524 | 0.698 | 283.557 |
| mcp over stdio: write | /small | 8 | 200 | 0.133 | 0.241 | 0.347 |
| browser: save | /large | 196 | 200 | 0.179 | 0.252 | 7.578 |
| api: write | /large | 196 | 200 | 0.742 | 0.971 | 1.165 |
| mcp over http: write | /large | 196 | 200 | 0.791 | 1.034 | 455.602 |
| mcp over stdio: write | /large | 196 | 200 | 0.247 | 0.353 | 0.412 |

of it the request after the save
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 200 | 5.946 | 6.781 | 9.948 |
| api: run | /small | 8 | 200 | 5.951 | 6.468 | 9.220 |
| mcp over http: run | /small | 8 | 200 | 6.096 | 6.588 | 8.357 |
| mcp over stdio: run | /small | 8 | 200 | 5.854 | 8.240 | 8.942 |
| browser: GET | /large | 196 | 200 | 33.314 | 45.324 | 51.308 |
| api: run | /large | 196 | 200 | 32.635 | 43.090 | 49.493 |
| mcp over http: run | /large | 196 | 200 | 32.392 | 42.354 | 45.515 |
| mcp over stdio: run | /large | 196 | 200 | 33.025 | 45.692 | 51.690 |

pressure on the disk during the run of 56 s: some process waited for it 470 ms (some), all processes at once 469 ms (full)
the server log with the lines `prepared ... in N ms` is interface-1-server.log, the log of `rusterpret mcp` interface-1-server.mcp.log

interface-2.txt
an unchanged page
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 2000 | 0.363 | 0.390 | 0.802 |
| api: run | /small | 8 | 2000 | 0.413 | 0.437 | 0.799 |
| mcp over http: run | /small | 8 | 2000 | 0.445 | 0.513 | 0.723 |
| mcp over stdio: run | /small | 8 | 2000 | 0.115 | 0.122 | 0.263 |
| browser: GET | /large | 196 | 2000 | 0.562 | 0.631 | 1.283 |
| api: run | /large | 196 | 2000 | 0.623 | 0.706 | 1.100 |
| mcp over http: run | /large | 196 | 2000 | 0.653 | 0.746 | 1.431 |
| mcp over stdio: run | /large | 196 | 2000 | 0.303 | 0.323 | 0.788 |

the first request after a change
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save and GET | /small | 8 | 200 | 6.257 | 8.604 | 9.705 |
| api: write and run | /small | 8 | 200 | 6.645 | 8.557 | 9.689 |
| mcp over http: write and run | /small | 8 | 200 | 6.749 | 7.765 | 9.797 |
| mcp over stdio: write and run | /small | 8 | 200 | 6.233 | 8.114 | 9.894 |
| browser: save and GET | /large | 196 | 200 | 35.111 | 47.745 | 53.319 |
| api: write and run | /large | 196 | 200 | 34.578 | 47.145 | 51.268 |
| mcp over http: write and run | /large | 196 | 200 | 34.992 | 47.465 | 53.302 |
| mcp over stdio: write and run | /large | 196 | 200 | 35.044 | 48.233 | 55.078 |

of it the save alone: the file written by the client, or the call `write` through the interface
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save | /small | 8 | 200 | 0.126 | 0.161 | 0.190 |
| api: write | /small | 8 | 200 | 0.511 | 0.660 | 0.780 |
| mcp over http: write | /small | 8 | 200 | 0.557 | 0.696 | 0.939 |
| mcp over stdio: write | /small | 8 | 200 | 0.121 | 0.225 | 0.273 |
| browser: save | /large | 196 | 200 | 0.169 | 0.249 | 0.562 |
| api: write | /large | 196 | 200 | 0.747 | 0.974 | 1.082 |
| mcp over http: write | /large | 196 | 200 | 0.758 | 0.959 | 1.106 |
| mcp over stdio: write | /large | 196 | 200 | 0.264 | 0.373 | 0.394 |

of it the request after the save
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 200 | 6.121 | 8.475 | 9.591 |
| api: run | /small | 8 | 200 | 6.125 | 8.052 | 9.249 |
| mcp over http: run | /small | 8 | 200 | 6.188 | 7.145 | 9.245 |
| mcp over stdio: run | /small | 8 | 200 | 6.083 | 7.967 | 9.778 |
| browser: GET | /large | 196 | 200 | 34.928 | 47.508 | 53.106 |
| api: run | /large | 196 | 200 | 33.851 | 46.199 | 50.584 |
| mcp over http: run | /large | 196 | 200 | 34.205 | 46.580 | 52.670 |
| mcp over stdio: run | /large | 196 | 200 | 34.821 | 47.883 | 54.816 |

pressure on the disk during the run of 42 s: some process waited for it 26 ms (some), all processes at once 19 ms (full)
the server log with the lines `prepared ... in N ms` is interface-2-server.log, the log of `rusterpret mcp` interface-2-server.mcp.log

interface-3.txt
an unchanged page
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 2000 | 0.396 | 0.485 | 0.906 |
| api: run | /small | 8 | 2000 | 0.421 | 0.473 | 0.673 |
| mcp over http: run | /small | 8 | 2000 | 0.442 | 0.506 | 0.732 |
| mcp over stdio: run | /small | 8 | 2000 | 0.114 | 0.122 | 0.198 |
| browser: GET | /large | 196 | 2000 | 0.562 | 0.610 | 1.058 |
| api: run | /large | 196 | 2000 | 0.620 | 0.711 | 1.330 |
| mcp over http: run | /large | 196 | 2000 | 0.649 | 0.743 | 1.142 |
| mcp over stdio: run | /large | 196 | 2000 | 0.286 | 0.294 | 0.512 |

the first request after a change
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save and GET | /small | 8 | 200 | 6.281 | 7.222 | 9.457 |
| api: write and run | /small | 8 | 200 | 6.629 | 7.181 | 56.636 |
| mcp over http: write and run | /small | 8 | 200 | 6.660 | 7.387 | 9.959 |
| mcp over stdio: write and run | /small | 8 | 200 | 6.255 | 8.697 | 15.796 |
| browser: save and GET | /large | 196 | 200 | 35.460 | 47.470 | 55.680 |
| api: write and run | /large | 196 | 200 | 34.985 | 47.392 | 53.906 |
| mcp over http: write and run | /large | 196 | 200 | 34.719 | 46.445 | 51.110 |
| mcp over stdio: write and run | /large | 196 | 200 | 34.576 | 45.910 | 52.117 |

of it the save alone: the file written by the client, or the call `write` through the interface
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save | /small | 8 | 200 | 0.132 | 0.203 | 0.237 |
| api: write | /small | 8 | 200 | 0.523 | 0.678 | 50.163 |
| mcp over http: write | /small | 8 | 200 | 0.536 | 0.676 | 0.814 |
| mcp over stdio: write | /small | 8 | 200 | 0.116 | 0.233 | 0.275 |
| browser: save | /large | 196 | 200 | 0.172 | 0.257 | 0.367 |
| api: write | /large | 196 | 200 | 0.739 | 0.930 | 1.054 |
| mcp over http: write | /large | 196 | 200 | 0.761 | 1.001 | 1.062 |
| mcp over stdio: write | /large | 196 | 200 | 0.234 | 0.348 | 0.390 |

of it the request after the save
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 200 | 6.121 | 7.072 | 9.362 |
| api: run | /small | 8 | 200 | 6.098 | 6.515 | 8.390 |
| mcp over http: run | /small | 8 | 200 | 6.121 | 6.807 | 9.398 |
| mcp over stdio: run | /small | 8 | 200 | 6.109 | 8.593 | 15.602 |
| browser: GET | /large | 196 | 200 | 35.267 | 47.288 | 55.556 |
| api: run | /large | 196 | 200 | 34.239 | 46.632 | 53.093 |
| mcp over http: run | /large | 196 | 200 | 33.993 | 45.665 | 50.511 |
| mcp over stdio: run | /large | 196 | 200 | 34.361 | 45.720 | 51.867 |

pressure on the disk during the run of 42 s: some process waited for it 29 ms (some), all processes at once 28 ms (full)
the server log with the lines `prepared ... in N ms` is interface-3-server.log, the log of `rusterpret mcp` interface-3-server.mcp.log

playground-1.txt
machine: AMD Ryzen 9 3950X 16-Core Processor, 32 logical processors, 61 GiB, Linux 7.0.0-48-generic, x86_64
measured: target/release/rusterpret of the checkout at commit 3760904c82a205e905af4402b59a6674fea06070
a playground for 15 sessions without a border between them: every session is a process of the user of the playground, its folder is on the disk
15 sessions are started one after another and stay; one of them is then asked 2000 times and saved 200 times, each save a new label of the button; then every session is reset
every request opens a new connection and is timed until the last byte of the answer; every answer is checked for the label it has to show and for whether it was prepared by this request
median: the sorted sample at index n // 2; p95: the sorted sample at index round(0.95 x (n - 1))

times
| measurement | page | lines | samples | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the start of a session | / | 124 | 15 | 9.702 | 14.111 | 25.699 |
| the first preview of a session | / | 124 | 15 | 68.592 | 84.465 | 85.393 |
| an unchanged preview | / | 124 | 2000 | 0.517 | 0.561 | 1.132 |
| a save until the preview shows it | / | 124 | 200 | 22.245 | 31.455 | 34.475 |
| a reset: the session ends and a new one starts | / | 124 | 15 | 12.528 | 12.931 | 13.134 |
| the first preview after a reset | / | 124 | 15 | 68.716 | 81.597 | 81.906 |
| the same page from serve: an unchanged GET | / | 124 | 2000 | 0.375 | 0.452 | 0.942 |
| the same page from serve: a save on the disk and the GET | / | 124 | 200 | 22.724 | 30.964 | 33.690 |

resident memory
| measurement | page | lines | samples | median MiB | p95 MiB | highest MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the server of a session after its first preview | / | 124 | 15 | 33.395 | 33.480 | 33.539 |
| the analysis process of a session after its first preview | / | 124 | 15 | 97.703 | 97.832 | 97.969 |
| both processes of a session after its first preview | / | 124 | 15 | 131.121 | 131.355 | 131.371 |
| both processes of a session after 200 saves | / | 124 | 1 | 148.086 | 148.086 | 148.086 |
| the playground itself with 15 sessions | / | 124 | 1 | 29.723 | 29.723 | 29.723 |

playground-2.txt
machine: AMD Ryzen 9 3950X 16-Core Processor, 32 logical processors, 61 GiB, Linux 7.0.0-48-generic, x86_64
measured: target/release/rusterpret of the checkout at commit 3760904c82a205e905af4402b59a6674fea06070
a playground for 15 sessions without a border between them: every session is a process of the user of the playground, its folder is on the disk
15 sessions are started one after another and stay; one of them is then asked 2000 times and saved 200 times, each save a new label of the button; then every session is reset
every request opens a new connection and is timed until the last byte of the answer; every answer is checked for the label it has to show and for whether it was prepared by this request
median: the sorted sample at index n // 2; p95: the sorted sample at index round(0.95 x (n - 1))

times
| measurement | page | lines | samples | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the start of a session | / | 124 | 15 | 9.313 | 11.484 | 12.820 |
| the first preview of a session | / | 124 | 15 | 67.063 | 75.969 | 88.747 |
| an unchanged preview | / | 124 | 2000 | 0.548 | 0.747 | 1.088 |
| a save until the preview shows it | / | 124 | 200 | 21.984 | 31.009 | 33.034 |
| a reset: the session ends and a new one starts | / | 124 | 15 | 12.077 | 12.925 | 13.010 |
| the first preview after a reset | / | 124 | 15 | 67.960 | 76.853 | 82.430 |
| the same page from serve: an unchanged GET | / | 124 | 2000 | 0.436 | 0.483 | 0.916 |
| the same page from serve: a save on the disk and the GET | / | 124 | 200 | 22.609 | 30.399 | 34.131 |

resident memory
| measurement | page | lines | samples | median MiB | p95 MiB | highest MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the server of a session after its first preview | / | 124 | 15 | 33.441 | 33.535 | 33.551 |
| the analysis process of a session after its first preview | / | 124 | 15 | 97.684 | 97.871 | 97.906 |
| both processes of a session after its first preview | / | 124 | 15 | 131.125 | 131.297 | 131.422 |
| both processes of a session after 200 saves | / | 124 | 1 | 163.492 | 163.492 | 163.492 |
| the playground itself with 15 sessions | / | 124 | 1 | 29.688 | 29.688 | 29.688 |

playground-3.txt
machine: AMD Ryzen 9 3950X 16-Core Processor, 32 logical processors, 61 GiB, Linux 7.0.0-48-generic, x86_64
measured: target/release/rusterpret of the checkout at commit 3760904c82a205e905af4402b59a6674fea06070
a playground for 15 sessions without a border between them: every session is a process of the user of the playground, its folder is on the disk
15 sessions are started one after another and stay; one of them is then asked 2000 times and saved 200 times, each save a new label of the button; then every session is reset
every request opens a new connection and is timed until the last byte of the answer; every answer is checked for the label it has to show and for whether it was prepared by this request
median: the sorted sample at index n // 2; p95: the sorted sample at index round(0.95 x (n - 1))

times
| measurement | page | lines | samples | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the start of a session | / | 124 | 15 | 8.796 | 10.050 | 12.072 |
| the first preview of a session | / | 124 | 15 | 67.870 | 79.668 | 80.580 |
| an unchanged preview | / | 124 | 2000 | 0.433 | 0.598 | 1.137 |
| a save until the preview shows it | / | 124 | 200 | 22.051 | 30.024 | 35.281 |
| a reset: the session ends and a new one starts | / | 124 | 15 | 11.530 | 12.590 | 15.351 |
| the first preview after a reset | / | 124 | 15 | 69.698 | 79.144 | 85.567 |
| the same page from serve: an unchanged GET | / | 124 | 2000 | 0.381 | 0.451 | 1.015 |
| the same page from serve: a save on the disk and the GET | / | 124 | 200 | 22.610 | 29.952 | 32.726 |

resident memory
| measurement | page | lines | samples | median MiB | p95 MiB | highest MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the server of a session after its first preview | / | 124 | 15 | 33.434 | 33.531 | 33.547 |
| the analysis process of a session after its first preview | / | 124 | 15 | 97.734 | 97.820 | 97.832 |
| both processes of a session after its first preview | / | 124 | 15 | 131.211 | 131.320 | 131.367 |
| both processes of a session after 200 saves | / | 124 | 1 | 148.055 | 148.055 | 148.055 |
| the playground itself with 15 sessions | / | 124 | 1 | 29.684 | 29.684 | 29.684 |
