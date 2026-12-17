pub fn outer() -> i32 {
    rusterpret_test_inner::level() + 1000
}

pub fn make(value: i32) -> rusterpret_test_inner::Token {
    rusterpret_test_inner::Token(value)
}
