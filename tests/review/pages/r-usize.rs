pub fn run(x: i32) -> usize {
    match x {
        0 => usize::MIN,
        1 => usize::MAX,
        2 => usize::MAX / 2 + 1,
        3 => 0,
        4 => 1,
        5 => usize::MIN / 3 + 7,
        _ => x as usize,
    }
}
