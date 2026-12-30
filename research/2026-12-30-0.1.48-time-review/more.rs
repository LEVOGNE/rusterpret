use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

pub fn run(n: i32) -> String {
    match n {
        0 => {
            // long limits, woken early each time: little time really waited
            let pair = Arc::new((Mutex::new(0u32), Condvar::new()));
            let p2 = pair.clone();
            let h = thread::spawn(move || {
                for _ in 0..5 {
                    thread::sleep(Duration::from_millis(20));
                    *p2.0.lock().unwrap() += 1;
                    p2.1.notify_one();
                }
            });
            let mut g = pair.0.lock().unwrap();
            let mut outs = 0;
            while *g < 5 {
                let (ng, r) = pair.1.wait_timeout(g, Duration::from_secs(9)).unwrap();
                g = ng;
                outs += r.timed_out() as u32;
            }
            drop(g);
            h.join().unwrap();
            format!("woken early five times, timed out {outs}")
        }
        1 => {
            // a sleeper of 3 s beside a thread that computes for a while
            let t = Instant::now();
            let h = thread::spawn(|| thread::sleep(Duration::from_secs(3)));
            let mut x = 0u64;
            for i in 0..20_000_000u64 {
                x = x.wrapping_mul(31).wrapping_add(i);
            }
            h.join().unwrap();
            format!("{} {}", x % 7, t.elapsed() >= Duration::from_secs(3))
        }
        2 => {
            // 9.5 s, then a wait of zero and a yield
            thread::sleep(Duration::from_millis(9500));
            thread::sleep(Duration::ZERO);
            thread::park_timeout(Duration::ZERO);
            String::from("9.5 s and waits of nothing")
        }
        3 => {
            // 60 threads sleep 200 ms one after another: 12 s
            for _ in 0..60 {
                thread::spawn(|| thread::sleep(Duration::from_millis(200))).join().unwrap();
            }
            String::from("sixty short sleepers in a row")
        }
        4 => {
            // 200 ms sleeps in 30 threads at once, 40 rounds: 8 s of wall time
            for _ in 0..40 {
                let hs: Vec<_> = (0..30).map(|_| thread::spawn(|| thread::sleep(Duration::from_millis(200)))).collect();
                for h in hs {
                    h.join().unwrap();
                }
            }
            String::from("forty rounds of thirty sleepers")
        }
        _ => String::new(),
    }
}
