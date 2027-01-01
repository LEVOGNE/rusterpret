use std::time::{Duration, Instant};

pub fn run(x: i32) -> String {
    let (sender, receiver) = std::sync::mpsc::channel::<i32>();
    let started = Instant::now();
    let result = receiver.recv_timeout(Duration::from_secs(x as u64));
    let elapsed = started.elapsed().as_millis();
    drop(sender);
    format!("{result:?} {elapsed} ms")
}

fn main() {
    let x = std::env::args().nth(1).unwrap().parse::<i32>().unwrap();
    println!("{}", run(x));
}
