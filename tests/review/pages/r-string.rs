pub fn run(x: i32) -> String {
    match x {
        0 => String::new(),
        1 => String::from("plain"),
        2 => "<html><body><script>alert(1)</script></body></html>".to_string(),
        3 => "line one\nline two\r\nline three\n".to_string(),
        4 => "tab\tnul\0bell\x07".to_string(),
        5 => "ünïcödé 日本語 \u{1F600}".repeat(50),
        6 => String::with_capacity(1000),
        7 => {
            let mut text = String::from("truncated here and not beyond");
            text.truncate(14);
            text
        }
        8 => "x".repeat(1_000_000),
        9 => (0..20_000).map(|i| i.to_string()).collect::<Vec<_>>().join(","),
        10 => String::from_utf8_lossy(&[b'a', 0xff, b'b', 0xc3, 0x28]).into_owned(),
        11 => format!("{:?}", "debug \"quoted\" \n"),
        12 => char::from_u32(0x10FFFF).map(String::from).unwrap_or_default(),
        13 => "\n\n\n".to_string(),
        14 => {
            let mut text = String::from("shrunk");
            text.reserve(4096);
            text.shrink_to_fit();
            text
        }
        15 => unsafe { String::from_utf8_unchecked(vec![b'r', b'a', b'w']) },
        _ => x.to_string(),
    }
}
