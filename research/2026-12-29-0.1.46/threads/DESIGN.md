# How the interpreter could run `std::thread`: a design, not a build

Written on 2026-12-29 against `018b475f` (the accepted state of `dev-0.1.46`), for the coordinator
of 0.1.46, before any code. Nothing in `src/` or `tests/` was changed, nothing was built, no test
and no measurement ran. **Every statement about the present state was read in the source and is
not run**, unless a test of the repository is named that holds it. `main.rs` means `src/main.rs`
of that commit; `std:` means `library/std/src/` of the pinned toolchain `nightly-2026-11-14`
(`rust-toolchain.toml`), read from its `rust-src` component.

## 1. What stands today

### One request, one machine, one thread

- A request is run by `Machine::run` (`main.rs:4066`), called once per request from the thread of
  the connection (`main.rs:26338`). The machine is a single struct (`main.rs:3994-4015`): one
  `memory: Vec<u8>`, one `frames: Vec<Frame>`, one `steps: u64`, one `heap`, and one each of
  `payload`, `flights`, `panics`, `raised`, `deferred`, `keys`, `locks`, `errno`.
- The memory is laid out as image, then stack, then heap: `stack = image rounded to 16`,
  `start = stack + limits.stack` (`main.rs:4075-4076`). A frame is an index into that memory
  (`Frame.base`, `main.rs:1815-1821`). A slot with the bit `ABSOLUTE` addresses the image
  (`main.rs:4575-4582`).
- The limits (`main.rs:1306-1324`): 100,000,000 steps, 1,000 frames, 64 MiB of heap, 4 MiB of
  stack, 30 s for a file lock. Steps are counted in one place, the head of the loop of `execute`
  (`main.rs:6093-6097`). Depth and stack are checked in `enter` (`main.rs:4777-4786`), the heap in
  `allocate` (`main.rs:4701-4716`). There is no limit of wall time besides the one for a file lock.
- `call` clears the frames and runs one function to its end (`main.rs:4527-4545`). `drive` already
  loops around `execute` for one signal that is no error, `Fault::Unwind` (`main.rs:4547-4554`).
  `execute` holds `frame`, `function`, `base` and `pc` in locals and returns when the last frame
  returns (`main.rs:6085-6092`, `6455-6459`). No host function calls `call`: its callers are all
  outside the loop (`main.rs:4210-4515`).
- A request is a process and `run` its `main` (CONTRIBUTING.md:934-945): `open` calls
  `thread::current_id` and `main_thread::set` (`main.rs:4208-4212`, `7168-7169`), `part` calls
  `rt::cleanup` and then the destructors of thread-local values, last registered first
  (`main.rs:4355-4362`).

### Where a thread is refused

- `std::thread::lifecycle::spawn_unchecked` is one of three paths in `Lowering::REFUSED`
  (`main.rs:7175-7182`). `build` replaces such a function by a stub with the reason "the start of
  a thread" (`main.rs:8673-8681`), a `Trap` that ends in `Fault::Unsupported` (`main.rs:6480-6483`)
  and so in 501 (`main.rs:1628`, `12052`). Both `thread::spawn` and `thread::scope` reach it; the
  acceptance test holds the two texts (`tests/acceptance.rs:1719-1726`).
- Behind the stub the library would call `pthread_attr_init`, `pthread_attr_setstacksize`,
  `pthread_create`, `pthread_join` and `pthread_detach` (`std:sys/thread/unix.rs:59-152`). None is
  a row of `Host::SYSTEM` (`main.rs:530-630`), so each would end in the trap for an unknown
  foreign function (`main.rs:8768-8769`).
- Before that, `spawn_unchecked` reads `RUST_MIN_STACK` (`std:thread/lifecycle.rs:37`). `getenv`
  answers only for `RUST_BACKTRACE` and `RUST_LIB_BACKTRACE` and is a 501 for every other name
  (`main.rs:559`, `630`, `5979-5990`).

### Locks, parking, atomics

- On Linux `Mutex`, `Condvar`, `RwLock`, `Once` and the parker are the futex forms
  (`std:sys/sync/mutex/mod.rs:1-15`, `condvar/mod.rs:1-16`, `once/mod.rs:10-25`,
  `thread_parking/mod.rs:1-16`). Without contention a lock is a compare-and-exchange
  (`std:sys/sync/mutex/futex.rs:25-32`) and never reaches the system. With contention, and in
  every wait, they call `libc::syscall(SYS_futex, …)` (`std:sys/sync/futex/unix.rs:55-63`, `82-93`).
- `syscall` is a row with one fixed argument (`main.rs:560`). `Host::Kernel` answers the number of
  `gettid` (186, on aarch64 178, `main.rs:525-529`) with the process number and every other number
  with 501, "the system call N" (`main.rs:5975-5978`). So `Condvar::wait`, `Barrier::wait`,
  `park`, `park_timeout` and a blocking `recv` are 501 today on Linux, which is what
  CONTRIBUTING.md:4733-4735 and the inventory row C16 (CONTRIBUTING.md:3456) say.
- A variadic foreign function gets the sizes the table lists when the table lists more than the
  declaration (`main.rs:8738-8745`); `fcntl` uses that (`main.rs:592`). Whether seven listed sizes
  for `syscall` carry the six arguments of a futex call correctly through `Op::Call`
  (`main.rs:6398-6418`) was not tried.
- On Apple the mutex is the one of the thread library, and its three calls are rows: a lock is an
  entry of `locks`, a second lock of a held mutex is a 501 "which waits forever in a single
  thread" (`main.rs:542-544`, `5295-5315`). The parker is a dispatch semaphore, also rows; a wait
  without a limit on an empty one is a 501 (`main.rs:550-554`, `5435-5449`). `pthread_cond_*` is
  not in the table.
- Atomic operations are lowered to plain instructions, without regard to the ordering: a load and
  a store are one `Load` or `Store` (`main.rs:11001-11020`), an exchange, a compare-and-exchange
  and the arithmetic forms are a sequence of several (`main.rs:11021-11110`; the
  compare-and-exchange is `Load`, compare, `Branch`, `Store`, `main.rs:11037-11066`). The two
  fences are nothing (`main.rs:10908-10909`). `sched_yield` and `miri_spin_loop` answer 0
  (`main.rs:572`, `8755-8759`).
- `thread::sleep` calls `clock_nanosleep` on Linux (`std:sys/thread/unix.rs:554-587`), which is no
  row: 501. `available_parallelism` calls `sched_getaffinity` (`std:sys/thread/unix.rs:157-196`):
  501 (CONTRIBUTING.md:1116).

### Thread-local values

- A `#[thread_local]` static is reached through `Rvalue::ThreadLocalRef`, which the lowering turns
  into the fixed address of that static in the image (`main.rs:9695-9700`, `8555-8576`). There is
  one copy per request. The library uses this native form wherever the target has it
  (`std:sys/thread_local/mod.rs:48-50`).
- Destructors come through `__cxa_thread_atexit_impl` (Apple: `_tlv_atexit`) into `deferred`
  (`main.rs:563`, `548`, `5352-5361`). A key of the thread library holds one value, and its destructor
  is dropped (`main.rs:5398-5430`; CONTRIBUTING.md:990-996).

### What the project says about its own code

- The program has one allowed `unsafe` block. New `unsafe`, atomics or `UnsafeCell` in `src/` make
  every run of `testctl.py` incomplete until Miri or a Loom model covers them
  (CONTRIBUTING.md:475, 506).
- A thread of the server that blocks in the system cannot be stopped without `unsafe`; this was
  the reason for the limit in time of a file lock (CONTRIBUTING.md:4592).
- The roadmap puts threads into 0.8.x and asks there for "permitted states and the progress" where
  a program is not deterministic (CONTRIBUTING.md:3093).

## 2. The models

**A. One machine, all threads of a request interleaved.** Each thread of the page is a record
inside the machine (its frames, its stack region, its panic state, its thread-local values). One
is current; a scheduler inside `drive` changes the current one. Memory, heap, step counter, files
and output stay single. Two variants: *A1 cooperative*, a change only where a thread calls the
system (a futex wait, a join, a yield, the spin hint, the end of the thread); *A2 preemptive*, in
addition a change after a quantum of steps.

**B. One thread of the operating system per thread of the page.** The loop of `execute` runs in
several threads of the server at once on one shared memory.

**C. In between.** *C1*: one system thread per thread of the page, but only the holder of a baton
runs (the machine in a `Mutex`, a `Condvar` to pass it on). *C2*: no scheduler, the child runs to
its end inside `pthread_create` and the parent goes on afterwards.

| Question | A (one machine) | B (system threads) | C1 (baton) / C2 (child first) |
| --- | --- | --- | --- |
| Same observable behaviour as native where it is defined | every run is one interleaving a native run may take; a correct program cannot tell. A1 alone starves a loop that waits without a call (`while !flag.load(..) {}`): it ends at the step limit, natively it ends well | the native set of interleavings, including the effects of the processor's memory model | C1 as A. C2 is a legal interleaving only while the child never waits for the parent; otherwise it must be refused |
| Determinism, repeatable tests | the schedule is a function of program and input (A2: also of the quantum). With sleeps and timeouts the clock enters, as it does today through `Instant` | none; a failing test cannot be replayed | C1 none (the system picks the next holder) unless the baton names its heir, which is A with more parts. C2 full |
| Limits of a request | steps, heap and files stay one counter each, checked where they are checked today. Depth and stack become per thread. New: a number of threads, and wall time spent waiting | the step counter becomes an atomic or a lock in the hottest line; a limit reached in one thread must stop the others, and one that waits in the system cannot be stopped (CONTRIBUTING.md:4592) | C1: counters as A, stopping as B. C2 as today |
| No second `unsafe` | no `unsafe`, no atomics, no `UnsafeCell` in `src/` | impossible as stated: `Vec<u8>` cannot be written from two threads in safe Rust. Left are a lock around the memory (then it is C1) or a memory of atomic cells, which changes every instruction, forbids growing the vector and brings the Miri or Loom duty of CONTRIBUTING.md:475 | C1: `Mutex` and `Condvar` only, as the server uses already. C2: none |
| Data races of a page with `unsafe` | undefined natively; here one of the allowed outcomes, never a torn value, never a fault of the server. Not diagnosed, as today (CONTRIBUTING.md:931) | a race of the page is a race on the server's own memory | as A |
| A page that deadlocks | the scheduler sees that no thread can run and none has a deadline: the request ends at once with a named error. The native program hangs forever | system threads wait forever inside the server; they leak with every such request | C1 as B unless every wait is the scheduler's own, C2 cannot deadlock (it refuses) |
| Panic in a thread, `JoinHandle::join` | library MIR does it all (`catch_unwind` in `std:thread/lifecycle.rs:66-80`, the result in the packet); the machine needs the unwinding state per thread | same, the state is per thread by itself | as A |
| `thread::scope` | library MIR on top of park and unpark; follows from the futex | same | C2: works, since every child has ended before the scope does |
| `thread_local!` with destructors | a block per thread, the destructors of a thread run when it ends | same need, same work | same |
| `park`/`unpark`, `Condvar`, `Barrier`, `mpsc` | all are library MIR over the futex on Linux: one wait and one wake in the machine carry all four | the real futex of the system could be used, but on addresses of the machine's memory, which needs `unsafe` | C1 as A. C2: only where the child does not wait |
| `available_parallelism` | the machine runs one thread at a time whatever it answers; the answer is a decision (section 6) | the true number is also the true parallelism | as A |
| Atomics and their orderings | every operation behaves as sequentially consistent, which each ordering permits; `compare_exchange_weak` never fails spuriously, which is permitted. A2 needs each operation to be one instruction (section 4) | orderings would have to be mapped to those of the host, on a memory of atomic cells | as A |
| Speed of a page without threads | A1: unchanged except one new instruction for thread-local addresses. A2: unchanged, if the quantum shares the compare of the step limit | every load and store slower | C1: a lock taken per request, else as A |

## 3. Recommendation

**Model A, built as A1 first and A2 later.** The reasons, in order of weight:

1. It is the only model that needs no `unsafe`, no atomics and no lock inside the machine. B
   cannot keep the rule of one `unsafe` block at all.
2. Every limit of a request stays where it is checked today, and a page that deadlocks or never
   ends is ended by the machine. In B and C1 such a page keeps threads of the server.
3. A run can be repeated. The project compares a native run with an interpreted one; with B the
   interpreted side would itself vary from run to run.
4. `run` is the `main` of a process (CONTRIBUTING.md:934). When `main` returns natively the other
   threads are gone. In A that is dropping their records; in B it is stopping system threads.
5. What B alone offers is real parallel speed. A request is short and bounded by steps; nothing in
   the roadmap asks a page to compute faster on several cores.

C2 was weighed as an even smaller start and is not recommended: it needs the same records per
thread as A1, and the code that runs a child inside `pthread_create` is thrown away afterwards.

### The smallest first step: A1 on Linux, without time

In the machine:

- A record per thread and a queue of the runnable ones. `drive` gets a second signal beside
  `Fault::Unwind`: a host function that must wait stores the `pc` in the top frame and returns it;
  `drive` puts the current record away, takes the next runnable one first in, first out, and calls
  `execute` again.
- New rows: `pthread_attr_init`, `pthread_attr_setstacksize`, `pthread_attr_destroy`,
  `pthread_create` (a new record whose first frame is the function pointer with its one argument,
  resolved as `callee` does, `main.rs:4365`), `pthread_join` (wait for the end of a record),
  `pthread_detach`, `pthread_self` and `pthread_setname_np` for a name (`std:sys/thread/unix.rs:444-468`), and
  `getenv` answering "not set" for `RUST_MIN_STACK`.
- `syscall` 202 (aarch64: 98), the two operations the library uses: wait if the word still holds
  the expected value, and wake up to n waiters of an address. A wait with a timeout stays 501 in
  this step.
- `gettid` answers a number per thread. `sched_yield` and `miri_spin_loop` become points of
  change, so the spin phase of a library lock (`std:sys/sync/mutex/futex.rs:68-84`) gives way.
- Thread-local statics per thread (section 4), destructors per thread at its end, and the
  destructors of keys for every thread but the first.
- The end: when `run` has returned, the other records are dropped without running anything. When
  no thread can run and the first has not returned, the request ends with an error of the kind
  `lock` (`main.rs:1595`), status 500, "every thread of the page waits and none can wake another".
- `spawn_unchecked` leaves `REFUSED` on Linux only.

**Runs after this step:** `spawn` and `join` with a value; `Builder` with a name and a stack
size; `scope`; a panic in a thread and `join` returning `Err`; `Mutex` and `RwLock` under
contention, with poisoning; `Condvar::wait` and `notify_*`; `Barrier`; `Once`, `OnceLock` and
`LazyLock` reached from several threads; `mpsc::channel` and `sync_channel` with blocking `recv`;
`park` and `unpark`; atomics shared between threads; `thread_local!` with a destructor in each
thread; `thread::current()`, `id()` and `name()` in a child.

**Still 501 after this step:** `thread::sleep`, `park_timeout`, `wait_timeout`, `recv_timeout`
(all need time, step 2); `available_parallelism` (a decision, section 6); every thread on macOS
(step 3). **Still wrong in kind:** a thread that waits in a loop without any call ends at the step
limit with 500 instead of running (step 4, A2). This must stand in the inventory when step 1
ships.

Later steps, each runnable alone: **2** time (deadlines in the scheduler, `clock_nanosleep`, the
futex with a timeout, a limit for the time a request may wait); **3** macOS (section 5);
**4** preemption after a quantum of steps, with atomic operations as single instructions;
**5** `available_parallelism`.

## 4. Where the change would lie

| Part | Today | Change |
| --- | --- | --- |
| `Machine` (`main.rs:3994`) | per-thread state lies flat in it | `frames`, `payload`, `flights`, `panics`, `raised`, `stopped`, `deferred`, `keys` (the values), `locks`, `errno` move into a record per thread; the machine holds the records, the index of the current one, the queue, and the waiters per address. The current record's parts are best kept in place and swapped at a change, so that `execute` reads them as now |
| `drive` (`main.rs:4547`) | loops for `Fault::Unwind` | also loops for the new signal and for the end of a thread that is not the first |
| `Fault` (`main.rs:1348`) | 15 kinds, 32 bytes by an assertion (`main.rs:1367-1370`) | one kind without a value for the change of thread; it never leaves `drive`. The assertion must still hold |
| `unwind` (`main.rs:4556`) | a panic that leaves the last frame ends the request | in a child it cannot leave: the library catches it. If it does, the first frame was `extern "C"`, and the request ends as an abort |
| `enter` (`main.rs:4777`) | stack ends at `heap.start` | stack ends at the limit of the current record |
| Stack of a child | none | a block of the heap of the size the library asked for (2 MiB by default), so it counts against the 64 MiB. Frames are indices, so a growing `memory` does not move them |
| `host` (`main.rs:5250`) | `Kernel`, `KeyCreate`/`KeySet`/`KeyGet`, `Deferred`, `Thread`, `Variable` | futex, values of keys per thread and the kept destructor, deferred per thread, thread number per thread, the new rows. `Host::SYSTEM` grows from 98 rows, and each new row needs its native comparison (CONTRIBUTING.md:996) |
| `Lowering` (`main.rs:9695`, `7175`) | `ThreadLocalRef` is a constant address | a new instruction that yields the address for the current thread: the constant for the first thread, for a child the same offset in its own copy. The ranges of thread-local statics are noted in `Program`; a child's copy is filled from `program.image`, which is never written (`main.rs:4078`) |
| `Program`, `Op` and the cache | `wire!` lists the fields (`main.rs:1265`), `Seal` hashes functions (`main.rs:1218-1238`) | one more field and one more instruction: prepared pages and the prepared library of older versions must not be read. How the cache tells versions apart was not read for this draft |
| `run` after the page (`main.rs:4108-4186`) | `released`, `part`, `closing`, `trace`, `culprit` use the one set of frames | all must run on the record of the first thread; a fault in a child reports the frames of that child |
| Limits (`main.rs:1306`) | steps, depth, memory, stack, lock | steps and memory stay totals of the request; depth and stack per thread; new: threads per request |

Swapping the bytes of thread-local statics in and out at a change of thread, instead of a new
instruction, was rejected: safe Rust can lend a thread-local value to a scoped thread
(`LOCAL.with(|v| thread::scope(|s| { s.spawn(|| v.get()); }))` for a `Sync` value), and the
borrowed address must then keep pointing at the lender's copy.

Guarantees touched: the count of steps of a page without threads should not move (one instruction
replaces one). The four categories of errors stay; the deadlock becomes a runtime error with a
kind that exists. The interface (MCP and API) returns what a request returns, so nothing new is
needed there beyond tests through it (priority of 2026-12-04). The speed of thread-local access
(every `println!` goes through one) must be measured against the threshold used for M18.

For A2 the quantum can share the compare of the step limit (`main.rs:6094`): the loop compares
with "the next event", the smaller of the limit and the end of the quantum. Then a change may fall
between any two instructions, and an exchange, a compare-and-exchange and the arithmetic forms
must each become one instruction, or two threads can both win one compare-and-exchange.

## 5. The evidence

**Programs, native and interpreted, the same source.** A file `tests/programs/threads.rs` in the
manner of the others, cases by number.

- Compared exactly, because the program fixes the result: values of `join`; sums guarded by a
  `Mutex` or an atomic; a channel with one sender (the order is defined); the number of leaders of
  a `Barrier` (exactly one); `Once` run once; `join` of a panicking thread as `Err` with its
  message; a poisoned `Mutex`; `scope` returning after all children; a thread-local counter that
  starts fresh in every thread; the same arithmetic with the same overflow checks inside a thread
  (CONTRIBUTING.md:3209 names this gap).
- Compared as a set: lines printed by several threads (sorted before comparing, each line whole,
  since `println!` holds the lock of standard output), the order of messages of several senders
  (each sender's own order kept), the order of destructors of different threads. Thread numbers in
  panic messages are already removed on both sides (CONTRIBUTING.md:4743-4745).
- Compared as a category only: the deadlock. The native side is run with a limit in time and must
  still be running at it; the interpreted side must answer 500 with the kind `lock`.
- Not comparable at all: which thread wins a race, counts of spurious wakeups, timings. A test
  must not assert them. For A the test also asserts that two interpreted runs give byte-equal
  output, which is the determinism claimed.
- Limits, interpreted only: steps spent in children count; a child that recurses hits its stack
  limit and not the heap; 1,000 frames per thread; too many threads end in the memory limit.

**From the Rust sources of the reference version.** In the toolchain on disk:
`library/std/src/thread/tests.rs`, `library/std/tests/thread.rs`, `library/std/tests/thread_local/`
and `library/std/tests/sync/` (`barrier.rs`, `condvar.rs`, `lazy_lock.rs`, `mpmc.rs`, `mpsc.rs`,
`mpsc_sync.rs`, seen by name, not read). They are unit tests with `#[test]`, so each chosen one
needs a wrapper as a page. From `tests/ui` of the compiler the folder `threads-sendsync` is the
candidate; this is from memory, the pinned commit was not fetched, and its list of files must be
read before a case is named (CONTRIBUTING.md:4835-4842).

**Mutations the tests must kill.** (1) thread-local statics shared by all threads; (2) a wake that
wakes nobody; (3) a wake of one that wakes all, and of all that wakes one; (4) a wait that does
not compare the expected value first; (5) `join` returning before the thread ended; (6) the
deadlock check removed (the test must still end, by steps, with another error); (7) steps of
children not counted; (8) the stack limit of a child not checked; (9) the depth counted over all
threads together; (10) destructors of a thread run on another thread, or in the order registered,
or for children never; (11) key destructors run for the first thread too; (12) `flights` and
`panics` shared, so a panic caught in one thread is resumed in another; (13) `errno` shared;
(14) children run on after `run` returned; (15) the queue last in, first out (a test with two
equal workers and a yield tells it); (16) `spawn_unchecked` left refused or refused again on
Linux; for A2: (17) a change of thread inside a compare-and-exchange.

**macOS.** There is no futex. The mutex is the thread library's (rows exist with the meaning of a
single thread and must learn owners and waiters), the condition variable is `pthread_cond_*` (no
rows yet), the parker is a dispatch semaphore (rows exist, the endless wait must block instead of
answering 501), and `Once` and `RwLock` are the queue forms built on park
(`std:sys/sync/once/mod.rs:27-35`). So step 1 on Linux proves the scheduler, and step 3 is a second
set of host functions with its own native comparison on a Mac, where nothing of this can be
assumed from Linux. The thread number comes from `pthread_threadid_np` (`main.rs:549`), the name
through `pthread_setname_np`, and `available_parallelism` through `sysconf`
(`std:sys/thread/unix.rs:261-265`). Whether the tower's run of the macOS library on Linux (P34,
CONTRIBUTING.md:3418) covers these paths was not checked.

## 6. Open, and what this draft does not know

Decisions for the coordinator or the owner:

- **The version.** The roadmap names threads for 0.8.x (CONTRIBUTING.md:3093), the standing rule
  is patch numbers only. Whether step 1 is a patch of 0.1.x is not this draft's to decide.
- **The stack of a child**: 2 MiB out of the 64 MiB of the request allows about 30 threads. The
  alternatives are a budget of its own or a smaller default than native.
- **The number of threads** a request may start, and the text and status at that limit.
- **Waiting time** (step 2): a page that sleeps holds a thread of the server. Whether the limit of
  a file lock (30 s) is reused or a new setting comes.
- **`available_parallelism`**: the number of the machine, as native says, though the interpreter
  runs one thread at a time, or 1. The quota of a cgroup is not seen either way (`cfg!(miri)` in
  `std:sys/thread/unix.rs:864`; CONTRIBUTING.md:1116).
- **Schedules in tests**: a setting for tests that changes the order of the queue by a seed, in
  the manner of `RUSTERPRET_MARK` (`main.rs:1325`), would let one program be run under many
  interleavings. Not part of step 1.

Not known:

- Nothing here ran. In particular: that the futex calls arrive with all arguments through the
  variadic `syscall`; that no other foreign function than those listed lies on the path of a
  spawned thread under `--cfg miri` (`main.rs:27537`); that `stack_overflow::Handler::new` does
  nothing there (read: `cfg!(miri)` at `std:sys/pal/unix/stack_overflow/mod.rs:43-75`).
- The futex operation numbers and flags were not read from the `libc` the library is built with.
  The `libc` 0.2.191 in the registry of this machine confirms only the system call numbers 202
  and 98, and 186 and 178 for `gettid`.
- How the compiler marks a thread-local static (the query the lowering would ask) was not read
  from the pinned commit. It must be, before the instruction is written.
- How many steps a spawn costs in library MIR, and so how many threads fit into 100,000,000 steps.
- Whether crates of the practical target (Tokio in 0.8.x) need what A never gives: threads that
  really run at once. A runtime with worker threads works under A but gains no speed.
- The cost of the new instruction on pages without threads, and of the larger machine record.
- Miri runs threads in one interpreter too, as far as remembered; its source is not part of the
  toolchain on disk and was not consulted.
