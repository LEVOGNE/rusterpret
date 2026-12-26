# Retrospective for 0.1.41: which claims about speed between versions still stand

State read: `main` `e97ad338`. Read only; nothing was built, started or measured for this list.

## What was read, and how

- `BENCHMARKS.md` (English, root): every line that is not a table row, from 0.1.40 back to 0.0.1,
  and the tables where a passage needed its numbers.
- `CHANGELOG.md`: "Measured", "The price, and what stays open", "Left open", "Left out after
  measuring" and "Mistakes and what they taught". Read in full for 0.1.40, 0.1.39 (mistakes),
  0.1.27, 0.1.24 and 0.1.23; for the other versions these sections were searched by words
  (slower, faster, lower, higher, price, cost, gain, loss, regress) and not read line by line.
  A claim that stands only in such a section of 0.1.38 to 0.1.25 or of 0.1.22 and older, in words
  the search did not catch, is not in this list.
- `CONTRIBUTING.md`, "What 0.1.x still leaves open", lines M1 to M15 (lines 3366 to 3380).

Where: `B:n` is line n of `BENCHMARKS.md`, `CL:n` of `CHANGELOG.md`, `CO:n` of `CONTRIBUTING.md`.

Numbers: "new beside old" as the text gives them. Δ is computed here, not quoted: the middle of
the range of the newer program against the middle of the range of the older one, unless the entry
says otherwise. A number the passage does not give is marked "not stated".

Builds: "inst/co" means the older version as installed from crates.io against a release build of
the checkout of the newer one. The changelogs say this for every release from 0.1.14 to 0.1.39
("against 0.1.x as installed from crates.io"), and 0.1.40 names it as the mistake (`CL:77`). For
0.1.2 to 0.1.13 the sections mostly do not say how the older program was built: "not stated".

Classes:

- **A** stays shown: the difference is far above 2.5 percent, or it does not depend on the speed
  of the interpreter (memory, bytes, a counted call of cargo, a build time), or one factor was
  switched in programs built the same way.
- **B** not shown by the measurement, because of the cut of the build: up to about 3.5 percent in
  a request whose time depends on the speed of the interpreter or of Rusterpret's own code.
  "B, text agrees" means the passage itself already says that it is no difference of the programs.
- **C** unclear, with the reason.

The yardstick for B, from the texts themselves: the same source in two builds gave fib(27) 31.485
to 32.282 ms (2.5 percent, `CL:62`); 0.1.5 installed against its own source built in a checkout
gave `math.rs` 3.7 percent apart (`B:7036`); the installed 0.1.10 was 2.3 to 6.2 percent faster
than every local build of its code (`B:5509`). Rows of an edit moved by about 0.1 ms (1.2 to 1.9
percent) between two programs with no change on that way (0.1.30, 0.1.36, 0.1.39), so small
differences in edit rows are counted as B as well.

## 0.1.40

| ID | Where | Row | New beside old | Δ | Builds | Cause in the program claimed | Class | Remark |
| --- | --- | --- | --- | ---: | --- | --- | --- | --- |
| R1 | `B:134` "Requests in 0.1.40"; `CL:46` "Measured"; `CL:15` | fib(27); step limit | 31.089 to 31.117 beside 31.692 to 32.241 ms; 472.841 to 477.433 beside 486.391 to 491.181 ms | -2.7 %; -2.8 % | both checkout | yes: "This is the loss of 0.1.39, given back", "gives the interpreter the speed of 0.1.38 back" | **B** | Corrected by the paragraphs at `B:46`, `CL:17`, `CL:62`; the bullets themselves stand unmarked |
| R2 | `B:136`; `CL:46` | edit of 196 lines | 35.720 to 35.817 beside 35.883 to 36.007 ms | -0.5 % | both checkout | yes, counted as part of "the loss given back" | **B** | In the repetition of 0.1.39 the same row overlapped (`B:243`) |
| R3 | `B:100` | fib(27), step limit | "the two rows in which 0.1.39 lay 3.9 and 2.5 percent higher, build against build" | 3.9 %; 2.5 % as stated | both checkout | implied | **B** | The two percentages cannot be recomputed from the tables of the section: against 0.1.40 the ranges give 1.9 to 3.6 % and 2.8 to 2.9 %; which numbers they rest on is not stated |
| R4 | `B:111`; `CL:48` | `integers.rs`, 15 rounds | 8.857 ms (0.1.40) beside 8.723 (0.1.38) and 8.772 (0.1.39) | +1.5 %; +1.0 % | all checkout | "slower built as one unit", then "inside the spread of its rounds" | **B, text agrees** | The sentence after it, "One unit gives fib(27) and the step limit the speed of 0.1.38 back", is R1 |
| R5 | `B:104`; `CL:47` | reused version of 7 lines; `shapes.rs`; `integers.rs`; list from the store | 0.190 to 0.197 beside 0.160 to 0.184; 0.372 to 0.396 beside 0.346 to 0.369; 8.563 to 8.638 beside 8.331 to 8.476; 0.392 to 0.404 beside 0.373 to 0.390 ms | +12.5 %; +7.4 %; +2.3 %; +4.3 % | both checkout | no | **B, text agrees** | 15 rounds in turn: three of the four the same (0.345 / 0.344 / 0.345 ms and so on). Shows that three runs of the benchmark can lie 7 to 12 % apart in a small row without any difference of the programs |
| R6 | `B:138` | `math.rs`; `system.rs` against 0.1.39 | 3.232 to 3.250 beside 3.115 to 3.219; 0.495 to 0.519 beside 0.480 to 0.487 ms | +2.3 % (rounds: +0.8 %); +4.9 % | both checkout | no | **B** | `system.rs` takes other steps from run to run |
| R7 | `CL:77`, `CL:78` "Mistakes" | fib(27) | "hid most of a loss of 2 percent ... Build against build showed it at once"; "code added in one place moves the optimisation of another" | 31.998 beside 31.279 ms, +2.3 % (from `B:254`) | both checkout | yes | **B** | `CL:79` says the loss belonged to one build; the two bullets before it still read as a loss of the version |
| R8 | `B:174`; `CL:50` | build; installation; size | 23.5 beside 16.9 s; 24.2 to 24.4 beside 17.1 to 17.5 s; 375,664 bytes smaller | +39 %; +40.5 % | same source, one unit beside 16 | yes: one unit | **A** | |

## Inventory lines M1 to M15 (`CONTRIBUTING.md`)

| ID | Where | Row | New beside old | Δ | Builds | Cause in the program claimed | Class | Remark |
| --- | --- | --- | --- | ---: | --- | --- | --- | --- |
| R9 | `CO:3378` M13 | fib(27); step limit | "Closed in 0.1.40, the cause found": 31.998 beside 31.279 ms; 482.641 beside 475.868 ms | +2.3 %; +1.4 % | both checkout | yes: "the new code of the preparation moved how rustc cuts the one crate" | **B** | Corrected at the end of the same cell. The name of the test, `the_release_build_is_one_unit_so_that_new_code_does_not_move_the_interpreter`, carries the old reading |
| R10 | `CO:3366` M1; `B:1422`; `CL:1027` | memory of four analysis processes over 100,000 preparations | 348.2 to 359.2 beside 287.9 to 301.4 MiB (0.1.27 beside 0.1.26), 57.8 and 60.3 MiB more | +19 to 21 % as stated | not stated | partly: the fourth arena, 20 to 24 MiB of it | **A** | Memory, not speed. Caveat from 0.1.40: one program held 343.5 and 393.4 MiB in two runs (`B:151`), 14.5 % apart, so a single run does not carry such a difference; M1 rests on two rounds in turn |
| R11 | `CO:3367` M2; `CL:1107`; `B:1651` | p95 of 190 lines after a save | up to 14.9 beside at most 12.7 ms in 6 of 16 rounds; about 4.5 ms per slow request | not stated as a percentage | both checkout ("0.1.26 as built from its commit") | yes: "It happens more often since the answer leaves before the teardown" | **C** | The slow requests themselves are shown (clock of the core 2.2 to 2.4 GHz). That the early answer makes them more frequent rests on 6 of 16 rounds while the p95 over all rounds was lower; the run with the governor `performance` was never made |
| R12 | `CO:3377` M12; `B:289` | later start; change of `Cargo.toml`, a package with other overflow checks | 244.17 to 245.90 beside 129.74 to 131.28 ms; 243.12 to 244.29 beside 130.24 to 131.21 ms | +88 %; +86 % | both checkout (`4dfd9470`, `e5876431`) | yes: one call of cargo | **A** | |
| R13 | `CO:3380` M15 | first start in an empty home directory | 36.0 s once, 18.0 s repeated, beside 14.9 s (0.1.39) | +142 %; +21 % | installed | no | **C** | Single runs after 1.5 GB were written to a turning disk; not a matter of the build |

M5 (`CO:3370`) makes no claim of its own: it says that no difference below 3 percent can be
claimed for the interpreter, which 0.1.40 confirmed. M11 (`CO:3376`) compares no versions; its
"about 33 ms" for fib(27) is the level of 0.1.2 to 0.1.15, the sections since 0.1.24 give 30.2 to
32.5 ms. M7 is entered below under 0.1.6 (R118).

## 0.1.39

| ID | Where | Row | New beside old | Δ | Builds | Cause in the program claimed | Class | Remark |
| --- | --- | --- | --- | ---: | --- | --- | --- | --- |
| R14 | `B:234` "Requests in 0.1.39" | edit of 196 lines; fib(27) | 35.655 to 36.062 beside 35.289 to 35.610; 31.993 to 32.148 beside 31.762 to 31.955 ms | +1.2 %; +0.7 % | inst/co | no, "the cause is open" | **B** | Corrected at `B:250` |
| R15 | `B:233` | edit of 7 lines | 6.179 to 6.246 beside 6.284 to 6.349 ms | -1.6 % | inst/co | no | **B** | Listed as "lies lower" without a word |
| R16 | `B:241` "Repeated" | step limit; process start | 486.584 to 486.645 beside 472.075 to 484.745; 7.282 to 7.464 beside 6.969 to 7.071 ms | +1.7 %; +5.0 % | inst/co | no: "lean higher ... whether that is the program is open" | **B** | The start overlapped later with both built the same way (M13) |
| R17 | `B:254` "Added on 2026-12-26, the cause" | fib(27); step limit | 31.998 beside 31.279 ms; 482.641 beside 475.868 ms | +2.3 %; +1.4 % | both checkout | yes: "the new code of the preparation had moved how the compiler cuts the program" | **B** | Stands under the heading "the cause". `B:250` only says it "holds for the two builds of the checkouts". The same source built in another folder is cut differently as well, so the new code is not shown to be the cause |
| R18 | `B:262` | `abstractions.rs`; `math.rs` | 0.377 to 0.381 beside 0.383 to 0.392; 3.196 to 3.244 beside 3.259 to 3.310 ms | -2.2 %; -2.0 % | inst/co | no | **B** | |
| R19 | `B:265` | size | 45,056 bytes larger | not stated | inst/co | no | **A** | |
| R20 | `B:289` | preparation of the dependencies with other overflow checks | see R12; first start 701.35 to 723.14 beside 587.78 to 602.33 ms | +88 %; +20 % | both checkout | yes | **A** | Same finding as R12 |

## 0.1.38

| ID | Where | Row | New beside old | Δ | Builds | Cause in the program claimed | Class | Remark |
| --- | --- | --- | --- | ---: | --- | --- | --- | --- |
| R21 | `B:347` "Requests in 0.1.38" | fib(27) | 30.232 to 31.088 beside 31.199 to 31.603 ms | -2.4 % | inst/co | no: "this is no gain of 0.1.38" | **B, text agrees** | |
| R22 | `B:398`, `B:403` "The full measurement" | edit of 59 lines; `abstractions.rs`; `system.rs` | 7.964 to 7.976 beside 7.803 to 7.954; 0.380 to 0.384 beside 0.373 to 0.379; 0.488 to 0.524 beside 0.476 to 0.485 ms | +1.2 %; +1.6 %; +5.3 % | inst/co | no: "no difference of the programs" | **B, text agrees** | |
| R23 | `B:359`, `B:430` | change of `Cargo.toml` | 127.8 to 128.7 beside 132.1 to 133.2 ms (the evening before); later 131.0 to 132.1 ms | -3.3 % | not in turn | no | **C** | Two days, no cause named; the time is cargo's, not the interpreter's |
| R24 | `B:425` | playground, save to preview | 20.8 to 20.9 beside 22.0 to 22.2 ms (2026-12-24) | -5.7 % | not in turn | no | **C** | The older number comes from the evening of R27, in which the installed 0.1.36 ran 15 % slower as well |
| R25 | `B:352` | size | 83,864 bytes larger | not stated | inst/co | "new code, no other cause is claimed" | **A** | |

## 0.1.37

| ID | Where | Row | New beside old | Δ | Builds | Cause in the program claimed | Class | Remark |
| --- | --- | --- | --- | ---: | --- | --- | --- | --- |
| R26 | `B:483` "Requests in 0.1.37" | process start; reused version; fib(27) | 7.212 to 7.435 beside 7.554 to 7.817; 0.149 to 0.164 beside 0.168 to 0.199; 30.843 to 31.467 beside 31.471 to 31.710 ms | -4.7 %; -14.7 %; -1.4 % | inst/co | no: "this is no gain of 0.1.37" | **B, text agrees** | The start lay the other way round in the evening (`B:541`) |
| R27 | `B:545` "The full measurement of 0.1.37" | fib(27); step limit | 31.155 to 31.647 beside 36.626 to 37.695; 476.503 to 484.981 beside 568.137 to 580.722 ms | -15.5 %; -16.3 % | inst/co | no: "That is not a gain of 0.1.37 ... no cause is claimed" | **C** | The same installed 0.1.36 took 31.471 to 31.710 ms that morning. One binary ran 15 to 16 % slower in all three runs of one evening. The cut of the build does not explain this; nothing does so far |
| R28 | `B:490`, `B:551` | `abstractions.rs`, `math.rs`; `doubled.rs`, `numbers.rs` | 0.381 to 0.409 beside 0.375 to 0.379; 3.103 to 3.183 beside 3.192 to 3.224; 0.148 to 0.149 beside 0.160 to 0.195; 0.442 to 0.449 beside 0.452 to 0.490 ms | +4.8 %; -2.0 %; -16.3 %; -5.4 % | inst/co | no (M5 named) | **C** | The two of the evening belong to R27 |
| R29 | `B:498`, `B:572` | change of `Cargo.toml`; later start | 134.74 to 135.34 and 132.1 to 133.2 beside 120.4 to 121.7 ms; 123 to 124 beside 111 to 117 ms | +11.6 %; +9.6 %; +8.3 % | new program alone beside the section of 0.1.36 | yes: "the price of the snapshot, one more call of cargo" | **A** | Not in turn. The later start is given without a cause |
| R30 | `B:503`; `CL:360` | change of `Cargo.toml`, first build of the snapshot | 170 beside 120 ms | +42 % | not stated | yes: `PWD` reached the page, found with `strace`, corrected | **A** | |
| R31 | `B:569` | playground, save to preview | 22.0 to 22.2 beside 20.9 to 21.1 ms (2026-12-23) | +5.2 % | not in turn | no | **C** | Back at 20.8 to 20.9 ms with 0.1.38 (R24); likely the evening of R27, not shown |
| R32 | `B:494` | size | 76,128 bytes larger | not stated | inst/co | "no cause is claimed" | **A** | |

## 0.1.36

| ID | Where | Row | New beside old | Δ | Builds | Cause in the program claimed | Class | Remark |
| --- | --- | --- | --- | ---: | --- | --- | --- | --- |
| R33 | `B:630` "Requests in 0.1.36" | `integers.rs`; `collections.rs`; `details.rs` | 8.508 to 8.560 beside 8.611 to 8.937; 1.024 to 1.029 beside 1.033 to 1.075; 0.809 to 0.810 beside 0.824 to 0.864 ms | -2.7 %; -2.6 %; -4.1 % | inst/co | no: "this is no gain of 0.1.36" | **B, text agrees** | |
| R34 | `B:672` "The full measurement of 0.1.36" | edit of 7 lines | 6.114 to 6.263 beside 6.289 to 6.325 ms | -1.9 % | inst/co | no | **B** | Given as "lower with 0.1.36" without a word; "nothing is meant to" change on that way |
| R35 | `B:675` | `collections.rs`; `waiting.rs` | 1.062 to 1.080 beside 1.034 to 1.040; 0.226 to 0.236 beside 0.240 to 0.275 ms | +3.3 %; -10.3 % | inst/co | no (M5 named) | **B, text agrees** | `collections.rs` lay lower in the morning (R33) |

## 0.1.35

| ID | Where | Row | New beside old | Δ | Builds | Cause in the program claimed | Class | Remark |
| --- | --- | --- | --- | ---: | --- | --- | --- | --- |
| R36 | `B:798` "The full measurement of 0.1.35" | fib(27); step limit | 30.454 to 31.091 beside 31.370 to 32.299; 466.326 to 474.515 beside 485.772 to 490.188 ms | -3.3 %; -3.6 % | inst/co | no | **B** | "both lower with 0.1.35", with no reservation in the bullet. The largest difference of this kind that stands without a word |
| R37 | `B:744` "Requests in 0.1.35" | edit of 196 lines; fib(27); form stored already | 35.805 to 37.762 beside 35.316 to 35.776; 31.094 to 31.774 beside 31.895 to 32.140; 0.407 to 0.432 beside 0.436 to 0.456 ms | +3.5 % (ranges 0.03 ms apart); -1.8 %; -5.9 % | inst/co | no: "Nothing changed on these ways" | **B, text agrees** | |
| R38 | `B:803` | `numbers.rs`; `collections.rs` | 0.441 to 0.449 beside 0.451 to 0.459; 0.998 to 1.006 beside 1.030 to 1.064 ms | -2.2 %; -4.3 % | inst/co | no (M5 named) | **B, text agrees** | |
| R39 | `B:765`; `CL:532` | start with the line about other versions | 8.68 / 9.20 beside 7.77 ms; 1,002 to 1,005 beside 6.9 to 7.0 ms | +12 to 18 %; more than a hundredfold | candidates | yes: adding up the folders | **A** | |

## 0.1.34 to 0.1.31

| ID | Where | Row | New beside old | Δ | Builds | Cause in the program claimed | Class | Remark |
| --- | --- | --- | --- | ---: | --- | --- | --- | --- |
| R40 | `B:872` "Requests in 0.1.34" | `collections.rs`; `integers.rs` | 1.043 to 1.052 beside 0.997 to 1.027; 8.544 to 9.272 beside 8.425 to 8.452 ms | +3.5 %; +5.6 % | inst/co, then six programs built the same way | no: "That follows the build, not the code" | **B, text agrees** | Six programs in turn: the code of 0.1.33 under the number 0.1.34 lies where 0.1.34 lies |
| R41 | `B:868` | reused version | 0.147 to 0.167 beside 0.167 to 0.184 ms | -10.5 % | inst/co | no | **C** | This row lies at two levels in every program (R75) |
| R42 | `B:942` "A page of a project with a name of its own in 0.1.33" | first request after a start | 62.751 to 63.607 beside 59.189 to 61.587 (installed) and 58.173 to 61.699 ms (built from the tag) | +4.6 %; +5.4 % | three programs in turn, one of them 0.1.32 built from its tag | yes: 104 instead of 61 functions of the library are translated | **A** | The count of functions is a fact of the program; the older version built two ways gave the same |
| R43 | `B:998` "Requests in 0.1.32" | edit of 196 lines | 35.940 to 36.650 beside 35.271 to 35.917 ms | +2.0 % | inst/co, then three programs in turn | no: "it is the spread between runs" | **B, text agrees** | |
| R44 | `B:1070` "Requests in 0.1.31" | process start; fib(27); step limit | 7.118 to 7.405 beside 6.764 to 7.097; 31.341 to 31.717 beside 30.593 to 31.087; 478.006 to 485.586 beside 472.433 to 474.635 ms | +4.8 %; +2.2 %; +1.7 % | inst/co, then three programs in turn | no: "the difference follows the build of the program ... not the code" | **B, text agrees** | 0.1.30 built from its tag took 31.327 to 32.088 ms beside 30.578 to 31.560 ms as installed |

## 0.1.30

| ID | Where | Row | New beside old | Δ | Builds | Cause in the program claimed | Class | Remark |
| --- | --- | --- | --- | ---: | --- | --- | --- | --- |
| R45 | `B:1178` "The requests on the final code of 0.1.30" | fib(27) | 31.375 to 31.422 beside 32.068 to 32.426 ms | -2.6 % | inst/co | no | **B** | "lies lower with 0.1.30", in brackets, without a reservation; the correction of F8 touched two places of the interpreter that run only after a panic |
| R46 | `B:1177` to `B:1179` | edit of 59 lines | 7.988 to 8.028 beside 7.826 to 7.927 ms (under load); 7.933 to 8.051 beside 7.866 to 7.930 ms (quiet) | +1.7 %; +1.2 % | inst/co, then three programs in turn | no: "the spread between runs, about 0.1 ms" | **B, text agrees** | |
| R47 | `B:1165` | edit of 7 lines and of a module | 0.03 and 0.004 ms lower | not stated | inst/co | no | **B** | Under the heading "No request is slower than with 0.1.29" |
| R48 | `B:1211` "A hash table as in the native program" | page with a `HashMap`, x = 1,000 | 17.9 beside 12.3 to 12.6 ms | +42 to 45 % as stated | laboratory arm | yes: SSE2 group interpreted | **A** | Not taken |

## 0.1.29 and 0.1.28

| ID | Where | Row | New beside old | Δ | Builds | Cause in the program claimed | Class | Remark |
| --- | --- | --- | --- | ---: | --- | --- | --- | --- |
| R49 | `B:1264` "Requests in 0.1.29" | fib(27); step limit | 31.5 to 31.9 beside 30.4 to 30.9; 477.1 to 479.7 beside 463.8 to 471.8 ms | +3.4 %; +2.3 % | inst/co | no: "the difference follows the build of the program" | **B, text agrees** | |
| R50 | `B:1341` "The fourth arena" | memory with the arm that waits for the threads | 323.0 and 287.3 beside 346.6 and 307.1 MiB (0.1.29) and 259.3 and 269.7 MiB (0.1.26); 0.4 ms more in median with four clients on one page | -6.8 %, -6.4 % against 0.1.29 | laboratory arm | yes: the fourth arena | **A** | Memory. The base of the 0.4 ms is not stated |
| R51 | `B:1399` "Requests in 0.1.28" | edit of a module; step limit | 24.687 to 24.871 beside 24.509 to 24.773; 477.8 to 484.9 beside 468.2 to 477.3 ms | +0.6 %; +1.8 % | inst/co | no: "nothing of this version touches the interpreter" | **B, text agrees** | |
| R52 | `B:1462`; `CL:1025` | page after a crate was compiled again | 93 to 120 beside 18 to 23 ms, once | about fivefold | five starts each in turn | yes: the seed and the page are translated anew | **A** | |
| R53 | `B:1481` "The arm of two arenas" | request after a save without a pause; memory | "slower in median in every one of six rounds, by 0.1 to 0.2 ms"; 182.1 and 194.1 beside 320.5 and 295.7 MiB | about +1.6 to 3.3 % of 6.1 to 6.3 ms (base taken from `B:1537`); -41 % | arm beside the candidate `d3e909d` | yes: one arena | **C** | The memory stands (A). The decision to leave the arm out rests on 0.1 to 0.2 ms; six of six rounds speak for it, the size is that of R46. The time is the compiler's, whose library is not built with Rusterpret |

## 0.1.27

| ID | Where | Row | New beside old | Δ | Builds | Cause in the program claimed | Class | Remark |
| --- | --- | --- | --- | ---: | --- | --- | --- | --- |
| R54 | `B:1536`; `CL:1149`; table `B:1620` | edit of 7 and of 196 lines | 6.123 to 6.320 beside 6.515 to 6.869; 35.560 to 35.962 beside 36.825 to 37.214 ms. In turn, both built from their commits: 6.579 → 6.053 and 11.024 → 10.181 ms | -7.0 %; -3.4 %; in turn -8.0 %; -7.6 % | inst/co, and both checkout in turn | yes: the answer before the teardown | **A** | The 3.4 % of the 196 lines alone would be B; the measurement in turn of two builds of the same kind and the Mac (R57) carry it |
| R55 | `B:1639`; `CL:1150` | 24 pages saved in turn; first request of a new page | 13.3 to 15.3 beside 16.9 to 17.9 ms; 18.965 → 15.102 ms | -18 %; -20 % | both checkout in turn | yes: the seed held once | **A** | |
| R56 | `B:1555`; `B:1676`; `CL:1151` | memory of the server | 43.4 beside 82.7 MiB; 9.8 to 13.0 beside 60.4 to 110.0 MiB | -48 %; about an eighth | in turn | yes | **A** | |
| R57 | `B:1602`; `CL:1154` | on a Mac | first request of a new page 8.06 → 6.68 ms, 24 pages 8.54 → 7.07 ms; p95 of 190 lines 5.232 → 5.589 ms | -17 %; -17 %; +6.8 % | 0.1.26 installed beside the candidate | yes for the medians | **A** | The higher p95 is given without a cause |
| R58 | `B:1559`; `CL:1110`, `CL:1152` | memory of four analysis processes after 20,000 | 322.1 beside 279.0 MiB | +15.4 % | inst/co, one run each | "the cause was not found" | **A** | See R10 and its caveat |
| R59 | `B:1697`; `CL:1117` | jemalloc in a laboratory copy | request after a save 1.5 to 1.8 ms slower; 72.6 beside 136.3 MiB | about +25 % of 6.5 ms; -47 % | laboratory copy | yes | **A** | |
| R60 | `B:1712`; `CL:1119` | settings of the allocator | 3.5 to 4.5 ms, 1 to 1.5 ms, 6 ms after a save | not stated as percentages | same program, settings | yes | **A** | |
| R61 | `B:1703`; `CL:1108`; table `B:1793` | first start with `base64` | 264 to 288 beside 252 to 273 ms, "12 to 15 ms above 0.1.25" | +5.1 %, the ranges overlap | inst/co, five starts each | yes: "the price of compiling a crate in a process of Rusterpret's own" | **C** | Five starts, overlapping ranges; `strsim` lay inside the spread. The laboratory copy with jemalloc closing "half of it" is the only support |

## 0.1.26 to 0.1.23

| ID | Where | Row | New beside old | Δ | Builds | Cause in the program claimed | Class | Remark |
| --- | --- | --- | --- | ---: | --- | --- | --- | --- |
| R62 | `B:1775` "The same call through four ways in 0.1.26" | request after a save, 8 and 196 lines | 7.237 to 7.622 beside 7.078 to 7.168; 37.044 to 37.541 beside 36.717 to 37.361 ms | +4.3 %; +0.7 % | two passes, hours apart | no: "whether the difference is the program or the hours ... was not measured" | **C** | 0.1.27 measured the two in turn: about 0.1 ms, inside the spread (`B:1690`) |
| R63 | `B:1803` | three slow changes of `Cargo.toml` | "0.1.25 has no such start among its ten" | not stated | inst/co | implied | **C** | Withdrawn in 0.1.27 (`B:1691`): "That sentence was wrong to conclude anything from ten starts" |
| R64 | `B:1893` "The same call through four ways in 0.1.25" | request after a save | 7.078 to 7.168 beside 7.005 to 7.103; 36.717 to 37.361 beside 36.090 to 36.628; 36.230 to 36.432 beside 37.389 to 39.914 ms | +1.0 %; +1.9 %; -6.0 % | two passes, hours apart | no: "was not measured" | **B, text agrees** | |
| R65 | `CL:1448` "Measured" of 0.1.24 | eight lines "faster and were not looked into": fib(27); step limit; `integers.rs`; `math.rs`; `collections.rs`; `abstractions.rs`; `details.rs`; type error | 31.268 to 31.491 beside 31.796 to 32.547; 483.3 to 484.5 beside 490.6 to 497.6; 8.373 to 8.431 beside 8.646 to 8.713; 3.117 to 3.214 beside 3.221 to 3.346; 0.987 to 1.007 beside 1.024 to 1.040; 0.365 to 0.378 beside 0.384 to 0.417; 0.788 to 0.817 beside 0.827 to 0.839; 10.365 to 10.398 beside 10.459 to 10.558 ms | -2.5 %; -2.1 %; -3.2 %; -3.6 %; -3.4 %; -7.2 %; -3.7 %; -1.2 % | inst/co | no: "Nothing in this version was written for speed" | **B** | Eight rows the same way in one comparison of two builds: the picture of one build at the fast end |
| R66 | `CL:1450`, `CL:1451`; `B:2111` | a crate compiled again behind the interface | 197 to 213 beside 99 to 103 ms; 279 beside 101 ms | about +100 %; +176 % | inst/co, one pass | yes: cargo takes the crate for stale | **A** | |
| R67 | `B:2163`; `CL:1553`, `CL:1592` | every preparation of a page, candidate `c2b8dc0` | "2.6 ms longer than with 0.1.22", in all three pairs | about +40 % of 6.5 ms; the times of the pairs are not stated | inst/co | yes: a kept list had the length six instead of seven; corrected in `873a999` | **A** | Far above the cut of a build, the cause named in the code and the difference gone after the correction (6.52 to 6.65 beside 6.44 to 6.69 ms) |
| R68 | `CL:1554` "Measured" of 0.1.23 | "Three lines are faster and were not looked into": `math.rs`; `integers.rs`; step limit | 3.115 to 3.198 beside 3.374 to 3.404; 8.305 to 8.394 beside 8.911 to 9.426; 488.8 to 491.4 beside 517.1 to 524.4 ms | -6.9 %; -8.9 %; -5.9 % | inst/co | no | **C** | More than twice the 2.5 %. The installed 0.1.23 took 490.6 to 497.6 ms at the step limit in the measurement of 0.1.24, so the lower level stayed with the installed program. 0.1.23 added a store per call to the interpreter. Whether the gain is the code or the build was never asked |
| R69 | `B:2173`; `CL:1550` | unchanged request of the 7-line page | 0.145 to 0.147 and 0.158 to 0.193 ms; in the pass before 0.190 to 0.196 and 0.153 to 0.184 ms | two levels about 15 to 25 % apart | inst/co | no: "two levels that do not follow the program" | **C** | Not explained. It makes every claim about this row (R41, R97, R102, R114) unsafe |
| R70 | `CL:1551`; tables `B:2348`, `B:2365` | a request that fails, through the HTTP API | under load 0.444 to 0.501 beside 0.372 to 0.431 ms; quiet 0.446 to 0.447 beside 0.432 to 0.439 ms; `chained` through the browser, quiet, with the same bytes: 0.444 to 0.452 beside 0.409 to 0.425 ms | +17.7 %; +2.5 %; +7.4 % | inst/co | yes: "carries more through the interface" (873 beside 496 bytes) | **C** | The bytes are a fact. On the quiet machine the price is 2.5 %, and a row with the same bytes moved by more |

## 0.1.22 to 0.1.18

| ID | Where | Row | New beside old | Δ | Builds | Cause in the program claimed | Class | Remark |
| --- | --- | --- | --- | ---: | --- | --- | --- | --- |
| R71 | `B:2589`; table `B:2599` | unchanged request, five local libraries | 0.63 beside 0.61 ms, median of 20 rounds | +3.3 % | inst/co | yes: "for the manifest of every local library the server now asks whether it is a link" | **B** | 0.02 ms for five calls of the system, between two builds; the calls were not counted or timed apart |
| R72 | `B:2593` | unchanged request with 205 members | 5.02 beside 0.72 ms | about sevenfold | same program | yes: reads every manifest | **A** | |
| R73 | `B:2418` | `system.rs`; `doubled.rs` | 0.520 to 0.535 beside 0.498 to 0.506; 0.146 to 0.159 beside 0.161 to 0.194 ms | +5.1 %; -14.1 % | inst/co | no: "not looked into" | **C** | |
| R74 | `B:2655` "Requests in 0.1.21" | step limit | 525.09 to 529.08 beside 519.88 to 522.57 ms | +1.1 % | inst/co, then four programs in turn | no: "the same source, another program" | **B, text agrees** | An early form of the finding of 0.1.40: only the program `cargo install` builds was faster |
| R75 | `B:2832` | start with a lockfile that names a package of another target, earlier form | 344.11 beside 317.11 ms | +8.5 % | builds of both forms, 20 rounds | yes: cargo asked once more | **A** | |
| R76 | `B:3012` "A project with a library from crates.io in 0.1.20" | preparation of the dependencies | 114.61 to 118.42 beside 310.23 to 314.66 ms; before the correction 490.43 to 523.66 ms; on a Mac 869 beside 495 ms | -63 %; +63 %; +76 % | inst/co in turn | yes: cargo's cache switched off, 27 starts of the compiler; `rustc -vV` 16.3 beside 9.3 ms | **A** | |
| R77 | `B:3137` "Requests in 0.1.19" | form stored already | "0.02 ms lower in 0.1.19" | about -5 % of 0.42 ms; the ranges are not stated in the passage | inst/co | no | **C** | The same row lay 0.03 ms higher with 0.1.18 (R78) and moved by 15 % in 0.1.11 (R102) |
| R78 | `B:3342`; `CL:2797` | form stored already | "0.03 ms higher in all three runs"; ... to 0.432 beside 0.390 to 0.411 ms | about +7 % | inst/co | no: "its cause was not looked for" | **C** | |
| R79 | `B:3449` "A project with a library from crates.io in 0.1.18" | later start, change of `Cargo.toml`; unchanged request of a project | "10 to 20 ms longer than in 0.1.17"; 0.45 to 0.51 beside 0.38 ms | about +4 to 7 % of 270 to 300 ms (base from 0.1.17); +26 % | inst/co in turn | yes: one more call of cargo and a shell; two questions per missing file | **A** | Processes started, not the interpreter |

## 0.1.17 to 0.1.14

| ID | Where | Row | New beside old | Δ | Builds | Cause in the program claimed | Class | Remark |
| --- | --- | --- | --- | ---: | --- | --- | --- | --- |
| R80 | `B:3704`, `B:3598`; `CL:3265` | request after a change of the small page | 6.805 to 7.335 beside 6.650 to 7.231 ms over four ways; in the benchmark 6.503 to 6.554 beside 6.382 to 6.529 and 8.069 to 8.233 beside 7.995 to 8.093 ms | +1.9 %; +1.1 %; +1.3 % | inst/co in turn | yes: "It is the check of the page at every preparation" | **B** | 0.1 to 0.2 ms. In the same section the large page overlaps, though the check walks more there, and the answer with a diagnostic lies 1.4 % lower without a cause (R81) |
| R81 | `B:3595` | answer with a diagnostic | 10.289 to 10.349 beside 10.359 to 10.563 ms | -1.4 % | inst/co | no | **B** | |
| R82 | `B:3642` | five ordinary pages below 0.1.16 | `doubled.rs` 0.165 to 0.168 beside 0.177 to 0.191 ms; the four others not stated in the passage | -9.5 % | inst/co | no: "was not looked into" | **C** | |
| R83 | `B:3776` "A project with a library from crates.io in 0.1.17" | later start; change of `Cargo.toml` | 273.82 to 285.10 beside 267.21 to 272.82; 273.18 to 276.23 beside 263.63 to 264.40 ms; the build without the call 263.32 to 271.56 and 262.06 to 265.42 ms | +3.5 %; +4.0 % | three programs in turn, one of them 0.1.17 without the call | yes: one more process of cargo | **A** | The arm without the call is the same source built the same way and reaches the times of 0.1.16; a process of cargo does not depend on the cut of Rusterpret |
| R84 | `B:3782` | change of the page of a project | 7.24 to 7.77 beside 7.13 to 7.21 ms | +4.7 % | three programs in turn | no: "the call is not what a change of the page pays" | **C** | The arm without the call took 7.30 to 7.52 ms |
| R85 | `B:3819` | first request after a start with a crate | 39 to 40 ms with `pxfm`, 5 to 6 ms with `linux-raw-sys`; without the cache 39.6 beside 9.0 ms | fourfold without the cache | `e8ab26d` beside 0.1.17 | yes: the check of a crate | **A** | |
| R86 | `B:3877`, `B:3911` | build; size | 11.3 to 11.8 beside 10.3 to 10.4 s; 196,648 bytes more | +11.6 %; +10.1 % as stated | fresh installations | yes for the size | **A** | |
| R87 | `B:3987` "Requests in 0.1.16" | answer with a diagnostic | 10.454 to 10.640 beside 10.335 to 10.466 ms | +1.4 % | inst/co | yes: "It is the path on which the analysis now records the data of the diagnostic" | **B** | The same row lay 1.4 % lower in 0.1.17 and 1.2 % lower in 0.1.24 without a cause |
| R88 | `B:4194` | build | 10.3 to 10.4 beside 9.3 to 9.7 s | +8.9 % | fresh installations | no | **A** | |
| R89 | `B:4298` "Requests in 0.1.15" | third run of one program: fib(27); step limit | 38.57 beside 33.42 to 34.22 ms; 538.1 beside 513.4 to 520.5 ms | +14 %; +4.1 % | one program | no: "was not looked into" | **C** | One binary, one run, like R27 and R120 |
| R90 | `B:4350`, `B:4389` | `collections.rs`; unchanged large page through the HTTP API | 1.056 to 1.065 beside 1.045 to 1.055; 0.585 to 0.587 beside 0.580 to 0.582 ms | +1.0 %; +0.9 % | inst/co; sections | no: "Why was not looked into" | **B** | Reported as "lay higher in every run" |
| R91 | `B:4559` "The start check, measured again in 0.1.15" | same page from `serve`; start of a session | 21.15 to 21.40 beside 23.35 to 23.50 ms; 8.37 to 8.42 beside 7.72 to 8.35 ms | -9.3 %; +4.2 % | two commits, before and after a restart | no: "comes with the restart of the machine and not with the code"; the session "was not measured apart" | **C** | A restart moved a row by 9 % |
| R92 | `B:4505`, `B:4528` | build; size | 9.3 to 9.7 beside 8.8 to 8.9 s; 130,216 bytes more | +7.3 %; +7.5 % as stated | fresh installations | yes for the size | **A** | |
| R93 | `B:4640` "Requests in 0.1.14" | fib(27) | 33.41 to 33.59 beside 33.61 to 33.70 ms | -0.5 % | inst/co | no: "why it lay lower was not looked into" | **B** | |
| R94 | `B:4691` | `waiting.rs`; `details.rs` | 0.220 to 0.230 beside 0.253 to 0.262; 0.829 to 0.845 beside 0.858 to 0.879 ms | -12.6 %; -3.6 % | inst/co | no: "The interpreter did not change" | **C** | 12.6 % is beyond what two builds have shown |

## 0.1.13 to 0.1.8

| ID | Where | Row | New beside old | Δ | Builds | Cause in the program claimed | Class | Remark |
| --- | --- | --- | --- | ---: | --- | --- | --- | --- |
| R95 | `B:4923` "Ordinary pages in 0.1.13" | `examples/vorgaenge`; `collections.rs`; `integers.rs` | 0.325 to 0.330 beside 0.337 to 0.367; 1.058 to 1.084 beside 1.095 to 1.109; 8.71 to 8.91 beside 9.14 to 9.17 ms | -7.0 %; -2.8 %; -3.8 % | not stated | no: "The interpreter did not change" | **C** | In the first pass two of the three overlapped |
| R96 | `B:5078` | size | 211,136 bytes more, 58,721 of them the files of the playground | +13.9 % as stated | installed | partly | **A** | |
| R97 | `B:5232`, `B:5269` "One more open folder per request in 0.1.12" | prepared 7-line page; its fastest request | 0.179 to 0.206 beside 0.144 to 0.198 ms; 0.140 to 0.151 beside 0.134 to 0.135 ms, "6 to 16 µs" | +12.6 % (ranges overlap); +4.5 to 11.9 % | benchmark: not stated; side by side: both built the same way | yes: "The reason is one more open folder per request" | **C** | The three more calls of the system are counted with `strace`. Both built the same way, the difference did not show (0.273 to 0.312 beside 0.273 to 0.306 ms), and "how much of it the three calls take was not measured apart". The row has two levels (R69) |
| R98 | `B:5309` | `math.rs` | 3.43 to 3.47 beside 3.33 to 3.38 ms | +2.8 % | then three programs side by side | no: "no order that follows the code" | **B, text agrees** | |
| R99 | `B:5372` | size | 32,832 bytes more | +2.2 % as stated | installed | yes | **A** | |
| R100 | `B:5503` "Requests in 0.1.11" | fib(27) | 33.47 to 33.78 beside 32.36 to 33.37 ms | +2.3 % | then five builds side by side | no: "Built in the same way, 0.1.11 is as fast as 0.1.10; the difference follows the build" | **B, text agrees** | The installed 0.1.10 took 31.55 and 31.38 ms, every local build of its own code 32.26 to 33.34 ms: 2.3 to 6.2 % |
| R101 | `B:5563` | `numbers.rs`; `math.rs` | 0.465 to 0.531 beside 0.454 to 0.461; 3.41 to 3.46 beside 3.33 to 3.35 ms | +8.9 %; +2.8 % | then side by side | no: "no order that follows the code" | **B, text agrees** | |
| R102 | `B:5497`, `B:5523` | prepared 7-line page; edit of 59 lines; form stored already | 0.144 to 0.165 beside 0.174 to 0.194; 8.09 to 8.17 beside 8.26 to 8.37; 0.415 to 0.420 beside 0.477 to 0.507 ms | -16.0 %; -2.2 %; -15.1 % | not stated | no; given as "or less", "a case that is stored already less" | **C** | 15 to 16 % in two small rows with no change named for them |
| R103 | `B:5746`, `B:5800` "Requests in 0.1.10", "Ordinary pages in 0.1.10" | fib(27); `shapes.rs`, `math.rs`, `integers.rs` | 33.78 to 34.28 beside 33.31 to 33.48 ms; 0.378 to 0.428 beside 0.370 to 0.376; 3.39 to 3.44 beside 3.36 to 3.38; 8.99 to 9.09 beside 8.93 to 8.96 ms | +1.9 %; +8.0 %; +1.3 %; +1.1 % | then four builds of the same kind side by side | no: "moves from build to build and not with the code" | **B, text agrees** | |
| R104 | `B:5808` | candidate `38ea394`, nine prepared pages | 0.18 to 0.69 ms longer | not stated as a percentage; `numbers.rs` is about 0.45 ms | builds side by side | yes: every request opened 13 sources of the library, seen with `strace`, corrected | **A** | |
| R105 | `B:5861` "The same call through four ways in 0.1.10" | unchanged small page through the HTTP API; four lines after a change | 0.379 to 0.381 beside 0.307 to 0.325 ms; 7.05 to 7.10 beside 6.78 to 6.90 ms; 37.42 to 37.76 beside 36.67 to 37.32 ms | +20.3 %; +3.4 %; +1.6 % | sections eight hours apart | no: the benchmark in turn finds them as fast | **C** | The 20 % of the small page is "the value of the section of 0.1.8 again": this row has two levels as well |
| R106 | `B:6059` "An instruction slower by the layout of an error" | fib(27), candidate `703bb68` | in the benchmark 35.0 to 35.5 beside 33.3 to 34.3 ms, step limit 539 to 545 beside 508 to 525 ms; side by side 35.179 to 35.410 beside 31.435 to 32.303 ms, and 31.438 to 31.840 ms with `Fault::Waited(String)` | +4.3 %; +4.9 %; side by side +10.7 % | six programs built the same way, in turn | yes: the layout of `Fault` | **A** | One factor switched in the same build; 10.7 % is four times the cut of a build. The 4.3 % of the benchmark alone would not have carried it |
| R107 | `B:6050` | `collections.rs` | 1.062 to 1.105 beside 1.036 to 1.051 ms | +3.8 % | then side by side, 0.1.8 twice | no: "Side by side the two versions took the same time" | **B, text agrees** | |
| R108 | `B:6118` | unchanged small page through the HTTP API; browser after a change | 0.307 to 0.325 beside 0.379 to 0.380 ms; 6.78 to 6.90 beside 6.98 to 7.02 ms | -16.7 %; -2.3 % | sections two days apart | no | **C** | "Two lines lie lower", without a word about the two days in that bullet |
| R109 | `B:6264`, `B:6377` "Requests in 0.1.8", "The same call through four ways in 0.1.8" | list read from the store; MCP over standard input | 0.407 to 0.436 beside 0.384 to 0.404 ms; 0.102 to 0.107 beside 0.085 to 0.089 ms | +7.0 %; +20.1 % | then side by side | no: "comes from the runs, not from the version", "from the hours between the two measurements" | **C** | Both gone side by side. 7 and 20 % between two measurements with no difference of the programs |
| R110 | `B:6302` | `math.rs`; `integers.rs` | "faster in every run", by 2.1 to 4.2 % and 1.5 to 4.5 % | as stated | not stated | no: "two builds of one interpreter differ by a few percent" | **B, text agrees** | |
| R111 | `B:6334` "The spelling of an address, side by side" | page through a link to a folder of 1,000 files | 0.32 to 0.33 ms longer | about +100 % of a request of 0.3 ms | side by side, how built not stated | yes: the folder is read | **A** | |
| R112 | `B:6329`, `B:6332` | a page or a file; a file through a link | at most 0.010 ms more; 0.013 to 0.014 ms longer | about +3 to 5 % of 0.3 ms; the base is not stated in the passage | side by side, how built not stated | yes: the folder of the link is read | **C** | Rows of one pair of programs set against each other, which takes the build out; the size is that of the spread of the Python client |
| R113 | `B:6428` | preparations, `endurance` | 36.4 to 36.5 beside 36.2 to 36.3 ms; 103.8 to 103.9 beside 102.1 to 103.2 ms | +0.6 %; +1.2 % | sections eight hours apart | no: "the preparation did not change" | **B, text agrees** | |

## 0.1.7 to 0.1.4

| ID | Where | Row | New beside old | Δ | Builds | Cause in the program claimed | Class | Remark |
| --- | --- | --- | --- | ---: | --- | --- | --- | --- |
| R114 | `B:6703`, `B:6752` | request on a reused version | 0.161 to 0.204 beside 0.142 to 0.160 ms | +20.9 % | then side by side | no: "No difference shows" | **C** | Higher in every run and gone side by side: the two levels of R69 |
| R115 | `B:6744` "Ordinary pages in 0.1.7" | `math.rs`; `integers.rs`; `abstractions.rs` | "faster in every run", by 2.2 to 5.5 %, 0.4 to 2.0 % and 0.2 to 12.1 % | as stated | not stated | no: "two builds of one interpreter differ by 1 to 3 percent, and single runs by more" | **B, text agrees** | |
| R116 | `B:7012`, `B:7044`; table `B:7036` | `math.rs`; `integers.rs`; `system.rs` | 3.325 to 3.364 beside 3.142 to 3.193; 8.704 to 8.847 beside 8.546 to 8.611; 0.485 to 0.487 beside 0.472 to 0.481 ms. Side by side: 0.1.5 installed 3.149 to 3.210, the same source built in a checkout 3.274 to 3.322, 0.1.6 3.360 to 3.414 ms | +5.6 %; +2.3 %; +2.0 %. Checkout beside installed +3.7 %; 0.1.6 beside the checkout of 0.1.5 +2.7 % | inst/co, then four programs side by side | yes: "About half of the difference of `math.rs` comes from building, the other half from the code" | **B** | The half given to the code is 1.5 to 4.3 % between two builds of two sources, and the text adds "The two ranges overlap". The same table shows 3.7 % between two builds of one source |
| R117 | `B:7049` | `math.rs`, the code for files moved out of the function | 3.437 to 3.462 beside 3.360 to 3.414 ms | +1.8 % | both checkout | yes: "made it slower, in all three series, so the size of that function is not the reason" | **B** | A conclusion about the code from 1.8 % between two builds |
| R118 | `B:6945`, `B:7051`; M7 | process start | 7.24 to 7.39 beside 6.79 to 6.93 ms in the benchmark; side by side 6.37 to 6.52 beside 6.34 to 6.48 ms | +6.6 %; side by side +0.3 % | inst/co | no: "The difference in the benchmark is not explained" | **C** | Open since 0.1.6 |
| R119 | `B:7137` | one client on a busy machine | 103.8 to 104.5 beside 102.1 to 103.1 ms | +1.5 % | sections three hours apart | no: "not looked into further" | **B, text agrees** | |
| R120 | `B:7240` "Requests in 0.1.5" | one run of 0.1.5: fib(27); step limit | 36.68 ms and 555.4 ms, 174.2 beside 183.3 and 182.9 million steps per second | -5 % in steps per second | one program | no: "single runs of one build differ by more than two builds do" | **C** | Direct comparison: 34.51 and 34.52 beside 34.62 and 34.40 ms |
| R121 | `B:7326`, `B:7332` | change of the large page; unchanged small page through the interface | 37.29 to 37.62 beside 37.09 to 37.17 ms; 0.381 to 0.395 beside 0.377 to 0.378 ms | +0.9 %; +2.8 % | sections four hours apart | no: the benchmark in turn "shows no difference" | **B, text agrees** | |
| R122 | `B:7472`, `B:7563`, `B:7606` | request after an edit; preparations | 6.33 to 6.57 beside 10.04 to 10.17; 36.13 to 36.40 beside 40.89 to 41.28 ms; "9 to 14 percent less" | -36 %; -11.7 % | not stated | yes: the kept functions are sent once, 973 × 0.004 ms = 3.9 ms | **A** | |
| R123 | `B:7585`, `B:7637` | memory of the server and of all processes | 2.1 to 2.4 MiB less; 32.6 beside 36.0 MiB; 517 to 574 beside 616 to 674 MiB | -9 %; -15 % | not stated | yes | **A** | |

## 0.1.3 to 0.1.0

| ID | Where | Row | New beside old | Δ | Builds | Cause in the program claimed | Class | Remark |
| --- | --- | --- | --- | ---: | --- | --- | --- | --- |
| R124 | `B:7724` "Requests in 0.1.3" | cost of a kept library function at a preparation | 8.8 to 9.2 → 9.8 to 10.0 ms (0.1.2) and 8.9 to 9.5 → 10.1 to 10.6 ms (0.1.3) for 242 more functions | 0.7 to 1.2 ms in each program, about 0.004 ms a function | inside one program each | yes | **A** | Measured inside one binary, so no build is compared; 0.1.4 confirmed it by taking it away (R122) |
| R125 | `B:7719`, `B:7735`, `B:7738`, `B:7740` | edit of 7, 59, 196 lines and of a module; first request of a fresh process; step limit | 9.98 to 10.07 beside 9.68 to 9.89; 11.71 to 11.99 beside 11.32 to 11.62; 41.15 to 41.21 beside 40.40 to 40.80; 29.05 to 29.60 beside 28.53 to 28.76; 34.59 to 34.88 beside 33.52 to 34.35; 520 to 525 beside 512 to 516 ms | +2.5 %; +3.3 %; +1.4 %; +2.4 %; +2.4 %; +1.7 % | not stated | yes for 0.2 ms (49 functions); "for what goes beyond 0.2 ms no cause was isolated"; the first request "for the same reason"; the step limit "was not isolated" | **B** | Of 0.1 to 1.1 ms only 0.2 ms follow from R124. The rest, the first request and the step limit are of the size of a build |
| R126 | `B:7783`, `B:7822` | unchanged call | 0.377 to 0.378 beside 0.370 to 0.371; 0.574 to 0.576 beside 0.558 to 0.562; 0.090 to 0.109 beside 0.084 to 0.102 ms | +1.9 %; +2.7 %; +7.0 % (ranges overlap) | not stated | yes: "That is the price of the start and the end of the runtime around every page, 2 percent of a call over HTTP and 7 percent of a call over standard input" | **B** | The 439 more steps are counted and stand. At 190 million steps per second they are about 2.3 µs (computed here); the 6 to 21 µs given as their price are not shown to be theirs |
| R127 | `B:7869` | preparations, `endurance` | 41.8 to 42.0 beside 41.3 to 41.6 ms; 114 to 116 beside 112 to 114 ms | +1.1 %; +1.8 % | not stated | implied by the section | **B** | "up to 2 percent longer than in 0.1.2" |
| R128 | `B:7900` | memory | server 35.6 to 36.0 beside 34.9 to 35.3 MiB; all processes 616 to 674 beside 574 to 653 MiB | +2.0 %; +5.1 % | not stated | yes: 49 functions per page | **A** | Memory; the ranges of the second overlap |
| R129 | `B:7971`, `B:8017` | page with a module; fib(27); `waiting.rs`; `math.rs` | 28.76 to 29.18 beside 28.47 to 28.65; 33.73 to 33.85 beside 32.91 to 33.40; 0.209 to 0.250 beside 0.197 to 0.201; 3.17 to 3.32 beside 3.12 to 3.14 ms | +1.4 %; +1.9 %; +15.3 %; +3.7 % | not stated | no: "the cause was not isolated", "not a property of the version" | **B, text agrees** | |
| R130 | `B:8086`, `B:8143`, `B:8162` | size; build; memory of the server | 30 % larger, 1.7 s longer to build; 34.9 to 35.3 beside 34.5 MiB; first series: the log as allocations | as stated | not stated | yes | **A** | |
| R131 | `B:8211`, `B:8334`, `B:8365` | first request of a fresh process; first preparation; memory before the first page | 33.5 to 33.8 beside 114.5 to 115.5 ms; 86 to 94 beside 156 to 158 ms; 30 beside 123 to 124 MiB | -71 %; -43 %; -76 % | installed 0.1.0 beside the checkout of 0.1.1 | yes | **A** | |
| R132 | `B:8235` | first request after a pause | 1.6 to 3.8 ms slower | about +6 to 15 % of 26 ms | as R131 | yes: the first request is now the first work of the compiler | **A** | The reason follows from R131 and was not measured apart |
| R133 | `B:8216`, `B:8266` | edit of the page with a module; `integers.rs`; `math.rs` | 0.7 to 1.3 ms faster; 8.508 to 9.162 beside 8.348 to 8.431; 3.181 to 3.466 beside 3.100 to 3.170 ms | about -2.5 to -4.5 %; +5.3 %; +6.0 % | installed 0.1.0 beside the checkout of 0.1.1, said so | no: "not claimed as a gain"; "What is compared are two builds" | **B, text agrees** | The first place that names installed against checkout as the reason |
| R134 | `B:8520` to `B:8546`, `B:8701` to `B:8719` | 0.1.0 against 0.0.3 | edit 9.8 to 10.0 beside 19.1 to 19.4 ms; 196 lines 40.8 to 41.7 beside 56.6 to 56.8 ms; first request 77 to 82 ms longer; 2.8 beside 1.2 MiB per page | -49 %; -27 %; +130 % | installed 0.0.3 beside the checkout | yes | **A** | fib(27) "did not change", the ranges overlap |

## 0.0.3 to 0.0.1

| ID | Where | Row | New beside old | Δ | Builds | Cause in the program claimed | Class | Remark |
| --- | --- | --- | --- | ---: | --- | --- | --- | --- |
| R135 | `B:8782`, `B:8793`, `B:8893` | interpreting; edit; pages that use the heap | 2.3 to 2.4 times as fast; edit 3.0 to 3.1 times slower; 0.23 to 0.30 ms sooner | as stated | two builds | yes | **A** | |
| R136 | `B:8805` | "One more kind of instruction cost 10 percent" | fib(27) 37.171 to 37.590 ms with it; the runs of the table without it, 33.2 to 34.2 ms in the nine quiet runs (`B:8940`) | +10.9 % | two builds, not in turn | yes | **C** | 10 % is far above the cut of a build, but single sessions of one binary have run 5 to 16 % slower (R27, R89, R120), and here three runs of one build stand beside three of another. No arm switched the instruction alone |
| R137 | `B:8828` "The published binary" | fib(27) | 33.9 to 34.5 beside 33.1 to 34.0 ms in alternating blocks | "1 to 4 percent" as stated | two builds of one interpreter | no: "Builds of the same loop differ by a few percent with the placement of their machine code" | **B, text agrees** | The effect of 0.1.40, written down in 0.0.3 |
| R138 | `B:8999` "The separate analysis process" (0.0.2) | fib(27) | "2 to 7 percent slower" | as stated | 0.0.1 as published beside 0.0.2 | hinted: "did not change apart from one more kind of value. The cause was not looked for" | **C** | Up to 7 %; the interpreter was replaced in 0.0.3 |
| R139 | `B:8987` | first request after an edit | "fell by 1.0 to 1.7 ms" | base not stated in the passage | as R138 | yes, with "That explanation fits the numbers and was not measured separately" | **C** | |
| R140 | `B:9091` (0.0.1) | fib(27) after pages and sites | "about 7 percent slower" | as stated | two states of the code on a Mac in use | yes: the values became larger | **C** | Machine in use, runs of different hours |

## What the texts show beside the cut of a build

These are not claims about a version; they bound what any of the claims above can carry.

- One binary through a whole measurement 15 to 16 % slower in what only interprets (R27), single
  runs 5 % and 14 % slower (R120, R89). None explained.
- The request on a reused version of 7 lines lies at two levels, about 0.145 to 0.160 ms and 0.168
  to 0.200 ms, in every program (R69); three runs of the benchmark do not separate them (R5).
- A restart of the machine moved rows by 9 % (R91) and, in 0.0.3, a preparation by 19 to 29 %
  (`B:8757`); the folder of a page moved an edit by 1.5 ms one way and 1.2 ms the other
  (`B:948`, `CL:687`).
- Sections measured hours or days apart differed by 4 to 20 % in small rows with no difference of
  the programs (R62, R105, R108, R109).

## Summary

140 entries.

| Class | Entries | Of them |
| --- | ---: | --- |
| A, stays shown | 46 | memory, size, build time, counted calls of cargo, and differences far above the cut of a build with one factor switched |
| B, not shown because of the cut of the build | 57 | 30 where the passage itself already says so ("B, text agrees"), 27 that stand without a reservation or name a cause in the program |
| C, unclear | 37 | mostly differences of 5 to 20 % that nobody looked into, and conclusions from rows with two levels |

The 27 entries of class B that the passage does not withdraw: R1, R2, R3, R6, R7, R9, R14, R15,
R16, R17, R18, R34, R36, R45, R47, R65, R71, R80, R81, R87, R90, R93, R116, R117, R125, R126,
R127. R1 to R3, R7, R9, R14, R16 and R17 are corrected by a paragraph elsewhere in the same
section, not in the sentence itself.

Those that name a cause in the program for a difference of this size, and are therefore the ones
to correct first:

1. **R116, 0.1.6, `math.rs`:** "the other half from the code" (2.7 % between two builds), and R117
   beside it.
2. **R80, 0.1.17, the request after a change of a small page:** "It is the check of the page at
   every preparation" (0.1 to 0.2 ms, 1.1 to 1.9 %), installed against checkout.
3. **R17 with R9 and R7, 0.1.39 and 0.1.40:** "the cause" of the 2.3 % is still given as the new
   code of the preparation in `BENCHMARKS.md` (0.1.39, "Added on 2026-12-26, the cause"), in M13
   ("the cause found") and in the mistakes of 0.1.40; the corrections stand beside them.

After these: R126 (0.1.3, the 2 percent of the runtime around a page), R125 (0.1.3, what goes
beyond 0.2 ms), R87 (0.1.16, the diagnostic), R71 (0.1.22, 0.02 ms for the question about a link).

Largest differences of class B that stand without any reservation and without a cause: R36
(0.1.35, fib(27) -3.3 % and the step limit -3.6 %), R65 (0.1.24, eight lines), R45 (0.1.30,
fib(27) -2.6 %).

The brief asked about these in particular:

- 0.1.23, the 2.6 ms per preparation: class A (R67). The three lines "faster and not looked into"
  of the same version are class C (R68) and are the largest open difference between two installed
  versions: the step limit fell from 517 to 524 ms to 489 to 498 ms and stayed there.
- 0.1.27: the early answer stands (R54, A); M1 stands as memory with a caveat (R10, R58); M2 is
  class C (R11).
- 0.1.36 beside 0.1.37, 36.6 beside 31.2 ms: class C (R27). The text already says it is no gain;
  the cut of a build cannot explain 15 % in one binary.
- 0.1.5 and 0.1.6, 0.8 to 7.1 % slower: class B (R116), with the cause claimed for half of it.
- M5 is the rule that 0.1.40 confirmed; M11 compares no versions and quotes a level of fib(27)
  that is out of date.

Not checked: the raw files under `research/`; the five translations; the tables of `BENCHMARKS.md`
row by row (only where a passage pointed to one); the "Measured" sections of the changelog outside
0.1.40, 0.1.27, 0.1.24 and 0.1.23 beyond the search by words.
