pub fn run() -> String {
    let big = std::hint::black_box(i32::MAX);
    format!("{} {}", a::value(), big + 1 == i32::MIN)
}
