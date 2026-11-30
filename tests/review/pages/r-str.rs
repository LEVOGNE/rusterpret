static TEXT: &str = "from a static";
const PARTS: [&str; 3] = ["zero", "one", "two"];

pub fn run(x: i32) -> &'static str {
    match x {
        0 => "",
        1 => "plain",
        2 => "<b>markup</b> &amp; \"quotes\" 'single'",
        3 => "line one\nline two\r\nline three\n",
        4 => "tab\tnul\0bell\x07escape\x1b[1m",
        5 => "ünïcödé 日本語 \u{1F600} \u{200B}zero-width \u{FEFF}bom",
        6 => TEXT,
        7 => PARTS[2],
        8 => Box::leak(format!("leaked {x}").into_boxed_str()),
        9 => &TEXT[5..],
        10 => "   leading and trailing spaces   ",
        11 => "\n",
        12 => " ",
        13 => "%20 %% {braces} \\backslash\\ /slash/",
        14 => Box::leak("long ".repeat(3000).into_boxed_str()),
        15 => "\u{FFFD}\u{10FFFF}\u{0}",
        _ => "other",
    }
}
