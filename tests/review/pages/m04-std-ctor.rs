fn build<T, R>(f: impl Fn(T) -> R, v: T) -> R {
    f(v)
}

pub fn run(x: i32) -> i32 {
    match x {
        0 => build(Some, x).unwrap(),
        1 => {
            let p: fn(i32) -> Option<i32> = Some;
            p(x).unwrap()
        }
        2 => build(Ok::<i32, ()>, x).unwrap(),
        3 => build(Err::<(), i32>, x).unwrap_err(),
        4 => [1, 2].iter().copied().map(Some).flatten().sum(),
        5 => *build(Box::new, x),
        6 => build(std::num::Wrapping, x).0,
        7 => build(std::cmp::Reverse, x).0,
        8 => Some(x).map(Some).flatten().unwrap(),
        9 => build(std::cell::Cell::new, x).get(),
        _ => x,
    }
}
