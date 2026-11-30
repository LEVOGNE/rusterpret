pub fn run(x: i32) -> u32 {
    match x {
        0 => u32::MIN,
        1 => u32::MAX,
        2 => u32::MAX / 2 + 1,
        3 => 0,
        4 => 1,
        5 => u32::MIN / 3 + 7,
        _ => x as u32,
    }
}
