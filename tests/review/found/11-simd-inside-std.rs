pub fn run(x: i32) -> usize {
    let text = "The quick brown fox jumps over the lazy dog.";
    match x {
        0 => text.contains("fox") as usize,
        1 => text.repeat(2).is_ascii() as usize,
        2 => text.repeat(2).as_bytes().is_ascii() as usize,
        _ => text.contains('f') as usize,
    }
}
