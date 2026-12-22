pub fn value() -> i32 {
    let big = std::hint::black_box(i32::MAX);
    (big + 1 == i32::MIN) as i32
}
