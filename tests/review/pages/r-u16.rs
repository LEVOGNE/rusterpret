pub fn run(x: i32) -> u16 {
    match x {
        0 => u16::MIN,
        1 => u16::MAX,
        2 => u16::MAX / 2 + 1,
        3 => 0,
        4 => 1,
        5 => u16::MIN / 3 + 7,
        _ => x as u16,
    }
}
