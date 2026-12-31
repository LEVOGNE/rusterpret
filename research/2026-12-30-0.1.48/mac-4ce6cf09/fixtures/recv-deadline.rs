#![feature(deadline_api)]

pub fn run(x: i32) -> String {
    let (sender, receiver) = std::sync::mpsc::channel::<i32>();
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(x as u64);
    let result = receiver.recv_deadline(deadline);
    drop(sender);
    format!("{result:?}")
}
