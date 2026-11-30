pub fn run(x: i32) -> u8 {
    match x {
        0 => u8::MIN,
        1 => u8::MAX,
        2 => u8::MAX / 2 + 1,
        3 => 0,
        4 => 1,
        5 => u8::MIN / 3 + 7,
        _ => x as u8,
    }
}
