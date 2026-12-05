use std::collections::HashMap;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

struct Outside;

impl Outside {
    fn hashed(count: i64) -> String {
        let mut names: HashMap<i64, i64> = HashMap::new();
        for value in 0..count {
            names.insert(value, value * value);
        }
        let mut found: Vec<i64> = names.values().copied().collect();
        found.sort_unstable();
        format!("{} values, the largest {:?}", found.len(), found.last())
    }

    fn written() -> String {
        print!("a line without an end");
        println!(", ended later");
        eprintln!("a line of errors");
        String::from("printed")
    }
}

pub fn run(kind: u32, a: i64) -> String {
    match kind {
        0 => format!("{}", std::fs::read_to_string("notes.txt").is_ok()),
        1 => format!("{:?}", std::fs::remove_file("missing.txt").map_err(|error| error.kind())),
        2 => format!("{}", std::fs::metadata(".").is_ok()),
        3 => {
            let passed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
            format!("{}", passed.as_millis())
        }
        4 => {
            let began = Instant::now();
            format!("{}", began.elapsed().as_secs() < 5)
        }
        5 => format!("{}", std::process::id() > 0),
        6 => std::io::Error::from_raw_os_error(a as i32).to_string(),
        7 => Outside::hashed(a),
        8 => format!("{:?}", std::env::var("HOME").is_ok()),
        9 => format!("{:?}", std::thread::spawn(move || a + 1).join().ok()),
        10 => Outside::written(),
        11 => format!("{:?}", std::env::current_dir().ok()),
        12 => format!("{}", std::net::TcpStream::connect("127.0.0.1:9").is_ok()),
        _ => String::new(),
    }
}
