pub fn run(x: i32) -> String {
    let _ = x;
    let first = std::time::Instant::now();
    let second = std::time::Instant::now();
    let difference = second.duration_since(first);
    (second >= first && first.checked_add(difference) == Some(second)).to_string()
}
