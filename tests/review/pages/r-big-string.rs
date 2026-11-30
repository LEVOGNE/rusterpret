pub fn run(x: i32) -> String {
    let size = if x == 0 { 1_048_577 } else { 3_000_000 };
    "y".repeat(size)
}
