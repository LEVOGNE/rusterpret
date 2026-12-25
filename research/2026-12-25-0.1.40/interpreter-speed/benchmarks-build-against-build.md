the older program against this one, libraries dropped (3 and 3 runs)
| measurement | samples | first median | first p95 | second median | second p95 | second max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| process start until the port is open | 20 | 7.088 to 7.326 | 7.710 to 11.159 | 7.230 to 7.458 | 7.811 to 10.201 | 7.887 to 10.954 |
| first request of a fresh process (includes first preparation) | 20 | 38.137 to 43.755 | 50.386 to 59.844 | 37.530 to 48.558 | 50.480 to 61.890 | 1183.209 to 1261.197 |
| request on a reused version, 7-line program, x=7 | 5000 | 0.170 to 0.189 | 0.216 to 0.281 | 0.166 to 0.190 | 0.226 to 0.250 | 0.380 to 0.448 |
| request after an edit, 7-line program | 300 | 6.281 to 6.339 | 8.830 to 9.510 | 6.194 to 6.339 | 8.940 to 9.653 | 32.148 to 66.916 |
| request after an edit, 59-line program | 300 | 7.966 to 8.050 | 8.851 to 11.122 | 7.895 to 8.038 | 10.620 to 11.040 | 12.305 to 14.666 |
| request after an edit, type error (diagnostic) | 300 | 10.349 to 10.617 | 11.350 to 14.640 | 10.415 to 10.489 | 11.488 to 13.914 | 38.533 to 61.442 |
| request fib(27) interpreted | 30 | 31.215 to 31.512 | 32.634 to 33.131 | 32.464 to 32.726 | 33.875 to 35.923 | 36.966 to 47.844 |
| fib(27) native Rust, same file, in process, after 300 ms of warming | 300 | 0.532 to 0.564 | 0.538 to 0.573 | 0.537 to 0.561 | 0.549 to 0.568 | 0.563 to 0.995 |
| request stopped by the step limit (100,000,000 steps) | 10 | 473.956 to 482.646 | 487.580 to 493.090 | 487.819 to 494.529 | 493.958 to 504.368 | 493.958 to 504.368 |
| request after an edit, 196-line program | 300 | 35.816 to 36.116 | 48.704 to 49.865 | 35.722 to 35.972 | 44.220 to 48.800 | 54.061 to 55.345 |
| request after an edit of a module, page and module of 101 lines | 300 | 24.800 to 24.926 | 33.148 to 35.242 | 24.732 to 25.078 | 33.505 to 34.305 | 38.107 to 38.875 |
| form that stores a case: lock, new file, sync_all, rename (examples/ablage) | 300 | 78.122 to 78.129 | 79.017 to 79.112 | 78.119 to 78.126 | 79.043 to 79.075 | 89.583 to 112.274 |
| form for a case that is stored already: lock and read | 300 | 0.413 to 0.450 | 0.737 to 0.759 | 0.432 to 0.440 | 0.527 to 0.767 | 0.896 to 1.124 |
| list read from the store (examples/ablage) | 300 | 0.378 to 0.443 | 0.398 to 0.493 | 0.376 to 0.387 | 0.407 to 0.449 | 0.687 to 0.708 |

| program | lines | first steps | second steps | first median | second median | second p95 | native median us |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| doubled.rs | 7 | 447 | 447 | 0.148 to 0.192 | 0.170 to 0.198 | 0.227 to 0.243 | 0.04 |
| numbers.rs | 72 | 35693 | 35693 | 0.452 to 0.527 | 0.446 to 0.457 | 0.505 to 0.531 | 1.85 to 1.94 |
| shapes.rs | 169 | 26525 | 26525 | 0.366 to 0.417 | 0.367 to 0.376 | 0.609 to 0.615 | 1.55 to 1.67 |
| collections.rs | 127 | 130905 | 130905 | 1.022 to 1.094 | 1.022 to 1.044 | 1.182 to 1.205 | 5.16 to 5.43 |
| abstractions.rs | 196 | 25672 | 25672 | 0.381 to 0.417 | 0.381 to 0.420 | 0.452 to 0.639 | 1.29 to 1.37 |
| system.rs | 101 | 39818 to 39848 | 39692 to 39775 | 0.484 to 0.525 | 0.489 to 0.502 | 0.533 to 0.614 | 1.30 |
| waiting.rs | 49 | 4980 | 4980 | 0.221 to 0.287 | 0.223 to 0.235 | 0.253 to 0.320 | 0.33 to 0.35 |
| details.rs | 212 | 83337 | 83337 | 0.804 to 0.842 | 0.809 to 0.823 | 0.901 to 0.974 | 4.50 to 4.75 |
| math.rs | 189 | 392548 | 392548 | 3.241 to 3.274 | 3.226 to 3.261 | 3.937 to 4.457 | 24.52 to 26.14 |
| integers.rs | 214 | 1148961 | 1148961 | 8.509 to 8.941 | 8.669 to 8.787 | 9.879 to 10.008 | 78.44 to 88.53 |
| vorgaenge.rs with records.rs | 101 | 9957 | 9957 | 0.342 to 0.384 | 0.338 to 0.343 | 0.550 to 0.571 | 0.51 to 0.53 |
