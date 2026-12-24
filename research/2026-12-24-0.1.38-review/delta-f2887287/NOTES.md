# Delta review of 0.1.38 at `f2887287` (Lineage, the installer, new tests)

Reviewer thread 7f3d8fcf, 2026-12-24 23:55 to 2026-12-25 01:10. Delta `974e88c6..f2887287`. Own
worktrees, ports 29023 to 29026, own caches; the mark folder was empty before every run.

## Verdict

No finding. `Lineage` ends an analysis process whose server is gone before it writes its seed, and no
arrangement tried ends one whose server lives. Remarks:

| | remark |
| --- | --- |
| N1 | the choice between two exporters is not the same at every start: on `767f14c5`, where the vtable case was still answered, the same project gave `44` at one start and `panic` at the next in 8 of 12 arrangements (`pick38.py`). On this candidate every one of them is refused. It means that anything `Makers::overflowing` misses shows as an answer that changes between starts, and that a test for such a miss cannot be red every time |
| T11 | mutations `reify-not-a-check` and `unsize-not-a-check` survive (the first is red in three of four runs at the developer's, by N1) |
| T12 | each of the two calls of `Lineage::end_if_orphaned` alone can be removed and the test stays green; with both gone (`never-orphaned`) it is red |

## (a) Can an analysis process with a living server end

Read in code: `Lineage::note` stores `getppid()` at the start of `Frontend::work`; `orphaned` compares it
with `getppid()` later. The analysis process is started by the server itself (`Worker::start`,
`Command::new(current_exe)`), without a shell between. `getppid` changes only when the parent ends
and the process is handed to init or a subreaper; a reused number of the dead parent is never
returned, because the kernel names the new parent. A parent in another PID namespace reads as 0 both
times. The thread of the server that started the process may end: the parent is the process.

At run time:

- a server started with `setsid nohup … &` from a shell that ends (its own parent becomes 1): pages
  answer before and after a change, the seed is written, the analysis process has the server as
  parent;
- `rusterpret mcp` over stdio (`mcp38.py`): `run` answers twice, the analysis process is a direct
  child of the mcp process.

Not run: a debugger attached to an analysis process on macOS (there an attach may change what
`getppid` returns; on Linux it reads the real parent), another PID namespace.

One window is left on the other side: a server that dies between the start of the analysis process
and `Lineage::note` leaves a process that takes init for its parent and writes.

## (b) What is still written after the server is gone

`orphan38b.py`, the seed removed before each start, the server killed with KILL after 0.05 to 2 s,
`974e88c6` beside the candidate:

| killed after | `974e88c6` | `f2887287` |
| --- | --- | --- |
| 0.05 to 0.3 s | nothing | nothing |
| 0.5 s | `calls/<pid>-1/base` 0.23 s after the kill | nothing |
| 0.8 s | `seed-…` 0.21 s after the kill | nothing |
| 1.2 s, 2.0 s | seed written before the kill | seed written before the kill |

`orphan38.py`, a project with two libraries and a crate in the differing state, the server killed
0 to 3 s after a request: two or three analysis processes each time, all ended within 0.02 to 2.6 s,
no file written later than 0.05 s after the kill.

Read in code: the seed is the only thing `Stock::store` writes, and it is the only caller of the
check; between the check and the `rename` the server can still die. A call of cargo that runs when
the server dies lives until its guard sees the closed pipe, and its compiler calls write into
`calls/<pid>-<run>/` for that moment (seen once on `974e88c6`, 0.23 s); the next start removes those
folders. An analysis process that is in the middle of a library writes into `locals/<pid>/` until it
reaches the check or its closed input.

A server stopped with TERM right after its address is printed also leaves no seed now (the analysis
process sees its parent gone); the next start writes it.

## The installer

`rustup toolchain install --help` of rustup 1.29.4 names `--no-self-update`; the changelog of rustup
has the feature since 0.4.0 (2016) and its documentation for this command in 1.18.0 (2019). A rustup
older than that with the toolchain of 2026-11-14 was not tried. The test is red without the option
(mutation by hand in `install.sh`).

## Suite and mutations

Suite: 495 passed, 1 failed (`documents_and_installer_stay_in_step`), 11 ignored, 1010 s.

Mutations (`mutate38e.py`, 14 tests): killed `first-flag-wins`, `y-and-true-read-as-off` (T9 closed),
`never-orphaned`; survive `no-check-before-the-store`, `no-check-after-the-seed-hook` (T12),
`reify-not-a-check`, `unsize-not-a-check` (T11).

## Not run

macOS, another target, the generator with its new ingredients (runs at the developer's), the
measurement.
