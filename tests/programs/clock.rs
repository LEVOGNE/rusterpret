use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const START_OF_2026: u64 = 1_767_225_600;
const TWENTY_YEARS: u64 = 20 * 365 * 86_400;

fn seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

pub fn run(x: i32) -> String {
    let started = Instant::now();
    let mut sum = 0i64;
    for n in 0..i64::from(x.unsigned_abs() % 500) {
        sum += n * n;
    }
    let taken = started.elapsed();
    let later = Instant::now();
    let now = seconds();
    let ordered = later >= started && later.duration_since(started) >= taken;
    let short = taken < Duration::from_secs(5);
    let present = now > START_OF_2026 && now < START_OF_2026 + TWENTY_YEARS;
    let moved = started + Duration::from_millis(250) > started;
    format!("{sum} {ordered} {short} {present} {moved}")
}
