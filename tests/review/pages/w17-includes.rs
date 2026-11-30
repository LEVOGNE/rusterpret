const TEMPLATE: &str = include_str!("w-data.txt");
static BYTES: &[u8] = include_bytes!("w-data.txt");

fn before_marker(text: &str) -> &str {
    text.split("@@END@@").next().unwrap_or("")
}

pub fn run(x: i32) -> String {
    let template = before_marker(TEMPLATE);
    let end = BYTES.windows(7).position(|w| w == b"@@END@@").unwrap_or(0);
    match x {
        0 => template.replace("{{title}}", "Included").replace("{{size}}", &x.to_string()),
        1 => format!("{} bytes, {} chars, {} lines", template.len(), template.chars().count(), template.lines().count()),
        2 => format!("{:?}", &BYTES[..end]),
        3 => format!("{} {}", concat!("built from ", file!(), " line ", line!()), stringify!(a + b)),
        _ => format!("{}", String::from_utf8_lossy(&BYTES[..end])),
    }
}
