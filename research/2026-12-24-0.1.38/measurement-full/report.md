waits for a quiet machine (34 waits, threshold 0.90)
| waits | threshold reached | not reached | waited in all s | longest wait s |
| ---: | ---: | ---: | ---: | ---: |
| 34 | 34 | 0 | 1045 | 135 |

the older program against this one, libraries dropped (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.329 to 7.532 | 7.885 to 11.029 | 7.033 to 7.534 | 8.212 to 10.548 | 8.478 to 11.411 |
| first request of a fresh process (includes first preparation) | 20 | 37.635 to 37.808 | 50.510 to 56.503 | 37.178 to 44.109 | 51.383 to 60.904 | 980.844 to 995.497 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.176 to 0.187 | 0.232 to 0.245 | 0.170 to 0.198 | 0.220 to 0.254 | 0.368 to 0.382 |
| request after an edit, 7-line program | 300 | 6.171 to 6.256 | 7.843 to 9.345 | 6.227 to 6.358 | 9.396 to 9.657 | 17.434 to 33.946 |
| request after an edit, 59-line program | 300 | 7.803 to 7.954 | 9.885 to 11.166 | 7.964 to 7.976 | 11.416 to 11.576 | 35.188 to 40.029 |
| request after an edit, type error (diagnostic) | 300 | 10.446 to 10.585 | 11.508 to 14.637 | 10.412 to 10.612 | 11.478 to 14.798 | 23.153 to 49.690 |
| request fib(27) interpreted | 30 | 30.852 to 33.396 | 32.373 to 38.930 | 31.188 to 31.475 | 32.391 to 33.357 | 32.465 to 42.632 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.644 to 0.673 | 0.649 to 0.682 | 0.632 to 0.640 | 0.641 to 0.653 | 0.649 to 0.670 |
| request stopped by the step limit (100,000,000 steps) | 10 | 479.547 to 510.676 | 488.802 to 532.450 | 478.779 to 479.909 | 486.494 to 495.580 | 486.494 to 495.580 |
| request after an edit, 196-line program | 300 | 35.674 to 35.928 | 45.602 to 47.815 | 35.700 to 35.996 | 46.077 to 48.457 | 52.265 to 55.644 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.748 to 25.040 | 33.849 to 34.213 | 24.873 to 25.100 | 32.985 to 35.054 | 37.929 to 41.392 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 77.940 to 78.142 | 78.890 to 79.084 | 78.014 to 78.185 | 78.903 to 79.126 | 93.273 to 112.311 |
| form for a case that is stored already: lock and read | 300 | 0.433 to 0.439 | 0.756 to 0.781 | 0.408 to 0.435 | 0.616 to 0.754 | 1.040 to 1.249 |
| list read from the store (examples/ablage) | 300 | 0.372 to 0.377 | 0.399 to 0.426 | 0.377 to 0.396 | 0.435 to 0.505 | 0.630 to 0.733 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.157 to 0.205 | 0.159 to 0.210 | 0.186 to 0.232 | 0.03 to 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.439 to 0.449 | 0.447 to 0.497 | 0.491 to 0.763 | 1.83 to 1.93 |
| shapes.rs | 169 | 26525 | 26525 | 0.362 to 0.372 | 0.372 to 0.394 | 0.427 to 0.588 | 1.61 to 1.68 |
| collections.rs | 127 | 130905 | 130905 | 1.014 to 1.033 | 1.010 to 1.028 | 1.057 to 1.174 | 5.22 to 5.43 |
| abstractions.rs | 196 | 25672 | 25672 | 0.373 to 0.379 | 0.380 to 0.384 | 0.453 to 0.634 | 1.32 to 1.40 |
| system.rs | 101 | 39771 to 39897 | 39743 to 39915 | 0.476 to 0.485 | 0.488 to 0.524 | 0.564 to 0.589 | 1.24 to 1.30 |
| waiting.rs | 49 | 4980 | 4980 | 0.247 to 0.265 | 0.222 to 0.270 | 0.325 to 0.367 | 0.32 to 0.33 |
| details.rs | 212 | 83337 | 83337 | 0.815 to 0.839 | 0.805 to 0.828 | 0.848 to 0.984 | 4.52 to 4.73 |
| math.rs | 189 | 392548 | 392548 | 3.074 to 3.187 | 3.173 to 3.293 | 3.359 to 4.475 | 24.30 to 27.58 |
| integers.rs | 214 | 1148961 | 1148961 | 8.347 to 8.811 | 8.459 to 8.598 | 9.586 to 9.866 | 83.75 to 87.54 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.332 to 0.382 | 0.336 to 0.383 | 0.433 to 0.570 | 0.48 to 0.51 |

this program: library dropped against written (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.033 to 7.534 | 8.212 to 10.548 | 6.929 to 7.436 | 7.904 to 10.070 | 8.627 to 10.324 |
| first request of a fresh process (includes first preparation) | 20 | 37.178 to 44.109 | 51.383 to 60.904 | 34.195 to 41.732 | 46.930 to 60.827 | 119.286 to 121.570 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.170 to 0.198 | 0.220 to 0.254 | 0.157 to 0.184 | 0.215 to 0.232 | 0.378 to 0.454 |
| request after an edit, 7-line program | 300 | 6.227 to 6.358 | 9.396 to 9.657 | 5.509 to 5.599 | 7.295 to 8.545 | 8.937 to 35.370 |
| request after an edit, 59-line program | 300 | 7.964 to 7.976 | 11.416 to 11.576 | 7.161 to 7.319 | 8.227 to 8.324 | 11.230 to 11.395 |
| request after an edit, type error (diagnostic) | 300 | 10.412 to 10.612 | 11.478 to 14.798 | 8.875 to 9.009 | 9.776 to 13.815 | 26.581 to 152.703 |
| request fib(27) interpreted | 30 | 31.188 to 31.475 | 32.391 to 33.357 | 30.966 to 31.365 | 32.398 to 32.732 | 32.584 to 32.787 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.632 to 0.640 | 0.641 to 0.653 | 0.636 to 0.669 | 0.643 to 0.680 | 0.652 to 1.184 |
| request stopped by the step limit (100,000,000 steps) | 10 | 478.779 to 479.909 | 486.494 to 495.580 | 466.784 to 475.803 | 488.233 to 508.164 | 488.233 to 508.164 |
| request after an edit, 196-line program | 300 | 35.700 to 35.996 | 46.077 to 48.457 | 33.008 to 33.323 | 39.917 to 43.607 | 46.646 to 51.870 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.873 to 25.100 | 32.985 to 35.054 | 22.468 to 22.490 | 30.667 to 31.353 | 34.794 to 286.974 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 78.014 to 78.185 | 78.903 to 79.126 | 78.181 to 78.204 | 79.175 to 79.326 | 99.707 to 1035.533 |
| form for a case that is stored already: lock and read | 300 | 0.408 to 0.435 | 0.616 to 0.754 | 0.416 to 0.457 | 0.709 to 0.807 | 1.167 to 1.230 |
| list read from the store (examples/ablage) | 300 | 0.377 to 0.396 | 0.435 to 0.505 | 0.386 to 0.438 | 0.426 to 0.498 | 0.700 to 0.851 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.159 to 0.210 | 0.147 to 0.182 | 0.172 to 0.211 | 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.447 to 0.497 | 0.445 to 0.451 | 0.492 to 0.567 | 1.82 to 1.91 |
| shapes.rs | 169 | 26525 | 26525 | 0.372 to 0.394 | 0.365 to 0.366 | 0.397 to 0.609 | 1.59 to 1.73 |
| collections.rs | 127 | 130905 | 130905 | 1.010 to 1.028 | 1.019 to 1.057 | 1.121 to 1.202 | 5.20 to 5.44 |
| abstractions.rs | 196 | 25672 | 25672 | 0.380 to 0.384 | 0.380 to 0.480 | 0.433 to 0.530 | 1.34 to 1.36 |
| system.rs | 101 | 39743 to 39915 | 39745 to 39947 | 0.488 to 0.524 | 0.462 to 0.484 | 0.522 to 0.556 | 1.26 to 1.32 |
| waiting.rs | 49 | 4980 | 4980 | 0.222 to 0.270 | 0.248 to 0.267 | 0.315 to 0.348 | 0.32 to 0.34 |
| details.rs | 212 | 83337 | 83337 | 0.805 to 0.828 | 0.803 to 0.843 | 0.893 to 1.283 | 4.52 to 4.75 |
| math.rs | 189 | 392548 | 392548 | 3.173 to 3.293 | 3.243 to 3.269 | 4.180 to 4.444 | 25.60 to 25.86 |
| integers.rs | 214 | 1148961 | 1148961 | 8.459 to 8.598 | 8.502 to 8.579 | 9.576 to 9.840 | 83.52 to 85.68 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.336 to 0.383 | 0.323 to 0.348 | 0.355 to 0.549 | 0.47 to 0.48 |

this program: library dropped against dropped and read (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.033 to 7.534 | 8.212 to 10.548 | 6.950 to 7.290 | 8.072 to 10.133 | 10.774 to 12.698 |
| first request of a fresh process (includes first preparation) | 20 | 37.178 to 44.109 | 51.383 to 60.904 | 34.568 to 37.488 | 43.497 to 46.925 | 44.795 to 57.876 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.170 to 0.198 | 0.220 to 0.254 | 0.163 to 0.176 | 0.219 to 0.243 | 0.441 to 0.517 |
| request after an edit, 7-line program | 300 | 6.227 to 6.358 | 9.396 to 9.657 | 5.607 to 5.713 | 7.850 to 8.624 | 34.951 to 50.616 |
| request after an edit, 59-line program | 300 | 7.964 to 7.976 | 11.416 to 11.576 | 7.264 to 7.340 | 7.876 to 8.101 | 11.056 to 11.400 |
| request after an edit, type error (diagnostic) | 300 | 10.412 to 10.612 | 11.478 to 14.798 | 8.930 to 9.087 | 9.379 to 11.123 | 30.998 to 35.192 |
| request fib(27) interpreted | 30 | 31.188 to 31.475 | 32.391 to 33.357 | 31.154 to 31.489 | 32.517 to 35.561 | 32.577 to 42.099 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.632 to 0.640 | 0.641 to 0.653 | 0.665 to 0.704 | 0.669 to 0.715 | 0.680 to 0.877 |
| request stopped by the step limit (100,000,000 steps) | 10 | 478.779 to 479.909 | 486.494 to 495.580 | 476.207 to 482.175 | 486.883 to 489.950 | 486.883 to 489.950 |
| request after an edit, 196-line program | 300 | 35.700 to 35.996 | 46.077 to 48.457 | 33.142 to 33.293 | 41.893 to 45.266 | 51.317 to 52.522 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.873 to 25.100 | 32.985 to 35.054 | 22.410 to 22.713 | 29.530 to 31.212 | 33.097 to 34.713 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 78.014 to 78.185 | 78.903 to 79.126 | 78.045 to 78.098 | 78.993 to 79.053 | 111.420 to 112.477 |
| form for a case that is stored already: lock and read | 300 | 0.408 to 0.435 | 0.616 to 0.754 | 0.409 to 0.448 | 0.555 to 0.719 | 1.236 to 1.276 |
| list read from the store (examples/ablage) | 300 | 0.377 to 0.396 | 0.435 to 0.505 | 0.391 to 0.423 | 0.419 to 0.444 | 0.481 to 0.734 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.159 to 0.210 | 0.148 to 0.183 | 0.171 to 0.232 | 0.03 to 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.447 to 0.497 | 0.445 to 0.449 | 0.508 to 0.521 | 1.79 to 1.92 |
| shapes.rs | 169 | 26525 | 26525 | 0.372 to 0.394 | 0.363 to 0.453 | 0.479 to 0.599 | 1.60 to 1.65 |
| collections.rs | 127 | 130905 | 130905 | 1.010 to 1.028 | 1.027 to 1.093 | 1.111 to 1.163 | 5.30 to 5.47 |
| abstractions.rs | 196 | 25672 | 25672 | 0.380 to 0.384 | 0.375 to 0.420 | 0.451 to 0.635 | 1.27 to 1.40 |
| system.rs | 101 | 39743 to 39915 | 39692 to 39838 | 0.488 to 0.524 | 0.480 to 0.521 | 0.551 to 0.579 | 1.22 to 1.32 |
| waiting.rs | 49 | 4980 | 4980 | 0.222 to 0.270 | 0.217 to 0.270 | 0.323 to 0.329 | 0.30 to 0.32 |
| details.rs | 212 | 83337 | 83337 | 0.805 to 0.828 | 0.795 to 0.844 | 0.899 to 0.994 | 4.39 to 4.73 |
| math.rs | 189 | 392548 | 392548 | 3.173 to 3.293 | 3.206 to 3.217 | 3.345 to 4.315 | 25.31 to 25.32 |
| integers.rs | 214 | 1148961 | 1148961 | 8.459 to 8.598 | 8.395 to 8.632 | 9.544 to 9.962 | 81.21 to 86.59 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.336 to 0.383 | 0.317 to 0.359 | 0.369 to 0.583 | 0.46 to 0.51 |

the older program: library dropped against written (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.329 to 7.532 | 7.885 to 11.029 | 6.891 to 7.127 | 7.331 to 9.630 | 7.510 to 11.408 |
| first request of a fresh process (includes first preparation) | 20 | 37.635 to 37.808 | 50.510 to 56.503 | 34.436 to 41.104 | 44.474 to 48.728 | 117.530 to 122.199 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.176 to 0.187 | 0.232 to 0.245 | 0.165 to 0.178 | 0.210 to 0.228 | 0.389 to 0.437 |
| request after an edit, 7-line program | 300 | 6.171 to 6.256 | 7.843 to 9.345 | 5.524 to 5.606 | 7.475 to 8.211 | 15.414 to 41.538 |
| request after an edit, 59-line program | 300 | 7.803 to 7.954 | 9.885 to 11.166 | 7.132 to 7.223 | 7.679 to 9.665 | 11.212 to 34.065 |
| request after an edit, type error (diagnostic) | 300 | 10.446 to 10.585 | 11.508 to 14.637 | 8.784 to 8.968 | 10.054 to 12.685 | 14.532 to 385.432 |
| request fib(27) interpreted | 30 | 30.852 to 33.396 | 32.373 to 38.930 | 31.540 to 31.675 | 32.424 to 40.747 | 32.732 to 41.855 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.644 to 0.673 | 0.649 to 0.682 | 0.646 to 0.672 | 0.654 to 0.677 | 0.687 to 0.703 |
| request stopped by the step limit (100,000,000 steps) | 10 | 479.547 to 510.676 | 488.802 to 532.450 | 475.491 to 482.657 | 494.927 to 507.598 | 494.927 to 507.598 |
| request after an edit, 196-line program | 300 | 35.674 to 35.928 | 45.602 to 47.815 | 33.057 to 33.352 | 43.757 to 46.209 | 52.151 to 54.024 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.748 to 25.040 | 33.849 to 34.213 | 22.238 to 22.450 | 30.554 to 32.184 | 33.564 to 419.894 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 77.940 to 78.142 | 78.890 to 79.084 | 78.098 to 78.154 | 78.995 to 79.184 | 89.704 to 1324.113 |
| form for a case that is stored already: lock and read | 300 | 0.433 to 0.439 | 0.756 to 0.781 | 0.403 to 0.443 | 0.562 to 0.789 | 1.171 to 1.278 |
| list read from the store (examples/ablage) | 300 | 0.372 to 0.377 | 0.399 to 0.426 | 0.385 to 0.423 | 0.426 to 0.466 | 0.678 to 0.720 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.157 to 0.205 | 0.148 to 0.195 | 0.167 to 0.243 | 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.439 to 0.449 | 0.424 to 0.488 | 0.502 to 0.533 | 1.89 to 1.91 |
| shapes.rs | 169 | 26525 | 26525 | 0.362 to 0.372 | 0.346 to 0.398 | 0.485 to 0.612 | 1.65 to 1.67 |
| collections.rs | 127 | 130905 | 130905 | 1.014 to 1.033 | 0.989 to 1.067 | 1.140 to 1.177 | 5.11 to 5.49 |
| abstractions.rs | 196 | 25672 | 25672 | 0.373 to 0.379 | 0.373 to 0.391 | 0.466 to 0.623 | 1.28 to 1.38 |
| system.rs | 101 | 39771 to 39897 | 39834 to 39979 | 0.476 to 0.485 | 0.474 to 0.499 | 0.522 to 0.568 | 1.29 to 1.31 |
| waiting.rs | 49 | 4980 | 4980 | 0.247 to 0.265 | 0.219 to 0.234 | 0.250 to 0.329 | 0.31 to 0.32 |
| details.rs | 212 | 83337 | 83337 | 0.815 to 0.839 | 0.784 to 0.826 | 0.907 to 0.983 | 4.43 to 4.66 |
| math.rs | 189 | 392548 | 392548 | 3.074 to 3.187 | 3.087 to 3.127 | 3.746 to 4.185 | 23.64 to 25.15 |
| integers.rs | 214 | 1148961 | 1148961 | 8.347 to 8.811 | 8.181 to 8.780 | 9.245 to 9.928 | 81.05 to 86.14 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.332 to 0.382 | 0.329 to 0.346 | 0.408 to 0.423 | 0.47 to 0.49 |

endurance (3 runs)
| measurement | samples | lowest | median | p95 | highest |
| --- | ---: | ---: | ---: | ---: | ---: |
| first preparation of a fresh analysis process, 196-line program | 20 | 77.330 to 79.126 | 88.546 to 96.389 | 112.785 to 116.264 | 946.867 to 978.918 |
| preparation, one client, quiet machine | 300 | 33.161 to 33.193 | 35.255 to 35.476 | 44.091 to 48.270 | 53.522 to 56.731 |
| preparation, four clients on four pages, quiet machine | 1200 | 29.771 to 30.572 | 35.684 to 35.725 | 43.716 to 45.893 | 52.158 to 54.241 |
| preparation, one client, every processor busy | 300 | 70.980 to 77.028 | 100.818 to 101.662 | 111.140 to 111.413 | 122.311 to 125.458 |
| preparation, four clients on four pages, every processor busy | 1200 | 54.549 to 55.738 | 98.369 to 98.940 | 110.024 to 110.862 | 125.111 to 134.320 |

| preparations and clients | server MiB | each analysis process MiB | sum MiB | anonymous MiB |
| --- | ---: | --- | ---: | ---: |
| 0 preparations, 1 clients | 29.5 to 29.6 | 31.3 to 31.4 | 60.8 to 61.0 | 12.8 |
| 1 preparations, 1 clients | 33.4 to 33.5 | 100.8 to 100.9 | 134.2 to 134.4 | 38.6 |
| 1001 preparations, 1 clients | 34.8 to 34.9 | 122.8 to 124.3 | 157.6 to 159.1 | 61.8 to 63.2 |
| 2001 preparations, 1 clients | 34.9 to 35.1 | 123.0 to 124.4 | 157.9 to 159.4 | 62.2 to 63.5 |
| 3001 preparations, 1 clients | 35.1 to 35.2 | 123.2 to 124.4 | 158.3 to 159.6 | 62.5 to 63.6 |
| 4001 preparations, 1 clients | 35.1 to 35.2 | 123.2 to 124.4 | 158.3 to 159.6 | 62.5 to 63.6 |
| 5001 preparations, 1 clients | 35.1 to 35.2 | 123.3 to 124.4 | 158.4 to 159.6 | 62.6 to 63.6 |
| 0 preparations, 4 clients | 29.5 to 29.7 | 31.4 to 31.5 | 60.9 to 61.2 | 12.8 |
| 4 preparations, 4 clients | 45.0 | 99.3 to 100.9 | 444.9 to 448.2 | 142.8 to 143.0 |
| 4004 preparations, 4 clients | 49.8 to 51.8 | 122.5 to 142.8 | 580.3 to 619.6 | 276.2 to 313.2 |
| 8004 preparations, 4 clients | 51.7 to 54.7 | 122.9 to 162.6 | 604.9 to 643.1 | 299.1 to 336.7 |
| 12004 preparations, 4 clients | 51.7 to 52.3 | 131.1 to 162.6 | 619.7 to 641.7 | 316.6 to 335.2 |
| 16004 preparations, 4 clients | 50.7 to 53.4 | 141.8 to 162.6 | 624.4 to 644.3 | 318.6 to 337.7 |
| 20004 preparations, 4 clients | 52.6 to 55.2 | 140.8 to 162.6 | 626.2 to 646.1 | 320.4 to 339.5 |

pause.txt
| program | pause before the first request, s | starts | lowest ms | median ms | highest ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| older | 0.0 | 15 | 33.9 | 36.2 | 53.5 |
| older | 0.2 | 15 | 24.0 | 24.5 | 27.1 |
| older | 0.5 | 15 | 23.8 | 24.5 | 38.6 |
| older | 1.0 | 15 | 23.7 | 24.6 | 25.7 |
| newer | 0.0 | 15 | 33.6 | 36.5 | 39.8 |
| newer | 0.2 | 15 | 23.5 | 24.6 | 39.3 |
| newer | 0.5 | 15 | 23.7 | 24.2 | 39.5 |
| newer | 1.0 | 15 | 23.5 | 24.6 | 41.7 |

pages-older.txt
| pass | pages prepared | analysis processes | anonymous MiB of each analysis process | anonymous MiB of the server |
| ---: | ---: | ---: | --- | ---: |
| 1 | 1 | 1 | 27.1 | 7.4 |
| 1 | 2 | 1 | 34.1 | 8.0 |
| 1 | 3 | 1 | 51.9 | 10.2 |
| 1 | 4 | 1 | 57.5 | 11.1 |
| 1 | 5 | 1 | 63.8 | 12.3 |
| 1 | 6 | 1 | 65.7 | 12.5 |
| 1 | 7 | 1 | 74.5 | 14.8 |
| 1 | 8 | 1 | 77.1 | 16.4 |
| 1 | 9 | 1 | 89.2 | 20.3 |
| 1 | 10 | 1 | 90.5 | 20.8 |
| 1 | 11 | 1 | 92.5 | 21.2 |
| 1 | 12 | 1 | 97.4 | 23.0 |
| 1 | 13 | 1 | 99.2 | 23.9 |
| 1 | 14 | 1 | 102.4 | 25.1 |
| 1 | 15 | 1 | 104.0 | 25.3 |
| 1 | 16 | 1 | 110.9 | 27.6 |
| 1 | 17 | 1 | 113.0 | 29.1 |
| 1 | 18 | 1 | 124.4 | 33.3 |
| 1 | 19 | 1 | 124.4 | 33.9 |
| 1 | 20 | 1 | 124.6 | 34.3 |
| 1 | 21 | 1 | 124.7 | 36.0 |
| 1 | 22 | 1 | 124.7 | 36.9 |
| 1 | 23 | 1 | 124.8 | 38.2 |
| 1 | 24 | 1 | 124.8 | 38.3 |
| 2 | 1 | 1 | 124.8 | 39.1 |
| 2 | 2 | 1 | 124.8 | 39.1 |
| 2 | 3 | 1 | 124.9 | 40.1 |
| 2 | 4 | 1 | 125.0 | 40.2 |
| 2 | 5 | 1 | 125.0 | 40.2 |
| 2 | 6 | 1 | 125.0 | 40.2 |
| 2 | 7 | 1 | 126.1 | 40.7 |
| 2 | 8 | 1 | 126.1 | 40.7 |
| 2 | 9 | 1 | 126.8 | 42.6 |
| 2 | 10 | 1 | 126.8 | 42.6 |
| 2 | 11 | 1 | 126.8 | 42.6 |
| 2 | 12 | 1 | 126.9 | 42.6 |
| 2 | 13 | 1 | 126.9 | 42.6 |
| 2 | 14 | 1 | 126.9 | 42.6 |
| 2 | 15 | 1 | 126.9 | 42.6 |
| 2 | 16 | 1 | 127.0 | 42.7 |
| 2 | 17 | 1 | 127.0 | 42.7 |
| 2 | 18 | 1 | 129.1 | 43.0 |
| 2 | 19 | 1 | 129.1 | 43.0 |
| 2 | 20 | 1 | 129.1 | 43.0 |
| 2 | 21 | 1 | 129.1 | 43.0 |
| 2 | 22 | 1 | 129.1 | 43.0 |
| 2 | 23 | 1 | 129.1 | 43.0 |
| 2 | 24 | 1 | 129.1 | 43.0 |
| 3 | 1 | 1 | 129.1 | 43.1 |
| 3 | 2 | 1 | 129.1 | 43.1 |
| 3 | 3 | 1 | 129.1 | 43.1 |
| 3 | 4 | 1 | 129.1 | 43.1 |
| 3 | 5 | 1 | 129.1 | 43.1 |
| 3 | 6 | 1 | 129.2 | 43.1 |
| 3 | 7 | 1 | 129.2 | 43.1 |
| 3 | 8 | 1 | 129.2 | 43.1 |
| 3 | 9 | 1 | 129.9 | 43.4 |
| 3 | 10 | 1 | 129.9 | 43.4 |
| 3 | 11 | 1 | 129.9 | 43.4 |
| 3 | 12 | 1 | 129.9 | 43.4 |
| 3 | 13 | 1 | 129.9 | 43.4 |
| 3 | 14 | 1 | 129.9 | 43.4 |
| 3 | 15 | 1 | 129.9 | 43.4 |
| 3 | 16 | 1 | 130.1 | 43.4 |
| 3 | 17 | 1 | 130.1 | 43.4 |
| 3 | 18 | 1 | 130.7 | 43.5 |
| 3 | 19 | 1 | 130.7 | 43.5 |
| 3 | 20 | 1 | 130.7 | 43.5 |
| 3 | 21 | 1 | 130.7 | 43.5 |
| 3 | 22 | 1 | 130.7 | 43.5 |
| 3 | 23 | 1 | 130.7 | 43.5 |
| 3 | 24 | 1 | 130.7 | 43.5 |

pages.txt
| pass | pages prepared | analysis processes | anonymous MiB of each analysis process | anonymous MiB of the server |
| ---: | ---: | ---: | --- | ---: |
| 1 | 1 | 1 | 27.1 | 7.4 |
| 1 | 2 | 1 | 34.1 | 8.0 |
| 1 | 3 | 1 | 52.4 | 10.2 |
| 1 | 4 | 1 | 58.3 | 11.1 |
| 1 | 5 | 1 | 63.7 | 12.3 |
| 1 | 6 | 1 | 65.6 | 12.5 |
| 1 | 7 | 1 | 72.8 | 14.8 |
| 1 | 8 | 1 | 75.8 | 16.4 |
| 1 | 9 | 1 | 89.8 | 20.3 |
| 1 | 10 | 1 | 91.0 | 20.8 |
| 1 | 11 | 1 | 93.1 | 21.2 |
| 1 | 12 | 1 | 98.3 | 23.0 |
| 1 | 13 | 1 | 100.2 | 23.9 |
| 1 | 14 | 1 | 103.3 | 25.1 |
| 1 | 15 | 1 | 104.9 | 25.3 |
| 1 | 16 | 1 | 111.6 | 27.6 |
| 1 | 17 | 1 | 113.6 | 29.2 |
| 1 | 18 | 1 | 124.8 | 33.3 |
| 1 | 19 | 1 | 125.0 | 33.9 |
| 1 | 20 | 1 | 125.0 | 34.3 |
| 1 | 21 | 1 | 125.1 | 36.0 |
| 1 | 22 | 1 | 125.1 | 36.9 |
| 1 | 23 | 1 | 125.2 | 38.2 |
| 1 | 24 | 1 | 125.2 | 38.3 |
| 2 | 1 | 1 | 125.2 | 39.1 |
| 2 | 2 | 1 | 125.2 | 39.1 |
| 2 | 3 | 1 | 125.3 | 40.1 |
| 2 | 4 | 1 | 125.4 | 40.2 |
| 2 | 5 | 1 | 125.4 | 40.2 |
| 2 | 6 | 1 | 125.5 | 40.2 |
| 2 | 7 | 1 | 126.1 | 40.7 |
| 2 | 8 | 1 | 126.2 | 40.7 |
| 2 | 9 | 1 | 129.5 | 42.6 |
| 2 | 10 | 1 | 129.5 | 42.6 |
| 2 | 11 | 1 | 129.5 | 42.6 |
| 2 | 12 | 1 | 129.6 | 42.6 |
| 2 | 13 | 1 | 129.6 | 42.6 |
| 2 | 14 | 1 | 129.7 | 42.6 |
| 2 | 15 | 1 | 129.7 | 42.6 |
| 2 | 16 | 1 | 129.7 | 42.7 |
| 2 | 17 | 1 | 129.7 | 42.7 |
| 2 | 18 | 1 | 129.9 | 43.0 |
| 2 | 19 | 1 | 129.9 | 43.0 |
| 2 | 20 | 1 | 129.9 | 43.0 |
| 2 | 21 | 1 | 130.0 | 43.0 |
| 2 | 22 | 1 | 130.0 | 43.0 |
| 2 | 23 | 1 | 130.0 | 43.0 |
| 2 | 24 | 1 | 130.0 | 43.0 |
| 3 | 1 | 1 | 130.0 | 43.1 |
| 3 | 2 | 1 | 130.0 | 43.1 |
| 3 | 3 | 1 | 130.0 | 43.1 |
| 3 | 4 | 1 | 130.0 | 43.1 |
| 3 | 5 | 1 | 130.0 | 43.1 |
| 3 | 6 | 1 | 130.0 | 43.1 |
| 3 | 7 | 1 | 130.4 | 43.1 |
| 3 | 8 | 1 | 130.4 | 43.1 |
| 3 | 9 | 1 | 130.8 | 43.4 |
| 3 | 10 | 1 | 130.8 | 43.4 |
| 3 | 11 | 1 | 130.8 | 43.4 |
| 3 | 12 | 1 | 130.8 | 43.4 |
| 3 | 13 | 1 | 130.8 | 43.4 |
| 3 | 14 | 1 | 130.8 | 43.4 |
| 3 | 15 | 1 | 130.8 | 43.4 |
| 3 | 16 | 1 | 130.9 | 43.4 |
| 3 | 17 | 1 | 130.9 | 43.4 |
| 3 | 18 | 1 | 131.0 | 43.5 |
| 3 | 19 | 1 | 131.0 | 43.5 |
| 3 | 20 | 1 | 131.0 | 43.5 |
| 3 | 21 | 1 | 131.3 | 43.5 |
| 3 | 22 | 1 | 131.3 | 43.5 |
| 3 | 23 | 1 | 131.3 | 43.5 |
| 3 | 24 | 1 | 131.3 | 43.5 |

long-older.txt
| preparations | seconds | server MiB | each analysis process MiB | sum MiB | anonymous MiB of each analysis process | anonymous sum MiB |
| ---: | ---: | ---: | --- | ---: | --- | ---: |
| 4000 | 37 | 52.9 | 123.0 / 141.7 / 122.9 / 122.6 | 563.0 | 53.1 / 72.3 / 52.8 / 52.8 | 258.0 |
| 8000 | 74 | 50.3 | 123.5 / 141.7 / 123.1 / 142.2 | 580.9 | 53.5 / 72.3 / 53.1 / 72.4 | 275.9 |
| 12000 | 112 | 53.2 | 143.1 / 142.2 / 123.2 / 141.8 | 603.5 | 73.2 / 72.8 / 53.1 / 72.0 | 298.3 |
| 16000 | 149 | 54.0 | 143.1 / 142.3 / 142.8 / 142.3 | 624.5 | 73.1 / 72.8 / 72.8 / 72.5 | 319.3 |
| 20000 | 186 | 51.4 | 143.2 / 142.3 / 129.9 / 142.2 | 609.0 | 73.2 / 72.8 / 59.8 / 72.4 | 303.8 |

long.txt
| preparations | seconds | server MiB | each analysis process MiB | sum MiB | anonymous MiB of each analysis process | anonymous sum MiB |
| ---: | ---: | ---: | --- | ---: | --- | ---: |
| 4000 | 37 | 53.7 | 142.3 / 142.3 / 142.2 / 161.2 | 641.7 | 72.3 / 72.7 / 72.8 / 91.8 | 337.6 |
| 8000 | 74 | 53.9 | 142.3 / 142.7 / 142.3 / 161.4 | 642.6 | 72.4 / 73.1 / 72.9 / 92.0 | 338.4 |
| 12000 | 111 | 52.3 | 142.4 / 136.5 / 143.3 / 161.4 | 635.9 | 72.4 / 66.9 / 73.9 / 92.0 | 331.7 |
| 16000 | 148 | 53.3 | 142.4 / 152.8 / 143.4 / 161.4 | 653.2 | 72.4 / 83.2 / 73.9 / 92.0 | 349.1 |
| 20000 | 185 | 49.3 | 142.8 / 152.8 / 143.4 / 161.5 | 649.7 | 72.8 / 83.2 / 73.9 / 92.1 | 345.5 |
| 24000 | 221 | 52.3 | 142.8 / 156.2 / 143.4 / 161.5 | 656.1 | 72.8 / 86.6 / 73.9 / 92.1 | 351.9 |
| 28000 | 258 | 51.4 | 142.8 / 154.1 / 143.4 / 161.5 | 653.2 | 72.8 / 84.4 / 73.9 / 92.1 | 348.9 |
| 32000 | 295 | 53.1 | 143.1 / 150.1 / 143.4 / 161.5 | 651.0 | 73.1 / 80.4 / 73.9 / 92.1 | 346.8 |
| 36000 | 332 | 51.5 | 143.1 / 152.9 / 143.4 / 161.7 | 652.5 | 73.1 / 83.2 / 73.9 / 92.2 | 348.2 |
| 40000 | 369 | 51.5 | 143.1 / 155.9 / 143.4 / 161.9 | 655.8 | 73.1 / 86.3 / 73.9 / 92.5 | 351.5 |
| 44000 | 406 | 51.6 | 143.1 / 162.3 / 143.4 / 161.9 | 662.2 | 73.1 / 92.6 / 73.9 / 92.5 | 357.9 |
| 48000 | 443 | 52.4 | 143.1 / 150.1 / 143.4 / 161.9 | 650.9 | 73.1 / 80.5 / 73.9 / 92.5 | 346.6 |
| 52000 | 480 | 51.7 | 143.1 / 150.1 / 143.4 / 161.9 | 650.2 | 73.1 / 80.5 / 73.9 / 92.5 | 345.9 |
| 56000 | 518 | 52.3 | 143.1 / 150.1 / 143.4 / 161.9 | 650.8 | 73.1 / 80.5 / 73.9 / 92.5 | 346.5 |
| 60000 | 555 | 50.4 | 143.1 / 162.3 / 143.5 / 161.9 | 661.2 | 73.1 / 92.6 / 74.1 / 92.5 | 356.9 |
| 64000 | 592 | 51.8 | 143.1 / 155.5 / 143.5 / 161.9 | 655.8 | 73.1 / 85.8 / 74.1 / 92.5 | 351.5 |
| 68000 | 629 | 51.6 | 143.1 / 155.7 / 143.5 / 162.0 | 655.8 | 73.1 / 86.0 / 74.1 / 92.5 | 351.5 |
| 72000 | 666 | 51.5 | 143.1 / 155.5 / 143.5 / 162.0 | 655.6 | 73.1 / 85.8 / 74.1 / 92.5 | 351.3 |
| 76000 | 702 | 51.5 | 143.2 / 153.8 / 143.5 / 162.0 | 653.9 | 73.1 / 84.1 / 74.1 / 92.5 | 349.6 |
| 80000 | 739 | 50.2 | 143.2 / 162.4 / 143.5 / 162.0 | 661.3 | 73.1 / 92.8 / 74.1 / 92.5 | 356.9 |
| 84000 | 776 | 52.4 | 143.3 / 162.2 / 143.6 / 162.0 | 663.4 | 73.2 / 92.5 / 74.1 / 92.5 | 359.0 |
| 88000 | 813 | 52.5 | 143.3 / 154.8 / 143.6 / 162.0 | 656.2 | 73.2 / 85.1 / 74.1 / 92.5 | 351.7 |
| 92000 | 851 | 53.2 | 143.3 / 147.6 / 143.6 / 162.0 | 649.6 | 73.2 / 77.9 / 74.1 / 92.5 | 345.2 |
| 96000 | 887 | 50.1 | 143.3 / 162.3 / 143.6 / 162.0 | 661.3 | 73.2 / 92.6 / 74.1 / 92.5 | 356.8 |
| 100000 | 924 | 51.7 | 143.3 / 162.2 / 143.6 / 162.0 | 662.8 | 73.2 / 92.5 / 74.1 / 92.5 | 358.4 |

interface-1.txt
an unchanged page
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 2000 | 0.346 | 0.399 | 0.621 |
| api: run | /small | 8 | 2000 | 0.422 | 0.481 | 0.669 |
| mcp over http: run | /small | 8 | 2000 | 0.447 | 0.510 | 0.787 |
| mcp over stdio: run | /small | 8 | 2000 | 0.114 | 0.122 | 0.288 |
| browser: GET | /large | 196 | 2000 | 0.564 | 0.610 | 1.039 |
| api: run | /large | 196 | 2000 | 0.628 | 0.724 | 1.350 |
| mcp over http: run | /large | 196 | 2000 | 0.652 | 0.750 | 1.229 |
| mcp over stdio: run | /large | 196 | 2000 | 0.299 | 0.551 | 0.673 |

the first request after a change
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save and GET | /small | 8 | 200 | 6.045 | 6.596 | 9.244 |
| api: write and run | /small | 8 | 200 | 6.447 | 6.884 | 9.089 |
| mcp over http: write and run | /small | 8 | 200 | 6.622 | 7.671 | 50.298 |
| mcp over stdio: write and run | /small | 8 | 200 | 6.038 | 8.142 | 32.850 |
| browser: save and GET | /large | 196 | 200 | 34.625 | 46.406 | 52.764 |
| api: write and run | /large | 196 | 200 | 34.740 | 44.777 | 48.525 |
| mcp over http: write and run | /large | 196 | 200 | 34.641 | 46.333 | 339.896 |
| mcp over stdio: write and run | /large | 196 | 200 | 33.743 | 44.077 | 50.135 |

of it the save alone: the file written by the client, or the call `write` through the interface
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save | /small | 8 | 200 | 0.130 | 0.178 | 0.221 |
| api: write | /small | 8 | 200 | 0.500 | 0.639 | 0.869 |
| mcp over http: write | /small | 8 | 200 | 0.527 | 0.691 | 44.464 |
| mcp over stdio: write | /small | 8 | 200 | 0.115 | 0.191 | 27.141 |
| browser: save | /large | 196 | 200 | 0.168 | 0.242 | 0.787 |
| api: write | /large | 196 | 200 | 0.741 | 0.949 | 1.133 |
| mcp over http: write | /large | 196 | 200 | 0.782 | 1.016 | 307.147 |
| mcp over stdio: write | /large | 196 | 200 | 0.244 | 0.348 | 0.805 |

of it the request after the save
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 200 | 5.913 | 6.453 | 9.139 |
| api: run | /small | 8 | 200 | 5.957 | 6.290 | 8.450 |
| mcp over http: run | /small | 8 | 200 | 6.062 | 6.906 | 9.046 |
| mcp over stdio: run | /small | 8 | 200 | 5.881 | 7.886 | 10.293 |
| browser: GET | /large | 196 | 200 | 34.467 | 46.212 | 52.661 |
| api: run | /large | 196 | 200 | 33.998 | 43.868 | 47.892 |
| mcp over http: run | /large | 196 | 200 | 33.781 | 45.208 | 49.565 |
| mcp over stdio: run | /large | 196 | 200 | 33.495 | 43.843 | 49.837 |

pressure on the disk during the run of 57 s: some process waited for it 244 ms (some), all processes at once 243 ms (full)
the server log with the lines `prepared ... in N ms` is interface-1-server.log, the log of `rusterpret mcp` interface-1-server.mcp.log

interface-2.txt
an unchanged page
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 2000 | 0.401 | 0.481 | 0.887 |
| api: run | /small | 8 | 2000 | 0.422 | 0.475 | 0.633 |
| mcp over http: run | /small | 8 | 2000 | 0.444 | 0.512 | 0.669 |
| mcp over stdio: run | /small | 8 | 2000 | 0.115 | 0.126 | 0.149 |
| browser: GET | /large | 196 | 2000 | 0.564 | 0.630 | 1.048 |
| api: run | /large | 196 | 2000 | 0.626 | 0.715 | 1.274 |
| mcp over http: run | /large | 196 | 2000 | 0.660 | 0.758 | 1.234 |
| mcp over stdio: run | /large | 196 | 2000 | 0.294 | 0.592 | 0.723 |

the first request after a change
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save and GET | /small | 8 | 200 | 6.031 | 7.718 | 9.620 |
| api: write and run | /small | 8 | 200 | 6.399 | 6.827 | 9.443 |
| mcp over http: write and run | /small | 8 | 200 | 6.496 | 7.298 | 9.355 |
| mcp over stdio: write and run | /small | 8 | 200 | 5.895 | 8.560 | 29.605 |
| browser: save and GET | /large | 196 | 200 | 33.781 | 46.001 | 52.489 |
| api: write and run | /large | 196 | 200 | 33.272 | 43.764 | 48.976 |
| mcp over http: write and run | /large | 196 | 200 | 33.416 | 43.833 | 47.581 |
| mcp over stdio: write and run | /large | 196 | 200 | 33.238 | 43.781 | 49.316 |

of it the save alone: the file written by the client, or the call `write` through the interface
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save | /small | 8 | 200 | 0.132 | 0.202 | 0.237 |
| api: write | /small | 8 | 200 | 0.488 | 0.629 | 0.694 |
| mcp over http: write | /small | 8 | 200 | 0.529 | 0.652 | 0.780 |
| mcp over stdio: write | /small | 8 | 200 | 0.124 | 0.242 | 23.785 |
| browser: save | /large | 196 | 200 | 0.166 | 0.248 | 0.823 |
| api: write | /large | 196 | 200 | 0.756 | 0.923 | 1.052 |
| mcp over http: write | /large | 196 | 200 | 0.745 | 0.962 | 1.089 |
| mcp over stdio: write | /large | 196 | 200 | 0.291 | 0.399 | 0.433 |

of it the request after the save
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 200 | 5.887 | 7.573 | 9.517 |
| api: run | /small | 8 | 200 | 5.898 | 6.270 | 8.998 |
| mcp over http: run | /small | 8 | 200 | 5.979 | 6.644 | 8.865 |
| mcp over stdio: run | /small | 8 | 200 | 5.716 | 8.204 | 8.882 |
| browser: GET | /large | 196 | 200 | 33.614 | 45.820 | 52.332 |
| api: run | /large | 196 | 200 | 32.558 | 43.153 | 48.092 |
| mcp over http: run | /large | 196 | 200 | 32.682 | 43.144 | 46.980 |
| mcp over stdio: run | /large | 196 | 200 | 33.022 | 43.472 | 49.040 |

pressure on the disk during the run of 41 s: some process waited for it 27 ms (some), all processes at once 26 ms (full)
the server log with the lines `prepared ... in N ms` is interface-2-server.log, the log of `rusterpret mcp` interface-2-server.mcp.log

interface-3.txt
an unchanged page
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 2000 | 0.337 | 0.426 | 0.722 |
| api: run | /small | 8 | 2000 | 0.423 | 0.491 | 0.644 |
| mcp over http: run | /small | 8 | 2000 | 0.445 | 0.515 | 0.728 |
| mcp over stdio: run | /small | 8 | 2000 | 0.115 | 0.131 | 0.258 |
| browser: GET | /large | 196 | 2000 | 0.568 | 0.631 | 1.017 |
| api: run | /large | 196 | 2000 | 0.625 | 0.710 | 1.242 |
| mcp over http: run | /large | 196 | 2000 | 0.651 | 0.742 | 1.142 |
| mcp over stdio: run | /large | 196 | 2000 | 0.299 | 0.596 | 0.672 |

the first request after a change
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save and GET | /small | 8 | 200 | 6.036 | 8.003 | 9.305 |
| api: write and run | /small | 8 | 200 | 6.417 | 7.292 | 104.789 |
| mcp over http: write and run | /small | 8 | 200 | 6.541 | 6.972 | 9.587 |
| mcp over stdio: write and run | /small | 8 | 200 | 5.818 | 8.354 | 15.083 |
| browser: save and GET | /large | 196 | 200 | 33.334 | 46.888 | 51.889 |
| api: write and run | /large | 196 | 200 | 33.077 | 43.471 | 48.317 |
| mcp over http: write and run | /large | 196 | 200 | 33.242 | 43.251 | 51.667 |
| mcp over stdio: write and run | /large | 196 | 200 | 33.062 | 45.980 | 52.749 |

of it the save alone: the file written by the client, or the call `write` through the interface
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: save | /small | 8 | 200 | 0.121 | 0.187 | 0.239 |
| api: write | /small | 8 | 200 | 0.500 | 0.664 | 99.066 |
| mcp over http: write | /small | 8 | 200 | 0.543 | 0.695 | 0.765 |
| mcp over stdio: write | /small | 8 | 200 | 0.123 | 0.224 | 0.261 |
| browser: save | /large | 196 | 200 | 0.170 | 0.249 | 0.705 |
| api: write | /large | 196 | 200 | 0.746 | 0.947 | 1.051 |
| mcp over http: write | /large | 196 | 200 | 0.757 | 0.965 | 1.053 |
| mcp over stdio: write | /large | 196 | 200 | 0.242 | 0.363 | 0.396 |

of it the request after the save
| way | page | lines | calls | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| browser: GET | /small | 8 | 200 | 5.920 | 7.893 | 9.194 |
| api: run | /small | 8 | 200 | 5.913 | 6.427 | 8.792 |
| mcp over http: run | /small | 8 | 200 | 5.988 | 6.370 | 8.847 |
| mcp over stdio: run | /small | 8 | 200 | 5.662 | 8.257 | 14.906 |
| browser: GET | /large | 196 | 200 | 33.231 | 46.735 | 51.721 |
| api: run | /large | 196 | 200 | 32.291 | 42.764 | 47.677 |
| mcp over http: run | /large | 196 | 200 | 32.420 | 42.336 | 51.199 |
| mcp over stdio: run | /large | 196 | 200 | 32.819 | 45.715 | 52.548 |

pressure on the disk during the run of 41 s: some process waited for it 30 ms (some), all processes at once 28 ms (full)
the server log with the lines `prepared ... in N ms` is interface-3-server.log, the log of `rusterpret mcp` interface-3-server.mcp.log

playground-1.txt
machine: AMD Ryzen 9 3950X 16-Core Processor, 32 logical processors, 61 GiB, Linux 7.0.0-48-generic, x86_64
measured: target/release/rusterpret of the checkout at commit e5876431c51463cd6b4168220b6d363f2bf7de3b
a playground for 15 sessions without a border between them: every session is a process of the user of the playground, its folder is on the disk
15 sessions are started one after another and stay; one of them is then asked 2000 times and saved 200 times, each save a new label of the button; then every session is reset
every request opens a new connection and is timed until the last byte of the answer; every answer is checked for the label it has to show and for whether it was prepared by this request
median: the sorted sample at index n // 2; p95: the sorted sample at index round(0.95 x (n - 1))

times
| measurement | page | lines | samples | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the start of a session | / | 124 | 15 | 9.763 | 10.472 | 12.913 |
| the first preview of a session | / | 124 | 15 | 68.223 | 70.999 | 71.017 |
| an unchanged preview | / | 124 | 2000 | 0.520 | 0.587 | 1.186 |
| a save until the preview shows it | / | 124 | 200 | 20.869 | 23.334 | 30.437 |
| a reset: the session ends and a new one starts | / | 124 | 15 | 11.999 | 13.075 | 15.976 |
| the first preview after a reset | / | 124 | 15 | 68.165 | 83.361 | 83.461 |
| the same page from serve: an unchanged GET | / | 124 | 2000 | 0.378 | 0.489 | 0.866 |
| the same page from serve: a save on the disk and the GET | / | 124 | 200 | 22.776 | 30.092 | 32.976 |

resident memory
| measurement | page | lines | samples | median MiB | p95 MiB | highest MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the server of a session after its first preview | / | 124 | 15 | 33.445 | 33.465 | 33.473 |
| the analysis process of a session after its first preview | / | 124 | 15 | 97.664 | 97.773 | 97.797 |
| both processes of a session after its first preview | / | 124 | 15 | 131.082 | 131.156 | 131.215 |
| both processes of a session after 200 saves | / | 124 | 1 | 148.074 | 148.074 | 148.074 |
| the playground itself with 15 sessions | / | 124 | 1 | 29.680 | 29.680 | 29.680 |

playground-2.txt
machine: AMD Ryzen 9 3950X 16-Core Processor, 32 logical processors, 61 GiB, Linux 7.0.0-48-generic, x86_64
measured: target/release/rusterpret of the checkout at commit e5876431c51463cd6b4168220b6d363f2bf7de3b
a playground for 15 sessions without a border between them: every session is a process of the user of the playground, its folder is on the disk
15 sessions are started one after another and stay; one of them is then asked 2000 times and saved 200 times, each save a new label of the button; then every session is reset
every request opens a new connection and is timed until the last byte of the answer; every answer is checked for the label it has to show and for whether it was prepared by this request
median: the sorted sample at index n // 2; p95: the sorted sample at index round(0.95 x (n - 1))

times
| measurement | page | lines | samples | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the start of a session | / | 124 | 15 | 9.092 | 9.854 | 12.458 |
| the first preview of a session | / | 124 | 15 | 68.691 | 73.561 | 81.468 |
| an unchanged preview | / | 124 | 2000 | 0.431 | 0.606 | 1.122 |
| a save until the preview shows it | / | 124 | 200 | 20.849 | 28.544 | 32.595 |
| a reset: the session ends and a new one starts | / | 124 | 15 | 12.471 | 13.044 | 13.166 |
| the first preview after a reset | / | 124 | 15 | 66.665 | 74.022 | 81.433 |
| the same page from serve: an unchanged GET | / | 124 | 2000 | 0.391 | 0.451 | 0.810 |
| the same page from serve: a save on the disk and the GET | / | 124 | 200 | 22.879 | 31.601 | 34.951 |

resident memory
| measurement | page | lines | samples | median MiB | p95 MiB | highest MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the server of a session after its first preview | / | 124 | 15 | 33.434 | 33.469 | 33.477 |
| the analysis process of a session after its first preview | / | 124 | 15 | 97.633 | 97.750 | 97.812 |
| both processes of a session after its first preview | / | 124 | 15 | 131.020 | 131.195 | 131.281 |
| both processes of a session after 200 saves | / | 124 | 1 | 163.133 | 163.133 | 163.133 |
| the playground itself with 15 sessions | / | 124 | 1 | 29.695 | 29.695 | 29.695 |

playground-3.txt
machine: AMD Ryzen 9 3950X 16-Core Processor, 32 logical processors, 61 GiB, Linux 7.0.0-48-generic, x86_64
measured: target/release/rusterpret of the checkout at commit e5876431c51463cd6b4168220b6d363f2bf7de3b
a playground for 15 sessions without a border between them: every session is a process of the user of the playground, its folder is on the disk
15 sessions are started one after another and stay; one of them is then asked 2000 times and saved 200 times, each save a new label of the button; then every session is reset
every request opens a new connection and is timed until the last byte of the answer; every answer is checked for the label it has to show and for whether it was prepared by this request
median: the sorted sample at index n // 2; p95: the sorted sample at index round(0.95 x (n - 1))

times
| measurement | page | lines | samples | median ms | p95 ms | highest ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the start of a session | / | 124 | 15 | 8.912 | 9.691 | 9.946 |
| the first preview of a session | / | 124 | 15 | 66.746 | 70.517 | 78.440 |
| an unchanged preview | / | 124 | 2000 | 0.443 | 0.607 | 1.124 |
| a save until the preview shows it | / | 124 | 200 | 20.820 | 26.365 | 38.067 |
| a reset: the session ends and a new one starts | / | 124 | 15 | 12.293 | 13.414 | 15.844 |
| the first preview after a reset | / | 124 | 15 | 68.306 | 79.332 | 82.271 |
| the same page from serve: an unchanged GET | / | 124 | 2000 | 0.384 | 0.450 | 1.066 |
| the same page from serve: a save on the disk and the GET | / | 124 | 200 | 22.862 | 32.139 | 33.736 |

resident memory
| measurement | page | lines | samples | median MiB | p95 MiB | highest MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| the server of a session after its first preview | / | 124 | 15 | 33.457 | 33.477 | 33.480 |
| the analysis process of a session after its first preview | / | 124 | 15 | 97.688 | 97.746 | 97.758 |
| both processes of a session after its first preview | / | 124 | 15 | 131.133 | 131.219 | 131.230 |
| both processes of a session after 200 saves | / | 124 | 1 | 147.641 | 147.641 | 147.641 |
| the playground itself with 15 sessions | / | 124 | 1 | 29.645 | 29.645 | 29.645 |
