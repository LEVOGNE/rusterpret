use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Barrier, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

pub fn run(n: i32) -> String {
    match n {
        0 => {
            let t = Instant::now();
            let s = SystemTime::now();
            thread::sleep(ms(50));
            let (a, b) = (t.elapsed(), s.elapsed().unwrap());
            format!("{} {} {}", a >= ms(50), b >= ms(45), a < ms(2000))
        }
        1 => {
            let order = Arc::new(Mutex::new(Vec::new()));
            let hs: Vec<_> = [120u64, 20, 70, 0, 40]
                .into_iter()
                .map(|d| {
                    let order = order.clone();
                    thread::spawn(move || {
                        let t = Instant::now();
                        thread::sleep(ms(d));
                        order.lock().unwrap().push(d);
                        t.elapsed() >= ms(d)
                    })
                })
                .collect();
            let ok: Vec<bool> = hs.into_iter().map(|h| h.join().unwrap()).collect();
            let order = order.lock().unwrap().clone();
            format!("{ok:?} {:?}", &order[1..])
        }
        2 => {
            thread::sleep(Duration::ZERO);
            thread::sleep(Duration::from_nanos(1));
            String::from("short sleeps")
        }
        3 => {
            let t = Instant::now();
            thread::sleep(ms(30));
            format!("{}", t.elapsed() >= ms(30))
        }
        4 => {
            let pair = (Mutex::new(false), Condvar::new());
            let t = Instant::now();
            let (g, r) = pair.1.wait_timeout(pair.0.lock().unwrap(), ms(40)).unwrap();
            format!("{} {} {}", r.timed_out(), *g, t.elapsed() >= ms(40))
        }
        5 => {
            let pair = Arc::new((Mutex::new(false), Condvar::new()));
            let p2 = pair.clone();
            let h = thread::spawn(move || {
                thread::sleep(ms(20));
                *p2.0.lock().unwrap() = true;
                p2.1.notify_one();
            });
            let t = Instant::now();
            let (g, r) = pair.1.wait_timeout_while(pair.0.lock().unwrap(), ms(3000), |ready| !*ready).unwrap();
            let out = format!("{} {} {}", r.timed_out(), *g, t.elapsed() < ms(2500));
            drop(g);
            h.join().unwrap();
            out
        }
        6 => {
            let pair = Arc::new((Mutex::new(0u32), Condvar::new()));
            let p2 = pair.clone();
            let h = thread::spawn(move || {
                for _ in 0..5 {
                    thread::sleep(ms(10));
                    *p2.0.lock().unwrap() += 1;
                    p2.1.notify_all();
                }
            });
            let deadline = Instant::now() + ms(2000);
            let mut g = pair.0.lock().unwrap();
            let mut wakes = 0;
            while *g < 5 {
                let left = deadline.saturating_duration_since(Instant::now());
                let (ng, r) = pair.1.wait_timeout(g, left).unwrap();
                g = ng;
                wakes += 1;
                if r.timed_out() {
                    break;
                }
            }
            let v = *g;
            drop(g);
            h.join().unwrap();
            format!("{v} {}", wakes >= 1)
        }
        7 => {
            let (tx, rx) = mpsc::channel::<u32>();
            let a = rx.recv_timeout(ms(30));
            let h = thread::spawn(move || {
                thread::sleep(ms(20));
                tx.send(9).unwrap();
            });
            let b = rx.recv_timeout(ms(3000));
            h.join().unwrap();
            let c = rx.recv_timeout(ms(30));
            format!("{a:?} {b:?} {c:?} {}", c == Err(RecvTimeoutError::Disconnected))
        }
        8 => {
            let t = Instant::now();
            thread::park_timeout(ms(40));
            let first = t.elapsed() >= ms(40);
            thread::current().unpark();
            let t = Instant::now();
            thread::park_timeout(ms(3000));
            let second = t.elapsed() < ms(2000);
            let main = thread::current();
            let h = thread::spawn(move || {
                thread::sleep(ms(20));
                main.unpark();
            });
            let t = Instant::now();
            thread::park_timeout(ms(3000));
            h.join().unwrap();
            format!("{first} {second} {}", t.elapsed() < ms(2500))
        }
        9 => {
            let (tx, rx) = mpsc::channel::<u32>();
            let h = thread::spawn(move || {
                for i in 0..6 {
                    thread::sleep(ms(15));
                    tx.send(i).unwrap();
                }
            });
            let (mut got, mut outs) = (Vec::new(), 0);
            loop {
                match rx.recv_timeout(ms(5)) {
                    Ok(v) => got.push(v),
                    Err(RecvTimeoutError::Timeout) => outs += 1,
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
            h.join().unwrap();
            format!("{got:?} {}", outs >= 6)
        }
        10 => {
            let b = Arc::new(Barrier::new(3));
            let hs: Vec<_> = (0..3u64)
                .map(|i| {
                    let b = b.clone();
                    thread::spawn(move || {
                        thread::sleep(ms(i * 20));
                        b.wait().is_leader() as u32
                    })
                })
                .collect();
            format!("{}", hs.into_iter().map(|h| h.join().unwrap()).sum::<u32>())
        }
        11 => {
            let total = AtomicU32::new(0);
            let t = Instant::now();
            thread::scope(|s| {
                for i in 1..=4u64 {
                    let total = &total;
                    s.spawn(move || {
                        thread::sleep(ms(i * 15));
                        total.fetch_add(i as u32, Ordering::SeqCst);
                    });
                }
            });
            format!("{} {}", total.load(Ordering::SeqCst), t.elapsed() >= ms(60))
        }
        12 => format!("{:?}", thread::available_parallelism().map(|n| n.get()).ok()),
        13 => {
            let pair = (Mutex::new(()), Condvar::new());
            let r = pair.1.wait_timeout(pair.0.lock().unwrap(), Duration::ZERO).unwrap().1.timed_out();
            let (_tx, rx) = mpsc::channel::<u32>();
            format!("{r} {:?}", rx.recv_timeout(Duration::ZERO))
        }
        14 => {
            // a thread with a limit beside threads without one
            let gate = Arc::new((Mutex::new(false), Condvar::new()));
            let g2 = gate.clone();
            let waiter = thread::spawn(move || {
                let _g = g2.1.wait_while(g2.0.lock().unwrap(), |open| !*open).unwrap();
                1
            });
            let g3 = gate.clone();
            let timed = thread::spawn(move || {
                let (_g, r) = g3.1.wait_timeout_while(g3.0.lock().unwrap(), ms(30), |open| !*open).unwrap();
                r.timed_out()
            });
            let timed_out = timed.join().unwrap();
            *gate.0.lock().unwrap() = true;
            gate.1.notify_all();
            format!("{timed_out} {}", waiter.join().unwrap())
        }
        15 => {
            // woken again after its limit: no lost and no double wake
            let pair = Arc::new((Mutex::new(0u32), Condvar::new()));
            let p2 = pair.clone();
            let h = thread::spawn(move || {
                let mut seen = Vec::new();
                let mut g = p2.0.lock().unwrap();
                let (ng, r) = p2.1.wait_timeout(g, ms(20)).unwrap();
                g = ng;
                seen.push((r.timed_out(), *g));
                while *g == 0 {
                    g = p2.1.wait(g).unwrap();
                }
                seen.push((false, *g));
                seen
            });
            thread::sleep(ms(80));
            *pair.0.lock().unwrap() = 5;
            pair.1.notify_one();
            format!("{:?}", h.join().unwrap())
        }
        16 => {
            let flag = Arc::new(AtomicBool::new(false));
            let f = flag.clone();
            let h = thread::spawn(move || {
                thread::sleep(ms(30));
                f.store(true, Ordering::SeqCst);
            });
            let mut turns = 0u64;
            while !flag.load(Ordering::SeqCst) {
                thread::yield_now();
                turns += 1;
            }
            h.join().unwrap();
            format!("{}", turns > 0)
        }
        20 => {
            for _ in 0..300 {
                thread::sleep(ms(40));
            }
            String::from("slept 12 s in short sleeps")
        }
        21 => {
            let hs: Vec<_> = (0..4).map(|_| thread::spawn(|| thread::sleep(ms(4000)))).collect();
            for h in hs {
                h.join().unwrap();
            }
            String::from("four threads slept 4 s each at once")
        }
        22 => {
            for _ in 0..4 {
                thread::spawn(|| thread::sleep(ms(3000))).join().unwrap();
            }
            String::from("four threads slept 3 s one after another")
        }
        23 => {
            thread::sleep(ms(9000));
            String::from("slept 9 s")
        }
        24 => {
            thread::sleep(ms(10500));
            String::from("slept 10.5 s")
        }
        25 => {
            thread::sleep(Duration::MAX);
            String::from("slept forever")
        }
        26 => {
            let pair = (Mutex::new(()), Condvar::new());
            for _ in 0..6 {
                let _ = pair.1.wait_timeout(pair.0.lock().unwrap(), ms(2000)).unwrap();
            }
            String::from("waited 12 s on a condition")
        }
        27 => {
            let (_tx, rx) = mpsc::channel::<u32>();
            format!("{:?}", rx.recv_timeout(Duration::from_secs(3600)))
        }
        28 => {
            thread::sleep(ms(6000));
            thread::park_timeout(ms(3000));
            String::from("6 s and 3 s")
        }
        29 => {
            thread::park_timeout(Duration::MAX);
            String::from("parked forever with a limit")
        }
        30 => {
            let hs: Vec<_> = (0..25).map(|_| thread::spawn(|| thread::sleep(ms(2000)))).collect();
            let mut turns = 0u64;
            while !hs.iter().all(|h| h.is_finished()) {
                thread::yield_now();
                turns += 1;
            }
            format!("{}", turns > 0)
        }
        _ => String::new(),
    }
}
