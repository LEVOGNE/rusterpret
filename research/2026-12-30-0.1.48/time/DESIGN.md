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

## Decided by the coordinator on 2026-12-30, 04:57, after this design

### The playground

The same 10 s, nothing of its own. Read in `src/main.rs`:

- A session of the playground is a Rusterpret of its own behind a line (`Session::call`). A call
  takes the lock of that line (`Session::line`) for its whole duration, so the calls of one
  session run one after another. A sleeping page therefore holds the line of its session and no
  other one: every session has a line of its own, and the playground handles every connection in
  a thread of its own (`Server::accept`). Several sleeping requests of one session queue behind
  each other, each for at most the limit.
- `--call-limit` (default 120 s, 1 to 86400) is watched from outside: `Playground::due` ends a
  session whose running call took longer than the limit ("because a call to it took longer than
  N s"), and the call is answered with "the session has ended". The time counts from the moment
  the call got the line, not from the moment it began to queue.
- Which limit is met first follows from the two numbers. With the default, the 10 s inside the
  session come first: the page ends with 500, class runtime, kind `wait`, and the session lives
  on. With `--call-limit` below 10 the playground ends the session before, with its own
  sentence. Stage 5 runs both, and it runs several sleeping requests of one session while another
  session and the page of the playground itself answer.

### How exact a time is

A test proves "at least the duration", which is what native Rust guarantees. An upper bound is
set only where it proves the limit: a request whose time lies behind the 10 s ends at once, so
its answer comes clearly below 10 s. The tests with a time window are built by the rule for such
tests (a window relative to the test's own events, the whole log of the server on a failure,
run under forced load) and are checked against three wrong machines: one that does not sleep at
all, one that always sleeps the whole limit, and one that adds the waits of every strand
instead of reading the clock on the wall.

### The end of the server and a client that leaves (stage 2)

Read in `src/main.rs`: the server installs no handler for a signal, so SIGTERM and SIGINT end
the process at once by the default of the system, with every sleeping request in it; nothing is
drained and nothing is answered. Behind `--api` over the standard streams the end of the
standard input ends the process the same way (`process::exit(0)`). A request is handled in a
thread of its own that does not watch its connection while the page runs: when the client
closes, the page runs on to its end or to the limit, and only the writing of the answer fails.
So a client that left costs a thread for at most the limit of 10 s, never longer. Stage 2 runs
both: a SIGTERM while a page sleeps (the process is gone well before the sleep would end, and
the next start serves), and a client that closes while the page sleeps (the log shows the end of
that request not later than the limit, and the server answers meanwhile).

## What the stages found

- Stage 1 (3fdd8318): the page counts as the native program under `taskset -c 0` in ten cases,
  the own number of the process is accepted as natively, nine mutations red.
- Stage 2: a sleep in the first thread. The waits are added as the time really passed on the
  clock (`Instant`) around each sleep, not as the time asked, so a sleep the system stretched
  counts with what it took. A request of exactly 10 s is waited, one of 10.001 s ends at once.
  Beside a sleeping request the same page, another page and the interface answered; a client
  that left cost its page nothing (the request ended with its 500 in the log 1.5 s later), and
  SIGTERM ended the process with signal 15 while a page slept. 18 mutations red.
- Stage 3: a sleeping strand has the pace `Until` and a list of its own beside the queue. Before
  the next strand is chosen, the sleepers whose time has come are queued in the order of their
  times; with an empty queue the machine waits for the earliest time, under the same limit and
  the same count as in stage 2. Ten mutations red, among them the third wrong machine (it adds
  the waits of every strand: the detached sleeper of an hour then ends the request). One
  mutation survived the first tests, a machine that waits for the latest time instead of the
  earliest; the case of an early sleeper beside one of an hour was added for it.
- Stage 4: a wait on a word with a time. Alone, the machine waits the time and answers
  `ETIMEDOUT`, because nobody can wake it. Among strands the waiter stands in both lists, with
  the place of its answer and of its `errno`; a wake takes it out of the list of the sleepers,
  its time takes it out of the list of the waiters. 15 mutations red. Two survived the first
  tests and got a case each: a late strand that stayed in the list of the waiters (a later wake
  was spent on it and the patient waiter behind it never woke), and a woken strand that kept its
  time (its next wait then returned once too often, which only a count of the rounds shows).
- Z1 (coordinator, 2026-12-30): work outside the count of steps. One thread in a loop of
  `yield_now` up to the limit of steps took 0.61 s without another thread, 1.0 s beside one
  sleeper and 7.3 s beside 254 sleepers, because every switch searched and sorted the list. The
  machine now carries the earliest time and searches only when it has come: 0.93 to 1.00 s
  beside 254 sleepers and 0.90 to 1.00 s beside one, against 0.63 to 0.71 s beside threads that
  wait without a time and 0.55 to 0.60 s without another thread, so 254 sleepers stay below the
  double of none. What is left is one reading of the clock at every switch while a thread
  sleeps. Release build, three rounds, a loaded machine; `z1/z1.txt`. The first form of the
  change was wrong, and the tests showed it: a time left behind by a woken thread made the
  machine wait and then name a deadlock. The earliest time is now renewed at every wake, and
  four mutations of it are red (`z1/mutations.txt`).
- L3 (reviewer on 58fa8e04, decision of the coordinator): `while !handle.is_finished() {
  thread::yield_now() }` beside sleepers reached the limit of steps after about 0.6 s. A
  thread that yields while no other can run and at least one sleeps with a time now makes the
  machine wait until the earliest time and one beat at most (`Limits::BEAT`, 1 ms), counted
  toward the 10 s. Not to the earliest time without the cap: a page that yields a moment beside
  a thread that sleeps an hour would get `wait` at once. Why 1 ms: the loop then makes 1,886
  rounds in 2.02 s and 8,334 in 9.02 s (a round of 1 ms takes 1.07 ms), so over the whole limit
  about 9,400 rounds, and a round may cost about 10,000 steps before the limit of steps is met;
  alone the same loop makes about 15 million rounds a second. A shorter beat buys nothing,
  because nothing but a time can change while no other thread can run. What follows, measured
  in `l3/beat.txt`: a thread that yields alone beside a sleeper is that slow too (2,000 yields
  2.17 s, 20,000 yields `wait` after 10.0 s), and a lock of the library that spins 100 rounds
  before it waits costs 0.11 s when the holder waits without a time beside a sleeper. Five
  cases (dozing 14 to 18), four mutations red; the fourth, a beat also while another thread can
  run, lived until case 18 (`l3/mutations.txt`).
- The grace (coordinator, 2026-12-30 07:12): the beat begins only when the same thread has
  yielded more than 128 times in a row with no other thread running in between
  (`Limits::GRACE`); the count falls back at a change of thread. 128 is the next power of two
  above the 100 rounds a `Mutex` and an `RwLock` of the pinned library spin before they wait
  (`spin = 100` in `sys/sync/mutex/futex.rs` and `sys/sync/rwlock/futex.rs`) and above the 91
  rounds the `Backoff` of a channel spins in its first seven steps before it turns to
  `yield_now` (`sync/mpmc/utils.rs`). What I had named
  as a consequence of the beat, 0.11 s for every contended lock beside a sleeper, was measured
  in a program that hangs natively (the holder waits without a time and only the waiting
  thread could free it): with the grace it ends with `wait` after 0.05 s instead of 0.16 s. In
  a program that ends, a spin with no other thread ready is always a wait for a time that
  would be waited anyway, because the beat never passes the earliest time; case 20 (200 locks
  whose holder sleeps 1 ms) answers as natively. With the grace the loop of the reviewer made
  2,049 rounds in 2.02 s and 8,676 in 9.02 s; 128 yields alone beside a sleeper took 38 µs,
  2,000 took 1.98 s, 20,000 end with `wait` (`l3/beat.txt`). Nine mutations red
  (`l3/grace.txt`): the four of the beat, no grace, a grace one yield shorter, a count that
  never falls back, one that falls back at every yield, one that does not fall back at a change
  of thread. A tenth changed nothing and its code was removed: a reset of the count when a
  sleeper is due, because the woken thread is queued and the count falls back when it runs.
- The second round of the reviewer (7943e042): nothing found in the program, four mutations
  lived. Three are red now (`l3/round2.txt`): the earliest time not renewed after a wake
  (cases 22 and 23, by their output), a beat of a second (case 24: 148 yields beside a thread
  that sleeps an hour end with `wait`), and the earliest time kept in `home`. A machine does
  not outlive its request (`Machine::run` builds one per request), but the page still runs in
  it after `home`: the end of the standard library and the destructors of thread-local values
  after an exit or an error. With a time left behind there, an end that waits for a lock of a
  dropped thread waits for that time before the deadlock is seen: 8.03 s instead of at once in
  case 25, which is the one case here that a time decides, with 3 s to spare. The count of
  yields is not reset in `home`: it has an effect only while a time is set, and after `home`
  only a destructor that starts threads again could meet it, up to 128 beats early. The fourth
  mutation still lives and is a known gap: a beat not cut to the earliest time, at most 1 ms
  late.
- B1 of the reviewer: a thread that sleeps 12 s beside one that yields ends with `wait` after
  10.0 s, not at once. It stays: the yielding thread need not wait for the sleeper, and a page
  that returns beside a detached sleeper answers at once as natively (case 6).
 the binary against `src/main.rs` of the
  working tree it was started in. A change of `src/main.rs` during the run turned 313 tests red
  ("the rusterpret binary is older than src/main.rs"). Nothing in `src/` is changed while a
  suite runs on the tree.

## Open, to be decided by a run and not here

- Whether the preview of a session (the page served to a browser) queues behind the same line as
  a call of the interface, to be read in stage 5 before its test.
- Two windows of time that the load of the machine closed (2026-12-30, `load/`): in `quick` on
  the merge with 0.1.47 (load 31 to 43) case 19 of `dozing` answered after 11.70 s against the
  9 s of every case, and case 6 of `timed` read `true` where the native program read `false`.
  Neither is a fault of the program. Case 19 never waits for a time: its 1,419,000 yields are
  work of the interpreter, 8.7 to 8.9 s in the debug build at a load of 19 to 20
  (`load/case19-debug-build.txt`), and what guards it is its answer, not its time (the
  mutation of the grace is red by the 500, `load/mutation-grace-one-shorter.txt`). The test
  now gives this one case the 60 s of patience instead of 9 s. Case 6 asks whether a
  disconnected channel ends the wait before its limit, and the limit was 60 ms, which the
  whole request already takes 35 to 250 ms of beside other work
  (`load/case6-debug-build.txt`); the limit is 2,000 ms now, the answer comes as fast as
  before, and an implementation that waits out the limit still reads `true`: with a wake that does
  not reach a thread waiting with a limit, the test is red at case 1 and case 6 asked by
  itself reads `Err(Disconnected) true` after 2.03 s (`load/mutation-waits-the-limit-out.txt`).
