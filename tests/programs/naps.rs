use std::fs;
use std::thread;
use std::time::{Duration, Instant};

unsafe extern "C" {
    fn clock_nanosleep(clock: i32, flags: i32, asked: *const [i64; 2], left: *mut [i64; 2]) -> i32;
    fn clock_gettime(clock: i32, now: *mut [i64; 2]) -> i32;
}

struct Naps;

impl Naps {
    const REALTIME: i32 = 0;
    const MONOTONIC: i32 = 1;
    const SPAN: i32 = 0;
    const MOMENT: i32 = 1;
    const UNTOUCHED: [i64; 2] = [-7, -7];
    const SECOND: i64 = 1_000_000_000;
    const LONG: u64 = 3600;

    fn span(millis: u64) -> [i64; 2] {
        [(millis / 1000) as i64, (millis % 1000) as i64 * 1_000_000]
    }

    fn later(millis: u64) -> [i64; 2] {
        let mut now = [0; 2];
        unsafe { clock_gettime(Self::MONOTONIC, &mut now) };
        let [seconds, part] = Self::span(millis);
        let part = now[1] + part;
        [now[0] + seconds + part / Self::SECOND, part % Self::SECOND]
    }

    fn asked(clock: i32, flags: i32, asked: [i64; 2], least: u64) -> String {
        let mut left = Self::UNTOUCHED;
        let began = Instant::now();
        let answer = unsafe { clock_nanosleep(clock, flags, &asked, &mut left) };
        let waited = began.elapsed() >= Duration::from_millis(least);
        format!("{answer} {waited} {}", left == Self::UNTOUCHED)
    }

    fn slept(millis: u64, times: u64) -> String {
        let began = Instant::now();
        for _ in 0..times {
            thread::sleep(Duration::from_millis(millis));
        }
        let least = Duration::from_millis(millis * times);
        format!("{} {times}", began.elapsed() >= least)
    }

    fn marked(millis: u64, then: u64) -> String {
        let written = fs::write("began", millis.to_string()).is_ok();
        let first = Self::slept(millis, 1);
        let ended = fs::write("ended", millis.to_string()).is_ok();
        thread::sleep(Duration::from_secs(then));
        format!("{written} {first} {ended}")
    }

    fn apart(millis: u64) -> String {
        let handle = thread::spawn(move || Self::slept(millis, 1));
        handle.join().unwrap_or_default()
    }
}

pub fn run(case: i32, x: u64) -> String {
    match case {
        0 => Naps::slept(x, 1),
        1 => Naps::asked(Naps::MONOTONIC, Naps::SPAN, Naps::span(x), x),
        2 => {
            let began = Instant::now();
            let asked = Naps::asked(Naps::MONOTONIC, Naps::MOMENT, Naps::later(x), 0);
            format!("{asked} {}", began.elapsed() >= Duration::from_millis(x))
        }
        3 => Naps::asked(Naps::MONOTONIC, Naps::MOMENT, [0, 0], 0),
        4 => Naps::asked(Naps::MONOTONIC, Naps::SPAN, [0, Naps::SECOND], 0),
        5 => Naps::asked(Naps::MONOTONIC, Naps::SPAN, [0, -1], 0),
        6 => Naps::asked(Naps::MONOTONIC, Naps::SPAN, [-1, 0], 0),
        7 => Naps::asked(Naps::MONOTONIC, Naps::MOMENT, [-1, 0], 0),
        8 => Naps::slept(1, x),
        9 => Naps::marked(x, 0),
        10 => Naps::slept(x, 3),
        11 => Naps::marked(x, Naps::LONG),
        12 => Naps::slept(x.saturating_mul(u64::MAX / 4), 1),
        13 => Naps::apart(x),
        14 => Naps::asked(Naps::REALTIME, Naps::SPAN, Naps::span(x), x),
        15 => Naps::asked(Naps::MONOTONIC, 2, Naps::span(x), 0),
        _ => x.to_string(),
    }
}
