pub fn run(x: i32) -> u128 {
    match x {
        0 => u128::MIN,
        1 => u128::MAX,
        2 => u128::MAX / 2 + 1,
        3 => 0,
        4 => 1,
        5 => u128::MIN / 3 + 7,
        _ => x as u128,
    }
}
