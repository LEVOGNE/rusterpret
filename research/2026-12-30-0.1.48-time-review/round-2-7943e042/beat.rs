use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Condvar, Mutex, RwLock};
use std::thread;
use std::time::{Duration, Instant};

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn sleeper(d: u64, flag: &Arc<AtomicBool>) -> thread::JoinHandle<()> {
    let flag = flag.clone();
    thread::spawn(move || {
        thread::sleep(ms(d));
        flag.store(true, Ordering::SeqCst);
    })
}

pub fn run(n: i32) -> String {
    let flag = Arc::new(AtomicBool::new(false));
    match n {
        0 => {
            let hs: Vec<_> = (0..25).map(|_| thread::spawn(|| thread::sleep(ms(2000)))).collect();
            while !hs.iter().all(|h| h.is_finished()) {
                thread::yield_now();
            }
            String::from("yielded for 25 sleepers of 2 s")
        }
        1 => {
            let t = Instant::now();
            let h = sleeper(3000, &flag);
            while !flag.load(Ordering::SeqCst) {
                std::hint::spin_loop();
            }
            h.join().unwrap();
            format!("spun for a sleeper {}", t.elapsed() >= ms(3000))
        }
        2 => {
            let h = sleeper(9500, &flag);
            while !flag.load(Ordering::SeqCst) {
                thread::yield_now();
            }
            h.join().unwrap();
            String::from("yielded 9.5 s")
        }
        3 => {
            for _ in 0..2 {
                let flag = Arc::new(AtomicBool::new(false));
                let h = sleeper(6000, &flag);
                while !flag.load(Ordering::SeqCst) {
                    thread::yield_now();
                }
                h.join().unwrap();
            }
            String::from("yielded 12 s")
        }
        4 => {
            // two spinners beside a sleeper: the documented limit
            let h = sleeper(2000, &flag);
            let f2 = flag.clone();
            let other = thread::spawn(move || {
                while !f2.load(Ordering::SeqCst) {
                    thread::yield_now();
                }
            });
            while !flag.load(Ordering::SeqCst) {
                thread::yield_now();
            }
            h.join().unwrap();
            other.join().unwrap();
            String::from("two spinners")
        }
        5 => {
            // a sleeper with a limit taken away by a wake; then many yields with nobody asleep
            let pair = Arc::new((Mutex::new(false), Condvar::new()));
            let p2 = pair.clone();
            let h = thread::spawn(move || {
                let (g, r) = p2.1.wait_timeout_while(p2.0.lock().unwrap(), ms(8000), |go| !*go).unwrap();
                drop(g);
                r.timed_out()
            });
            for _ in 0..20 {
                thread::yield_now();
            }
            *pair.0.lock().unwrap() = true;
            pair.1.notify_one();
            let out = h.join().unwrap();
            let t = Instant::now();
            for _ in 0..30_000 {
                thread::yield_now();
            }
            format!("{out} {}", t.elapsed() < ms(5000))
        }
        6 => {
            // the same, but the woken thread stays alive and waits without a limit
            let pair = Arc::new((Mutex::new(0u32), Condvar::new()));
            let p2 = pair.clone();
            let h = thread::spawn(move || {
                let mut g = p2.0.lock().unwrap();
                while *g == 0 {
                    g = p2.1.wait_timeout(g, ms(8000)).unwrap().0;
                }
                while *g == 1 {
                    g = p2.1.wait(g).unwrap();
                }
                *g
            });
            for _ in 0..20 {
                thread::yield_now();
            }
            *pair.0.lock().unwrap() = 1;
            pair.1.notify_one();
            let t = Instant::now();
            for _ in 0..30_000 {
                thread::yield_now();
            }
            let quick = t.elapsed() < ms(5000);
            *pair.0.lock().unwrap() = 2;
            pair.1.notify_one();
            format!("{} {quick}", h.join().unwrap())
        }
        7 => {
            // two sleepers with the same moment
            let until = Instant::now() + ms(300);
            let count = Arc::new(AtomicU32::new(0));
            let hs: Vec<_> = (0..2)
                .map(|_| {
                    let count = count.clone();
                    thread::spawn(move || {
                        thread::sleep(until.saturating_duration_since(Instant::now()));
                        count.fetch_add(1, Ordering::SeqCst);
                    })
                })
                .collect();
            while count.load(Ordering::SeqCst) < 2 {
                thread::yield_now();
            }
            for h in hs {
                h.join().unwrap();
            }
            format!("{}", Instant::now() >= until)
        }
        8 => {
            // a moment already over when the first thread gives way
            let h = sleeper(0, &flag);
            let h2 = sleeper(1, &flag);
            let mut x = 0u64;
            for i in 0..2_000_000u64 {
                x = x.wrapping_add(i);
            }
            while !flag.load(Ordering::SeqCst) {
                thread::yield_now();
            }
            h.join().unwrap();
            h2.join().unwrap();
            format!("{}", x % 10)
        }
        9 => {
            // sleepers of different length, the first thread yields through all of them
            let order = Arc::new(Mutex::new(Vec::new()));
            let hs: Vec<_> = [400u64, 100, 250, 50]
                .into_iter()
                .map(|d| {
                    let order = order.clone();
                    thread::spawn(move || {
                        thread::sleep(ms(d));
                        order.lock().unwrap().push(d);
                    })
                })
                .collect();
            while order.lock().unwrap().len() < 4 {
                thread::yield_now();
            }
            for h in hs {
                h.join().unwrap();
            }
            format!("{:?}", order.lock().unwrap())
        }
        10 => {
            // limits under competition
            let lock = Arc::new(RwLock::new(0u32));
            let pair = Arc::new((Mutex::new(Vec::<u32>::new()), Condvar::new()));
            let (tx, rx) = mpsc::channel::<u32>();
            let mut hs = Vec::new();
            for id in 0..3u32 {
                let (lock, pair, tx) = (lock.clone(), pair.clone(), tx.clone());
                hs.push(thread::spawn(move || {
                    for i in 0..10 {
                        thread::sleep(ms(3 + id as u64));
                        *lock.write().unwrap() += 1;
                        pair.0.lock().unwrap().push(id * 100 + i);
                        pair.1.notify_all();
                        tx.send(id * 100 + i).unwrap();
                    }
                }));
            }
            drop(tx);
            let p2 = pair.clone();
            let taker = thread::spawn(move || {
                let (mut sum, mut outs) = (0u32, 0u32);
                let mut g = p2.0.lock().unwrap();
                loop {
                    while let Some(v) = g.pop() {
                        sum += v;
                    }
                    let (ng, r) = p2.1.wait_timeout(g, ms(40)).unwrap();
                    g = ng;
                    if r.timed_out() && g.is_empty() {
                        outs += 1;
                        if outs == 3 {
                            return sum;
                        }
                    }
                }
            });
            let (mut got, mut outs) = (0u32, 0u32);
            loop {
                match rx.recv_timeout(ms(2)) {
                    Ok(v) => got += v,
                    Err(RecvTimeoutError::Timeout) => {
                        outs += 1;
                        thread::park_timeout(ms(1));
                    }
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
            for h in hs {
                h.join().unwrap();
            }
            format!("{got} {} {} {}", taker.join().unwrap(), *lock.read().unwrap(), outs > 0)
        }
        11 => {
            // exactly the grace: 100 yields beside a sleeper, then join
            let h = sleeper(200, &flag);
            for _ in 0..100 {
                thread::yield_now();
            }
            h.join().unwrap();
            format!("{}", flag.load(Ordering::SeqCst))
        }
        12 => {
            // a sleeper of 12 s is refused at once, also beside a yielding thread
            let h = sleeper(12_000, &flag);
            while !flag.load(Ordering::SeqCst) {
                thread::yield_now();
            }
            h.join().unwrap();
            String::from("12 s")
        }
        13 => {
            // yields with nobody asleep at all
            let t = Instant::now();
            for _ in 0..200_000 {
                thread::yield_now();
            }
            format!("{}", t.elapsed() < ms(5000))
        }
        _ => String::new(),
    }
}
