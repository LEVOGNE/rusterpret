pub fn run(x: i32) -> usize {
    let bytes: Vec<u8> = (0..200u32).map(|i| (i * 7 % 120) as u8 + 1).collect();
    let text = "The quick brown fox jumps over the lazy dog. ".repeat(9);
    let mixed = "aé日 Z".repeat(40);
    match x {
        0 => bytes.is_ascii() as usize,
        1 => bytes[..8].is_ascii() as usize,
        2 => bytes[..31].is_ascii() as usize,
        3 => bytes[..32].is_ascii() as usize,
        4 => text.is_ascii() as usize,
        5 => mixed.is_ascii() as usize,
        6 => text.to_ascii_uppercase().len(),
        7 => text.eq_ignore_ascii_case(&text.to_ascii_lowercase()) as usize,
        8 => text.find("lazy dog. The").unwrap_or(0),
        9 => text.rfind('q').unwrap_or(0),
        10 => bytes.contains(&0x41) as usize,
        11 => mixed.chars().count(),
        12 => mixed.to_uppercase().len(),
        13 => std::str::from_utf8(&mixed.as_bytes()[..mixed.len() - 1]).map_or_else(|e| e.valid_up_to(), |t| t.len()),
        14 => (bytes == bytes.clone()) as usize,
        15 => bytes.iter().position(|b| *b == 77).unwrap_or(0),
        16 => text.matches("fox").count(),
        17 => text.split(' ').count(),
        18 => text.bytes().filter(|b| b.is_ascii_uppercase()).count(),
        19 => text.to_lowercase().len(),
        20 => text.make_ascii_uppercase_copy(),
        21 => bytes.iter().filter(|b| b.is_ascii_alphabetic()).count(),
        22 => text.trim().len() + text.trim_ascii().len(),
        23 => text.as_bytes().escape_ascii().count(),
        24 => text.char_indices().filter(|(_, c)| c.is_whitespace()).count(),
        25 => text.replace("fox", "cat").len(),
        26 => text.contains("dog. T") as usize + text.starts_with("The") as usize,
        27 => text.lines().count() + text.split_ascii_whitespace().count(),
        _ => 0,
    }
}

trait UpperCopy {
    fn make_ascii_uppercase_copy(&self) -> usize;
}
impl UpperCopy for String {
    fn make_ascii_uppercase_copy(&self) -> usize {
        let mut copy = self.clone();
        copy.make_ascii_uppercase();
        copy.matches('T').count()
    }
}
