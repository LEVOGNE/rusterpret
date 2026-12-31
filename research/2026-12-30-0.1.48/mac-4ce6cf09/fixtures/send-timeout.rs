#![feature(std_internals)]
#![allow(internal_features)]

pub fn run(x: i32) -> String {
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    sender.send(41).unwrap();
    let result = sender.send_timeout(42, std::time::Duration::from_millis(x as u64));
    drop(receiver);
    format!("{result:?}")
}
