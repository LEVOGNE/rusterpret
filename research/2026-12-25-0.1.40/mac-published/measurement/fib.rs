fn fib(n: i32) -> i32 {
    if n < 2 { n } else { fib(n - 1) + fib(n - 2) }
}

pub fn run(x: i32) -> i32 {
    fib(x)
}
