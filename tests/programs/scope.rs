const LIMIT: i32 = 10;
const FACTOR: i32 = 2 + 1;
const ENABLED: bool = true;

fn is_small(x: i32) -> bool {
    x < LIMIT && x > 0 - LIMIT
}

fn factorial(n: i32) -> i32 {
    if n <= 1 { 1 } else { n * factorial(n - 1) }
}

fn magnitude(x: i32) -> i32 {
    if x >= 0 {
        return x;
    }
    0 - x
}

fn sign(x: i32) -> i32 {
    if x > 0 {
        1
    } else if x < 0 {
        0 - 1
    } else {
        0
    }
}

fn pick(flag: bool, yes: i32, no: i32) -> i32 {
    if flag == ENABLED { yes } else { no }
}

fn is_even(n: i32) -> bool {
    if n == 0 { true } else { is_odd(n - 1) }
}

fn is_odd(n: i32) -> bool {
    if n == 0 { false } else { is_even(n - 1) }
}

pub fn run(x: i32) -> i32 {
    let size = magnitude(x);
    let mut total = size + FACTOR;
    if is_small(x) {
        total = total + factorial(size);
        total = pick(is_even(size), total * 2, total - 7);
    } else if x == 12 || x != 13 && size > 100 {
        total = total - 1;
    }
    let grows = sign(x) * x >= size;
    let shadow = total;
    let total = if grows != false {
        shadow * FACTOR
    } else {
        shadow
    };
    total + sign(x) * LIMIT
}
