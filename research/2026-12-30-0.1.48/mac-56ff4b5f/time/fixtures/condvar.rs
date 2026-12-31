pub fn run(x: i32) -> String {
    let _ = x;
    let mutex = std::sync::Mutex::new(0);
    let variable = std::sync::Condvar::new();
    let (guard, result) = variable.wait_timeout(
        mutex.lock().unwrap(), std::time::Duration::from_millis(20),
    ).unwrap();
    format!("{} {}", *guard, result.timed_out())
}
