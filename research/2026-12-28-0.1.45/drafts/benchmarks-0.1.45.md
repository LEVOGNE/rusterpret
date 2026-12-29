### The memory of the analysis processes on macOS (0.1.44 as installed, measured for 0.1.45)

Run by the agent "Rusterpret Debugger" on a Mac17,6 (Apple M5 Max, 18 logical processors, 64 GiB), macOS 27.3, on 2026-12-28 from 02:30, with `rusterpret` 0.1.44 installed by `cargo +nightly-2026-11-14 install rusterpret@0.1.44 --locked` (`research/2026-12-28-0.1.45/mac/memory/evidence/`). The procedure of the phase `long` of `measure.py`: four clients, each saves its own copy of a page of 196 lines and asks it, 100,000 preparations in all, a sample after every 4,000. Two series. Every preparation was confirmed in the journal of the server, no answer other than 200 and no error of transport. The whole Mac used 13.4 to 56.3 percent of its processors over 10 s, median 19.1, the measurement included.

macOS has no anonymous memory to read as Linux has. Two numbers stand in its place: the footprint (`phys_footprint`, the memory the system charges a process for) and the resident size of `ps`. Neither is comparable to the anonymous memory of the Linux rows above, and no sum here includes the server.

| | series 1 | series 2 |
| --- | ---: | ---: |
| preparations, time | 100,000 in 1,237.3 s | 100,000 in 1,004.6 s |
| footprint of each analysis process from 20,000 preparations on, MiB | 24.8 to 31.8 | 28.4 to 33.1 |
| footprint of the four together at 20,000 and at 100,000, MiB | 108.4 and 105.8 | 117.3 and 115.2 |
| resident size of the four together at 20,000 and at 100,000, MiB | 433.2 and 501.5 | 481.3 and 533.7 |
| resident size of the server at 100,000, MiB | 50.7 | 52.3 |

The footprint stays between 25 and 33 MiB per process and shows no step by the rule of the measurement (a distance of at least 1 MiB between two pairs of points whose own spread is at most 0.25 MiB); two processes in each series spread more than 3 MiB at single points and came back, which the rule reads as open. The resident size rises in both series, by 12.3 to 20.3 MiB per process from 20,000 to 100,000 preparations, and does not level off within the run. What it is made of was not looked into; it is open.
