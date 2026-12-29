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

## A second red run the same day: a place found by a process number

`quick` on the work for H8 was red in `a_new_server_leaves_the_runs_of_a_living_server_and_removes_those_of_an_ended_one`,
in the part that runs the new and changed tests under `aarch64-apple-darwin`. The test finds the
folder of the calls of its project by the lock named after the number of its server. The cache
folder of the tests held a lock of that number from 05:08 the same day, in the place of another
project, left by a killed server (`stale-lock-listing.txt`: the lock of 05:08 beside the files the
test laid there at 07:57). The test laid its files in that place, and the server never looked there.

Four tests found their place by the number alone. They now take the place whose lock is held, which
only a living server does. The same fault had been found in another test earlier that day, and the
other four were not searched for then.
