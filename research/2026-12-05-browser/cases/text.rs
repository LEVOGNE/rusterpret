pub fn run(a: i64, b: &str) -> String {
    let real = a as f64 / 7.0;
    let mut words: Vec<&str> = b.split_whitespace().collect();
    words.sort_unstable();
    words.dedup();
    let turned: String = b.chars().rev().collect();
    format!(
        "{a:>8}|{a:#x}|{a:e}|{real:.3}|{real:?}|{:?}|{}|{turned}|{}",
        words,
        b.to_uppercase(),
        f64::from_bits(a as u64)
    )
}
