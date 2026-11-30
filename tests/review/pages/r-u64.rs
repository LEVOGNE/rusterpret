pub fn run(x: i32) -> u64 {
    match x {
        0 => u64::MIN,
        1 => u64::MAX,
        2 => u64::MAX / 2 + 1,
        3 => 0,
        4 => 1,
        5 => u64::MIN / 3 + 7,
        _ => x as u64,
    }
}
