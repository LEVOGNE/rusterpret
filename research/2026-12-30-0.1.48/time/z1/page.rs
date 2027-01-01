use std::thread;
use std::time::Duration;

pub fn run(x: usize, parked: bool) -> usize {
    let mut started = 0;
    for _ in 0..x {
        let built = thread::Builder::new().stack_size(65536);
        let spawned = match parked {
            true => built.spawn(|| loop {
                thread::park();
            }),
            false => built.spawn(|| thread::sleep(Duration::from_secs(3600))),
        };
        if spawned.is_ok() {
            started += 1;
        }
    }
    if x > 1000 {
        return started;
    }
    loop {
        thread::yield_now();
    }
}
