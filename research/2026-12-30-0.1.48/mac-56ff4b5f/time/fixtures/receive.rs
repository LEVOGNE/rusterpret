pub fn run(x: i32) -> String {
    let _ = x;
    let (sender, receiver) = std::sync::mpsc::channel::<i32>();
    let result = receiver.recv_timeout(std::time::Duration::from_millis(20));
    drop(sender);
    format!("{result:?}")
}
