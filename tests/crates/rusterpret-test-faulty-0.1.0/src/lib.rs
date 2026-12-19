pub fn third(items: &[i32]) -> i32 {
    items[2]
}

pub fn each<F: Fn(i32) -> i32>(items: &[i32], change: F) -> i32 {
    items.iter().map(|item| change(*item)).sum()
}

pub fn place() -> &'static str {
    file!()
}

pub fn thrown() -> i32 {
    std::panic::panic_any(7u8)
}
