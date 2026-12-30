use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

static GATE: Mutex<()> = Mutex::new(());

struct Last;

impl Drop for Last {
    fn drop(&mut self) {
        let _held = GATE.lock();
    }
}

thread_local! {
    static LAST: Last = const { Last };
}

struct Dozing;

impl Dozing {
    const LONG: u64 = 3600;

    fn joined(millis: u64) -> String {
        let began = Instant::now();
        let child = thread::spawn(move || {
            thread::sleep(Duration::from_millis(millis));
            millis + 1
        });
        let answer = child.join().unwrap_or(0);
        format!("{answer} {}", began.elapsed() >= Duration::from_millis(millis))
    }

    fn ordered(millis: u64) -> String {
        let order = Arc::new(Mutex::new(Vec::new()));
        let handles: Vec<thread::JoinHandle<()>> = [3, 1, 4, 2]
            .into_iter()
            .map(|rank: u64| {
                let order = Arc::clone(&order);
                thread::spawn(move || {
                    thread::sleep(Duration::from_millis(millis * rank));
                    order.lock().unwrap().push(rank);
                })
            })
            .collect();
        for handle in handles {
            let _ = handle.join();
        }
        format!("{:?}", order.lock().unwrap())
    }

    fn beside(millis: u64) -> String {
        let done = Arc::new(AtomicBool::new(false));
        let turns = Arc::new(AtomicU64::new(0));
        let began = Instant::now();
        let child = {
            let done = Arc::clone(&done);
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(millis));
                done.store(true, Ordering::SeqCst);
            })
        };
        while !done.load(Ordering::SeqCst) {
            turns.fetch_add(1, Ordering::SeqCst);
            thread::yield_now();
        }
        let waited = began.elapsed() >= Duration::from_millis(millis);
        let _ = child.join();
        format!("{waited} {}", turns.load(Ordering::SeqCst) > 0 || millis == 0)
    }

    fn both(millis: u64) -> String {
        let began = Instant::now();
        let child = thread::spawn(move || thread::sleep(Duration::from_millis(millis)));
        thread::sleep(Duration::from_millis(millis));
        let _ = child.join();
        format!("{}", began.elapsed() >= Duration::from_millis(millis))
    }

    fn after(millis: u64) -> String {
        let child = thread::spawn(move || thread::sleep(Duration::from_millis(millis)));
        let _ = child.join();
        let began = Instant::now();
        thread::sleep(Duration::from_millis(millis));
        format!("{}", began.elapsed() >= Duration::from_millis(millis))
    }

    fn locked(millis: u64) -> String {
        let shared = Arc::new(Mutex::new(0u64));
        let ready = Arc::new(AtomicBool::new(false));
        let child = {
            let (shared, ready) = (Arc::clone(&shared), Arc::clone(&ready));
            thread::spawn(move || {
                let mut held = shared.lock().unwrap();
                ready.store(true, Ordering::SeqCst);
                thread::sleep(Duration::from_millis(millis));
                *held = millis + 5;
            })
        };
        while !ready.load(Ordering::SeqCst) {
            thread::yield_now();
        }
        let began = Instant::now();
        let seen = *shared.lock().unwrap();
        let _ = child.join();
        format!("{seen} {}", began.elapsed() >= Duration::from_millis(millis.saturating_sub(1)))
    }

    fn left(x: u64) -> String {
        thread::spawn(|| thread::sleep(Duration::from_secs(Self::LONG)));
        thread::yield_now();
        x.to_string()
    }

    fn scoped(millis: u64) -> String {
        let total = AtomicU64::new(0);
        let began = Instant::now();
        thread::scope(|scope| {
            for rank in 1..=3 {
                let total = &total;
                scope.spawn(move || {
                    thread::sleep(Duration::from_millis(millis * rank));
                    total.fetch_add(rank, Ordering::SeqCst);
                });
            }
        });
        let waited = began.elapsed() >= Duration::from_millis(millis * 3);
        format!("{} {waited}", total.load(Ordering::SeqCst))
    }

    fn signalled(millis: u64) -> String {
        let pair = Arc::new((Mutex::new(false), Condvar::new()));
        let child = {
            let pair = Arc::clone(&pair);
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(millis));
                *pair.0.lock().unwrap() = true;
                pair.1.notify_one();
            })
        };
        let began = Instant::now();
        let mut set = pair.0.lock().unwrap();
        while !*set {
            set = pair.1.wait(set).unwrap();
        }
        let waited = began.elapsed() >= Duration::from_millis(millis.saturating_sub(1));
        drop(set);
        let _ = child.join();
        format!("{waited}")
    }

    fn many(millis: u64) -> String {
        let handles: Vec<thread::JoinHandle<u64>> = (0..8)
            .map(|index: u64| {
                thread::spawn(move || {
                    for _ in 0..3 {
                        thread::sleep(Duration::from_millis(millis));
                    }
                    index
                })
            })
            .collect();
        let sum: u64 = handles.into_iter().map(|handle| handle.join().unwrap_or(0)).sum();
        sum.to_string()
    }

    fn spinning(x: u64) -> String {
        thread::spawn(|| thread::sleep(Duration::from_secs(Self::LONG)));
        let mut turns = x;
        loop {
            turns = std::hint::black_box(turns.wrapping_add(1));
            if turns == x {
                return turns.to_string();
            }
        }
    }

    fn parked(millis: u64) -> String {
        let first = thread::current();
        let done = Arc::new(AtomicBool::new(false));
        let began = Instant::now();
        let child = {
            let done = Arc::clone(&done);
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(millis));
                done.store(true, Ordering::SeqCst);
                first.unpark();
            })
        };
        while !done.load(Ordering::SeqCst) {
            thread::park();
        }
        let waited = began.elapsed() >= Duration::from_millis(millis);
        let _ = child.join();
        format!("{waited}")
    }

    fn early(millis: u64) -> String {
        thread::spawn(|| thread::sleep(Duration::from_secs(Self::LONG)));
        Self::joined(millis)
    }

    fn stuck(millis: u64) -> String {
        let child = thread::spawn(move || thread::sleep(Duration::from_millis(millis)));
        let _ = child.join();
        loop {
            thread::park();
        }
    }
}

impl Dozing {
    fn finished(millis: u64) -> String {
        let began = Instant::now();
        let handles: Vec<thread::JoinHandle<u64>> = (0..25)
            .map(|rank: u64| {
                thread::spawn(move || {
                    thread::sleep(Duration::from_millis(millis));
                    rank
                })
            })
            .collect();
        while !handles.iter().all(|handle| handle.is_finished()) {
            thread::yield_now();
        }
        let waited = began.elapsed() >= Duration::from_millis(millis);
        let sum: u64 = handles
            .into_iter()
            .map(|handle| handle.join().unwrap_or(1000))
            .sum();
        format!("{sum} {waited}")
    }

    fn polled(millis: u64) -> String {
        thread::spawn(|| thread::sleep(Duration::from_secs(Self::LONG)));
        let began = Instant::now();
        let mut turns = 0u64;
        while began.elapsed() < Duration::from_millis(millis) {
            turns += 1;
            thread::yield_now();
        }
        format!("{} {}", turns > 0, began.elapsed() >= Duration::from_millis(millis))
    }

    fn hinted(millis: u64) -> String {
        let done = Arc::new(AtomicBool::new(false));
        let child = {
            let done = Arc::clone(&done);
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(millis));
                done.store(true, Ordering::SeqCst);
            })
        };
        while !done.load(Ordering::SeqCst) {
            std::hint::spin_loop();
        }
        let _ = child.join();
        String::from("done")
    }

    fn passing(turns: u64) -> String {
        thread::spawn(|| thread::sleep(Duration::from_secs(Self::LONG)));
        let handles: Vec<thread::JoinHandle<u64>> = (0..2)
            .map(|_| {
                thread::spawn(move || {
                    let mut done = 0;
                    while done < turns {
                        done += 1;
                        thread::yield_now();
                    }
                    done
                })
            })
            .collect();
        let sum: u64 = handles
            .into_iter()
            .map(|handle| handle.join().unwrap_or(0))
            .sum();
        sum.to_string()
    }

    fn graced(rounds: u64) -> String {
        thread::spawn(|| thread::sleep(Duration::from_secs(Self::LONG)));
        let woken = Arc::new(AtomicU64::new(0));
        let child = {
            let woken = Arc::clone(&woken);
            thread::spawn(move || {
                loop {
                    thread::park();
                    woken.fetch_add(1, Ordering::SeqCst);
                }
            })
        };
        let mut yields = 0u64;
        for _ in 0..rounds {
            for _ in 0..128 {
                yields += 1;
                thread::yield_now();
            }
            child.thread().unpark();
            thread::yield_now();
        }
        format!("{yields} {}", woken.load(Ordering::SeqCst) <= rounds)
    }

    fn contended(millis: u64) -> String {
        thread::spawn(|| thread::sleep(Duration::from_secs(Self::LONG)));
        let held = Arc::new(Mutex::new(0u64));
        let child = {
            let held = Arc::clone(&held);
            thread::spawn(move || {
                for _ in 0..200 {
                    let mut guard = held.lock().unwrap();
                    thread::sleep(Duration::from_millis(millis));
                    *guard += 1;
                    drop(guard);
                    thread::yield_now();
                }
            })
        };
        for _ in 0..200 {
            *held.lock().unwrap() += 1;
            thread::yield_now();
        }
        let _ = child.join();
        held.lock().map(|sum| sum.to_string()).unwrap_or_default()
    }

    fn crowded(millis: u64) -> String {
        let held = Arc::new(Mutex::new(0u64));
        let done = Arc::new(AtomicBool::new(false));
        let sleeper = {
            let (held, done) = (Arc::clone(&held), Arc::clone(&done));
            thread::spawn(move || {
                let mut guard = held.lock().unwrap();
                thread::sleep(Duration::from_millis(millis));
                *guard += 1;
                done.store(true, Ordering::SeqCst);
            })
        };
        let spinners: Vec<thread::JoinHandle<bool>> = (0..2)
            .map(|_| {
                let (held, done) = (Arc::clone(&held), Arc::clone(&done));
                thread::spawn(move || {
                    while !done.load(Ordering::SeqCst) {
                        std::hint::spin_loop();
                    }
                    *held.lock().unwrap() += 1;
                    true
                })
            })
            .collect();
        let spun = spinners
            .into_iter()
            .map(|handle| handle.join().unwrap_or(false))
            .filter(|ended| *ended)
            .count();
        let _ = sleeper.join();
        format!("{spun} {}", held.lock().map(|sum| *sum).unwrap_or(0))
    }

    fn taken(millis: u64) -> String {
        let pair = Arc::new((Mutex::new(false), Condvar::new()));
        let child = {
            let pair = Arc::clone(&pair);
            thread::spawn(move || {
                let (guard, result) = pair
                    .1
                    .wait_timeout_while(
                        pair.0.lock().unwrap(),
                        Duration::from_millis(millis),
                        |go| !*go,
                    )
                    .unwrap();
                drop(guard);
                result.timed_out()
            })
        };
        for _ in 0..20 {
            thread::yield_now();
        }
        *pair.0.lock().unwrap() = true;
        pair.1.notify_one();
        let late = child.join().unwrap_or(true);
        let began = Instant::now();
        for _ in 0..30_000 {
            thread::yield_now();
        }
        format!("{late} {}", began.elapsed() < Duration::from_millis(millis / 2))
    }

    fn outlived(millis: u64) -> String {
        let pair = Arc::new((Mutex::new(0u32), Condvar::new()));
        let child = {
            let pair = Arc::clone(&pair);
            thread::spawn(move || {
                let mut guard = pair.0.lock().unwrap();
                while *guard == 0 {
                    guard = pair
                        .1
                        .wait_timeout(guard, Duration::from_millis(millis))
                        .unwrap()
                        .0;
                }
                while *guard == 1 {
                    guard = pair.1.wait(guard).unwrap();
                }
                *guard
            })
        };
        for _ in 0..20 {
            thread::yield_now();
        }
        *pair.0.lock().unwrap() = 1;
        pair.1.notify_one();
        let began = Instant::now();
        for _ in 0..30_000 {
            thread::yield_now();
        }
        let quick = began.elapsed() < Duration::from_millis(millis / 2);
        *pair.0.lock().unwrap() = 2;
        pair.1.notify_one();
        format!("{} {quick}", child.join().unwrap_or(0))
    }

    fn paced(yields: u64) -> String {
        thread::spawn(|| thread::sleep(Duration::from_secs(Self::LONG)));
        let mut done = 0u64;
        while done < yields {
            done += 1;
            thread::yield_now();
        }
        done.to_string()
    }

    fn closed(millis: u64) -> String {
        let held = GATE.lock();
        thread::spawn(|| {
            LAST.with(|_| ());
            thread::sleep(Duration::from_millis(100));
            std::process::exit(3)
        });
        thread::sleep(Duration::from_millis(millis));
        drop(held);
        String::from("slept")
    }

    fn endless(x: u64) -> String {
        thread::park_timeout(Duration::MAX);
        x.to_string()
    }
}

pub fn run(case: i32, x: u64) -> String {
    match case {
        0 => Dozing::joined(x),
        1 => Dozing::ordered(x),
        2 => Dozing::beside(x),
        3 => Dozing::both(x),
        4 => Dozing::after(x),
        5 => Dozing::locked(x),
        6 => Dozing::left(x),
        7 => Dozing::scoped(x),
        8 => Dozing::signalled(x),
        9 => Dozing::many(x),
        10 => Dozing::spinning(x),
        11 => Dozing::parked(x),
        12 => Dozing::stuck(x),
        13 => Dozing::early(x),
        14 => Dozing::finished(x),
        15 => Dozing::polled(x),
        16 => Dozing::hinted(x),
        17 => Dozing::endless(x),
        18 => Dozing::passing(x),
        19 => Dozing::graced(x),
        20 => Dozing::contended(x),
        21 => Dozing::crowded(x),
        22 => Dozing::taken(x),
        23 => Dozing::outlived(x),
        24 => Dozing::paced(x),
        25 => Dozing::closed(x),
        _ => x.to_string(),
    }
}
