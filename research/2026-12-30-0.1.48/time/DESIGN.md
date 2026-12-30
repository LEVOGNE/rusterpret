# Waiting for a time, and the number of processors: design for 0.1.48

Written on 2026-12-30, before any code, on the branch `wip-0.1.48-time` from `dev-0.1.47` at
`94151745`. Decisions of the coordinator of 2026-12-30, 04:47, are marked as such. Row C16 of the
inventory in `CONTRIBUTING.md`.

## What is refused today

The probe in `probe/` (`probe.txt`, the pages beside it) ran six pages natively and with the state
of the threads. Natively each answers; the page answers 501 for each:

| Page | Native | Rusterpret today |
| --- | --- | --- |
| `thread::sleep` in a started thread | `7 true` | 501, `clock_nanosleep` |
| `thread::sleep` in the first thread, without `spawn` | `true` | 501, `clock_nanosleep` |
| `park_timeout` | `3` | 501, "a wait for another thread with a limit of time" |
| `recv_timeout`, once with a value and once disconnected | `Ok(20) Err(Disconnected)` | 501, the same sentence |
| `Condvar::wait_timeout_while` and `wait_timeout` | `true false true` | 501, the same sentence |
| `available_parallelism` | a count | 501, `sched_getaffinity` |

Every case is loud. None gives another value.

## What was read

The standard library of the pinned toolchain, `nightly-2026-11-14`, under
`lib/rustlib/src/rust/library/std/src/`, and `libc` 0.2.191, the version the preparation of the
library compiles.

- **`thread::sleep`** (`sys/thread/unix.rs`, `sleep`): on Linux it calls
  `clock_nanosleep(Instant::CLOCK_ID, 0, &ts, &mut ts)` in a loop, with a relative time of at most
  `time_t::MAX` seconds per call. A return of 0 ends the call; another value must be `EINTR` (4,
  `linux_l4re_shared.rs`), after which the library reads the rest from the second argument and
  calls again. `CLOCK_ID` is `CLOCK_MONOTONIC`, 1 (`linux_like/mod.rs`).
- **`thread::sleep_until`** (the same file, `sleep_until`): returns at once for a negative
  `tv_sec`; otherwise `clock_nanosleep(CLOCK_MONOTONIC, TIMER_ABSTIME, &ts, null)` in a loop until
  0. `TIMER_ABSTIME` is 1 (`linux_like/mod.rs`). With `TIMER_ABSTIME` no rest is written.
- **The wait with a time** (`sys/sync/futex/unix.rs`, `futex_wait`): the library computes an
  absolute time, `Timespec::now(CLOCK_MONOTONIC)` plus the duration, and calls
  `syscall(SYS_futex, address, FUTEX_WAIT_BITSET | FUTEX_PRIVATE_FLAG, expected, &timespec, null,
  !0u32)`. Without a time the fourth argument is null; that is the call the threads of 0.1.47
  answer. The time is absolute against `CLOCK_MONOTONIC` because the flag `FUTEX_CLOCK_REALTIME`
  is not set (`FUTEX_WAIT_BITSET` 9, `FUTEX_PRIVATE_FLAG` 128, `FUTEX_CLOCK_REALTIME` 256,
  `src/new/linux_uapi/linux/futex.rs` of `libc`). A return below 0 with `errno` `ETIMEDOUT` makes `futex_wait` return `false`; with
  `EINTR` it loops; everything else returns `true`. `ETIMEDOUT` is 110 for x86_64 and for aarch64
  (`linux/gnu/b64/x86_64/mod.rs`, `linux/gnu/b64/aarch64/mod.rs`).
- **What the library builds on it.** `park_timeout`, `Condvar::wait_timeout` and the wait of a
  channel (`recv_timeout`) all end in `futex_wait` with `Some(duration)`; they differ in what they
  do with `false`. This is read from the callers of `futex_wait` and is run, not relied on: the
  three pages of the probe are the first tests.
- **`available_parallelism`** (`sys/thread/unix.rs`): on Linux `cgroups::quota()` first, then
  `sched_getaffinity(0, size_of::<cpu_set_t>(), &mut set)`, and `CPU_COUNT(&set)` capped by the
  quota; only when that count is 0 does it ask `sysconf(_SC_NPROCESSORS_ONLN)`.
  `cgroups::quota()` begins with `if cfg!(miri) { return usize::MAX }`. Rusterpret interprets the
  library prepared for Miri, so no file under `/proc/self` or `/sys/fs/cgroup` is opened on this
  way. A page that opens `/proc/self/cgroup` itself is answered with 501 "outside the served
  folder", with and without `--api` (probe); that stays.

Read in `src/main.rs` at `94151745`:

- The clock of a page is the real one: `Host::Clock` answers `clock_gettime` from `Instant` and
  `SystemTime`. So a sleep has to let real time pass, or `elapsed() >= duration` is false where it
  is true natively.
- `Machine::futex` answers `WAIT` only with a null time and refuses every other wait with the
  sentence above; `Host::WAITS` is `WAIT | PRIVATE`, the operation 0. The operation
  `FUTEX_WAIT_BITSET`, 9, is refused as "the operation 9" when called by hand (row P59).
- A request has a limit of steps and none of time (`Limits`: steps, depth, memory, stack, fill,
  lock). A sleep executes no step.
- The scheduler: `Pace` is `Ready`, `Word(address)`, `Join(index)` or `Ended`; `Machine::turn`
  ends a page with `Fault::Deadlock` when the queue is empty.

## The design

**A strand that waits can carry a time.** `Pace::Word` and a new state for a plain sleep carry an
optional instant of the machine's clock. The two calls of the system that give one:

- `clock_nanosleep(clock, flags, request, rest)`. Taken: the clock `CLOCK_MONOTONIC`, the flags 0
  (relative) and `TIMER_ABSTIME` (absolute against the clock of the page, which is
  `Host::UPTIME + self.clock.elapsed()`). Every other clock and flag is 501 with its number. A
  `tv_nsec` outside 0 to 999,999,999 or a negative `tv_sec` is answered with `EINVAL`, 22, as the
  manual of the call says; that is compared with a native program that calls it by hand. The call
  returns 0 after the time; nothing interrupts a page, so `EINTR` never comes and the rest is
  never written. A time that has passed already returns at once and still yields, like
  `sched_yield`.
- `futex` with `FUTEX_WAIT_BITSET | FUTEX_PRIVATE_FLAG` and a time that is not null: absolute
  against `CLOCK_MONOTONIC`. The set of bits must be `!0u32`, what the library passes; another set
  stays 501 (P59). `FUTEX_WAIT` with a time, which is relative, is taken as well, because a page
  may call it by hand and the rule is the same. With `FUTEX_CLOCK_REALTIME`: 501.

**The scheduler.** When a strand parks with a time it goes to the waiting ones as today. When the
queue of ready strands is empty:

1. no waiting strand has a time: `Fault::Deadlock`, as today;
2. otherwise the machine takes the earliest time. If it lies behind what the request may still
   wait (below), the request ends at once with the new fault. Otherwise the thread of the request
   sleeps until that time (`std::thread::sleep` of the server's own thread, no step counted), the
   strand becomes ready, and a strand that waited on a word is answered with -1 and `ETIMEDOUT`.

A strand whose time has passed while others ran is made ready before the next turn, so a busy
thread does not starve a sleeper beyond its own turn. A wake that arrives before the time removes
the time. **Leading rule (coordinator):** a strand that does not reach its time answers as
natively. The order of a wake and a time that fall together is not compared and becomes a row of
the list.

**The limit (coordinator).** A request waits at most 10 s of real time in all, counted on the
clock of the machine while the thread of the request really sleeps, not added per strand. The
machine never sleeps past it: when the earliest time lies behind the rest of the 10 s the request
ends then and there. The answer is of the class runtime, 500, with a kind of its own, `wait`, in
the schema of the interface and in both header lines, and its sentence names the limit. It is
fixed like the limit of steps; no option in this version. Natively the program sleeps on; that
deviation goes into the README and into the list.

**What a sleeping request does to the server.** A request is run by one thread of the server; the
sleep blocks that thread alone. Shown by tests, not assumed: while one request sleeps, other
requests are answered, for the same page and for another one, with and without `--api`; and a
client that goes away does not make the sleep end later than the limit.

**`available_parallelism` (coordinator, as decided on 2026-12-29).** `sched_getaffinity(0, size,
mask)` writes a mask with exactly the processor 0 into `size` bytes, the rest zero, and returns 0;
a `size` that is 0 or not a multiple of 8 is `EINVAL`, a process number other than 0 or the own
one is 501. `available_parallelism` then gives 1. Compared with the native program under
`taskset -c 0`, which gives 1 there. `sysconf(_SC_NPROCESSORS_ONLN)` is not reached on this way
and stays as it is.

**macOS.** Nothing of this is built there in 0.1.48: threads are 501 on macOS, and the calls the
library uses there to sleep and to wait are other ones, which were not read for this design. The
tests for the other platform expect the 501 of today. What a Mac block has to
show is that nothing changed there.

## Stages, each with a comparison against native and mutations

1. `sched_getaffinity` and `available_parallelism`, against `taskset -c 0`.
2. `clock_nanosleep` in the first thread without any other strand: relative and absolute, the
   arguments by hand, the limit of 10 s with its kind `wait`, and the server beside a sleeping
   request.
3. The time in the scheduler: a sleep in a started thread, sleepers beside running threads,
   several sleepers in the order of their times.
4. `futex` with a time: `park_timeout`, `Condvar::wait_timeout`, `recv_timeout`, each once woken
   before the time and once not, and the call by hand.
5. Behind `--api`, in a local library, the documents in six languages, the rows of the list.

## Open, to be decided by a run and not here

- Whether the 10 s also bound a page of the playground the same way (a session runs a Rusterpret
  of its own; nothing separate is planned).
- How exact a time is: natively a sleep lasts at least the duration. The tests compare "at least",
  and an upper bound only loosely, by the rule for tests with a time window.
