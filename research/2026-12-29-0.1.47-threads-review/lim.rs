use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

thread_local! {
    static KEPT: RefCell<Option<mpsc::Sender<u32>>> = const { RefCell::new(None) };
    static SEEN: RefCell<u32> = const { RefCell::new(0) };
}

pub fn run(n: i32) -> String {
    match n {
        0 => {
            let stop = Arc::new((Mutex::new(false), Condvar::new()));
            let mut held = Vec::new();
            let mut refused = 0;
            for _ in 0..400 {
                let stop = stop.clone();
                match thread::Builder::new().spawn(move || {
                    let (m, c) = &*stop;
                    let _g = c.wait_while(m.lock().unwrap(), |go| !*go).unwrap();
                }) {
                    Ok(h) => held.push(h),
                    Err(_) => refused += 1,
                }
            }
            *stop.0.lock().unwrap() = true;
            stop.1.notify_all();
            let count = held.len();
            for h in held {
                h.join().unwrap();
            }
            format!("{count} {refused}")
        }
        1 => {
            let (tx, rx) = mpsc::channel::<u32>();
            let h = thread::spawn(move || {
                let _kept = tx;
            });
            let r = rx.recv();
            h.join().unwrap();
            format!("{r:?}")
        }
        2 => {
            let (tx, rx) = mpsc::channel::<u32>();
            let h = thread::spawn(move || {
                KEPT.with(|k| *k.borrow_mut() = Some(tx));
            });
            let r = rx.recv();
            h.join().unwrap();
            format!("{r:?}")
        }
        3 => {
            let (tx, rx) = mpsc::channel::<u32>();
            drop(thread::spawn(move || {
                KEPT.with(|k| *k.borrow_mut() = Some(tx));
            }));
            format!("{:?}", rx.recv())
        }
        4 => {
            let (tx, rx) = mpsc::channel::<u32>();
            let h = thread::spawn(move || {
                let _kept = tx;
                panic!("with the sender");
            });
            let r = rx.recv();
            format!("{r:?} {}", h.join().is_err())
        }
        5 => {
            let done = Arc::new(AtomicUsize::new(0));
            let mut made = 0u64;
            loop {
                let done = done.clone();
                if thread::Builder::new().spawn(move || { done.fetch_add(1, Ordering::Relaxed); }).is_ok() {
                    made += 1;
                }
                if made == u64::MAX {
                    return String::new();
                }
            }
        }
        6 => {
            let stop = Arc::new(AtomicBool::new(false));
            let hs: Vec<_> = (0..250)
                .map(|_| {
                    let stop = stop.clone();
                    thread::spawn(move || {
                        while !stop.load(Ordering::Relaxed) {
                            thread::yield_now();
                        }
                    })
                })
                .collect();
            loop {
                thread::yield_now();
                if hs.is_empty() {
                    return String::new();
                }
            }
        }
        7 => {
            let hs: Vec<_> = (0..200)
                .map(|i| thread::spawn(move || vec![i as u8; 1 << 20].len()))
                .collect();
            format!("{}", hs.into_iter().map(|h| h.join().unwrap()).sum::<usize>())
        }
        8 => {
            let mut total = 0usize;
            for round in 0..2000 {
                let hs: Vec<_> = (0..8).map(|i| thread::spawn(move || round + i)).collect();
                total += hs.into_iter().map(|h| h.join().unwrap()).sum::<usize>();
            }
            format!("{total}")
        }
        9 => {
            let before = SEEN.with(|s| *s.borrow());
            SEEN.with(|s| *s.borrow_mut() = 77);
            let child = thread::spawn(|| SEEN.with(|s| *s.borrow())).join().unwrap();
            format!("{before} {child}")
        }
        10 => {
            let m = Arc::new(Mutex::new(0u32));
            let g = m.lock().unwrap();
            let m2 = m.clone();
            let h = thread::spawn(move || *m2.lock().unwrap());
            for _ in 0..10 {
                thread::yield_now();
            }
            drop(g);
            format!("{}", h.join().unwrap())
        }
        11 => {
            let m = Arc::new(Mutex::new(0u32));
            let _g = m.lock().unwrap();
            let m2 = m.clone();
            let h = thread::spawn(move || *m2.lock().unwrap());
            format!("{}", h.join().unwrap())
        }
        12 => {
            fn deep(n: u64) -> u64 {
                let pad = [n; 64];
                if n == 0 { 0 } else { pad[0] - pad[1] + 1 + deep(n - 1) }
            }
            let r = thread::Builder::new().stack_size(64 << 20).spawn(|| deep(100_000)).unwrap().join();
            format!("{}", r.is_ok())
        }
        13 => {
            let stop = Arc::new(AtomicBool::new(false));
            let s2 = stop.clone();
            drop(thread::spawn(move || {
                while !s2.load(Ordering::Relaxed) {
                    thread::yield_now();
                }
            }));
            String::from("returned with a child still running")
        }
        14 => {
            let h = thread::spawn(|| std::process::exit(3));
            let _ = h.join();
            String::from("after exit")
        }
        _ => String::new(),
    }
}
