use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

struct Clock;

impl Clock {
    fn seconds(instant: Instant) -> Option<u64> {
        let shown = format!("{instant:?}");
        let (_, rest) = shown.split_once("tv_sec: ")?;
        rest.split(|c: char| !c.is_ascii_digit())
            .next()?
            .parse()
            .ok()
    }

    fn apart(instant: Instant) -> bool {
        let wall = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        Self::seconds(instant).is_some_and(|seconds| wall.abs_diff(seconds) > 3_600)
    }

    fn ordered(count: u32) -> bool {
        let mut last = Instant::now();
        (0..count).all(|_| {
            let now = Instant::now();
            let kept = now >= last;
            last = now;
            kept
        })
    }

    fn back(instant: Instant) -> bool {
        instant.checked_sub(Duration::from_secs(60)).is_some()
    }
}

pub fn run(x: i32) -> String {
    let now = Instant::now();
    format!(
        "{} {} {} {}",
        Clock::apart(now),
        Clock::ordered(x.unsigned_abs() % 200 + 1),
        Clock::back(now),
        now.elapsed() < Duration::from_secs(60)
    )
}
