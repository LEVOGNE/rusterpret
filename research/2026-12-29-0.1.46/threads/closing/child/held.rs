use std::thread;

struct Last(&'static str);

impl Drop for Last {
    fn drop(&mut self) {
        eprintln!("closed {} in {:?}", self.0, thread::current().name());
    }
}

thread_local! {
    static LAST: Last = Last("unset");
    static NAMED: std::cell::Cell<&'static str> = const { std::cell::Cell::new("none") };
}

fn deep(level: u64) -> u64 {
    let room = [level; 4096];
    match level {
        0 => room[0],
        _ => deep(level - 1) + std::hint::black_box(room)[1],
    }
}

pub fn run(x: i32) -> String {
    NAMED.with(|named| named.set("first"));
    LAST.with(|_| ());
    print!("printed by the first");
    let child = thread::Builder::new()
        .name(String::from("child"))
        .spawn(move || {
            NAMED.with(|named| named.set("child"));
            LAST.with(|_| ());
            print!(" and by the child");
            match x {
                1 => std::process::exit(3),
                2 => {
                    deep(1_000_000);
                }
                3 => loop {
                    std::hint::black_box(x);
                },
                4 => std::process::abort(),
                _ => {}
            }
        })
        .unwrap();
    let joined = child.join().is_ok();
    format!("{joined} {}", NAMED.with(|named| named.get()))
}
