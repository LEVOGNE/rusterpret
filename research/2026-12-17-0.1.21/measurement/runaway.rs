fn slow(n: i32) -> i32 {
    if n < 2 { n } else { slow(n - 1) + slow(n - 2) }
}

pub fn run(x: i32) -> i32 {
    slow(x + 33)
}
