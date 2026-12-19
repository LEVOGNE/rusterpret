The pass of measure.py on c2b8dc0, 2026-12-19 from 13:34, stopped by the developer after its phase
`benchmarks`: benchmark-older-<n>.txt is 0.1.22 as installed, benchmark-<n>.txt the build of c2b8dc0.
The first request after an edit took about 2.6 ms longer with c2b8dc0 in all three pairs, for a page
that compiles (7 lines: 6.50, 6.59, 6.58 ms beside 9.07, 9.30, 9.21 ms; 59 lines: 8.30, 8.39, 8.20
beside 10.98, 11.06, 11.05), and not for one that does not (the diagnostic: 10.20, 10.55, 10.38
beside 10.46, 10.39, 10.36).

The cause, found by reading: the correction of `panic_any` had added a seventh function to the list
of functions around a request (`payload_as_str` of the library), and `Program::AROUND`, the length a
kept list has to have to be taken again, stayed 6. So no preparation took the kept list, and each
one looked the seven functions up in the modules of the standard library again.

The correction sets the length to 7, and the list is an array of that length, so the compiler holds
the two together. One run of the benchmark each, after it, in this order (medians, ms):

                                   corrected   0.1.22   corrected
request after an edit, 7 lines       6.505      6.673     6.551
request after an edit, 59 lines      8.335      8.351     8.378
the diagnostic of a type error      10.316     10.320    10.227
an unchanged request, 7 lines        0.154      0.172     0.189

A pass before this one, also on c2b8dc0 and begun at 12:57, was stopped by the developer after 35
minutes for the same difference in its first pair and then taken for a difference between two runs,
because a file of the second pair was read while the pass was rewriting it. It was the same finding.
