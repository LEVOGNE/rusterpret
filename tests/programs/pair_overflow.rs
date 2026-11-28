fn next(pair: (i32, bool)) -> (i32, bool) {
    let x = pair.0;
    (x + 1, pair.1)
}

pub fn run(x: i32) -> i32 {
    let pair = next((x, x > 0));
    if pair.1 { pair.0 } else { 0 - pair.0 }
}
