#[track_caller]
#[inline(never)]
pub fn run(x: i32) -> i32 {
    let value: Option<i32> = if x == 3 { None } else { Some(x) };
    if x == 5 {
        return run(x - 1) + 100;
    }
    let again: fn(i32) -> i32 = run;
    if x == 6 {
        return again(1) + 200;
    }
    Option::unwrap(value) + 1
}
