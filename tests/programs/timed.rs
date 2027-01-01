use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

unsafe extern "C" {
    fn syscall(number: i64, ...) -> i64;
    fn clock_gettime(clock: i32, now: *mut [i64; 2]) -> i32;
}

static WORD: AtomicU32 = AtomicU32::new(0);
static OTHER: AtomicU32 = AtomicU32::new(0);

struct Timed;

impl Timed {
    const NUMBER: i64 = if cfg!(target_arch = "aarch64") {
        98
    } else {
        202
    };
    const SPAN: i32 = 0;
    const WAKE: i32 = 1;
    const MOMENT: i32 = 9;
    const PRIVATE: i32 = 128;
    const REALTIME: i32 = 256;
    const EVERY: u32 = u32::MAX;
    const SECOND: i64 = 1_000_000_000;
    const LONG: u64 = 3600;

    fn said(answer: i64) -> String {
        match answer {
            ..0 => format!(
                "{answer}/{}",
                std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
            ),
            _ => format!("{answer}"),
        }
    }

    fn span(millis: u64) -> [i64; 2] {
        [(millis / 1000) as i64, (millis % 1000) as i64 * 1_000_000]
    }

    fn later(millis: u64) -> [i64; 2] {
        let mut now = [0; 2];
        unsafe { clock_gettime(1, &mut now) };
        let [seconds, part] = Self::span(millis);
        let part = now[1] + part;
        [now[0] + seconds + part / Self::SECOND, part % Self::SECOND]
    }

    fn wait(word: &AtomicU32, operation: i32, value: u32, time: &[i64; 2], bits: u32) -> i64 {
        unsafe {
            syscall(
                Self::NUMBER,
                word.as_ptr() as usize,
                operation | Self::PRIVATE,
                value,
                time.as_ptr() as usize,
                0usize,
                bits,
            )
        }
    }

    fn wake(word: &AtomicU32) -> i64 {
        unsafe {
            syscall(
                Self::NUMBER,
                word.as_ptr() as usize,
                Self::WAKE | Self::PRIVATE,
                1,
            )
        }
    }

    fn asked(operation: i32, value: u32, time: [i64; 2], bits: u32, least: u64) -> String {
        let began = Instant::now();
        let answer = Self::wait(&WORD, operation, value, &time, bits);
        let said = Self::said(answer);
        format!("{said} {}", began.elapsed() >= Duration::from_millis(least))
    }

    fn parked(millis: u64) -> String {
        let began = Instant::now();
        thread::park_timeout(Duration::from_millis(millis));
        format!("{}", began.elapsed() >= Duration::from_millis(millis))
    }

    fn unparked(millis: u64) -> String {
        let first = thread::current();
        let done = Arc::new(AtomicBool::new(false));
        let child = {
            let done = Arc::clone(&done);
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(millis));
                done.store(true, Ordering::SeqCst);
                first.unpark();
            })
        };
        let began = Instant::now();
        while !done.load(Ordering::SeqCst) {
            thread::park_timeout(Duration::from_secs(Self::LONG));
        }
        let early = began.elapsed() < Duration::from_secs(Self::LONG);
        let _ = child.join();
        format!("{early} {}", began.elapsed() >= Duration::from_millis(millis))
    }

    fn unsignalled(millis: u64) -> String {
        let pair = (Mutex::new(false), Condvar::new());
        let began = Instant::now();
        let held = pair.0.lock().unwrap();
        let (held, late) = pair
            .1
            .wait_timeout(held, Duration::from_millis(millis))
            .unwrap();
        let waited = began.elapsed() >= Duration::from_millis(millis);
        format!("{} {} {waited}", *held, late.timed_out())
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
        let held = pair.0.lock().unwrap();
        let (held, late) = pair
            .1
            .wait_timeout_while(held, Duration::from_secs(Self::LONG), |set| !*set)
            .unwrap();
        let answer = format!("{} {}", *held, late.timed_out());
        drop(held);
        let _ = child.join();
        answer
    }

    fn received(millis: u64, sent: bool, kept: bool) -> String {
        let (sender, receiver) = mpsc::channel::<u64>();
        let began = Instant::now();
        let child = thread::spawn(move || {
            if sent {
                thread::sleep(Duration::from_millis(millis));
                let _ = sender.send(millis + 2);
            }
            if kept {
                thread::sleep(Duration::from_millis(millis * 3));
            }
        });
        let limit = match sent {
            true => Duration::from_secs(Self::LONG),
            false => Duration::from_millis(millis),
        };
        let got = receiver.recv_timeout(limit);
        let waited = began.elapsed() >= Duration::from_millis(millis);
        let _ = child.join();
        format!("{got:?} {waited}")
    }

    fn apart(millis: u64) -> String {
        let child = thread::spawn(move || Self::parked(millis));
        child.join().unwrap_or_default()
    }

    fn ordered(millis: u64) -> String {
        let order = Arc::new(Mutex::new(Vec::new()));
        let handles: Vec<thread::JoinHandle<()>> = [3, 1, 4, 2]
            .into_iter()
            .map(|rank: u64| {
                let order = Arc::clone(&order);
                thread::spawn(move || {
                    let pair = (Mutex::new(()), Condvar::new());
                    let held = pair.0.lock().unwrap();
                    let limit = Duration::from_millis(millis * rank);
                    let late = pair.1.wait_timeout(held, limit).unwrap().1.timed_out();
                    order.lock().unwrap().push((rank, late));
                })
            })
            .collect();
        for handle in handles {
            let _ = handle.join();
        }
        format!("{:?}", order.lock().unwrap())
    }

    fn woken_then_waiting(millis: u64) -> String {
        WORD.store(0, Ordering::SeqCst);
        OTHER.store(0, Ordering::SeqCst);
        let began = Instant::now();
        let child = thread::spawn(move || {
            let mut first = 0;
            while WORD.load(Ordering::SeqCst) == 0 {
                first = Self::wait(&WORD, Self::MOMENT, 0, &Self::later(millis * 4), Self::EVERY);
            }
            let mut second = 0;
            let mut rounds = 0;
            let never = [0usize; 2];
            while OTHER.load(Ordering::SeqCst) == 0 {
                rounds += 1;
                second = unsafe {
                    syscall(
                        Self::NUMBER,
                        OTHER.as_ptr() as usize,
                        Self::MOMENT | Self::PRIVATE,
                        0u32,
                        never[0],
                        never[1],
                        Self::EVERY,
                    )
                };
            }
            (first, second, rounds)
        });
        thread::sleep(Duration::from_millis(millis));
        WORD.store(1, Ordering::SeqCst);
        Self::wake(&WORD);
        thread::sleep(Duration::from_millis(millis * 7));
        OTHER.store(1, Ordering::SeqCst);
        Self::wake(&OTHER);
        let answers = child.join().unwrap_or((-9, -9, -9));
        let waited = began.elapsed() >= Duration::from_millis(millis * 8);
        format!("{answers:?} {waited}")
    }

    fn passed_over(millis: u64) -> String {
        WORD.store(0, Ordering::SeqCst);
        let late = thread::spawn(move || {
            Self::said(Self::wait(&WORD, Self::MOMENT, 0, &Self::later(millis), Self::EVERY))
        });
        let patient = thread::spawn(|| {
            let mut rounds = 0;
            while WORD.load(Ordering::SeqCst) == 0 {
                rounds += 1;
                unsafe {
                    syscall(
                        Self::NUMBER,
                        WORD.as_ptr() as usize,
                        Self::MOMENT | Self::PRIVATE,
                        0u32,
                        0usize,
                        0usize,
                        Self::EVERY,
                    )
                };
            }
            rounds
        });
        thread::sleep(Duration::from_millis(millis * 3));
        WORD.store(1, Ordering::SeqCst);
        let woken = Self::wake(&WORD);
        let late = late.join().unwrap_or_default();
        let rounds = patient.join().unwrap_or(-9);
        format!("{late} {woken} {rounds}")
    }

    fn stuck(millis: u64) -> String {
        let child = thread::spawn(|| thread::park_timeout(Duration::from_secs(Self::LONG)));
        thread::sleep(Duration::from_millis(millis));
        child.thread().unpark();
        let _ = child.join();
        loop {
            thread::park();
        }
    }

    fn plain(millis: u64) -> String {
        WORD.store(0, Ordering::SeqCst);
        let child = thread::spawn(|| {
            let mut answer = 0;
            while WORD.load(Ordering::SeqCst) == 0 {
                answer = unsafe {
                    syscall(
                        Self::NUMBER,
                        WORD.as_ptr() as usize,
                        Self::SPAN | Self::PRIVATE,
                        0u32,
                        0usize,
                    )
                };
            }
            Self::said(answer)
        });
        thread::sleep(Duration::from_millis(millis));
        WORD.store(1, Ordering::SeqCst);
        let woken = Self::wake(&WORD);
        format!("{} {woken}", child.join().unwrap_or_default())
    }

    fn twice(millis: u64) -> String {
        format!("{} {}", Self::parked(millis), Self::parked(millis))
    }
}

pub fn run(case: i32, x: u64) -> String {
    match case {
        0 => Timed::parked(x),
        1 => Timed::unparked(x),
        2 => Timed::unsignalled(x),
        3 => Timed::signalled(x),
        4 => Timed::received(x, false, true),
        5 => Timed::received(x, true, false),
        6 => Timed::received(x, false, false),
        7 => Timed::asked(Timed::MOMENT, 0, Timed::later(x), Timed::EVERY, x),
        8 => Timed::asked(Timed::MOMENT, 7, Timed::later(x), Timed::EVERY, 0),
        9 => format!(
            "{} {}",
            Timed::asked(Timed::MOMENT, 0, [0, Timed::SECOND], Timed::EVERY, 0),
            Timed::asked(Timed::MOMENT, 7, [-1, 0], Timed::EVERY, 0)
        ),
        10 => Timed::asked(Timed::MOMENT, 0, [0, 0], Timed::EVERY, 0),
        11 => Timed::asked(Timed::SPAN, 0, Timed::span(x), 0, x),
        12 => Timed::asked(Timed::MOMENT, 0, Timed::later(x), 0, 0),
        13 => Timed::apart(x),
        14 => Timed::ordered(x),
        15 => Timed::woken_then_waiting(x),
        16 => Timed::twice(x),
        17 => Timed::asked(Timed::MOMENT | Timed::REALTIME, 7, Timed::later(x), Timed::EVERY, 0),
        18 => Timed::asked(Timed::SPAN, 7, Timed::span(x), 0, 0),
        19 => Timed::passed_over(x),
        20 => Timed::stuck(x),
        21 => Timed::plain(x),
        _ => x.to_string(),
    }
}
