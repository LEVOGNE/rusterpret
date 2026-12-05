mod curve;

use std::sync::Mutex;

use curve::Scroll;

static SCROLL: Mutex<Scroll> = Mutex::new(Scroll::new());

pub fn run(event: u32, value: i64, now: i64) -> i64 {
    let mut scroll = SCROLL.lock().unwrap();
    let seconds = now as f64 / Scroll::SECOND;
    let amount = value as f64 / Scroll::UNIT;
    match event {
        0 => (scroll.frame(seconds) * Scroll::UNIT).round() as i64,
        1 => {
            scroll.wheel(amount, seconds);
            (scroll.target * Scroll::UNIT).round() as i64
        }
        2 => {
            scroll.size(amount, now as f64);
            (scroll.extent * Scroll::UNIT).round() as i64
        }
        3 => i64::from(scroll.resting()),
        4 => (scroll.velocity * Scroll::UNIT).round() as i64,
        5 => {
            scroll.jump(value as f64);
            (scroll.target * Scroll::UNIT).round() as i64
        }
        _ => (scroll.position * Scroll::UNIT).round() as i64,
    }
}
