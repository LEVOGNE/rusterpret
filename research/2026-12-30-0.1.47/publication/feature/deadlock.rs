pub fn run() -> i32 {
    let (sender, receiver) = std::sync::mpsc::channel::<i32>();
    let waiting = std::thread::spawn(move || receiver.recv().unwrap());
    let value = waiting.join().unwrap();
    drop(sender);
    value
}
