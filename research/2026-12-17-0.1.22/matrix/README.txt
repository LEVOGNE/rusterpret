Workspaces: a matrix beside `cargo run`, 2026-12-17 (Linux, x86_64), before anything of 0.1.22 was built.

workspace.py lays every case as matrix.py of 0.1.21 does (research/2026-12-17-0.1.21/matrix/), which it
imports: a twin for `cargo run --offline`, a served folder without the interface and one with `--api`,
a first start with two requests, a second start, then every change in the files of the running server,
and the lockfile compared byte for byte after the first request and at the end. New: a case may prepare
its folder with a link or a named pipe, serve a folder below the one it lays, and write its changes
through `write` of the interface. 41 cases, 77 lines.

run-base.txt, rows-base.json   the installed 0.1.21 from crates.io
run-open.txt, rows-open.json   a build of 0.1.21 in which one refusal is switched off by a variable of
                               the environment: "a workspace with members is not supported yet" in
                               Graph::read. Nothing else differs. It is a probe and no candidate.

With 0.1.21 every form with a member answers 501, also an empty [workspace] with a path dependency
(case 2). No case answers 200 with another value than `cargo run` printed. Members by a glob (3, 4, 23)
answer 500 with cargo's message and not 501: the copy of the project cargo works on holds no manifest
of a member that only the glob names.

With the refusal off:
- as `cargo run`, with its lockfile byte for byte at the first request and at the end, with and without
  the interface: 1, 2, 6 to 22, 24 to 28, 35. Among them the members nobody uses (15 to 20: no feature of
  theirs reaches a shared member with any resolver, a build script and a procedural macro of theirs do
  not stop the page, a source of theirs that does not compile is not read), a member that arrives and
  goes (21, and 22 through `write`), versions and features that change (24), crates of the registry
  (25), flags, [env] and [lints] (26 to 28), and what a workspace gives its members (7 to 11).
- 500 where `cargo run` runs: 3, 4 and 23, members by a glob, as with 0.1.21.
- 200 where `cargo run` fails: 5, default-members without the package at the root. `cargo run` at the
  root looks for a binary among the default members and finds none; the server serves the page of the
  root. No value differs, since cargo prints none.
- refused with 501 as path dependencies are: a member below a name with a dot with the interface (30;
  without it 200 as native), through a link (31, 32), outside (33, where cargo fails too), as a named
  pipe (34), [patch] at the root (29, the message names `patch`), no package at the root (38), the
  served folder as a member of a workspace above (39; the reason given is the path dependency that
  leads outside, not the workspace). Through `write` a file below `.u` is denied with 403, and the
  manifest that then names `.u` is answered with 501 (40).
- fails as `cargo run` fails: 36 (a glob meets a folder without a manifest), 37 (two members with one
  package name), 41 (a circle over the page), and the steps of 11, 13 and 14 where a lint or an
  overflow stops the program.

Not looked at in this run: whether a manifest of a member is read before its checks, the calls of the
compiler per member, the time, macOS (the checking agent runs the same script there).
