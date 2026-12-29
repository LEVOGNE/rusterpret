use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Barrier, Condvar, Mutex, Once, OnceLock, RwLock};
use std::thread;

static DROPPED: AtomicUsize = AtomicUsize::new(0);

struct Noted(u32);

impl Drop for Noted {
    fn drop(&mut self) {
        DROPPED.fetch_add(self.0 as usize, Ordering::SeqCst);
    }
}

thread_local! {
    static LOCAL: RefCell<Vec<Noted>> = const { RefCell::new(Vec::new()) };
    static COUNT: Cell<u32> = const { Cell::new(0) };
}

fn joined<T: Send + 'static>(handles: Vec<thread::JoinHandle<T>>) -> Vec<T> {
    handles.into_iter().map(|h| h.join().unwrap()).collect()
}

pub fn run(n: i32) -> String {
    match n {
        0 => {
            let m = Arc::new(Mutex::new(0u64));
            let hs: Vec<_> = (0..8)
                .map(|_| {
                    let m = m.clone();
                    thread::spawn(move || {
                        for _ in 0..200 {
                            let mut g = m.lock().unwrap();
                            let v = *g;
                            thread::yield_now();
                            *g = v + 1;
                        }
                    })
                })
                .collect();
            joined(hs);
            format!("{}", *m.lock().unwrap())
        }
        1 => {
            let l = Arc::new(RwLock::new(Vec::<u32>::new()));
            let mut hs = Vec::new();
            for w in 0..4u32 {
                let l = l.clone();
                hs.push(thread::spawn(move || {
                    for i in 0..50 {
                        let mut g = l.write().unwrap();
                        thread::yield_now();
                        g.push(w * 100 + i);
                    }
                    0usize
                }));
            }
            for _ in 0..4 {
                let l = l.clone();
                hs.push(thread::spawn(move || {
                    let mut seen = 0;
                    for _ in 0..50 {
                        let g = l.read().unwrap();
                        thread::yield_now();
                        seen = seen.max(g.len());
                    }
                    (seen <= 200) as usize
                }));
            }
            let r = joined(hs);
            let mut v = l.read().unwrap().clone();
            v.sort();
            format!("{} {} {:?}", v.len(), v.iter().sum::<u32>(), r)
        }
        2 => {
            let pair = Arc::new((Mutex::new(false), Condvar::new()));
            let woke = Arc::new(AtomicUsize::new(0));
            let hs: Vec<_> = (0..6)
                .map(|_| {
                    let (pair, woke) = (pair.clone(), woke.clone());
                    thread::spawn(move || {
                        let (m, c) = &*pair;
                        let mut g = m.lock().unwrap();
                        while !*g {
                            g = c.wait(g).unwrap();
                        }
                        woke.fetch_add(1, Ordering::SeqCst);
                    })
                })
                .collect();
            for _ in 0..20 {
                thread::yield_now();
            }
            *pair.0.lock().unwrap() = true;
            pair.1.notify_all();
            joined(hs);
            format!("{}", woke.load(Ordering::SeqCst))
        }
        3 => {
            let state = Arc::new((Mutex::new(0u32), Condvar::new()));
            let hs: Vec<_> = (0..3u32)
                .map(|id| {
                    let state = state.clone();
                    thread::spawn(move || {
                        let mut turns = Vec::new();
                        let (m, c) = &*state;
                        loop {
                            let mut g = m.lock().unwrap();
                            while *g < 30 && *g % 3 != id {
                                g = c.wait(g).unwrap();
                            }
                            if *g >= 30 {
                                c.notify_all();
                                return turns;
                            }
                            turns.push(*g);
                            *g += 1;
                            c.notify_all();
                        }
                    })
                })
                .collect();
            format!("{:?}", joined(hs))
        }
        4 => {
            let b = Arc::new(Barrier::new(5));
            let hs: Vec<_> = (0..5)
                .map(|_| {
                    let b = b.clone();
                    thread::spawn(move || b.wait().is_leader() as u32)
                })
                .collect();
            format!("{}", joined(hs).iter().sum::<u32>())
        }
        5 => {
            let (tx, rx) = mpsc::channel::<u64>();
            let hs: Vec<_> = (0..6u64)
                .map(|id| {
                    let tx = tx.clone();
                    thread::spawn(move || {
                        for i in 0..100 {
                            tx.send(id * 1000 + i).unwrap();
                            if i % 7 == 0 {
                                thread::yield_now();
                            }
                        }
                    })
                })
                .collect();
            drop(tx);
            let got: Vec<u64> = rx.iter().collect();
            joined(hs);
            format!("{} {}", got.len(), got.iter().sum::<u64>())
        }
        6 => {
            let (tx, rx) = mpsc::sync_channel::<u32>(0);
            let h = thread::spawn(move || {
                for i in 0..20 {
                    tx.send(i).unwrap();
                }
            });
            let got: Vec<u32> = rx.iter().collect();
            h.join().unwrap();
            format!("{got:?}")
        }
        7 => {
            let (tx, rx) = mpsc::sync_channel::<u32>(2);
            let hs: Vec<_> = (0..3u32)
                .map(|id| {
                    let tx = tx.clone();
                    thread::spawn(move || {
                        for i in 0..30 {
                            tx.send(id * 100 + i).unwrap();
                        }
                    })
                })
                .collect();
            drop(tx);
            let mut got: Vec<u32> = rx.iter().collect();
            joined(hs);
            got.sort();
            format!("{} {}", got.len(), got.iter().sum::<u32>())
        }
        8 => {
            static CELL: OnceLock<u32> = OnceLock::new();
            static INITS: AtomicUsize = AtomicUsize::new(0);
            let hs: Vec<_> = (0..8u32)
                .map(|id| {
                    thread::spawn(move || {
                        *CELL.get_or_init(|| {
                            INITS.fetch_add(1, Ordering::SeqCst);
                            thread::yield_now();
                            thread::yield_now();
                            id + 100
                        })
                    })
                })
                .collect();
            let r = joined(hs);
            format!("{} {}", INITS.load(Ordering::SeqCst), r.iter().all(|v| *v == r[0]))
        }
        9 => {
            static ONCE: Once = Once::new();
            static RUNS: AtomicUsize = AtomicUsize::new(0);
            let hs: Vec<_> = (0..8)
                .map(|_| {
                    thread::spawn(|| {
                        ONCE.call_once(|| {
                            thread::yield_now();
                            RUNS.fetch_add(1, Ordering::SeqCst);
                        });
                        ONCE.is_completed()
                    })
                })
                .collect();
            format!("{} {:?}", RUNS.load(Ordering::SeqCst) + joined(hs).len(), RUNS.load(Ordering::SeqCst))
        }
        10 => {
            let a = Arc::new(AtomicUsize::new(0));
            let hs: Vec<_> = (0..8)
                .map(|_| {
                    let a = a.clone();
                    thread::spawn(move || {
                        for _ in 0..300 {
                            let mut cur = a.load(Ordering::Relaxed);
                            loop {
                                thread::yield_now();
                                match a.compare_exchange_weak(cur, cur + 1, Ordering::SeqCst, Ordering::Relaxed) {
                                    Ok(_) => break,
                                    Err(now) => cur = now,
                                }
                            }
                        }
                    })
                })
                .collect();
            joined(hs);
            format!("{}", a.load(Ordering::SeqCst))
        }
        11 => {
            DROPPED.store(0, Ordering::SeqCst);
            let hs: Vec<_> = (1..=5u32)
                .map(|id| {
                    thread::spawn(move || {
                        LOCAL.with(|l| l.borrow_mut().push(Noted(id)));
                        thread::yield_now();
                        LOCAL.with(|l| l.borrow_mut().push(Noted(id * 10)));
                        LOCAL.with(|l| l.borrow().len())
                    })
                })
                .collect();
            let r = joined(hs);
            format!("{:?} {} {}", r, DROPPED.load(Ordering::SeqCst), LOCAL.with(|l| l.borrow().len()))
        }
        12 => {
            let mut data = vec![1u64, 2, 3, 4, 5, 6, 7, 8];
            let total = AtomicUsize::new(0);
            let name = String::from("borrowed");
            thread::scope(|s| {
                for chunk in data.chunks_mut(2) {
                    let (total, name) = (&total, &name);
                    s.spawn(move || {
                        for v in chunk.iter_mut() {
                            *v *= 10;
                            thread::yield_now();
                        }
                        total.fetch_add(name.len(), Ordering::SeqCst);
                    });
                }
            });
            format!("{:?} {}", data, total.load(Ordering::SeqCst))
        }
        13 => {
            let counter = Mutex::new(0u32);
            thread::scope(|outer| {
                for _ in 0..3 {
                    outer.spawn(|| {
                        thread::scope(|inner| {
                            for _ in 0..3 {
                                inner.spawn(|| {
                                    let mut g = counter.lock().unwrap();
                                    thread::yield_now();
                                    *g += 1;
                                });
                            }
                        });
                        *counter.lock().unwrap() += 100;
                    });
                }
            });
            format!("{}", counter.into_inner().unwrap())
        }
        14 => {
            let h = thread::spawn(|| {
                thread::park();
                thread::park();
                7
            });
            h.thread().unpark();
            thread::yield_now();
            for _ in 0..50 {
                thread::yield_now();
            }
            h.thread().unpark();
            format!("{}", h.join().unwrap())
        }
        15 => {
            thread::current().unpark();
            thread::park();
            let main = thread::current();
            let flag = Arc::new(AtomicBool::new(false));
            let f = flag.clone();
            let h = thread::spawn(move || {
                f.store(true, Ordering::SeqCst);
                main.unpark();
            });
            while !flag.load(Ordering::SeqCst) {
                thread::park();
            }
            h.join().unwrap();
            String::from("parked and woken")
        }
        16 => {
            let h = thread::spawn(|| -> u32 { panic!("child {}", 42) });
            let e = h.join().unwrap_err();
            let h2 = thread::spawn(|| std::panic::panic_any(17u8));
            let e2 = h2.join().unwrap_err();
            format!("{:?} {:?}", e.downcast_ref::<String>(), e2.downcast_ref::<u8>())
        }
        17 => {
            let m = Arc::new(Mutex::new(5));
            let m2 = m.clone();
            let r = thread::spawn(move || {
                let _g = m2.lock().unwrap();
                panic!("while held");
            })
            .join();
            let poisoned = m.is_poisoned();
            let inner = match m.lock() {
                Ok(g) => *g,
                Err(e) => *e.into_inner() + 1000,
            };
            format!("{} {} {}", r.is_err(), poisoned, inner)
        }
        18 => {
            let h = thread::Builder::new()
                .name(String::from("worker-a"))
                .stack_size(256 * 1024)
                .spawn(|| thread::current().name().map(str::to_owned))
                .unwrap();
            let unnamed = thread::spawn(|| thread::current().name().map(str::to_owned)).join().unwrap();
            format!("{:?} {:?} {:?}", h.join().unwrap(), unnamed, thread::current().name())
        }
        19 => {
            let own = thread::current().id();
            let ids = joined((0..5).map(|_| thread::spawn(|| thread::current().id())).collect());
            let mut distinct = ids.clone();
            distinct.dedup();
            format!("{} {}", distinct.len(), ids.iter().all(|id| *id != own))
        }
        20 => {
            let h = thread::spawn(|| (String::from("text"), vec![1u8, 2, 3], Box::new(9u64)));
            let (s, v, b) = h.join().unwrap();
            format!("{s} {v:?} {b}")
        }
        21 => {
            let mut total = 0u64;
            for i in 0..600u64 {
                total += thread::spawn(move || i * 2).join().unwrap();
            }
            format!("{total}")
        }
        22 => {
            let hs: Vec<_> = (0..300u64).map(|i| thread::spawn(move || i)).collect();
            format!("{}", joined(hs).iter().sum::<u64>())
        }
        23 => {
            let (a, b) = (Arc::new(Mutex::new(0)), Arc::new(Mutex::new(0)));
            let gate = Arc::new(Barrier::new(2));
            let (a2, b2, g2) = (a.clone(), b.clone(), gate.clone());
            let h = thread::spawn(move || {
                let _x = b2.lock().unwrap();
                g2.wait();
                let _y = a2.lock().unwrap();
            });
            let _x = a.lock().unwrap();
            gate.wait();
            let _y = b.lock().unwrap();
            drop((_x, _y));
            h.join().unwrap();
            String::from("no deadlock")
        }
        25 => {
            let (tx, rx) = mpsc::channel::<u32>();
            let h = thread::spawn(move || {
                tx.send(1).unwrap();
            });
            let first = rx.recv();
            let second = rx.recv();
            h.join().unwrap();
            format!("{first:?} {}", second.is_err())
        }
        26 => {
            let (tx, rx) = mpsc::channel::<u32>();
            let r = rx.recv();
            drop(tx);
            format!("{r:?}")
        }
        27 => {
            let h = thread::spawn(|| {
                thread::sleep(std::time::Duration::from_millis(5));
                3
            });
            format!("{}", h.join().unwrap())
        }
        28 => {
            let (tx, rx) = mpsc::channel::<u32>();
            let r = rx.recv_timeout(std::time::Duration::from_millis(5));
            drop(tx);
            format!("{r:?}")
        }
        29 => {
            thread::park_timeout(std::time::Duration::from_millis(5));
            String::from("timed park over")
        }
        30 => format!("{}", thread::available_parallelism().map(|n| n.get() >= 1).unwrap_or(false)),
        31 => {
            let flag = Arc::new(AtomicBool::new(false));
            let f = flag.clone();
            let h = thread::spawn(move || f.store(true, Ordering::SeqCst));
            let mut spins = 0u64;
            while !flag.load(Ordering::SeqCst) {
                std::hint::spin_loop();
                spins += 1;
            }
            h.join().unwrap();
            format!("{}", spins < u64::MAX)
        }
        32 => {
            let flag = Arc::new(AtomicBool::new(false));
            let f = flag.clone();
            let h = thread::spawn(move || f.store(true, Ordering::SeqCst));
            while !flag.load(Ordering::SeqCst) {}
            h.join().unwrap();
            String::from("busy wait over")
        }
        34 => {
            let r = std::panic::catch_unwind(|| {
                thread::scope(|s| {
                    s.spawn(|| panic!("in scope"));
                    s.spawn(|| 5);
                });
            });
            format!("{}", r.is_err())
        }
        37 => {
            let q = Arc::new((Mutex::new((Vec::<u32>::new(), 0u32)), Condvar::new()));
            let mut hs = Vec::new();
            for p in 0..3u32 {
                let q = q.clone();
                hs.push(thread::spawn(move || {
                    for i in 0..40 {
                        let (m, c) = &*q;
                        m.lock().unwrap().0.push(p * 1000 + i);
                        c.notify_one();
                        if i % 5 == 0 {
                            thread::yield_now();
                        }
                    }
                    let (m, c) = &*q;
                    m.lock().unwrap().1 += 1;
                    c.notify_all();
                    0u64
                }));
            }
            for _ in 0..4 {
                let q = q.clone();
                hs.push(thread::spawn(move || {
                    let (m, c) = &*q;
                    let mut sum = 0u64;
                    loop {
                        let mut g = c.wait_while(m.lock().unwrap(), |s| s.0.is_empty() && s.1 < 3).unwrap();
                        match g.0.pop() {
                            Some(v) => sum += v as u64,
                            None => return sum,
                        }
                    }
                }));
            }
            format!("{}", joined(hs).iter().sum::<u64>())
        }
        39 => {
            COUNT.with(|c| c.set(1));
            let r = joined(
                (0..4u32)
                    .map(|id| {
                        thread::spawn(move || {
                            let before = COUNT.with(|c| c.get());
                            COUNT.with(|c| c.set(id + 10));
                            thread::yield_now();
                            (before, COUNT.with(|c| c.get()), COUNT.with(|c| c as *const _ as usize))
                        })
                    })
                    .collect(),
            );
            let mut places: Vec<usize> = r.iter().map(|t| t.2).collect();
            places.push(COUNT.with(|c| c as *const _ as usize));
            places.sort();
            places.dedup();
            format!("{:?} {} {}", r.iter().map(|t| (t.0, t.1)).collect::<Vec<_>>(), COUNT.with(|c| c.get()), places.len())
        }
        40 => {
            let r = thread::spawn(|| thread::spawn(|| thread::spawn(|| 3).join().unwrap() + 1).join().unwrap() + 1).join().unwrap();
            format!("{r}")
        }
        41 => {
            let h = thread::spawn(|| 1);
            while !h.is_finished() {
                thread::yield_now();
            }
            format!("{} {}", h.is_finished(), h.join().unwrap())
        }
        42 => {
            let m = Arc::new(Mutex::new(0));
            let g = m.lock().unwrap();
            let m2 = m.clone();
            let h = thread::spawn(move || m2.try_lock().is_err());
            let blocked = h.join().unwrap();
            drop(g);
            format!("{blocked}")
        }
        43 => {
            let data = Arc::new(Mutex::new(Vec::new()));
            let hs: Vec<_> = (0..4)
                .map(|id| {
                    let data = data.clone();
                    thread::spawn(move || {
                        println!("thread {id} prints");
                        data.lock().unwrap().push(format!("{:?}", thread::current().id()).len() > 0);
                    })
                })
                .collect();
            joined(hs);
            format!("{}", data.lock().unwrap().len())
        }
        44 => {
            let h = thread::spawn(|| {
                let v: Vec<u8> = Vec::new();
                v[std::hint::black_box(3)]
            });
            format!("{}", h.join().is_err())
        }
        45 => {
            fn deep(n: u32) -> u32 {
                if n == 0 { 0 } else { 1 + deep(n - 1) }
            }
            let h = thread::spawn(|| deep(200));
            format!("{}", h.join().unwrap())
        }
        46 => {
            let a = Arc::new(AtomicUsize::new(0));
            let a2 = a.clone();
            drop(thread::spawn(move || {
                a2.store(5, Ordering::SeqCst);
            }));
            for _ in 0..100 {
                thread::yield_now();
            }
            let seen = a.load(Ordering::SeqCst);
            format!("{}", seen == 5 || seen == 0)
        }
        _ => String::new(),
    }
}
