pub fn run(x: i32) -> usize {
    if x % 2 == 0 {
        std::panic::set_hook(Box::new(|_| {}));
    }
    let message = "m".repeat(if x < 2 { 10_000 } else { 100 });
    let mut caught = 0;
    for round in 0..5000 {
        caught += std::panic::catch_unwind(|| panic!("{message}{round}")).is_err() as usize;
    }
    caught
}
