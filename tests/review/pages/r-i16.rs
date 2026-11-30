pub fn run(x: i32) -> i16 {
    match x {
        0 => i16::MIN,
        1 => i16::MAX,
        2 => i16::MAX / 2 + 1,
        3 => 0,
        4 => 1,
        5 => i16::MIN / 3 + 7,
        _ => x as i16,
    }
}
