   993	Not supported yet: files outside the served folder, the owner
   994	of a file, the environment, processes and sockets, three things on macOS (threads, everything
   995	that waits for a time, which is `sleep`, `park_timeout`, `recv_timeout` and `wait_timeout`, and
   996	`available_parallelism`), `async` closures, crates with a build
  1236	From 0.1.48 a page waits for a time on Linux, with threads or without: `thread::sleep`,
  1237	`park_timeout`, `recv_timeout`, `Condvar::wait_timeout` and `wait_timeout_while`. The time is really
  1238	waited, on the clock of the machine. A wait that is woken in time answers as natively, and one that
  1256	  the machine. The limit is fixed, like the limit of steps, and no option changes it. The machine
  1257	  never sleeps past it: a wait that would pass it ends the request at once, before that wait, with
  1258	  500, `X-Rusterpret-Error: runtime` and `X-Rusterpret-Error-Kind: wait`. So
  1259	  `thread::sleep(Duration::from_millis(10_000))` returns after 10 seconds, and with `10_001` the
  1260	  request ends within milliseconds, where the native program sleeps and goes on. This holds where no
  1261	  thread can run. Where a thread yields beside a thread that sleeps past the limit, the beats run up
  1262	  to the limit and `wait` comes after 10 seconds: the yielding thread need not wait for the sleeper,
  1263	  and a page that returns while a thread it left behind still sleeps answers at once, as natively. A
  1277	A page that calls the system call `clock_nanosleep` by hand gets 501 for every clock other than
  1278	`CLOCK_MONOTONIC` and for other flags, and `futex` with `FUTEX_CLOCK_REALTIME` is 501. On macOS
  1279	`available_parallelism` and every wait for a time are answered with 501: `thread::sleep`,
  1280	`Condvar::wait_timeout`, and `park_timeout` and `recv_timeout` where they would have to wait. A wait
  1281	of no time, and one that need not wait because the thread was unparked or a message is there,
  1282	answer as natively. Until 0.1.47 `park_timeout` returned at once there and `recv_timeout` kept a
  1283	processor busy until its time or the limit of steps. The refusal of these two was run on a Mac
  1284	with 20 ms, 3 s and 15 s. A page that calls the system call `futex` by hand gets
  2057	## Known limits of 0.1.48
  2058	
  2059	- **From 0.1.48: requests that wait for a time are bounded by the system only.** The server has no
  2060	  number of requests that may wait at once: 300 requests that each slept 5 seconds brought it to
  2061	  301 threads and 80 MiB, of which 74 MiB stayed afterwards (one run on Linux under other load).
  2062	  A request whose client has closed the connection is not ended; it waits on to its time or to
  2063	  the limit of 10 seconds. Together a client with short connections can leave many waiting
  2064	  requests behind. This is not worse than a request that computes to the limit of steps, but
  2065	  cheaper to cause. Do not serve pages that sleep to clients you do not trust.
  2330	- The server sends no signal to its analysis processes when it ends. Each of them ends when it
  2331	  reads the end of its pipe, and one that was started just before does so only at its first read:
  2332	  after 0.80 s on a calm machine, 0.69 s of it processor time, and after up to 21 s at a load above
  2333	  100 on 32 processors. Measured with the development build, a program of 98.8 MB that the process
  2334	  reads once at its start; the release program is smaller and was not measured there.
