waits for a quiet machine (37 waits, threshold 0.90)
| waits | threshold reached | not reached | waited in all s | longest wait s |
| ---: | ---: | ---: | ---: | ---: |
| 37 | 37 | 0 | 1180 | 120 |

the older program against this one, libraries dropped (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.063 to 7.211 | 8.012 to 11.171 | 7.008 to 7.579 | 10.160 to 10.706 | 10.342 to 12.614 |
| first request of a fresh process (includes first preparation) | 20 | 36.958 to 43.299 | 58.220 to 61.837 | 34.421 to 36.118 | 46.112 to 49.371 | 923.106 to 1067.805 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.147 to 0.197 | 0.177 to 0.257 | 0.147 to 0.211 | 0.180 to 0.277 | 0.422 to 0.465 |
| request after an edit, 7-line program | 300 | 6.119 to 6.278 | 7.072 to 9.016 | 6.165 to 6.304 | 8.214 to 8.867 | 12.417 to 19.416 |
| request after an edit, 59-line program | 300 | 7.862 to 7.965 | 10.226 to 11.810 | 7.748 to 7.936 | 8.565 to 10.705 | 33.860 to 70.180 |
| request after an edit, type error (diagnostic) | 300 | 10.369 to 10.468 | 12.930 to 14.543 | 10.408 to 10.444 | 11.381 to 14.196 | 27.523 to 41.582 |
| request fib(27) interpreted | 30 | 31.123 to 31.776 | 32.700 to 32.940 | 32.400 to 32.751 | 33.493 to 34.334 | 33.988 to 40.079 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.555 to 0.629 | 0.570 to 0.639 | 0.552 to 0.593 | 0.561 to 0.604 | 0.611 to 1.182 |
| request stopped by the step limit (100,000,000 steps) | 10 | 477.383 to 493.654 | 493.527 to 506.611 | 485.802 to 496.059 | 504.489 to 508.129 | 504.489 to 508.129 |
| request after an edit, 196-line program | 300 | 35.498 to 35.687 | 45.312 to 47.789 | 35.496 to 35.578 | 44.973 to 47.931 | 50.120 to 55.383 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.590 to 24.927 | 32.646 to 34.094 | 24.713 to 24.769 | 33.436 to 34.465 | 36.794 to 39.365 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 77.609 to 89.265 | 79.053 to 101.091 | 77.990 to 144.610 | 79.044 to 223.396 | 122.895 to 318.311 |
| form for a case that is stored already: lock and read | 300 | 0.427 to 0.447 | 0.541 to 0.766 | 0.410 to 0.440 | 0.729 to 0.786 | 1.186 to 1.315 |
| list read from the store (examples/ablage) | 300 | 0.391 to 0.442 | 0.468 to 0.677 | 0.376 to 0.393 | 0.398 to 0.664 | 0.460 to 0.728 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.167 to 0.199 | 0.148 to 0.162 | 0.188 to 0.214 | 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.448 to 0.495 | 0.451 to 0.458 | 0.493 to 0.536 | 1.84 to 1.93 |
| shapes.rs | 169 | 26525 | 26525 | 0.369 to 0.376 | 0.368 to 0.373 | 0.456 to 0.625 | 1.62 to 1.69 |
| collections.rs | 127 | 130905 | 130905 | 1.027 to 1.079 | 1.032 to 1.051 | 1.188 to 1.210 | 5.20 to 5.44 |
| abstractions.rs | 196 | 25672 | 25672 | 0.414 to 0.433 | 0.375 to 0.386 | 0.445 to 0.634 | 1.30 to 1.40 |
| system.rs | 101 | 39745 to 39982 | 39692 to 39848 | 0.492 to 0.529 | 0.491 to 0.530 | 0.558 to 0.580 | 1.27 to 1.32 |
| waiting.rs | 49 | 4980 | 4980 | 0.220 to 0.256 | 0.235 to 0.271 | 0.254 to 0.368 | 0.33 to 0.34 |
| details.rs | 212 | 83337 | 83337 | 0.805 to 0.813 | 0.836 to 0.857 | 0.882 to 1.213 | 4.30 to 4.50 |
| math.rs | 189 | 392548 | 392548 | 3.206 to 3.251 | 3.243 to 3.353 | 3.989 to 4.277 | 25.26 to 26.51 |
| integers.rs | 214 | 1148961 | 1148961 | 8.584 to 9.184 | 8.728 to 8.796 | 9.669 to 9.950 | 80.61 to 86.34 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.318 to 0.412 | 0.318 to 0.334 | 0.375 to 0.564 | 0.51 |

this program: library dropped against written (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.008 to 7.579 | 10.160 to 10.706 | 6.943 to 7.021 | 7.570 to 11.016 | 8.220 to 11.297 |
| first request of a fresh process (includes first preparation) | 20 | 34.421 to 36.118 | 46.112 to 49.371 | 33.303 to 35.540 | 43.934 to 53.912 | 114.379 to 119.532 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.147 to 0.211 | 0.180 to 0.277 | 0.160 to 0.193 | 0.212 to 0.242 | 0.360 to 0.448 |
| request after an edit, 7-line program | 300 | 6.165 to 6.304 | 8.214 to 8.867 | 5.502 to 5.546 | 6.802 to 7.790 | 8.792 to 41.682 |
| request after an edit, 59-line program | 300 | 7.748 to 7.936 | 8.565 to 10.705 | 7.090 to 7.326 | 8.665 to 10.002 | 11.189 to 36.613 |
| request after an edit, type error (diagnostic) | 300 | 10.408 to 10.444 | 11.381 to 14.196 | 8.879 to 9.008 | 9.629 to 12.645 | 32.882 to 97.167 |
| request fib(27) interpreted | 30 | 32.400 to 32.751 | 33.493 to 34.334 | 31.722 to 32.891 | 33.072 to 34.125 | 33.886 to 43.742 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.552 to 0.593 | 0.561 to 0.604 | 0.591 to 0.626 | 0.599 to 0.634 | 0.643 to 1.344 |
| request stopped by the step limit (100,000,000 steps) | 10 | 485.802 to 496.059 | 504.489 to 508.129 | 485.633 to 491.995 | 489.752 to 504.215 | 489.752 to 504.215 |
| request after an edit, 196-line program | 300 | 35.496 to 35.578 | 44.973 to 47.931 | 32.821 to 33.324 | 40.087 to 46.419 | 77.046 to 116.476 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.713 to 24.769 | 33.436 to 34.465 | 22.410 to 22.504 | 31.336 to 32.345 | 36.072 to 297.732 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 77.990 to 144.610 | 79.044 to 223.396 | 78.135 to 78.987 | 79.067 to 100.991 | 88.593 to 1349.186 |
| form for a case that is stored already: lock and read | 300 | 0.410 to 0.440 | 0.729 to 0.786 | 0.412 to 0.440 | 0.646 to 0.768 | 1.194 to 1.347 |
| list read from the store (examples/ablage) | 300 | 0.376 to 0.393 | 0.398 to 0.664 | 0.381 to 0.395 | 0.413 to 0.677 | 0.702 to 0.749 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.148 to 0.162 | 0.169 to 0.197 | 0.226 to 0.247 | 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.451 to 0.458 | 0.453 to 0.460 | 0.494 to 0.546 | 1.83 to 1.97 |
| shapes.rs | 169 | 26525 | 26525 | 0.368 to 0.373 | 0.376 to 0.380 | 0.422 to 0.614 | 1.61 to 1.73 |
| collections.rs | 127 | 130905 | 130905 | 1.032 to 1.051 | 1.040 to 1.047 | 1.078 to 1.190 | 5.14 to 5.38 |
| abstractions.rs | 196 | 25672 | 25672 | 0.375 to 0.386 | 0.376 to 0.396 | 0.619 to 0.633 | 1.25 to 1.35 |
| system.rs | 101 | 39692 to 39848 | 39725 to 39755 | 0.491 to 0.530 | 0.484 to 0.492 | 0.559 to 0.789 | 1.23 to 1.30 |
| waiting.rs | 49 | 4980 | 4980 | 0.235 to 0.271 | 0.221 to 0.268 | 0.329 to 0.369 | 0.33 to 0.34 |
| details.rs | 212 | 83337 | 83337 | 0.836 to 0.857 | 0.807 to 0.855 | 0.895 to 0.941 | 4.32 to 4.64 |
| math.rs | 189 | 392548 | 392548 | 3.243 to 3.353 | 3.252 to 3.272 | 3.437 to 3.783 | 25.63 to 26.99 |
| integers.rs | 214 | 1148961 | 1148961 | 8.728 to 8.796 | 8.494 to 8.704 | 9.649 to 9.887 | 80.48 to 87.40 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.318 to 0.334 | 0.337 to 0.351 | 0.561 to 0.572 | 0.51 to 0.56 |

this program: library dropped against dropped and read (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.008 to 7.579 | 10.160 to 10.706 | 6.896 to 7.366 | 7.784 to 10.273 | 10.483 to 11.606 |
| first request of a fresh process (includes first preparation) | 20 | 34.421 to 36.118 | 46.112 to 49.371 | 34.094 to 34.857 | 44.318 to 47.508 | 48.649 to 57.097 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.147 to 0.211 | 0.180 to 0.277 | 0.155 to 0.169 | 0.202 to 0.227 | 0.361 to 0.436 |
| request after an edit, 7-line program | 300 | 6.165 to 6.304 | 8.214 to 8.867 | 5.741 to 5.940 | 6.947 to 7.955 | 33.869 to 37.269 |
| request after an edit, 59-line program | 300 | 7.748 to 7.936 | 8.565 to 10.705 | 7.249 to 7.356 | 7.944 to 8.032 | 11.135 to 33.936 |
| request after an edit, type error (diagnostic) | 300 | 10.408 to 10.444 | 11.381 to 14.196 | 9.042 to 9.574 | 9.541 to 10.513 | 31.977 to 46.851 |
| request fib(27) interpreted | 30 | 32.400 to 32.751 | 33.493 to 34.334 | 32.546 to 32.982 | 33.867 to 34.360 | 33.966 to 40.891 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.552 to 0.593 | 0.561 to 0.604 | 0.566 to 0.630 | 0.585 to 0.639 | 0.594 to 0.655 |
| request stopped by the step limit (100,000,000 steps) | 10 | 485.802 to 496.059 | 504.489 to 508.129 | 489.926 to 497.649 | 501.147 to 508.672 | 501.147 to 508.672 |
| request after an edit, 196-line program | 300 | 35.496 to 35.578 | 44.973 to 47.931 | 33.411 to 33.980 | 42.882 to 45.705 | 47.453 to 52.538 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.713 to 24.769 | 33.436 to 34.465 | 22.504 to 23.204 | 30.985 to 32.461 | 33.969 to 41.400 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 77.990 to 144.610 | 79.044 to 223.396 | 78.084 to 78.111 | 78.972 to 79.250 | 100.872 to 111.483 |
| form for a case that is stored already: lock and read | 300 | 0.410 to 0.440 | 0.729 to 0.786 | 0.424 to 0.456 | 0.552 to 0.755 | 1.115 to 1.197 |
| list read from the store (examples/ablage) | 300 | 0.376 to 0.393 | 0.398 to 0.664 | 0.380 to 0.445 | 0.412 to 0.500 | 0.698 to 0.765 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.148 to 0.162 | 0.148 to 0.149 | 0.184 to 0.209 | 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.451 to 0.458 | 0.457 to 0.483 | 0.500 to 0.567 | 1.82 to 1.95 |
| shapes.rs | 169 | 26525 | 26525 | 0.368 to 0.373 | 0.381 to 0.405 | 0.435 to 0.594 | 1.67 to 1.68 |
| collections.rs | 127 | 130905 | 130905 | 1.032 to 1.051 | 1.037 to 1.041 | 1.126 to 1.188 | 5.15 to 5.48 |
| abstractions.rs | 196 | 25672 | 25672 | 0.375 to 0.386 | 0.377 to 0.385 | 0.439 to 0.632 | 1.27 to 1.38 |
| system.rs | 101 | 39692 to 39848 | 39755 to 39927 | 0.491 to 0.530 | 0.488 to 0.496 | 0.564 to 0.572 | 1.24 to 1.32 |
| waiting.rs | 49 | 4980 | 4980 | 0.235 to 0.271 | 0.225 to 0.266 | 0.332 to 0.362 | 0.33 to 0.35 |
| details.rs | 212 | 83337 | 83337 | 0.836 to 0.857 | 0.807 to 0.817 | 0.842 to 0.935 | 4.15 to 4.53 |
| math.rs | 189 | 392548 | 392548 | 3.243 to 3.353 | 3.274 to 3.293 | 3.899 to 3.985 | 24.41 to 26.31 |
| integers.rs | 214 | 1148961 | 1148961 | 8.728 to 8.796 | 8.649 to 8.738 | 9.855 to 10.095 | 77.23 to 85.93 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.318 to 0.334 | 0.326 to 0.382 | 0.396 to 0.558 | 0.50 to 0.54 |

the older program: library dropped against written (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.063 to 7.211 | 8.012 to 11.171 | 6.942 to 7.028 | 7.743 to 8.418 | 8.147 to 10.721 |
| first request of a fresh process (includes first preparation) | 20 | 36.958 to 43.299 | 58.220 to 61.837 | 33.739 to 34.543 | 38.393 to 45.559 | 117.117 to 126.399 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.147 to 0.197 | 0.177 to 0.257 | 0.163 to 0.208 | 0.202 to 0.253 | 0.388 to 0.424 |
| request after an edit, 7-line program | 300 | 6.119 to 6.278 | 7.072 to 9.016 | 5.546 to 5.588 | 7.660 to 8.707 | 35.057 to 68.625 |
| request after an edit, 59-line program | 300 | 7.862 to 7.965 | 10.226 to 11.810 | 7.234 to 7.287 | 7.946 to 9.991 | 11.046 to 12.103 |
| request after an edit, type error (diagnostic) | 300 | 10.369 to 10.468 | 12.930 to 14.543 | 8.814 to 8.965 | 9.445 to 13.502 | 21.533 to 38.969 |
| request fib(27) interpreted | 30 | 31.123 to 31.776 | 32.700 to 32.940 | 31.578 to 32.014 | 32.883 to 42.984 | 33.076 to 43.409 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.555 to 0.629 | 0.570 to 0.639 | 0.550 to 0.626 | 0.561 to 0.638 | 0.567 to 1.256 |
| request stopped by the step limit (100,000,000 steps) | 10 | 477.383 to 493.654 | 493.527 to 506.611 | 476.804 to 488.851 | 494.836 to 503.204 | 494.836 to 503.204 |
| request after an edit, 196-line program | 300 | 35.498 to 35.687 | 45.312 to 47.789 | 32.705 to 33.041 | 42.140 to 43.822 | 52.581 to 68.451 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.590 to 24.927 | 32.646 to 34.094 | 22.230 to 22.444 | 26.004 to 31.485 | 42.772 to 219.101 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 77.609 to 89.265 | 79.053 to 101.091 | 78.101 to 78.113 | 78.942 to 79.191 | 90.635 to 736.128 |
| form for a case that is stored already: lock and read | 300 | 0.427 to 0.447 | 0.541 to 0.766 | 0.401 to 0.446 | 0.683 to 0.766 | 1.223 to 1.314 |
| list read from the store (examples/ablage) | 300 | 0.391 to 0.442 | 0.468 to 0.677 | 0.383 to 0.440 | 0.403 to 0.505 | 0.695 to 0.750 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.167 to 0.199 | 0.147 to 0.195 | 0.195 to 0.239 | 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.448 to 0.495 | 0.449 to 0.457 | 0.512 to 0.532 | 1.83 to 1.94 |
| shapes.rs | 169 | 26525 | 26525 | 0.369 to 0.376 | 0.368 to 0.375 | 0.507 to 0.619 | 1.58 to 1.66 |
| collections.rs | 127 | 130905 | 130905 | 1.027 to 1.079 | 1.026 to 1.030 | 1.167 to 1.188 | 5.05 to 5.47 |
| abstractions.rs | 196 | 25672 | 25672 | 0.414 to 0.433 | 0.380 to 0.429 | 0.449 to 0.495 | 1.27 to 1.36 |
| system.rs | 101 | 39745 to 39982 | 39664 to 39838 | 0.492 to 0.529 | 0.480 to 0.512 | 0.559 to 0.597 | 1.26 to 1.30 |
| waiting.rs | 49 | 4980 | 4980 | 0.220 to 0.256 | 0.263 | 0.296 to 0.301 | 0.33 |
| details.rs | 212 | 83337 | 83337 | 0.805 to 0.813 | 0.834 to 0.854 | 0.949 to 0.984 | 4.31 to 4.54 |
| math.rs | 189 | 392548 | 392548 | 3.206 to 3.251 | 3.180 to 3.291 | 3.423 to 4.193 | 26.15 to 26.67 |
| integers.rs | 214 | 1148961 | 1148961 | 8.584 to 9.184 | 8.462 to 9.210 | 9.376 to 10.238 | 82.16 to 87.58 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.318 to 0.412 | 0.338 to 0.341 | 0.394 to 0.559 | 0.52 |

endurance (3 runs)
| measurement | samples | lowest | median | p95 | highest |
| --- | ---: | ---: | ---: | ---: | ---: |
| first preparation of a fresh analysis process, 196-line program | 20 | 77.225 to 78.126 | 81.660 to 95.670 | 106.708 to 112.264 | 986.987 to 1003.517 |
| preparation, one client, quiet machine | 300 | 33.186 to 33.368 | 35.267 to 35.697 | 48.524 to 48.614 | 55.015 to 56.034 |
| preparation, four clients on four pages, quiet machine | 1200 | 29.448 to 30.429 | 35.440 to 35.675 | 42.764 to 44.654 | 52.983 to 54.031 |
| preparation, one client, every processor busy | 300 | 59.203 to 77.405 | 100.328 to 100.873 | 111.023 to 114.344 | 119.983 to 127.726 |
| preparation, four clients on four pages, every processor busy | 1200 | 47.932 to 53.938 | 98.634 to 98.803 | 109.894 to 110.172 | 125.855 to 129.828 |

| preparations and clients | server MiB | each analysis process MiB | sum MiB | anonymous MiB |
| --- | ---: | --- | ---: | ---: |
| 0 preparations, 1 clients | 29.7 | 31.4 to 31.5 | 61.1 to 61.2 | 12.8 |
| 1 preparations, 1 clients | 33.6 | 100.6 to 100.7 | 134.2 to 134.3 | 38.5 to 38.6 |
| 1001 preparations, 1 clients | 35.0 | 123.1 to 123.6 | 158.1 to 158.6 | 62.1 to 62.6 |
| 2001 preparations, 1 clients | 35.2 | 123.1 to 123.6 | 158.3 to 158.8 | 62.3 to 62.7 |
| 3001 preparations, 1 clients | 35.3 | 123.1 to 143.5 | 158.4 to 178.8 | 62.5 to 82.8 |
| 4001 preparations, 1 clients | 35.3 | 123.2 to 143.5 | 158.5 to 178.8 | 62.5 to 82.8 |
| 5001 preparations, 1 clients | 35.3 | 123.2 to 143.5 | 158.5 to 178.8 | 62.5 to 82.8 |
| 0 preparations, 4 clients | 29.7 | 31.2 to 31.5 | 60.9 to 61.2 | 12.8 |
| 4 preparations, 4 clients | 45.0 to 45.2 | 100.4 to 100.8 | 447.1 to 447.6 | 142.9 to 143.0 |
| 4004 preparations, 4 clients | 50.1 to 54.8 | 122.7 to 143.2 | 561.6 to 586.0 | 255.6 to 280.6 |
| 8004 preparations, 4 clients | 51.8 to 53.4 | 122.7 to 153.8 | 595.3 to 603.6 | 289.8 to 297.5 |
| 12004 preparations, 4 clients | 50.4 to 54.3 | 122.8 to 143.3 | 602.3 to 626.3 | 296.3 to 320.8 |
| 16004 preparations, 4 clients | 52.4 to 53.0 | 122.9 to 162.5 | 605.3 to 644.0 | 299.3 to 338.4 |
| 20004 preparations, 4 clients | 51.2 to 54.4 | 126.3 to 162.8 | 623.1 to 674.8 | 317.0 to 369.2 |

pause.txt
| program | pause before the first request, s | starts | lowest ms | median ms | highest ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| older | 0.0 | 15 | 33.6 | 35.0 | 37.5 |
| older | 0.2 | 15 | 23.5 | 24.4 | 35.9 |
| older | 0.5 | 15 | 23.3 | 24.2 | 38.3 |
| older | 1.0 | 15 | 23.5 | 24.8 | 39.7 |
| newer | 0.0 | 15 | 33.1 | 35.5 | 47.8 |
| newer | 0.2 | 15 | 23.2 | 24.4 | 39.1 |
| newer | 0.5 | 15 | 23.7 | 24.4 | 39.6 |
| newer | 1.0 | 15 | 23.6 | 24.2 | 26.6 |

pages-older.txt
| pass | pages prepared | analysis processes | anonymous MiB of each analysis process | anonymous MiB of the server |
| ---: | ---: | ---: | --- | ---: |
| 1 | 1 | 1 | 27.2 | 7.4 |
| 1 | 2 | 1 | 34.2 | 8.0 |
| 1 | 3 | 1 | 42.6 | 10.2 |
| 1 | 4 | 1 | 56.2 | 11.1 |
| 1 | 5 | 1 | 64.0 | 12.3 |
| 1 | 6 | 1 | 66.6 | 12.5 |
| 1 | 7 | 1 | 75.3 | 14.8 |
| 1 | 8 | 1 | 77.5 | 16.4 |
| 1 | 9 | 1 | 93.9 | 20.3 |
| 1 | 10 | 1 | 95.6 | 20.8 |
| 1 | 11 | 1 | 97.5 | 21.2 |
| 1 | 12 | 1 | 99.4 | 23.0 |
| 1 | 13 | 1 | 101.5 | 23.9 |
| 1 | 14 | 1 | 103.6 | 25.1 |
| 1 | 15 | 1 | 105.2 | 25.3 |
| 1 | 16 | 1 | 107.6 | 27.6 |
| 1 | 17 | 1 | 109.7 | 29.2 |
| 1 | 18 | 1 | 115.2 | 33.3 |
| 1 | 19 | 1 | 115.2 | 33.9 |
| 1 | 20 | 1 | 115.2 | 34.3 |
| 1 | 21 | 1 | 115.3 | 36.0 |
| 1 | 22 | 1 | 115.4 | 36.9 |
| 1 | 23 | 1 | 115.6 | 38.2 |
| 1 | 24 | 1 | 115.6 | 38.3 |
| 2 | 1 | 1 | 115.7 | 39.1 |
| 2 | 2 | 1 | 115.7 | 39.1 |
| 2 | 3 | 1 | 115.7 | 40.1 |
| 2 | 4 | 1 | 115.8 | 40.2 |
| 2 | 5 | 1 | 115.8 | 40.2 |
| 2 | 6 | 1 | 115.9 | 40.2 |
| 2 | 7 | 1 | 116.1 | 40.7 |
| 2 | 8 | 1 | 116.2 | 40.7 |
| 2 | 9 | 1 | 129.5 | 42.6 |
| 2 | 10 | 1 | 129.5 | 42.6 |
| 2 | 11 | 1 | 129.7 | 42.6 |
| 2 | 12 | 1 | 129.8 | 42.6 |
| 2 | 13 | 1 | 129.8 | 42.6 |
| 2 | 14 | 1 | 129.8 | 42.6 |
| 2 | 15 | 1 | 129.9 | 42.6 |
| 2 | 16 | 1 | 129.9 | 42.7 |
| 2 | 17 | 1 | 129.9 | 42.7 |
| 2 | 18 | 1 | 131.8 | 43.0 |
| 2 | 19 | 1 | 131.8 | 43.0 |
| 2 | 20 | 1 | 131.9 | 43.0 |
| 2 | 21 | 1 | 131.9 | 43.0 |
| 2 | 22 | 1 | 131.9 | 43.1 |
| 2 | 23 | 1 | 131.9 | 43.1 |
| 2 | 24 | 1 | 132.0 | 43.1 |
| 3 | 1 | 1 | 132.0 | 43.1 |
| 3 | 2 | 1 | 132.0 | 43.1 |
| 3 | 3 | 1 | 132.0 | 43.1 |
| 3 | 4 | 1 | 132.0 | 43.1 |
| 3 | 5 | 1 | 132.0 | 43.1 |
| 3 | 6 | 1 | 132.0 | 43.1 |
| 3 | 7 | 1 | 132.1 | 43.1 |
| 3 | 8 | 1 | 132.1 | 43.1 |
| 3 | 9 | 1 | 132.5 | 43.4 |
| 3 | 10 | 1 | 132.5 | 43.4 |
| 3 | 11 | 1 | 132.5 | 43.4 |
| 3 | 12 | 1 | 132.5 | 43.4 |
| 3 | 13 | 1 | 132.5 | 43.4 |
| 3 | 14 | 1 | 132.5 | 43.4 |
| 3 | 15 | 1 | 132.5 | 43.4 |
| 3 | 16 | 1 | 132.7 | 43.4 |
| 3 | 17 | 1 | 132.7 | 43.4 |
| 3 | 18 | 1 | 133.1 | 43.5 |
| 3 | 19 | 1 | 133.1 | 43.5 |
| 3 | 20 | 1 | 133.1 | 43.5 |
| 3 | 21 | 1 | 133.1 | 43.5 |
| 3 | 22 | 1 | 133.1 | 43.5 |
| 3 | 23 | 1 | 133.1 | 43.5 |
| 3 | 24 | 1 | 133.1 | 43.5 |

pages.txt
| pass | pages prepared | analysis processes | anonymous MiB of each analysis process | anonymous MiB of the server |
| ---: | ---: | ---: | --- | ---: |
| 1 | 1 | 1 | 26.9 | 7.4 |
| 1 | 2 | 1 | 40.6 | 8.0 |
| 1 | 3 | 1 | 50.9 | 10.2 |
| 1 | 4 | 1 | 61.0 | 11.1 |
| 1 | 5 | 1 | 63.7 | 12.3 |
| 1 | 6 | 1 | 66.1 | 12.5 |
| 1 | 7 | 1 | 73.5 | 14.8 |
| 1 | 8 | 1 | 75.5 | 16.4 |
| 1 | 9 | 1 | 90.6 | 20.3 |
| 1 | 10 | 1 | 91.7 | 20.8 |
| 1 | 11 | 1 | 93.7 | 21.2 |
| 1 | 12 | 1 | 95.6 | 23.0 |
| 1 | 13 | 1 | 98.2 | 23.9 |
| 1 | 14 | 1 | 100.2 | 25.1 |
| 1 | 15 | 1 | 101.9 | 25.3 |
| 1 | 16 | 1 | 104.1 | 27.6 |
| 1 | 17 | 1 | 106.4 | 29.2 |
| 1 | 18 | 1 | 112.1 | 33.3 |
| 1 | 19 | 1 | 112.2 | 33.9 |
| 1 | 20 | 1 | 112.2 | 34.3 |
| 1 | 21 | 1 | 114.2 | 36.0 |
| 1 | 22 | 1 | 115.2 | 36.9 |
| 1 | 23 | 1 | 115.3 | 38.2 |
| 1 | 24 | 1 | 115.4 | 38.3 |
| 2 | 1 | 1 | 115.4 | 39.1 |
| 2 | 2 | 1 | 115.4 | 39.1 |
| 2 | 3 | 1 | 116.7 | 40.1 |
| 2 | 4 | 1 | 116.8 | 40.2 |
| 2 | 5 | 1 | 116.8 | 40.2 |
| 2 | 6 | 1 | 116.8 | 40.2 |
| 2 | 7 | 1 | 120.4 | 40.7 |
| 2 | 8 | 1 | 120.6 | 40.7 |
| 2 | 9 | 1 | 121.5 | 42.6 |
| 2 | 10 | 1 | 121.5 | 42.6 |
| 2 | 11 | 1 | 121.5 | 42.6 |
| 2 | 12 | 1 | 121.6 | 42.6 |
| 2 | 13 | 1 | 121.6 | 42.6 |
| 2 | 14 | 1 | 121.6 | 42.6 |
| 2 | 15 | 1 | 121.6 | 42.6 |
| 2 | 16 | 1 | 121.7 | 42.7 |
| 2 | 17 | 1 | 121.7 | 42.7 |
| 2 | 18 | 1 | 121.8 | 43.0 |
| 2 | 19 | 1 | 121.8 | 43.0 |
| 2 | 20 | 1 | 121.8 | 43.0 |
| 2 | 21 | 1 | 121.8 | 43.0 |
| 2 | 22 | 1 | 121.8 | 43.1 |
| 2 | 23 | 1 | 121.8 | 43.1 |
| 2 | 24 | 1 | 121.8 | 43.1 |
| 3 | 1 | 1 | 121.8 | 43.1 |
| 3 | 2 | 1 | 121.8 | 43.1 |
| 3 | 3 | 1 | 121.8 | 43.1 |
| 3 | 4 | 1 | 121.8 | 43.1 |
| 3 | 5 | 1 | 121.8 | 43.1 |
| 3 | 6 | 1 | 121.8 | 43.1 |
| 3 | 7 | 1 | 122.0 | 43.1 |
| 3 | 8 | 1 | 122.0 | 43.1 |
| 3 | 9 | 1 | 132.0 | 43.4 |
| 3 | 10 | 1 | 132.0 | 43.4 |
| 3 | 11 | 1 | 132.0 | 43.4 |
| 3 | 12 | 1 | 132.0 | 43.4 |
| 3 | 13 | 1 | 132.0 | 43.4 |
| 3 | 14 | 1 | 132.0 | 43.4 |
| 3 | 15 | 1 | 132.1 | 43.4 |
| 3 | 16 | 1 | 132.1 | 43.4 |
| 3 | 17 | 1 | 132.1 | 43.4 |
| 3 | 18 | 1 | 133.2 | 43.5 |
| 3 | 19 | 1 | 133.2 | 43.5 |
| 3 | 20 | 1 | 133.2 | 43.5 |
| 3 | 21 | 1 | 133.2 | 43.5 |
| 3 | 22 | 1 | 133.2 | 43.5 |
| 3 | 23 | 1 | 133.2 | 43.5 |
| 3 | 24 | 1 | 133.2 | 43.5 |

long-older.txt
| preparations | seconds | server MiB | each analysis process MiB | sum MiB | anonymous MiB of each analysis process | anonymous sum MiB |
| ---: | ---: | ---: | --- | ---: | --- | ---: |
| 4000 | 37 | 53.2 | 138.0 / 124.2 / 122.8 / 142.4 | 580.6 | 68.1 / 54.2 / 52.9 / 72.4 | 274.8 |
| 8000 | 74 | 52.5 | 142.1 / 124.2 / 142.4 / 142.5 | 603.7 | 72.1 / 54.2 / 72.5 / 72.5 | 297.8 |
| 12000 | 111 | 53.3 | 142.1 / 124.2 / 142.3 / 142.6 | 604.5 | 72.2 / 54.2 / 72.3 / 72.6 | 298.6 |
| 16000 | 148 | 52.6 | 142.1 / 124.2 / 142.4 / 142.5 | 603.9 | 72.2 / 54.2 / 72.5 / 72.5 | 298.0 |
| 20000 | 185 | 51.5 | 142.3 / 143.8 / 143.4 / 142.4 | 623.5 | 72.3 / 73.8 / 73.4 / 72.4 | 317.5 |

long.txt
| preparations | seconds | server MiB | each analysis process MiB | sum MiB | anonymous MiB of each analysis process | anonymous sum MiB |
| ---: | ---: | ---: | --- | ---: | --- | ---: |
| 4000 | 37 | 51.5 | 143.8 / 123.5 / 123.5 / 123.7 | 565.9 | 73.8 / 53.3 / 53.8 / 54.0 | 260.5 |
| 8000 | 74 | 50.7 | 144.0 / 124.0 / 143.0 / 143.4 | 605.1 | 74.1 / 53.8 / 73.3 / 73.6 | 299.6 |
| 12000 | 111 | 52.3 | 144.0 / 143.6 / 123.9 / 138.2 | 602.0 | 74.1 / 73.5 / 54.1 / 68.4 | 296.4 |
| 16000 | 148 | 50.1 | 144.0 / 143.6 / 123.9 / 123.9 | 585.5 | 74.1 / 73.4 / 54.1 / 54.1 | 279.9 |
| 20000 | 185 | 50.8 | 144.0 / 143.7 / 123.9 / 143.5 | 606.0 | 74.1 / 73.6 / 54.1 / 73.7 | 300.4 |
| 24000 | 222 | 50.8 | 144.0 / 143.6 / 143.3 / 156.3 | 638.1 | 74.1 / 73.5 / 73.6 / 86.5 | 332.5 |
| 28000 | 261 | 51.7 | 144.0 / 143.7 / 142.3 / 143.4 | 625.1 | 74.1 / 73.5 / 72.5 / 73.6 | 319.5 |
| 32000 | 300 | 53.3 | 144.0 / 143.6 / 143.3 / 153.0 | 637.3 | 74.1 / 73.5 / 73.6 / 83.2 | 331.7 |
| 36000 | 337 | 51.5 | 144.0 / 143.7 / 143.4 / 153.1 | 635.7 | 74.1 / 73.5 / 73.6 / 83.3 | 330.1 |
| 40000 | 373 | 51.9 | 144.4 / 143.7 / 143.4 / 153.2 | 636.5 | 74.4 / 73.5 / 73.6 / 83.4 | 330.9 |
| 44000 | 410 | 54.1 | 144.4 / 143.7 / 143.2 / 148.4 | 633.8 | 74.4 / 73.5 / 73.5 / 78.6 | 328.2 |
| 48000 | 448 | 49.9 | 144.4 / 143.7 / 133.9 / 163.2 | 635.0 | 74.4 / 73.6 / 64.1 / 93.4 | 329.4 |
| 52000 | 485 | 51.7 | 144.4 / 143.7 / 128.1 / 163.2 | 631.1 | 74.4 / 73.6 / 58.4 / 93.4 | 325.5 |
| 56000 | 522 | 52.4 | 144.4 / 144.1 / 131.2 / 163.2 | 635.2 | 74.4 / 73.9 / 61.4 / 93.4 | 329.6 |
| 60000 | 558 | 51.9 | 144.4 / 144.1 / 143.3 / 163.4 | 647.1 | 74.4 / 73.9 / 73.6 / 93.6 | 341.5 |
| 64000 | 595 | 51.7 | 144.4 / 144.1 / 130.1 / 163.2 | 633.5 | 74.4 / 73.9 / 60.3 / 93.4 | 327.8 |
| 68000 | 632 | 49.4 | 144.4 / 144.1 / 143.4 / 163.2 | 644.6 | 74.4 / 73.9 / 73.7 / 93.4 | 338.9 |
| 72000 | 669 | 52.7 | 164.0 / 144.7 / 143.4 / 163.2 | 668.0 | 94.0 / 74.5 / 73.7 / 93.4 | 362.3 |
| 76000 | 706 | 51.6 | 164.0 / 144.7 / 137.9 / 163.2 | 661.4 | 94.0 / 74.5 / 68.1 / 93.4 | 355.7 |
| 80000 | 743 | 52.5 | 156.9 / 144.7 / 130.2 / 163.3 | 647.5 | 86.9 / 74.5 / 60.4 / 93.5 | 341.8 |
| 84000 | 780 | 52.5 | 156.9 / 144.7 / 143.4 / 163.3 | 660.8 | 86.9 / 74.5 / 73.7 / 93.5 | 355.1 |
| 88000 | 817 | 51.1 | 156.9 / 144.8 / 143.4 / 163.3 | 659.5 | 86.9 / 74.7 / 73.6 / 93.5 | 353.8 |
| 92000 | 854 | 53.4 | 156.9 / 144.8 / 137.7 / 163.3 | 656.2 | 86.9 / 74.7 / 68.0 / 93.5 | 350.5 |
| 96000 | 890 | 53.3 | 156.9 / 145.4 / 137.7 / 163.3 | 656.7 | 86.9 / 75.3 / 68.0 / 93.5 | 351.0 |
| 100000 | 928 | 53.6 | 164.0 / 145.5 / 137.7 / 163.3 | 664.2 | 94.0 / 75.4 / 68.0 / 93.5 | 358.6 |

interface-1.txt
an unchanged page
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 2000 | 0.365 | 0.397 | 1.755 |
| api: run | /small | 8 | 2000 | 0.423 | 0.472 | 0.663 |
| mcp over http: run | /small | 8 | 2000 | 0.443 | 0.509 | 0.700 |
| mcp over stdio: run | /small | 8 | 2000 | 0.118 | 0.211 | 0.244 |
| browser: GET | /large | 196 | 2000 | 0.569 | 0.643 | 0.998 |
| api: run | /large | 196 | 2000 | 0.626 | 0.706 | 1.080 |
| mcp over http: run | /large | 196 | 2000 | 0.659 | 0.756 | 1.160 |
| mcp over stdio: run | /large | 196 | 2000 | 0.305 | 0.569 | 0.729 |

the first request after a change
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save and GET | /small | 8 | 200 | 6.131 | 6.895 | 9.010 |
| api: write and run | /small | 8 | 200 | 6.491 | 6.912 | 47.884 |
| mcp over http: write and run | /small | 8 | 200 | 6.590 | 7.196 | 9.448 |
| mcp over stdio: write and run | /small | 8 | 200 | 5.893 | 7.458 | 47.441 |
| browser: save and GET | /large | 196 | 200 | 34.084 | 48.732 | 314.582 |
| api: write and run | /large | 196 | 200 | 33.478 | 43.790 | 48.936 |
| mcp over http: write and run | /large | 196 | 200 | 33.221 | 45.732 | 332.741 |
| mcp over stdio: write and run | /large | 196 | 200 | 34.317 | 44.606 | 52.359 |

of it the save alone: the file written by the client, or the call `write` through the interface
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save | /small | 8 | 200 | 0.137 | 0.205 | 0.224 |
| api: write | /small | 8 | 200 | 0.503 | 0.658 | 40.563 |
| mcp over http: write | /small | 8 | 200 | 0.531 | 0.671 | 0.781 |
| mcp over stdio: write | /small | 8 | 200 | 0.123 | 0.232 | 40.834 |
| browser: save | /large | 196 | 200 | 0.170 | 0.250 | 282.665 |
| api: write | /large | 196 | 200 | 0.735 | 0.957 | 1.047 |
| mcp over http: write | /large | 196 | 200 | 0.760 | 1.008 | 194.517 |
| mcp over stdio: write | /large | 196 | 200 | 0.240 | 0.348 | 0.738 |

of it the request after the save
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 200 | 6.008 | 6.721 | 8.913 |
| api: run | /small | 8 | 200 | 5.992 | 6.364 | 8.306 |
| mcp over http: run | /small | 8 | 200 | 6.039 | 6.677 | 9.039 |
| mcp over stdio: run | /small | 8 | 200 | 5.755 | 6.619 | 10.964 |
| browser: GET | /large | 196 | 200 | 33.814 | 48.210 | 51.586 |
| api: run | /large | 196 | 200 | 32.764 | 42.889 | 48.313 |
| mcp over http: run | /large | 196 | 200 | 32.366 | 44.474 | 138.225 |
| mcp over stdio: run | /large | 196 | 200 | 34.098 | 44.266 | 52.103 |

pressure on the disk during the run of 57 s: some process waited for it 393 ms (some), all processes at once 388 ms (full)
the server log with the lines `prepared ... in N ms` is interface-1-server.log, the log of `rusterpret mcp` interface-1-server.mcp.log

interface-2.txt
an unchanged page
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 2000 | 0.386 | 0.448 | 0.868 |
| api: run | /small | 8 | 2000 | 0.420 | 0.450 | 0.711 |
| mcp over http: run | /small | 8 | 2000 | 0.440 | 0.469 | 0.754 |
| mcp over stdio: run | /small | 8 | 2000 | 0.099 | 0.107 | 0.470 |
| browser: GET | /large | 196 | 2000 | 0.568 | 0.639 | 1.006 |
| api: run | /large | 196 | 2000 | 0.628 | 0.711 | 1.214 |
| mcp over http: run | /large | 196 | 2000 | 0.652 | 0.741 | 1.316 |
| mcp over stdio: run | /large | 196 | 2000 | 0.306 | 0.567 | 0.665 |

the first request after a change
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save and GET | /small | 8 | 200 | 5.963 | 8.214 | 13.285 |
| api: write and run | /small | 8 | 200 | 6.285 | 6.714 | 8.411 |
| mcp over http: write and run | /small | 8 | 200 | 6.341 | 6.797 | 7.612 |
| mcp over stdio: write and run | /small | 8 | 200 | 5.819 | 8.135 | 10.693 |
| browser: save and GET | /large | 196 | 200 | 33.751 | 45.754 | 52.439 |
| api: write and run | /large | 196 | 200 | 33.252 | 46.047 | 50.891 |
| mcp over http: write and run | /large | 196 | 200 | 33.125 | 43.048 | 48.766 |
| mcp over stdio: write and run | /large | 196 | 200 | 32.954 | 40.036 | 48.280 |

of it the save alone: the file written by the client, or the call `write` through the interface
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save | /small | 8 | 200 | 0.119 | 0.188 | 0.222 |
| api: write | /small | 8 | 200 | 0.466 | 0.616 | 0.757 |
| mcp over http: write | /small | 8 | 200 | 0.498 | 0.679 | 0.765 |
| mcp over stdio: write | /small | 8 | 200 | 0.115 | 0.200 | 0.279 |
| browser: save | /large | 196 | 200 | 0.175 | 0.247 | 8.373 |
| api: write | /large | 196 | 200 | 0.761 | 0.943 | 1.082 |
| mcp over http: write | /large | 196 | 200 | 0.762 | 0.982 | 1.107 |
| mcp over stdio: write | /large | 196 | 200 | 0.233 | 0.346 | 0.404 |

of it the request after the save
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 200 | 5.839 | 8.110 | 13.190 |
| api: run | /small | 8 | 200 | 5.826 | 6.185 | 7.914 |
| mcp over http: run | /small | 8 | 200 | 5.855 | 6.198 | 7.057 |
| mcp over stdio: run | /small | 8 | 200 | 5.687 | 8.014 | 10.523 |
| browser: GET | /large | 196 | 200 | 33.511 | 45.586 | 52.202 |
| api: run | /large | 196 | 200 | 32.489 | 45.097 | 50.056 |
| mcp over http: run | /large | 196 | 200 | 32.370 | 42.437 | 48.132 |
| mcp over stdio: run | /large | 196 | 200 | 32.734 | 39.706 | 47.908 |

pressure on the disk during the run of 40 s: some process waited for it 18 ms (some), all processes at once 16 ms (full)
the server log with the lines `prepared ... in N ms` is interface-2-server.log, the log of `rusterpret mcp` interface-2-server.mcp.log

interface-3.txt
an unchanged page
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 2000 | 0.366 | 0.395 | 0.801 |
| api: run | /small | 8 | 2000 | 0.422 | 0.470 | 0.650 |
| mcp over http: run | /small | 8 | 2000 | 0.443 | 0.510 | 0.706 |
| mcp over stdio: run | /small | 8 | 2000 | 0.104 | 0.120 | 0.157 |
| browser: GET | /large | 196 | 2000 | 0.566 | 0.626 | 1.260 |
| api: run | /large | 196 | 2000 | 0.628 | 0.708 | 1.263 |
| mcp over http: run | /large | 196 | 2000 | 0.651 | 0.738 | 1.206 |
| mcp over stdio: run | /large | 196 | 2000 | 0.281 | 0.565 | 0.683 |

the first request after a change
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save and GET | /small | 8 | 200 | 6.100 | 8.412 | 9.347 |
| api: write and run | /small | 8 | 200 | 6.473 | 7.623 | 9.720 |
| mcp over http: write and run | /small | 8 | 200 | 6.500 | 7.064 | 9.505 |
| mcp over stdio: write and run | /small | 8 | 200 | 5.760 | 6.230 | 9.105 |
| browser: save and GET | /large | 196 | 200 | 33.305 | 45.304 | 50.832 |
| api: write and run | /large | 196 | 200 | 33.309 | 45.259 | 52.171 |
| mcp over http: write and run | /large | 196 | 200 | 33.325 | 45.182 | 50.919 |
| mcp over stdio: write and run | /large | 196 | 200 | 32.895 | 41.642 | 51.423 |

of it the save alone: the file written by the client, or the call `write` through the interface
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save | /small | 8 | 200 | 0.140 | 0.198 | 0.222 |
| api: write | /small | 8 | 200 | 0.496 | 0.649 | 0.742 |
| mcp over http: write | /small | 8 | 200 | 0.533 | 0.653 | 0.807 |
| mcp over stdio: write | /small | 8 | 200 | 0.116 | 0.182 | 0.279 |
| browser: save | /large | 196 | 200 | 0.172 | 0.242 | 0.568 |
| api: write | /large | 196 | 200 | 0.744 | 0.908 | 1.014 |
| mcp over http: write | /large | 196 | 200 | 0.783 | 0.975 | 1.612 |
| mcp over stdio: write | /large | 196 | 200 | 0.268 | 0.386 | 14.140 |

of it the request after the save
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 200 | 5.949 | 8.233 | 9.195 |
| api: run | /small | 8 | 200 | 5.967 | 7.072 | 8.978 |
| mcp over http: run | /small | 8 | 200 | 5.958 | 6.407 | 8.922 |
| mcp over stdio: run | /small | 8 | 200 | 5.630 | 6.106 | 9.002 |
| browser: GET | /large | 196 | 200 | 33.113 | 45.067 | 50.662 |
| api: run | /large | 196 | 200 | 32.579 | 44.460 | 51.327 |
| mcp over http: run | /large | 196 | 200 | 32.541 | 44.325 | 50.080 |
| mcp over stdio: run | /large | 196 | 200 | 32.689 | 41.392 | 51.112 |

pressure on the disk during the run of 40 s: some process waited for it 24 ms (some), all processes at once 23 ms (full)
the server log with the lines `prepared ... in N ms` is interface-3-server.log, the log of `rusterpret mcp` interface-3-server.mcp.log

playground-1.txt
machine: AMD Ryzen 9 3950X 16-Core Processor, 32 logical processors, 61 GiB, Linux 7.0.0-48-generic, x86_64
measured: target/release/rusterpret of the checkout at commit 55c3be9039ae198fd3be57c63c77ca972e15eea2
a playground for 15 sessions without a border between them: every session is a process of the user of the playground, its folder is on the disk
15 sessions are started one after another and stay; one of them is then asked 2000 times and saved 200 times, each save a new label of the button; then every session is reset
every request opens a new connection and is timed until the last byte of the answer; every answer is checked for the label it has to show and for whether it was prepared by this request
median: the sorted sample at index n // 2; p95: the sorted sample at index round(0.95 x (n - 1))

times
| measurement | page | lines | samples | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the start of a session | / | 124 | 15 | 9.519 | 9.962 | 10.053 |
| the first preview of a session | / | 124 | 15 | 66.230 | 79.528 | 84.180 |
| an unchanged preview | / | 124 | 2000 | 0.526 | 0.565 | 1.343 |
| a save until the preview shows it | / | 124 | 200 | 21.008 | 28.555 | 30.971 |
| a reset: the session ends and a new one starts | / | 124 | 15 | 12.060 | 13.290 | 13.563 |
| the first preview after a reset | / | 124 | 15 | 66.739 | 70.886 | 81.217 |
| the same page from serve: an unchanged GET | / | 124 | 2000 | 0.394 | 0.457 | 0.889 |
| the same page from serve: a save on the disk and the GET | / | 124 | 200 | 22.798 | 30.065 | 125.497 |

resident memory
| measurement | page | lines | samples | median MiB | p95 MiB | highest MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the server of a session after its first preview | / | 124 | 15 | 33.461 | 33.523 | 33.539 |
| the analysis process of a session after its first preview | / | 124 | 15 | 97.543 | 97.652 | 97.664 |
| both processes of a session after its first preview | / | 124 | 15 | 131.047 | 131.109 | 131.180 |
| both processes of a session after 200 saves | / | 124 | 1 | 148.426 | 148.426 | 148.426 |
| the playground itself with 15 sessions | / | 124 | 1 | 29.629 | 29.629 | 29.629 |

playground-2.txt
machine: AMD Ryzen 9 3950X 16-Core Processor, 32 logical processors, 61 GiB, Linux 7.0.0-48-generic, x86_64
measured: target/release/rusterpret of the checkout at commit 55c3be9039ae198fd3be57c63c77ca972e15eea2
a playground for 15 sessions without a border between them: every session is a process of the user of the playground, its folder is on the disk
15 sessions are started one after another and stay; one of them is then asked 2000 times and saved 200 times, each save a new label of the button; then every session is reset
every request opens a new connection and is timed until the last byte of the answer; every answer is checked for the label it has to show and for whether it was prepared by this request
median: the sorted sample at index n // 2; p95: the sorted sample at index round(0.95 x (n - 1))

times
| measurement | page | lines | samples | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the start of a session | / | 124 | 15 | 9.041 | 10.053 | 13.350 |
| the first preview of a session | / | 124 | 15 | 65.278 | 68.314 | 68.994 |
| an unchanged preview | / | 124 | 2000 | 0.513 | 0.689 | 1.265 |
| a save until the preview shows it | / | 124 | 200 | 20.999 | 27.939 | 31.195 |
| a reset: the session ends and a new one starts | / | 124 | 15 | 11.945 | 12.845 | 13.114 |
| the first preview after a reset | / | 124 | 15 | 65.927 | 68.786 | 69.443 |
| the same page from serve: an unchanged GET | / | 124 | 2000 | 0.390 | 0.454 | 1.045 |
| the same page from serve: a save on the disk and the GET | / | 124 | 200 | 22.809 | 32.041 | 34.504 |

resident memory
| measurement | page | lines | samples | median MiB | p95 MiB | highest MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the server of a session after its first preview | / | 124 | 15 | 33.457 | 33.527 | 33.527 |
| the analysis process of a session after its first preview | / | 124 | 15 | 97.516 | 97.656 | 97.680 |
| both processes of a session after its first preview | / | 124 | 15 | 130.969 | 131.125 | 131.188 |
| both processes of a session after 200 saves | / | 124 | 1 | 148.312 | 148.312 | 148.312 |
| the playground itself with 15 sessions | / | 124 | 1 | 29.641 | 29.641 | 29.641 |

playground-3.txt
machine: AMD Ryzen 9 3950X 16-Core Processor, 32 logical processors, 61 GiB, Linux 7.0.0-48-generic, x86_64
measured: target/release/rusterpret of the checkout at commit 55c3be9039ae198fd3be57c63c77ca972e15eea2
a playground for 15 sessions without a border between them: every session is a process of the user of the playground, its folder is on the disk
15 sessions are started one after another and stay; one of them is then asked 2000 times and saved 200 times, each save a new label of the button; then every session is reset
every request opens a new connection and is timed until the last byte of the answer; every answer is checked for the label it has to show and for whether it was prepared by this request
median: the sorted sample at index n // 2; p95: the sorted sample at index round(0.95 x (n - 1))

times
| measurement | page | lines | samples | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the start of a session | / | 124 | 15 | 8.928 | 9.759 | 9.925 |
| the first preview of a session | / | 124 | 15 | 66.825 | 76.277 | 81.688 |
| an unchanged preview | / | 124 | 2000 | 0.508 | 0.638 | 1.243 |
| a save until the preview shows it | / | 124 | 200 | 20.659 | 26.130 | 30.110 |
| a reset: the session ends and a new one starts | / | 124 | 15 | 11.975 | 12.646 | 13.537 |
| the first preview after a reset | / | 124 | 15 | 65.103 | 79.574 | 81.484 |
| the same page from serve: an unchanged GET | / | 124 | 2000 | 0.386 | 0.454 | 0.804 |
| the same page from serve: a save on the disk and the GET | / | 124 | 200 | 22.779 | 30.989 | 34.352 |

resident memory
| measurement | page | lines | samples | median MiB | p95 MiB | highest MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the server of a session after its first preview | / | 124 | 15 | 33.457 | 33.527 | 33.555 |
| the analysis process of a session after its first preview | / | 124 | 15 | 97.531 | 97.645 | 97.703 |
| both processes of a session after its first preview | / | 124 | 15 | 130.969 | 131.129 | 131.176 |
| both processes of a session after 200 saves | / | 124 | 1 | 148.383 | 148.383 | 148.383 |
| the playground itself with 15 sessions | / | 124 | 1 | 29.594 | 29.594 | 29.594 |
