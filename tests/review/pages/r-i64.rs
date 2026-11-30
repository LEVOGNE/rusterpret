pub fn run(x: i32) -> i64 {
    match x {
        0 => i64::MIN,
        1 => i64::MAX,
        2 => i64::MAX / 2 + 1,
        3 => 0,
        4 => 1,
        5 => i64::MIN / 3 + 7,
        _ => x as i64,
    }
}
