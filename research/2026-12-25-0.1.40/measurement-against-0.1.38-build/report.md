waits for a quiet machine (37 waits, threshold 0.90)
| waits | threshold reached | not reached | waited in all s | longest wait s |
| ---: | ---: | ---: | ---: | ---: |
| 37 | 37 | 0 | 915 | 115 |

the older program against this one, libraries dropped (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 6.955 to 7.089 | 7.686 to 11.188 | 7.049 to 7.577 | 8.001 to 9.904 | 8.133 to 11.307 |
| first request of a fresh process (includes first preparation) | 20 | 36.181 to 43.890 | 51.057 to 61.108 | 35.597 to 44.195 | 50.947 to 55.521 | 891.669 to 997.889 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.160 to 0.184 | 0.209 to 0.239 | 0.190 to 0.197 | 0.227 to 0.234 | 0.390 to 0.590 |
| request after an edit, 7-line program | 300 | 6.171 to 6.234 | 6.761 to 9.340 | 6.080 to 6.322 | 7.052 to 9.504 | 13.781 to 72.929 |
| request after an edit, 59-line program | 300 | 7.810 to 8.056 | 9.233 to 10.997 | 7.909 to 7.914 | 8.829 to 19.594 | 32.118 to 59.925 |
| request after an edit, type error (diagnostic) | 300 | 10.374 to 10.582 | 11.533 to 12.017 | 10.464 to 10.625 | 11.568 to 13.794 | 36.705 to 41.932 |
| request fib(27) interpreted | 30 | 31.138 to 32.143 | 32.538 to 42.855 | 31.251 to 31.602 | 32.593 to 32.647 | 32.925 to 44.220 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.536 to 0.578 | 0.539 to 0.587 | 0.529 to 0.564 | 0.532 to 0.574 | 0.537 to 0.914 |
| request stopped by the step limit (100,000,000 steps) | 10 | 476.649 to 487.668 | 489.447 to 519.144 | 476.515 to 482.145 | 484.635 to 494.499 | 484.635 to 494.499 |
| request after an edit, 196-line program | 300 | 35.543 to 36.896 | 45.275 to 50.656 | 35.370 to 35.937 | 43.212 to 48.640 | 49.845 to 57.153 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.566 to 25.006 | 32.645 to 34.363 | 24.746 to 24.852 | 26.301 to 34.802 | 35.600 to 41.097 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 78.093 to 78.177 | 78.975 to 89.184 | 78.085 to 78.101 | 79.206 to 89.947 | 112.351 to 293.469 |
| form for a case that is stored already: lock and read | 300 | 0.408 to 0.438 | 0.640 to 0.777 | 0.415 to 0.436 | 0.659 to 0.716 | 1.176 to 1.265 |
| list read from the store (examples/ablage) | 300 | 0.373 to 0.390 | 0.432 to 0.670 | 0.392 to 0.404 | 0.461 to 0.645 | 0.715 to 0.740 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.159 to 0.183 | 0.148 to 0.177 | 0.175 to 0.214 | 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.443 to 0.454 | 0.453 to 0.486 | 0.493 to 0.528 | 1.87 to 1.95 |
| shapes.rs | 169 | 26525 | 26525 | 0.346 to 0.369 | 0.372 to 0.396 | 0.436 to 0.449 | 1.58 to 1.68 |
| collections.rs | 127 | 130905 | 130905 | 1.017 to 1.081 | 1.026 to 1.027 | 1.155 to 1.166 | 5.22 to 5.44 |
| abstractions.rs | 196 | 25672 | 25672 | 0.374 to 0.384 | 0.379 to 0.385 | 0.423 to 0.634 | 1.28 to 1.37 |
| system.rs | 101 | 39692 to 39743 | 39692 to 39887 | 0.477 to 0.486 | 0.470 to 0.488 | 0.540 to 0.561 | 1.24 to 1.30 |
| waiting.rs | 49 | 4980 | 4980 | 0.216 to 0.240 | 0.221 to 0.256 | 0.320 to 0.369 | 0.32 to 0.33 |
| details.rs | 212 | 83337 | 83337 | 0.793 to 0.832 | 0.807 to 0.850 | 0.858 to 1.034 | 4.14 to 4.45 |
| math.rs | 189 | 392548 | 392548 | 3.203 to 3.235 | 3.205 to 3.260 | 3.585 to 4.273 | 25.13 to 26.23 |
| integers.rs | 214 | 1148961 | 1148961 | 8.331 to 8.476 | 8.563 to 8.638 | 9.575 to 9.973 | 80.12 to 87.44 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.319 to 0.374 | 0.335 to 0.346 | 0.553 to 0.561 | 0.51 to 0.54 |

this program: library dropped against written (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.049 to 7.577 | 8.001 to 9.904 | 6.932 to 7.034 | 7.438 to 7.927 | 7.604 to 9.182 |
| first request of a fresh process (includes first preparation) | 20 | 35.597 to 44.195 | 50.947 to 55.521 | 34.016 to 35.370 | 35.886 to 57.510 | 117.191 to 135.460 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.190 to 0.197 | 0.227 to 0.234 | 0.161 to 0.178 | 0.192 to 0.231 | 0.359 to 0.367 |
| request after an edit, 7-line program | 300 | 6.080 to 6.322 | 7.052 to 9.504 | 5.454 to 5.575 | 6.222 to 8.295 | 32.579 to 72.905 |
| request after an edit, 59-line program | 300 | 7.909 to 7.914 | 8.829 to 19.594 | 7.219 to 7.331 | 8.265 to 9.812 | 11.436 to 48.605 |
| request after an edit, type error (diagnostic) | 300 | 10.464 to 10.625 | 11.568 to 13.794 | 8.798 to 8.917 | 9.504 to 12.780 | 31.851 to 55.242 |
| request fib(27) interpreted | 30 | 31.251 to 31.602 | 32.593 to 32.647 | 31.104 to 31.533 | 32.758 to 33.158 | 33.563 to 39.574 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.529 to 0.564 | 0.532 to 0.574 | 0.556 to 0.567 | 0.563 to 0.584 | 0.568 to 1.123 |
| request stopped by the step limit (100,000,000 steps) | 10 | 476.515 to 482.145 | 484.635 to 494.499 | 473.078 to 482.048 | 487.022 to 553.441 | 487.022 to 553.441 |
| request after an edit, 196-line program | 300 | 35.370 to 35.937 | 43.212 to 48.640 | 33.423 to 33.822 | 44.325 to 46.792 | 52.253 to 53.375 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.746 to 24.852 | 26.301 to 34.802 | 22.448 to 22.585 | 30.808 to 32.862 | 33.471 to 332.729 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 78.085 to 78.101 | 79.206 to 89.947 | 78.041 to 78.065 | 78.951 to 79.091 | 216.228 to 767.809 |
| form for a case that is stored already: lock and read | 300 | 0.415 to 0.436 | 0.659 to 0.716 | 0.410 to 0.443 | 0.707 to 0.773 | 1.167 to 1.249 |
| list read from the store (examples/ablage) | 300 | 0.392 to 0.404 | 0.461 to 0.645 | 0.374 to 0.391 | 0.412 to 0.448 | 0.689 to 0.695 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.148 to 0.177 | 0.148 to 0.181 | 0.194 to 0.231 | 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.453 to 0.486 | 0.449 to 0.463 | 0.505 to 0.533 | 1.85 to 1.93 |
| shapes.rs | 169 | 26525 | 26525 | 0.372 to 0.396 | 0.373 to 0.374 | 0.542 to 0.621 | 1.62 to 1.70 |
| collections.rs | 127 | 130905 | 130905 | 1.026 to 1.027 | 1.025 to 1.028 | 1.092 to 1.114 | 5.16 to 5.40 |
| abstractions.rs | 196 | 25672 | 25672 | 0.379 to 0.385 | 0.382 to 0.397 | 0.435 to 0.455 | 1.25 to 1.29 |
| system.rs | 101 | 39692 to 39887 | 39818 to 39901 | 0.470 to 0.488 | 0.470 to 0.491 | 0.512 to 0.567 | 1.20 to 1.27 |
| waiting.rs | 49 | 4980 | 4980 | 0.221 to 0.256 | 0.235 to 0.248 | 0.252 to 0.352 | 0.30 to 0.35 |
| details.rs | 212 | 83337 | 83337 | 0.807 to 0.850 | 0.814 to 0.835 | 0.855 to 1.002 | 4.26 to 4.56 |
| math.rs | 189 | 392548 | 392548 | 3.205 to 3.260 | 3.221 to 3.243 | 3.996 to 4.338 | 26.59 to 27.25 |
| integers.rs | 214 | 1148961 | 1148961 | 8.563 to 8.638 | 8.545 to 8.609 | 9.687 to 9.864 | 81.74 to 86.05 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.335 to 0.346 | 0.318 to 0.340 | 0.366 to 0.566 | 0.53 to 0.54 |

this program: library dropped against dropped and read (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.049 to 7.577 | 8.001 to 9.904 | 6.982 to 7.734 | 7.697 to 11.245 | 7.824 to 11.337 |
| first request of a fresh process (includes first preparation) | 20 | 35.597 to 44.195 | 50.947 to 55.521 | 35.287 to 36.756 | 47.981 to 50.347 | 53.381 to 58.142 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.190 to 0.197 | 0.227 to 0.234 | 0.148 to 0.182 | 0.190 to 0.237 | 0.340 to 0.424 |
| request after an edit, 7-line program | 300 | 6.080 to 6.322 | 7.052 to 9.504 | 5.643 to 5.772 | 7.424 to 8.680 | 36.166 to 41.308 |
| request after an edit, 59-line program | 300 | 7.909 to 7.914 | 8.829 to 19.594 | 7.170 to 7.460 | 7.856 to 10.962 | 11.192 to 11.857 |
| request after an edit, type error (diagnostic) | 300 | 10.464 to 10.625 | 11.568 to 13.794 | 8.954 to 9.040 | 10.168 to 13.224 | 23.618 to 38.030 |
| request fib(27) interpreted | 30 | 31.251 to 31.602 | 32.593 to 32.647 | 30.864 to 31.714 | 32.099 to 33.850 | 33.147 to 43.598 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.529 to 0.564 | 0.532 to 0.574 | 0.523 to 0.561 | 0.527 to 0.578 | 0.540 to 1.113 |
| request stopped by the step limit (100,000,000 steps) | 10 | 476.515 to 482.145 | 484.635 to 494.499 | 473.166 to 483.167 | 487.696 to 498.448 | 487.696 to 498.448 |
| request after an edit, 196-line program | 300 | 35.370 to 35.937 | 43.212 to 48.640 | 33.053 to 34.187 | 42.589 to 48.006 | 48.749 to 52.376 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.746 to 24.852 | 26.301 to 34.802 | 22.386 to 22.582 | 30.447 to 31.755 | 33.224 to 67.627 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 78.085 to 78.101 | 79.206 to 89.947 | 78.064 to 78.087 | 78.925 to 78.960 | 111.718 to 112.627 |
| form for a case that is stored already: lock and read | 300 | 0.415 to 0.436 | 0.659 to 0.716 | 0.417 to 0.443 | 0.563 to 0.772 | 1.094 to 1.320 |
| list read from the store (examples/ablage) | 300 | 0.392 to 0.404 | 0.461 to 0.645 | 0.376 to 0.390 | 0.395 to 0.467 | 0.713 to 0.727 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.148 to 0.177 | 0.147 to 0.192 | 0.173 to 0.237 | 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.453 to 0.486 | 0.448 to 0.474 | 0.512 to 0.542 | 1.87 to 1.91 |
| shapes.rs | 169 | 26525 | 26525 | 0.372 to 0.396 | 0.371 to 0.400 | 0.429 to 0.616 | 1.63 to 1.64 |
| collections.rs | 127 | 130905 | 130905 | 1.026 to 1.027 | 1.024 to 1.066 | 1.103 to 1.186 | 5.15 to 5.24 |
| abstractions.rs | 196 | 25672 | 25672 | 0.379 to 0.385 | 0.377 to 0.417 | 0.443 to 0.633 | 1.30 to 1.32 |
| system.rs | 101 | 39692 to 39887 | 39745 to 39848 | 0.470 to 0.488 | 0.481 to 0.500 | 0.527 to 0.584 | 1.23 to 1.29 |
| waiting.rs | 49 | 4980 | 4980 | 0.221 to 0.256 | 0.217 to 0.236 | 0.253 to 0.320 | 0.32 to 0.34 |
| details.rs | 212 | 83337 | 83337 | 0.807 to 0.850 | 0.834 to 0.858 | 0.930 to 0.985 | 4.39 to 4.63 |
| math.rs | 189 | 392548 | 392548 | 3.205 to 3.260 | 3.206 to 3.252 | 3.766 to 4.414 | 25.66 to 27.05 |
| integers.rs | 214 | 1148961 | 1148961 | 8.563 to 8.638 | 8.580 to 8.660 | 9.895 to 9.924 | 83.36 to 88.23 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.335 to 0.346 | 0.319 to 0.339 | 0.378 to 0.551 | 0.51 to 0.54 |

the older program: library dropped against written (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 6.955 to 7.089 | 7.686 to 11.188 | 6.885 to 7.106 | 7.592 to 10.071 | 7.908 to 10.214 |
| first request of a fresh process (includes first preparation) | 20 | 36.181 to 43.890 | 51.057 to 61.108 | 36.528 to 36.612 | 47.997 to 58.074 | 119.928 to 121.484 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.160 to 0.184 | 0.209 to 0.239 | 0.150 to 0.185 | 0.187 to 0.230 | 0.416 to 0.465 |
| request after an edit, 7-line program | 300 | 6.171 to 6.234 | 6.761 to 9.340 | 5.480 to 5.515 | 6.407 to 6.433 | 8.810 to 15.316 |
| request after an edit, 59-line program | 300 | 7.810 to 8.056 | 9.233 to 10.997 | 7.145 to 7.296 | 8.238 to 10.141 | 34.615 to 37.227 |
| request after an edit, type error (diagnostic) | 300 | 10.374 to 10.582 | 11.533 to 12.017 | 8.874 to 8.923 | 9.487 to 12.865 | 31.128 to 38.681 |
| request fib(27) interpreted | 30 | 31.138 to 32.143 | 32.538 to 42.855 | 30.755 to 31.447 | 31.805 to 32.950 | 32.364 to 32.990 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.536 to 0.578 | 0.539 to 0.587 | 0.531 to 0.568 | 0.539 to 0.573 | 0.549 to 0.581 |
| request stopped by the step limit (100,000,000 steps) | 10 | 476.649 to 487.668 | 489.447 to 519.144 | 473.516 to 483.400 | 482.281 to 507.377 | 482.281 to 507.377 |
| request after an edit, 196-line program | 300 | 35.543 to 36.896 | 45.275 to 50.656 | 33.213 to 33.434 | 42.628 to 45.813 | 50.433 to 51.936 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.566 to 25.006 | 32.645 to 34.363 | 22.343 to 22.536 | 30.952 to 31.275 | 34.579 to 312.687 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 78.093 to 78.177 | 78.975 to 89.184 | 78.063 to 78.081 | 78.984 to 79.148 | 370.909 to 1192.258 |
| form for a case that is stored already: lock and read | 300 | 0.408 to 0.438 | 0.640 to 0.777 | 0.411 to 0.442 | 0.759 to 0.768 | 1.176 to 1.294 |
| list read from the store (examples/ablage) | 300 | 0.373 to 0.390 | 0.432 to 0.670 | 0.386 to 0.426 | 0.433 to 0.660 | 0.707 to 0.750 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.159 to 0.183 | 0.147 to 0.206 | 0.175 to 0.232 | 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.443 to 0.454 | 0.451 to 0.496 | 0.513 to 0.554 | 1.86 to 1.95 |
| shapes.rs | 169 | 26525 | 26525 | 0.346 to 0.369 | 0.369 to 0.409 | 0.462 to 0.565 | 1.64 to 1.71 |
| collections.rs | 127 | 130905 | 130905 | 1.017 to 1.081 | 1.008 to 1.020 | 1.146 to 1.163 | 5.20 to 5.41 |
| abstractions.rs | 196 | 25672 | 25672 | 0.374 to 0.384 | 0.378 to 0.396 | 0.415 to 0.619 | 1.32 to 1.34 |
| system.rs | 101 | 39692 to 39743 | 39664 to 39771 | 0.477 to 0.486 | 0.478 to 0.485 | 0.528 to 0.572 | 1.19 to 1.32 |
| waiting.rs | 49 | 4980 | 4980 | 0.216 to 0.240 | 0.223 to 0.239 | 0.253 to 0.340 | 0.32 to 0.35 |
| details.rs | 212 | 83337 | 83337 | 0.793 to 0.832 | 0.826 to 0.841 | 0.955 to 0.985 | 4.27 to 4.37 |
| math.rs | 189 | 392548 | 392548 | 3.203 to 3.235 | 3.246 to 3.273 | 3.915 to 4.445 | 25.05 to 26.63 |
| integers.rs | 214 | 1148961 | 1148961 | 8.331 to 8.476 | 8.528 to 8.885 | 9.563 to 10.083 | 83.73 to 87.32 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.319 to 0.374 | 0.325 to 0.381 | 0.432 to 0.565 | 0.51 to 0.54 |

endurance (3 runs)
| measurement | samples | lowest | median | p95 | highest |
| --- | ---: | ---: | ---: | ---: | ---: |
| first preparation of a fresh analysis process, 196-line program | 20 | 75.476 to 77.596 | 89.522 to 100.946 | 108.480 to 113.124 | 884.061 to 925.202 |
| preparation, one client, quiet machine | 300 | 32.980 to 33.747 | 35.346 to 35.641 | 43.281 to 46.292 | 50.550 to 56.647 |
| preparation, four clients on four pages, quiet machine | 1200 | 29.738 to 30.661 | 35.527 to 35.733 | 42.239 to 44.630 | 53.021 to 57.494 |
| preparation, one client, every processor busy | 300 | 63.411 to 74.759 | 101.080 to 101.696 | 110.173 to 114.355 | 118.626 to 137.660 |
| preparation, four clients on four pages, every processor busy | 1200 | 53.356 to 60.031 | 97.948 to 98.867 | 109.789 to 110.761 | 125.709 to 126.374 |

| preparations and clients | server MiB | each analysis process MiB | sum MiB | anonymous MiB |
| --- | ---: | --- | ---: | ---: |
| 0 preparations, 1 clients | 29.6 to 29.7 | 31.1 to 31.3 | 60.7 to 60.9 | 12.8 |
| 1 preparations, 1 clients | 33.5 to 33.6 | 100.4 to 100.6 | 133.9 to 134.1 | 38.5 to 38.6 |
| 1001 preparations, 1 clients | 34.8 to 35.0 | 122.6 to 123.8 | 157.5 to 158.6 | 61.8 to 62.9 |
| 2001 preparations, 1 clients | 35.0 to 35.1 | 122.7 to 124.0 | 157.8 to 159.0 | 62.1 to 63.2 |
| 3001 preparations, 1 clients | 35.1 to 35.3 | 122.7 to 124.0 | 157.9 to 159.1 | 62.2 to 63.4 |
| 4001 preparations, 1 clients | 35.1 to 35.3 | 122.8 to 124.1 | 158.0 to 159.3 | 62.2 to 63.5 |
| 5001 preparations, 1 clients | 35.1 to 35.3 | 122.8 to 124.1 | 158.0 to 159.3 | 62.3 to 63.5 |
| 0 preparations, 4 clients | 29.6 | 31.2 to 31.3 | 60.8 | 12.8 |
| 4 preparations, 4 clients | 44.9 | 100.2 to 100.7 | 446.5 to 447.0 | 142.9 to 143.0 |
| 4004 preparations, 4 clients | 50.5 to 53.0 | 122.7 to 142.6 | 562.6 to 621.9 | 257.3 to 316.7 |
| 8004 preparations, 4 clients | 50.0 to 54.7 | 124.1 to 143.7 | 587.2 to 624.4 | 282.3 to 319.2 |
| 12004 preparations, 4 clients | 51.5 to 55.0 | 142.2 to 147.5 | 623.1 to 628.6 | 317.9 to 323.7 |
| 16004 preparations, 4 clients | 53.2 to 53.6 | 142.4 to 146.0 | 623.6 to 629.1 | 318.4 to 324.2 |
| 20004 preparations, 4 clients | 53.2 to 55.2 | 142.5 to 162.9 | 627.5 to 646.2 | 322.1 to 341.3 |

pause.txt
| program | pause before the first request, s | starts | lowest ms | median ms | highest ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| older | 0.0 | 15 | 34.8 | 36.5 | 38.4 |
| older | 0.2 | 15 | 23.3 | 24.3 | 25.9 |
| older | 0.5 | 15 | 23.8 | 24.6 | 38.9 |
| older | 1.0 | 15 | 23.7 | 24.7 | 34.1 |
| newer | 0.0 | 15 | 32.0 | 35.3 | 36.1 |
| newer | 0.2 | 15 | 23.1 | 23.8 | 38.1 |
| newer | 0.5 | 15 | 23.5 | 24.4 | 38.5 |
| newer | 1.0 | 15 | 23.4 | 23.8 | 38.3 |

pages-older.txt
| pass | pages prepared | analysis processes | anonymous MiB of each analysis process | anonymous MiB of the server |
| ---: | ---: | ---: | --- | ---: |
| 1 | 1 | 1 | 27.2 | 7.4 |
| 1 | 2 | 1 | 40.5 | 8.0 |
| 1 | 3 | 1 | 50.8 | 10.2 |
| 1 | 4 | 1 | 60.9 | 11.1 |
| 1 | 5 | 1 | 63.5 | 12.3 |
| 1 | 6 | 1 | 65.9 | 12.5 |
| 1 | 7 | 1 | 75.3 | 14.8 |
| 1 | 8 | 1 | 77.4 | 16.4 |
| 1 | 9 | 1 | 90.8 | 20.3 |
| 1 | 10 | 1 | 91.8 | 20.8 |
| 1 | 11 | 1 | 93.7 | 21.2 |
| 1 | 12 | 1 | 97.8 | 23.0 |
| 1 | 13 | 1 | 99.8 | 23.9 |
| 1 | 14 | 1 | 102.2 | 25.2 |
| 1 | 15 | 1 | 103.8 | 25.3 |
| 1 | 16 | 1 | 109.9 | 27.6 |
| 1 | 17 | 1 | 111.9 | 29.2 |
| 1 | 18 | 1 | 124.5 | 33.3 |
| 1 | 19 | 1 | 124.6 | 33.9 |
| 1 | 20 | 1 | 124.7 | 34.3 |
| 1 | 21 | 1 | 124.8 | 36.0 |
| 1 | 22 | 1 | 124.8 | 36.9 |
| 1 | 23 | 1 | 124.9 | 38.2 |
| 1 | 24 | 1 | 125.0 | 38.3 |
| 2 | 1 | 1 | 125.0 | 39.1 |
| 2 | 2 | 1 | 125.0 | 39.1 |
| 2 | 3 | 1 | 125.1 | 40.1 |
| 2 | 4 | 1 | 125.2 | 40.2 |
| 2 | 5 | 1 | 125.2 | 40.2 |
| 2 | 6 | 1 | 125.2 | 40.2 |
| 2 | 7 | 1 | 125.4 | 40.7 |
| 2 | 8 | 1 | 125.5 | 40.7 |
| 2 | 9 | 1 | 130.1 | 42.6 |
| 2 | 10 | 1 | 130.1 | 42.6 |
| 2 | 11 | 1 | 130.1 | 42.6 |
| 2 | 12 | 1 | 130.1 | 42.6 |
| 2 | 13 | 1 | 130.2 | 42.6 |
| 2 | 14 | 1 | 130.2 | 42.6 |
| 2 | 15 | 1 | 130.2 | 42.6 |
| 2 | 16 | 1 | 130.2 | 42.7 |
| 2 | 17 | 1 | 130.2 | 42.7 |
| 2 | 18 | 1 | 131.5 | 43.0 |
| 2 | 19 | 1 | 131.5 | 43.0 |
| 2 | 20 | 1 | 131.5 | 43.0 |
| 2 | 21 | 1 | 131.5 | 43.0 |
| 2 | 22 | 1 | 131.5 | 43.1 |
| 2 | 23 | 1 | 131.5 | 43.1 |
| 2 | 24 | 1 | 131.5 | 43.1 |
| 3 | 1 | 1 | 131.5 | 43.1 |
| 3 | 2 | 1 | 131.5 | 43.1 |
| 3 | 3 | 1 | 131.5 | 43.1 |
| 3 | 4 | 1 | 131.5 | 43.1 |
| 3 | 5 | 1 | 131.5 | 43.1 |
| 3 | 6 | 1 | 131.5 | 43.1 |
| 3 | 7 | 1 | 131.6 | 43.1 |
| 3 | 8 | 1 | 131.6 | 43.1 |
| 3 | 9 | 1 | 135.2 | 43.4 |
| 3 | 10 | 1 | 135.2 | 43.4 |
| 3 | 11 | 1 | 135.2 | 43.4 |
| 3 | 12 | 1 | 135.2 | 43.4 |
| 3 | 13 | 1 | 135.2 | 43.4 |
| 3 | 14 | 1 | 135.2 | 43.4 |
| 3 | 15 | 1 | 135.2 | 43.4 |
| 3 | 16 | 1 | 135.2 | 43.4 |
| 3 | 17 | 1 | 135.2 | 43.4 |
| 3 | 18 | 1 | 135.6 | 43.5 |
| 3 | 19 | 1 | 135.6 | 43.5 |
| 3 | 20 | 1 | 135.6 | 43.5 |
| 3 | 21 | 1 | 135.7 | 43.5 |
| 3 | 22 | 1 | 135.7 | 43.5 |
| 3 | 23 | 1 | 135.7 | 43.5 |
| 3 | 24 | 1 | 135.7 | 43.5 |

pages.txt
| pass | pages prepared | analysis processes | anonymous MiB of each analysis process | anonymous MiB of the server |
| ---: | ---: | ---: | --- | ---: |
| 1 | 1 | 1 | 27.1 | 7.4 |
| 1 | 2 | 1 | 40.8 | 8.0 |
| 1 | 3 | 1 | 53.2 | 10.2 |
| 1 | 4 | 1 | 60.6 | 11.1 |
| 1 | 5 | 1 | 63.8 | 12.3 |
| 1 | 6 | 1 | 65.8 | 12.5 |
| 1 | 7 | 1 | 74.4 | 14.8 |
| 1 | 8 | 1 | 76.7 | 16.4 |
| 1 | 9 | 1 | 93.8 | 20.3 |
| 1 | 10 | 1 | 95.2 | 20.8 |
| 1 | 11 | 1 | 97.4 | 21.2 |
| 1 | 12 | 1 | 99.4 | 23.0 |
| 1 | 13 | 1 | 101.2 | 23.9 |
| 1 | 14 | 1 | 103.3 | 25.1 |
| 1 | 15 | 1 | 104.9 | 25.3 |
| 1 | 16 | 1 | 107.3 | 27.6 |
| 1 | 17 | 1 | 109.3 | 29.2 |
| 1 | 18 | 1 | 114.8 | 33.3 |
| 1 | 19 | 1 | 114.9 | 33.9 |
| 1 | 20 | 1 | 115.3 | 34.3 |
| 1 | 21 | 1 | 115.4 | 36.0 |
| 1 | 22 | 1 | 115.4 | 36.9 |
| 1 | 23 | 1 | 115.5 | 38.2 |
| 1 | 24 | 1 | 115.5 | 38.3 |
| 2 | 1 | 1 | 115.5 | 39.1 |
| 2 | 2 | 1 | 115.5 | 39.1 |
| 2 | 3 | 1 | 115.6 | 40.1 |
| 2 | 4 | 1 | 115.6 | 40.2 |
| 2 | 5 | 1 | 115.6 | 40.2 |
| 2 | 6 | 1 | 115.7 | 40.2 |
| 2 | 7 | 1 | 115.8 | 40.7 |
| 2 | 8 | 1 | 115.9 | 40.7 |
| 2 | 9 | 1 | 128.4 | 42.6 |
| 2 | 10 | 1 | 128.5 | 42.6 |
| 2 | 11 | 1 | 128.5 | 42.6 |
| 2 | 12 | 1 | 128.6 | 42.6 |
| 2 | 13 | 1 | 128.6 | 42.6 |
| 2 | 14 | 1 | 128.8 | 42.6 |
| 2 | 15 | 1 | 128.8 | 42.6 |
| 2 | 16 | 1 | 129.1 | 42.7 |
| 2 | 17 | 1 | 129.1 | 42.7 |
| 2 | 18 | 1 | 133.4 | 43.0 |
| 2 | 19 | 1 | 133.4 | 43.0 |
| 2 | 20 | 1 | 133.4 | 43.0 |
| 2 | 21 | 1 | 133.4 | 43.0 |
| 2 | 22 | 1 | 133.4 | 43.1 |
| 2 | 23 | 1 | 133.5 | 43.1 |
| 2 | 24 | 1 | 133.5 | 43.1 |
| 3 | 1 | 1 | 133.5 | 43.1 |
| 3 | 2 | 1 | 133.5 | 43.1 |
| 3 | 3 | 1 | 133.5 | 43.1 |
| 3 | 4 | 1 | 133.5 | 43.1 |
| 3 | 5 | 1 | 133.5 | 43.1 |
| 3 | 6 | 1 | 133.5 | 43.1 |
| 3 | 7 | 1 | 133.5 | 43.1 |
| 3 | 8 | 1 | 133.6 | 43.1 |
| 3 | 9 | 1 | 134.9 | 43.4 |
| 3 | 10 | 1 | 134.9 | 43.4 |
| 3 | 11 | 1 | 134.9 | 43.4 |
| 3 | 12 | 1 | 134.9 | 43.4 |
| 3 | 13 | 1 | 134.9 | 43.4 |
| 3 | 14 | 1 | 134.9 | 43.4 |
| 3 | 15 | 1 | 134.9 | 43.4 |
| 3 | 16 | 1 | 134.9 | 43.4 |
| 3 | 17 | 1 | 134.9 | 43.4 |
| 3 | 18 | 1 | 135.1 | 43.5 |
| 3 | 19 | 1 | 135.1 | 43.5 |
| 3 | 20 | 1 | 135.1 | 43.5 |
| 3 | 21 | 1 | 135.1 | 43.5 |
| 3 | 22 | 1 | 135.1 | 43.5 |
| 3 | 23 | 1 | 135.1 | 43.5 |
| 3 | 24 | 1 | 135.1 | 43.5 |

long-older.txt
| preparations | seconds | server MiB | each analysis process MiB | sum MiB | anonymous MiB of each analysis process | anonymous sum MiB |
| ---: | ---: | ---: | --- | ---: | --- | ---: |
| 4000 | 37 | 51.2 | 143.4 / 142.3 / 142.1 / 142.1 | 621.2 | 73.3 / 72.3 / 72.4 / 72.5 | 315.8 |
| 8000 | 74 | 51.6 | 162.9 / 142.6 / 142.1 / 142.2 | 641.5 | 92.8 / 72.7 / 72.4 / 72.6 | 336.1 |
| 12000 | 111 | 52.3 | 163.1 / 142.6 / 142.2 / 142.3 | 642.5 | 93.0 / 72.7 / 72.4 / 72.6 | 337.1 |
| 16000 | 148 | 53.3 | 163.0 / 142.6 / 142.7 / 162.7 | 664.4 | 92.9 / 72.7 / 73.0 / 93.1 | 359.0 |
| 20000 | 185 | 54.1 | 163.0 / 143.8 / 142.7 / 162.7 | 666.4 | 92.9 / 73.9 / 73.0 / 93.1 | 361.0 |

long.txt
| preparations | seconds | server MiB | each analysis process MiB | sum MiB | anonymous MiB of each analysis process | anonymous sum MiB |
| ---: | ---: | ---: | --- | ---: | --- | ---: |
| 4000 | 37 | 52.4 | 122.2 / 123.0 / 142.3 / 122.1 | 562.0 | 53.3 / 53.3 / 72.3 / 53.3 | 258.7 |
| 8000 | 74 | 49.7 | 123.3 / 142.9 / 142.8 / 140.5 | 599.2 | 54.4 / 73.0 / 72.8 / 71.7 | 295.9 |
| 12000 | 112 | 52.5 | 143.1 / 142.8 / 142.9 / 141.7 | 622.9 | 74.2 / 72.9 / 72.9 / 72.9 | 319.6 |
| 16000 | 149 | 54.1 | 142.9 / 142.8 / 142.9 / 154.8 | 637.5 | 74.0 / 73.0 / 72.9 / 86.0 | 334.1 |
| 20000 | 185 | 54.9 | 142.9 / 142.9 / 142.9 / 154.4 | 638.0 | 74.0 / 73.0 / 72.9 / 85.6 | 334.7 |
| 24000 | 222 | 54.0 | 142.9 / 142.9 / 142.9 / 160.5 | 643.3 | 74.0 / 73.0 / 72.9 / 91.7 | 339.9 |
| 28000 | 259 | 55.8 | 142.9 / 142.9 / 142.9 / 161.6 | 646.2 | 74.0 / 73.0 / 72.9 / 92.8 | 342.8 |
| 32000 | 296 | 52.0 | 142.9 / 142.9 / 142.9 / 161.6 | 642.4 | 74.0 / 73.0 / 72.9 / 92.8 | 339.0 |
| 36000 | 333 | 51.7 | 142.9 / 142.9 / 142.9 / 153.7 | 634.2 | 74.0 / 73.0 / 72.9 / 84.9 | 330.8 |
| 40000 | 370 | 52.5 | 143.0 / 142.9 / 143.0 / 161.6 | 642.9 | 74.1 / 73.0 / 72.9 / 92.8 | 339.4 |
| 44000 | 407 | 51.7 | 143.0 / 142.9 / 143.0 / 161.8 | 642.3 | 74.1 / 73.0 / 72.9 / 92.9 | 338.8 |
| 48000 | 443 | 51.8 | 143.0 / 143.0 / 143.0 / 156.1 | 636.8 | 74.1 / 73.1 / 72.9 / 87.3 | 333.3 |
| 52000 | 481 | 50.8 | 143.0 / 143.2 / 143.2 / 161.7 | 641.9 | 74.1 / 73.3 / 73.1 / 92.8 | 338.3 |
| 56000 | 518 | 51.1 | 143.5 / 143.2 / 143.2 / 162.0 | 643.1 | 74.6 / 73.3 / 73.1 / 93.1 | 339.5 |
| 60000 | 556 | 53.5 | 143.9 / 143.2 / 143.2 / 154.1 | 638.0 | 75.0 / 73.3 / 73.1 / 85.3 | 334.4 |
| 64000 | 593 | 53.3 | 144.0 / 143.2 / 143.5 / 154.2 | 638.2 | 75.0 / 73.3 / 73.5 / 85.3 | 334.6 |
| 68000 | 630 | 51.7 | 144.0 / 142.9 / 143.6 / 154.2 | 636.3 | 75.0 / 73.0 / 73.5 / 85.3 | 332.7 |
| 72000 | 667 | 53.9 | 144.0 / 142.9 / 143.6 / 162.1 | 646.4 | 75.0 / 73.0 / 73.5 / 93.2 | 342.8 |
| 76000 | 704 | 49.7 | 144.0 / 142.9 / 143.6 / 161.9 | 642.1 | 75.0 / 73.0 / 73.5 / 93.1 | 338.5 |
| 80000 | 741 | 52.4 | 144.0 / 137.5 / 143.6 / 162.1 | 639.6 | 75.0 / 67.6 / 73.5 / 93.3 | 336.0 |
| 84000 | 778 | 50.7 | 144.0 / 143.2 / 143.6 / 161.8 | 643.4 | 75.0 / 73.3 / 73.5 / 93.0 | 339.8 |
| 88000 | 815 | 52.7 | 144.0 / 143.3 / 143.6 / 162.1 | 645.6 | 75.0 / 73.4 / 73.5 / 93.2 | 342.0 |
| 92000 | 852 | 51.8 | 144.0 / 143.3 / 143.6 / 162.1 | 644.7 | 75.0 / 73.4 / 73.5 / 93.2 | 341.1 |
| 96000 | 889 | 51.7 | 144.0 / 143.3 / 143.6 / 162.1 | 644.7 | 75.0 / 73.4 / 73.5 / 93.2 | 341.1 |
| 100000 | 926 | 54.2 | 144.0 / 143.3 / 143.6 / 162.1 | 647.1 | 75.0 / 73.4 / 73.5 / 93.2 | 343.5 |

interface-1.txt
an unchanged page
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 2000 | 0.312 | 0.371 | 0.774 |
| api: run | /small | 8 | 2000 | 0.412 | 0.447 | 0.724 |
| mcp over http: run | /small | 8 | 2000 | 0.442 | 0.515 | 0.690 |
| mcp over stdio: run | /small | 8 | 2000 | 0.118 | 0.224 | 0.255 |
| browser: GET | /large | 196 | 2000 | 0.571 | 0.645 | 1.349 |
| api: run | /large | 196 | 2000 | 0.627 | 0.711 | 1.300 |
| mcp over http: run | /large | 196 | 2000 | 0.652 | 0.758 | 1.398 |
| mcp over stdio: run | /large | 196 | 2000 | 0.290 | 0.603 | 0.704 |

the first request after a change
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save and GET | /small | 8 | 200 | 6.077 | 7.284 | 78.734 |
| api: write and run | /small | 8 | 200 | 6.456 | 7.172 | 8.719 |
| mcp over http: write and run | /small | 8 | 200 | 6.519 | 7.613 | 79.885 |
| mcp over stdio: write and run | /small | 8 | 200 | 6.005 | 8.771 | 29.880 |
| browser: save and GET | /large | 196 | 200 | 33.414 | 46.185 | 50.919 |
| api: write and run | /large | 196 | 200 | 33.394 | 43.144 | 46.524 |
| mcp over http: write and run | /large | 196 | 200 | 33.478 | 44.928 | 459.647 |
| mcp over stdio: write and run | /large | 196 | 200 | 33.043 | 43.707 | 52.068 |

of it the save alone: the file written by the client, or the call `write` through the interface
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save | /small | 8 | 200 | 0.126 | 0.202 | 72.908 |
| api: write | /small | 8 | 200 | 0.489 | 0.612 | 0.711 |
| mcp over http: write | /small | 8 | 200 | 0.528 | 0.696 | 73.917 |
| mcp over stdio: write | /small | 8 | 200 | 0.124 | 0.230 | 24.457 |
| browser: save | /large | 196 | 200 | 0.172 | 0.248 | 0.431 |
| api: write | /large | 196 | 200 | 0.730 | 0.944 | 1.057 |
| mcp over http: write | /large | 196 | 200 | 0.766 | 1.006 | 415.449 |
| mcp over stdio: write | /large | 196 | 200 | 0.241 | 0.351 | 0.415 |

of it the request after the save
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 200 | 5.942 | 6.728 | 9.376 |
| api: run | /small | 8 | 200 | 5.947 | 6.636 | 8.218 |
| mcp over http: run | /small | 8 | 200 | 5.989 | 6.572 | 9.217 |
| mcp over stdio: run | /small | 8 | 200 | 5.842 | 8.557 | 10.877 |
| browser: GET | /large | 196 | 200 | 33.230 | 46.034 | 50.738 |
| api: run | /large | 196 | 200 | 32.677 | 42.420 | 45.792 |
| mcp over http: run | /large | 196 | 200 | 32.652 | 42.907 | 48.107 |
| mcp over stdio: run | /large | 196 | 200 | 32.821 | 43.452 | 51.818 |

pressure on the disk during the run of 56 s: some process waited for it 388 ms (some), all processes at once 386 ms (full)
the server log with the lines `prepared ... in N ms` is interface-1-server.log, the log of `rusterpret mcp` interface-1-server.mcp.log

interface-2.txt
an unchanged page
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 2000 | 0.354 | 0.409 | 0.795 |
| api: run | /small | 8 | 2000 | 0.421 | 0.483 | 0.645 |
| mcp over http: run | /small | 8 | 2000 | 0.444 | 0.514 | 0.711 |
| mcp over stdio: run | /small | 8 | 2000 | 0.103 | 0.111 | 0.139 |
| browser: GET | /large | 196 | 2000 | 0.566 | 0.630 | 1.052 |
| api: run | /large | 196 | 2000 | 0.626 | 0.711 | 1.156 |
| mcp over http: run | /large | 196 | 2000 | 0.656 | 0.747 | 1.257 |
| mcp over stdio: run | /large | 196 | 2000 | 0.306 | 0.317 | 0.619 |

the first request after a change
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save and GET | /small | 8 | 200 | 6.055 | 6.978 | 9.122 |
| api: write and run | /small | 8 | 200 | 6.398 | 6.772 | 9.177 |
| mcp over http: write and run | /small | 8 | 200 | 6.482 | 7.241 | 9.825 |
| mcp over stdio: write and run | /small | 8 | 200 | 5.816 | 7.899 | 10.041 |
| browser: save and GET | /large | 196 | 200 | 33.387 | 45.798 | 51.699 |
| api: write and run | /large | 196 | 200 | 33.237 | 45.245 | 48.739 |
| mcp over http: write and run | /large | 196 | 200 | 33.316 | 43.069 | 51.178 |
| mcp over stdio: write and run | /large | 196 | 200 | 33.219 | 44.033 | 49.101 |

of it the save alone: the file written by the client, or the call `write` through the interface
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save | /small | 8 | 200 | 0.135 | 0.186 | 0.244 |
| api: write | /small | 8 | 200 | 0.491 | 0.624 | 0.683 |
| mcp over http: write | /small | 8 | 200 | 0.534 | 0.660 | 0.779 |
| mcp over stdio: write | /small | 8 | 200 | 0.111 | 0.197 | 0.293 |
| browser: save | /large | 196 | 200 | 0.175 | 0.244 | 1.160 |
| api: write | /large | 196 | 200 | 0.742 | 0.926 | 1.298 |
| mcp over http: write | /large | 196 | 200 | 0.763 | 0.956 | 1.047 |
| mcp over stdio: write | /large | 196 | 200 | 0.247 | 0.351 | 0.569 |

of it the request after the save
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 200 | 5.931 | 6.830 | 8.969 |
| api: run | /small | 8 | 200 | 5.888 | 6.235 | 8.760 |
| mcp over http: run | /small | 8 | 200 | 5.958 | 6.615 | 9.194 |
| mcp over stdio: run | /small | 8 | 200 | 5.674 | 7.782 | 9.941 |
| browser: GET | /large | 196 | 200 | 33.179 | 45.629 | 51.598 |
| api: run | /large | 196 | 200 | 32.516 | 44.588 | 47.854 |
| mcp over http: run | /large | 196 | 200 | 32.560 | 42.156 | 50.471 |
| mcp over stdio: run | /large | 196 | 200 | 32.962 | 43.786 | 48.906 |

pressure on the disk during the run of 40 s: some process waited for it 23 ms (some), all processes at once 23 ms (full)
the server log with the lines `prepared ... in N ms` is interface-2-server.log, the log of `rusterpret mcp` interface-2-server.mcp.log

interface-3.txt
an unchanged page
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 2000 | 0.361 | 0.394 | 0.829 |
| api: run | /small | 8 | 2000 | 0.421 | 0.484 | 0.678 |
| mcp over http: run | /small | 8 | 2000 | 0.444 | 0.524 | 0.714 |
| mcp over stdio: run | /small | 8 | 2000 | 0.099 | 0.106 | 0.145 |
| browser: GET | /large | 196 | 2000 | 0.564 | 0.616 | 1.012 |
| api: run | /large | 196 | 2000 | 0.625 | 0.704 | 1.280 |
| mcp over http: run | /large | 196 | 2000 | 0.654 | 0.745 | 1.365 |
| mcp over stdio: run | /large | 196 | 2000 | 0.306 | 0.567 | 0.692 |

the first request after a change
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save and GET | /small | 8 | 200 | 6.051 | 8.144 | 10.967 |
| api: write and run | /small | 8 | 200 | 6.443 | 6.878 | 9.373 |
| mcp over http: write and run | /small | 8 | 200 | 6.503 | 7.093 | 9.522 |
| mcp over stdio: write and run | /small | 8 | 200 | 5.821 | 7.692 | 9.213 |
| browser: save and GET | /large | 196 | 200 | 33.373 | 46.122 | 52.149 |
| api: write and run | /large | 196 | 200 | 33.492 | 45.714 | 53.195 |
| mcp over http: write and run | /large | 196 | 200 | 33.408 | 44.350 | 54.393 |
| mcp over stdio: write and run | /large | 196 | 200 | 33.252 | 45.060 | 146.306 |

of it the save alone: the file written by the client, or the call `write` through the interface
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save | /small | 8 | 200 | 0.135 | 0.200 | 0.250 |
| api: write | /small | 8 | 200 | 0.500 | 0.639 | 0.709 |
| mcp over http: write | /small | 8 | 200 | 0.535 | 0.678 | 0.765 |
| mcp over stdio: write | /small | 8 | 200 | 0.124 | 0.222 | 0.308 |
| browser: save | /large | 196 | 200 | 0.172 | 0.250 | 0.714 |
| api: write | /large | 196 | 200 | 0.753 | 0.917 | 1.016 |
| mcp over http: write | /large | 196 | 200 | 0.742 | 0.973 | 1.089 |
| mcp over stdio: write | /large | 196 | 200 | 0.254 | 0.365 | 113.524 |

of it the request after the save
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 200 | 5.912 | 8.048 | 10.768 |
| api: run | /small | 8 | 200 | 5.923 | 6.333 | 8.873 |
| mcp over http: run | /small | 8 | 200 | 5.971 | 6.539 | 8.977 |
| mcp over stdio: run | /small | 8 | 200 | 5.673 | 7.579 | 9.105 |
| browser: GET | /large | 196 | 200 | 33.220 | 45.891 | 51.962 |
| api: run | /large | 196 | 200 | 32.727 | 45.010 | 52.450 |
| mcp over http: run | /large | 196 | 200 | 32.697 | 43.808 | 53.533 |
| mcp over stdio: run | /large | 196 | 200 | 32.983 | 44.665 | 52.044 |

pressure on the disk during the run of 41 s: some process waited for it 62 ms (some), all processes at once 61 ms (full)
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
| the start of a session | / | 124 | 15 | 9.721 | 11.825 | 13.928 |
| the first preview of a session | / | 124 | 15 | 64.783 | 73.836 | 86.338 |
| an unchanged preview | / | 124 | 2000 | 0.517 | 0.555 | 1.303 |
| a save until the preview shows it | / | 124 | 200 | 20.972 | 27.984 | 33.846 |
| a reset: the session ends and a new one starts | / | 124 | 15 | 11.831 | 12.797 | 13.140 |
| the first preview after a reset | / | 124 | 15 | 65.037 | 68.027 | 68.601 |
| the same page from serve: an unchanged GET | / | 124 | 2000 | 0.382 | 0.462 | 0.862 |
| the same page from serve: a save on the disk and the GET | / | 124 | 200 | 22.715 | 31.293 | 67.758 |

resident memory
| measurement | page | lines | samples | median MiB | p95 MiB | highest MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the server of a session after its first preview | / | 124 | 15 | 33.363 | 33.402 | 33.406 |
| the analysis process of a session after its first preview | / | 124 | 15 | 97.465 | 97.586 | 97.645 |
| both processes of a session after its first preview | / | 124 | 15 | 130.793 | 130.945 | 131.043 |
| both processes of a session after 200 saves | / | 124 | 1 | 148.441 | 148.441 | 148.441 |
| the playground itself with 15 sessions | / | 124 | 1 | 29.523 | 29.523 | 29.523 |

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
| the start of a session | / | 124 | 15 | 8.737 | 9.472 | 9.988 |
| the first preview of a session | / | 124 | 15 | 66.437 | 70.859 | 80.724 |
| an unchanged preview | / | 124 | 2000 | 0.434 | 0.570 | 1.203 |
| a save until the preview shows it | / | 124 | 200 | 20.835 | 29.630 | 134.073 |
| a reset: the session ends and a new one starts | / | 124 | 15 | 11.990 | 13.073 | 13.301 |
| the first preview after a reset | / | 124 | 15 | 67.443 | 69.648 | 73.965 |
| the same page from serve: an unchanged GET | / | 124 | 2000 | 0.384 | 0.461 | 0.948 |
| the same page from serve: a save on the disk and the GET | / | 124 | 200 | 22.990 | 31.197 | 37.203 |

resident memory
| measurement | page | lines | samples | median MiB | p95 MiB | highest MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the server of a session after its first preview | / | 124 | 15 | 33.387 | 33.410 | 33.422 |
| the analysis process of a session after its first preview | / | 124 | 15 | 97.461 | 97.578 | 97.594 |
| both processes of a session after its first preview | / | 124 | 15 | 130.840 | 130.934 | 130.980 |
| both processes of a session after 200 saves | / | 124 | 1 | 162.500 | 162.500 | 162.500 |
| the playground itself with 15 sessions | / | 124 | 1 | 29.512 | 29.512 | 29.512 |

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
| the start of a session | / | 124 | 15 | 9.474 | 11.859 | 12.264 |
| the first preview of a session | / | 124 | 15 | 67.610 | 69.762 | 70.681 |
| an unchanged preview | / | 124 | 2000 | 0.553 | 0.748 | 1.100 |
| a save until the preview shows it | / | 124 | 200 | 21.067 | 28.536 | 34.062 |
| a reset: the session ends and a new one starts | / | 124 | 15 | 12.353 | 13.028 | 16.420 |
| the first preview after a reset | / | 124 | 15 | 65.441 | 67.771 | 81.292 |
| the same page from serve: an unchanged GET | / | 124 | 2000 | 0.391 | 0.476 | 0.801 |
| the same page from serve: a save on the disk and the GET | / | 124 | 200 | 22.654 | 31.536 | 34.944 |

resident memory
| measurement | page | lines | samples | median MiB | p95 MiB | highest MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the server of a session after its first preview | / | 124 | 15 | 33.367 | 33.422 | 33.422 |
| the analysis process of a session after its first preview | / | 124 | 15 | 97.383 | 97.512 | 97.598 |
| both processes of a session after its first preview | / | 124 | 15 | 130.777 | 130.918 | 130.965 |
| both processes of a session after 200 saves | / | 124 | 1 | 148.000 | 148.000 | 148.000 |
| the playground itself with 15 sessions | / | 124 | 1 | 29.594 | 29.594 | 29.594 |
