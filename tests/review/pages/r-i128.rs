pub fn run(x: i32) -> i128 {
    match x {
        0 => i128::MIN,
        1 => i128::MAX,
        2 => i128::MAX / 2 + 1,
        3 => 0,
        4 => 1,
        5 => i128::MIN / 3 + 7,
        _ => x as i128,
    }
}
