Independent review of 0.1.22, 2026-12-19, Linux x86_64. Nothing of the product was changed.

Round 1, candidate 2dc276b (folder 2dc276b/): not released.
  probes.py   cases beside `cargo run`, as workspace.py of the matrix lays them (number = order in the file)
  manual.py   oracle, deeper (behind --api), stall (a pattern of many stars), cached (a pattern onto the cache folder)
  before.py   the manifest over 16 MiB as a path dependency without a workspace, with 0.1.21 as installed
  mutate.py   13 mutations of the new checks
Found: default members beside the root (1-7: another value than cargo run, or 200 where it fails), a pattern of
many stars does not end (stall), a manifest over 16 MiB is read and not watched (31, 32; in 0.1.21 as well, before.txt),
the manifest behind a link is opened (v4-strace.txt), `./` in exclude and members (18, 19: 500), a member that
arrives while the time of the folder stays (33), behind --api a pattern tells whether a name with a dot is there.
Matrix: 94 lines, none different. Mutations that no test saw: 4, 5, 8, 9, 11 (mutations.txt).

Round 2, correction 2eb8059 (code 81a84aa; folder 2eb8059/): all of the above answered as cargo run or 501
without a lockfile; no open of the manifest behind the link. Open: deeper.txt, behind --api a pattern with a
fixed part below a name with a dot ("[.]hid/secret") tells whether that path is a folder, a file or missing.
Not run in round 2: the mutations, the tests of the suite, macOS.

Round 3, 8886800 (folder 8886800/): behind --api 27 forms of a pattern as members, exclude and default-members,
each against 7 states of a name with a dot (manual.py forms): one answer per form, 81 of 81. All probes again,
with three new ones for names with a space, a letter that is not ASCII, //, ./ and x/.. (37 to 39): as cargo run.
A member named by itself below a name with a dot: one stat, no open (literal-strace.txt).
Behind --api a pattern that begins with `*` is refused now, crates/* among them (8, 18, 19, 33 to 35).
Not run in round 3: the matrix, the mutations, the tests of the suite, macOS.
