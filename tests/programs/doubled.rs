fn double(x: i32) -> i32 {
    x * 2
}

pub fn run(x: i32) -> i32 {
    if x < 0 { 0 } else { double(x) }
}
