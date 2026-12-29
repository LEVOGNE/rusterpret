use std::cell::Cell;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Barrier, Condvar, LazyLock, Mutex, Once, OnceLock, RwLock};
use std::thread;

static STARTED: Once = Once::new();
static RUNS: AtomicUsize = AtomicUsize::new(0);
static CHOSEN: OnceLock<usize> = OnceLock::new();
static TABLE: LazyLock<Vec<u32>> = LazyLock::new(|| (1..=4).map(|value| value * value).collect());

thread_local! {
    static COUNT: Cell<u32> = const { Cell::new(0) };
    static NOTED: Noted = Noted::new();
}

struct Noted {
    log: Cell<Option<Arc<Mutex<Vec<String>>>>>,
    name: Cell<&'static str>,
}

impl Noted {
    fn new() -> Noted {
        Noted {
            log: Cell::new(None),
            name: Cell::new(""),
        }
    }
}

impl Drop for Noted {
    fn drop(&mut self) {
        if let Some(log) = self.log.take() {
            let mut log = log.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            log.push(format!("dropped {}", self.name.get()));
        }
    }
}

struct Threads;

impl Threads {
    fn value(x: i32) -> String {
        let handle = thread::spawn(move || x * 2 + 1);
        format!("{:?}", handle.join().ok())
    }

    fn named(x: i32) -> String {
        let built = thread::Builder::new()
            .name(format!("worker-{x}"))
            .stack_size(256 * 1024)
            .spawn(|| {
                let current = thread::current();
                String::from(current.name().unwrap_or("none"))
            });
        let inner = built.ok().and_then(|handle| handle.join().ok());
        let outer = thread::current().name().map(String::from);
        format!("{inner:?} {}", outer.is_some())
    }

    fn scoped(x: i32) -> String {
        let numbers: Vec<i32> = (0..x).collect();
        let mut doubled = vec![0; numbers.len()];
        let total = thread::scope(|scope| {
            let (left, right) = numbers.split_at(numbers.len() / 2);
            let first = scope.spawn(|| left.iter().sum::<i32>());
            let second = scope.spawn(|| right.iter().sum::<i32>());
            scope.spawn(|| {
                for (slot, number) in doubled.iter_mut().zip(&numbers) {
                    *slot = number * 2;
                }
            });
            first.join().unwrap_or(-1) + second.join().unwrap_or(-1)
        });
        format!("{total} {doubled:?}")
    }

    fn panicked(x: i32) -> String {
        let handle = thread::spawn(move || {
            if x > 0 {
                panic!("worker {x} gave up");
            }
            x
        });
        match handle.join() {
            Ok(value) => format!("ok {value}"),
            Err(payload) => format!("err {:?}", payload.downcast_ref::<String>()),
        }
    }

    fn guarded(x: i32) -> String {
        let total = Arc::new(Mutex::new(0i64));
        let handles: Vec<_> = (0..4)
            .map(|worker| {
                let total = Arc::clone(&total);
                thread::spawn(move || {
                    for round in 0..x {
                        let mut held = total
                            .lock()
                            .unwrap_or_else(|poisoned| poisoned.into_inner());
                        let before = *held;
                        thread::yield_now();
                        *held = before + i64::from(worker * round);
                    }
                })
            })
            .collect();
        let joined = handles
            .into_iter()
            .filter_map(|handle| handle.join().ok())
            .count();
        let total = *total
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        format!("{joined} {total}")
    }

    fn poisoned(x: i32) -> String {
        let kept = Arc::new(Mutex::new(x));
        let shared = Arc::clone(&kept);
        let ended = thread::spawn(move || {
            let mut held = shared
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            *held += 1;
            panic!("with the lock held");
        })
        .join();
        let poisoned = kept.is_poisoned();
        let value = match kept.lock() {
            Ok(held) => *held,
            Err(poisoned) => -*poisoned.into_inner(),
        };
        format!("{} {poisoned} {value}", ended.is_err())
    }

    fn signalled(x: i32) -> String {
        let pair = Arc::new((Mutex::new(Vec::new()), Condvar::new()));
        let producer = {
            let pair = Arc::clone(&pair);
            thread::spawn(move || {
                for item in 0..x {
                    let (queue, ready) = &*pair;
                    queue
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner())
                        .push(item);
                    ready.notify_one();
                    thread::yield_now();
                }
            })
        };
        let mut taken = Vec::new();
        let (queue, ready) = &*pair;
        while taken.len() < x as usize {
            let mut held = queue
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            while held.is_empty() {
                held = ready
                    .wait(held)
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
            }
            taken.append(&mut held);
        }
        format!("{} {taken:?}", producer.join().is_ok())
    }

    fn barred(x: i32) -> String {
        let count = x.clamp(1, 8) as usize;
        let barrier = Arc::new(Barrier::new(count));
        let passed = Arc::new(AtomicUsize::new(0));
        let handles: Vec<_> = (0..count)
            .map(|_| {
                let (barrier, passed) = (Arc::clone(&barrier), Arc::clone(&passed));
                thread::spawn(move || {
                    let leader = barrier.wait().is_leader();
                    passed.fetch_add(1, Ordering::SeqCst);
                    leader
                })
            })
            .collect();
        let leaders = handles
            .into_iter()
            .filter_map(|handle| handle.join().ok())
            .filter(|leader| *leader)
            .count();
        format!("{leaders} {}", passed.load(Ordering::SeqCst))
    }

    fn once(x: i32) -> String {
        let handles: Vec<_> = (0..x.clamp(1, 6) as usize)
            .map(|worker| {
                thread::spawn(move || {
                    STARTED.call_once(|| {
                        thread::yield_now();
                        RUNS.fetch_add(1, Ordering::SeqCst);
                    });
                    let chosen = *CHOSEN.get_or_init(|| {
                        thread::yield_now();
                        worker + 100
                    });
                    (chosen >= 100, TABLE.iter().sum::<u32>())
                })
            })
            .collect();
        let seen: Vec<(bool, u32)> = handles
            .into_iter()
            .filter_map(|handle| handle.join().ok())
            .collect();
        let agreed = seen.iter().all(|entry| *entry == (true, 30));
        format!("{} {agreed} {}", RUNS.load(Ordering::SeqCst), seen.len())
    }

    fn channel(x: i32) -> String {
        let (sender, receiver) = mpsc::channel();
        let producer = thread::spawn(move || {
            for item in 0..x {
                if sender.send(item * item).is_err() {
                    return false;
                }
                thread::yield_now();
            }
            true
        });
        let received: Vec<i32> = receiver.iter().collect();
        format!("{:?} {received:?}", producer.join().ok())
    }

    fn rendezvous(x: i32) -> String {
        let (sender, receiver) = mpsc::sync_channel::<i32>(0);
        let (answer, answered) = mpsc::channel();
        let worker = thread::spawn(move || {
            let mut sum = 0;
            for item in receiver {
                sum += item;
                if answer.send(sum).is_err() {
                    break;
                }
            }
            sum
        });
        let mut sums = Vec::new();
        for item in 1..=x {
            if sender.send(item).is_err() {
                break;
            }
            sums.push(answered.recv().unwrap_or(-1));
        }
        drop(sender);
        format!("{:?} {sums:?}", worker.join().ok())
    }

    fn parked(x: i32) -> String {
        let flag = Arc::new(AtomicU32::new(0));
        let sleeper = {
            let flag = Arc::clone(&flag);
            thread::spawn(move || {
                while flag.load(Ordering::SeqCst) == 0 {
                    thread::park();
                }
                flag.load(Ordering::SeqCst)
            })
        };
        thread::yield_now();
        flag.store(x as u32 + 1, Ordering::SeqCst);
        sleeper.thread().unpark();
        format!("{:?}", sleeper.join().ok())
    }

    fn counted(x: i32) -> String {
        let hits = Arc::new(AtomicUsize::new(0));
        let handles: Vec<_> = (0..3)
            .map(|_| {
                let hits = Arc::clone(&hits);
                thread::spawn(move || {
                    for _ in 0..x {
                        hits.fetch_add(1, Ordering::Relaxed);
                        thread::yield_now();
                    }
                })
            })
            .collect();
        let joined = handles
            .into_iter()
            .filter_map(|handle| handle.join().ok())
            .count();
        format!("{joined} {}", hits.load(Ordering::SeqCst))
    }

    fn local(x: i32) -> String {
        let log = Arc::new(Mutex::new(Vec::new()));
        COUNT.with(|count| count.set(1000));
        let mut seen = Vec::new();
        for name in ["first", "second"] {
            let log = Arc::clone(&log);
            let handle = thread::spawn(move || {
                NOTED.with(|noted| {
                    noted.log.set(Some(Arc::clone(&log)));
                    noted.name.set(name);
                });
                for _ in 0..x {
                    COUNT.with(|count| count.set(count.get() + 1));
                    thread::yield_now();
                }
                COUNT.with(Cell::get)
            });
            seen.push(handle.join().unwrap_or(0));
        }
        let own = COUNT.with(Cell::get);
        let log = log.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        format!("{seen:?} {own} {log:?}")
    }

    fn lent(x: i32) -> String {
        COUNT.with(|count| {
            count.set(x as u32);
            let shown = AtomicU32::new(count.get());
            let inner = thread::scope(|scope| {
                scope
                    .spawn(|| {
                        let own = COUNT.with(Cell::get);
                        (own, shown.load(Ordering::SeqCst))
                    })
                    .join()
                    .ok()
            });
            format!("{inner:?} {}", count.get())
        })
    }

    fn identities(x: i32) -> String {
        let own = thread::current().id();
        let others: Vec<_> = (0..x.clamp(1, 5))
            .map(|_| thread::spawn(|| thread::current().id()))
            .filter_map(|handle| handle.join().ok())
            .collect();
        let distinct = others
            .iter()
            .enumerate()
            .all(|(at, id)| *id != own && others[..at].iter().all(|earlier| earlier != id));
        format!("{} {distinct}", others.len())
    }

    fn shared(x: i32) -> String {
        let table = Arc::new(RwLock::new(vec![x]));
        let readers: Vec<_> = (0..3)
            .map(|_| {
                let table = Arc::clone(&table);
                thread::spawn(move || {
                    let held = table
                        .read()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    thread::yield_now();
                    held.len()
                })
            })
            .collect();
        let writer = {
            let table = Arc::clone(&table);
            thread::spawn(move || {
                let mut held = table
                    .write()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                held.push(x + 1);
                held.len()
            })
        };
        let read: Vec<bool> = readers
            .into_iter()
            .filter_map(|handle| handle.join().ok())
            .map(|length| (1..=2).contains(&length))
            .collect();
        let written = writer.join().ok();
        let table = table
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        format!("{read:?} {written:?} {table:?}")
    }

    fn overflowed(x: i32) -> String {
        let handle = thread::spawn(move || {
            let mut value = i32::MAX - 2;
            for _ in 0..x {
                value += 1;
            }
            value
        });
        match handle.join() {
            Ok(value) => format!("ok {value}"),
            Err(payload) => format!("err {:?}", payload.downcast_ref::<&str>()),
        }
    }

    fn nested(x: i32) -> String {
        let outer = thread::spawn(move || {
            let inner = thread::spawn(move || {
                let innermost = thread::spawn(move || x + 3);
                innermost.join().unwrap_or(0) + 2
            });
            inner.join().unwrap_or(0) + 1
        });
        format!("{:?}", outer.join().ok())
    }

    fn detached(x: i32) -> String {
        let (sender, receiver) = mpsc::channel();
        for worker in 0..x.clamp(1, 6) {
            let sender = sender.clone();
            drop(thread::spawn(move || sender.send(worker * 10).is_ok()));
        }
        drop(sender);
        let mut received: Vec<i32> = receiver.iter().collect();
        received.sort_unstable();
        format!("{received:?}")
    }

    fn spun(x: i32) -> String {
        let flag = Arc::new(AtomicU32::new(0));
        let setter = {
            let flag = Arc::clone(&flag);
            thread::spawn(move || flag.store(x as u32 + 1, Ordering::SeqCst))
        };
        while flag.load(Ordering::SeqCst) == 0 {
            std::hint::spin_loop();
        }
        format!("{} {}", flag.load(Ordering::SeqCst), setter.join().is_ok())
    }

    fn yielded(x: i32) -> String {
        let flag = Arc::new(AtomicU32::new(0));
        let setter = {
            let flag = Arc::clone(&flag);
            thread::spawn(move || flag.store(x as u32 + 1, Ordering::SeqCst))
        };
        while flag.load(Ordering::SeqCst) == 0 {
            thread::yield_now();
        }
        format!("{} {}", flag.load(Ordering::SeqCst), setter.join().is_ok())
    }

    fn tangled(x: i32) -> String {
        let handles: Vec<_> = (0..3)
            .map(|worker| {
                thread::spawn(move || {
                    let _slow = Slow(x);
                    if worker != 1 {
                        panic!("worker {worker} of {x}");
                    }
                    let caught = std::panic::catch_unwind(|| {
                        let _slow = Slow(x);
                        panic!("inside {worker}");
                    });
                    caught
                        .err()
                        .and_then(|payload| payload.downcast_ref::<&str>().copied())
                })
            })
            .collect();
        let ended: Vec<String> = handles
            .into_iter()
            .map(|handle| match handle.join() {
                Ok(caught) => format!("ok {caught:?}"),
                Err(payload) => format!("err {:?}", payload.downcast_ref::<String>()),
            })
            .collect();
        format!("{ended:?}")
    }

    fn errors(x: i32) -> String {
        let missing = thread::spawn(move || {
            let opened = std::fs::File::open(format!("no-such-file-{x}"));
            thread::yield_now();
            thread::yield_now();
            let last = std::io::Error::last_os_error().raw_os_error();
            (opened.is_err(), last)
        });
        let present = thread::spawn(|| {
            thread::yield_now();
            let made = std::fs::create_dir(".");
            thread::yield_now();
            let last = std::io::Error::last_os_error().raw_os_error();
            (made.is_err(), last)
        });
        format!("{:?} {:?}", missing.join().ok(), present.join().ok())
    }

    fn many(x: i32) -> String {
        let mut sum = 0;
        for round in 0..40 + x {
            sum += thread::spawn(move || round * 2).join().unwrap_or(0);
        }
        let dropped = (0..40 + x)
            .map(|round| {
                drop(thread::spawn(move || round));
                thread::yield_now();
            })
            .count();
        format!("{sum} {dropped}")
    }
}

struct Slow(i32);

impl Drop for Slow {
    fn drop(&mut self) {
        for _ in 0..self.0 {
            thread::yield_now();
        }
    }
}

pub fn run(case: i32, x: i32) -> String {
    match case {
        0 => Threads::value(x),
        1 => Threads::named(x),
        2 => Threads::scoped(x),
        3 => Threads::panicked(x),
        4 => Threads::guarded(x),
        5 => Threads::poisoned(x),
        6 => Threads::signalled(x),
        7 => Threads::barred(x),
        8 => Threads::once(x),
        9 => Threads::channel(x),
        10 => Threads::rendezvous(x),
        11 => Threads::parked(x),
        12 => Threads::counted(x),
        13 => Threads::local(x),
        14 => Threads::lent(x),
        15 => Threads::identities(x),
        16 => Threads::shared(x),
        17 => Threads::overflowed(x),
        18 => Threads::nested(x),
        19 => Threads::detached(x),
        20 => Threads::spun(x),
        21 => Threads::yielded(x),
        22 => Threads::tangled(x),
        23 => Threads::errors(x),
        24 => Threads::many(x),
        _ => String::from("no such case"),
    }
}
