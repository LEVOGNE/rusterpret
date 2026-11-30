pub fn run(x: i32) -> i8 {
    match x {
        0 => i8::MIN,
        1 => i8::MAX,
        2 => i8::MAX / 2 + 1,
        3 => 0,
        4 => 1,
        5 => i8::MIN / 3 + 7,
        _ => x as i8,
    }
}
