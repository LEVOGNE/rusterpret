# A red run of quick on 2026-12-29, and its cause

`quick` on the work for P41 was red in one test that the work did not touch:
`an_analysis_process_whose_server_was_killed_ends_before_it_writes_its_seed`, with
`a size: Os { code: 2, kind: NotFound }` (`acceptance-red.txt`, `quick-p41-red.txt`).

The test copies the prepared library out of the cache folder all tests share. It listed the folder
and then asked for the size of each file. A file another test laid there and removed again between
the two steps ended the test. That is a fault of the test, not of the program.

The cause was forced, not guessed: a loop that lays 200 empty files in that folder and removes them,
beside the test run alone twelve times. Before the change 4 of 12 runs were red with the same
message at the same line; after it 12 of 12 were green under the same loop.

The change: a file that is gone when it is copied is passed over, and every other failure of the
copy still ends the test and names the file. Which test lays the file that vanished in the red run
is not known.
