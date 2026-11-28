fn nothing() {}

fn differs(flag: bool, other: bool) -> bool {
    flag != other
}

fn sum_below(limit: i32) -> i32 {
    let mut index = 0;
    let mut sum = 0;
    while index < limit {
        sum = sum + index;
        index = index + 1;
    }
    sum
}

fn countdown(start: i32) -> i32 {
    let mut left = start;
    let mut rounds = 0;
    loop {
        if left <= 0 {
            break rounds;
        }
        left = left - 3;
        rounds = rounds + 1;
    }
}

fn bucket(x: i32) -> i32 {
    match x {
        -1 => 100,
        0 => 200,
        1..=5 => 300,
        _ => 400,
    }
}

fn flip(flag: bool) -> i32 {
    match flag {
        true => 1,
        false => 0,
    }
}

pub fn run(x: i32) -> i32 {
    fn inner(y: i32) -> i32 {
        y + 1
    }
    nothing();
    let capped = if x > 200 {
        200
    } else if x < 0 - 200 {
        0 - 200
    } else {
        x
    };
    let base = if differs(capped > 0, false) {
        inner(capped)
    } else {
        inner(0 - capped)
    };
    sum_below(base) + countdown(base) + bucket(x) + flip(x > 3)
}
