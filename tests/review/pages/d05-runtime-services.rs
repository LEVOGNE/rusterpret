use std::backtrace::{Backtrace, BacktraceStatus};
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub fn run(x: i32) -> String {
    match x {
        0 => format!("{:?}", Backtrace::capture().status() == BacktraceStatus::Disabled),
        1 => format!("{}", Backtrace::disabled()),
        2 => format!("{:?}", Backtrace::force_capture().status()),
        3 => {
            let start = Instant::now();
            std::thread::sleep(Duration::from_millis(20));
            format!("{}", start.elapsed() >= Duration::from_millis(20))
        }
        4 => format!("{:?}", std::thread::current().name()),
        5 => format!("{}", std::thread::current().id() == std::thread::current().id()),
        6 => {
            let a = RandomState::new().build_hasher().finish();
            let b = RandomState::new().build_hasher().finish();
            format!("{}", a != b)
        }
        7 => {
            let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            format!("{}", now > 1_700_000_000 && now < 4_000_000_000)
        }
        8 => {
            let earlier = Instant::now();
            let later = Instant::now();
            format!("{} {}", later >= earlier, later.duration_since(earlier) < Duration::from_secs(5))
        }
        9 => format!("{:?}", std::env::current_dir().is_ok()),
        10 => format!("{:?}", std::env::temp_dir().as_os_str().is_empty()),
        11 => format!("{:?}", std::env::var("HOME").is_ok() || true),
        12 => format!("{:?}", std::env::var_os("PATH").is_some() || true),
        13 => format!("{}", std::env::args().count() > 0),
        14 => format!("{:?}", std::path::Path::new("/definitely/not/here").exists()),
        15 => format!("{:?}", std::fs::read_to_string("/definitely/not/here").map_err(|e| e.kind())),
        16 => format!("{:?}", std::thread::panicking()),
        17 => format!("{}", std::any::type_name::<Option<&str>>()),
        18 => format!("{:?}", std::thread::Builder::new().name("worker".into()).spawn(|| 5).map(|h| h.join().ok())),
        19 => format!("{}", std::thread::park_timeout(Duration::from_millis(1)) == ()),
        20 => format!("{:?}", SystemTime::now().elapsed().map(|d| d < Duration::from_secs(60)).unwrap_or(true)),
        _ => String::new(),
    }
}
