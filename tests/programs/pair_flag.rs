fn flag(pair: (i32, bool)) -> bool {
    pair.1
}

pub fn run(x: i32) -> i32 {
    let mut hits = 0;
    if flag((x, true)) {
        hits = hits + 1;
    }
    if flag((x, false)) {
        hits = hits + 10;
    }
    if flag((x, x > 0)) {
        hits = hits + 100;
    }
    hits
}
