pub fn run(x: i32) -> isize {
    match x {
        0 => isize::MIN,
        1 => isize::MAX,
        2 => isize::MAX / 2 + 1,
        3 => 0,
        4 => 1,
        5 => isize::MIN / 3 + 7,
        _ => x as isize,
    }
}
