#[derive(Default, Debug)]
struct Counts {
    assigned: u32,
    alphabetic: u32,
    numeric: u32,
    alphanumeric: u32,
    whitespace: u32,
    uppercase: u32,
    lowercase: u32,
    control: u32,
    upper_changes: u32,
    lower_changes: u32,
    upper_expands: u32,
    lower_expands: u32,
    upper_sum: u64,
    lower_sum: u64,
    round_trip_differs: u32,
    digits: u64,
    utf8: u64,
    utf16: u64,
    debug_escaped: u32,
    debug_sum: u64,
    ascii_classes: u64,
    ignore_case_pairs: u32,
}

fn scan(from: u32, to: u32) -> Counts {
    let mut c = Counts::default();
    for code in from..to {
        let Some(ch) = char::from_u32(code) else { continue };
        c.assigned += 1;
        c.alphabetic += ch.is_alphabetic() as u32;
        c.numeric += ch.is_numeric() as u32;
        c.alphanumeric += ch.is_alphanumeric() as u32;
        c.whitespace += ch.is_whitespace() as u32;
        c.uppercase += ch.is_uppercase() as u32;
        c.lowercase += ch.is_lowercase() as u32;
        c.control += ch.is_control() as u32;
        let mut upper = ch.to_uppercase();
        let mut lower = ch.to_lowercase();
        c.upper_expands += (upper.len() > 1) as u32;
        c.lower_expands += (lower.len() > 1) as u32;
        let first_upper = upper.next().unwrap_or(ch);
        let first_lower = lower.next().unwrap_or(ch);
        c.upper_changes += (first_upper != ch) as u32;
        c.lower_changes += (first_lower != ch) as u32;
        c.upper_sum = c.upper_sum.wrapping_mul(31).wrapping_add(first_upper as u64 + upper.map(|u| u as u64 * 7).sum::<u64>());
        c.lower_sum = c.lower_sum.wrapping_mul(31).wrapping_add(first_lower as u64 + lower.map(|l| l as u64 * 7).sum::<u64>());
        c.round_trip_differs += (first_upper.to_lowercase().next() != Some(first_lower)) as u32;
        c.digits = c.digits.wrapping_mul(3).wrapping_add(ch.to_digit(36).map_or(99, u64::from));
        c.utf8 += ch.len_utf8() as u64;
        c.utf16 += ch.len_utf16() as u64;
        let debug = format!("{ch:?}");
        c.debug_escaped += (debug.len() != ch.len_utf8() + 2) as u32;
        c.debug_sum = c.debug_sum.wrapping_mul(131).wrapping_add(debug.len() as u64);
        c.ascii_classes += ch.is_ascii() as u64
            + ch.is_ascii_alphabetic() as u64 * 2
            + ch.is_ascii_digit() as u64 * 4
            + ch.is_ascii_hexdigit() as u64 * 8
            + ch.is_ascii_punctuation() as u64 * 16
            + ch.is_ascii_graphic() as u64 * 32
            + ch.is_ascii_whitespace() as u64 * 64
            + ch.is_ascii_control() as u64 * 128
            + ch.is_ascii_uppercase() as u64 * 256
            + ch.is_ascii_lowercase() as u64 * 512
            + ch.is_ascii_alphanumeric() as u64 * 1024;
        c.ignore_case_pairs += ch.eq_ignore_ascii_case(&first_upper) as u32;
    }
    c
}
fn strings(from: u32, to: u32) -> String {
    let text: String = (from..to).filter_map(char::from_u32).filter(|c| c.is_alphabetic()).collect();
    let upper = text.to_uppercase();
    let lower = text.to_lowercase();
    let hash = |t: &str| t.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    format!(
        "{} chars; upper {} bytes {:016x}; lower {} bytes {:016x}; lower(upper) {:016x}; words {} whitespace-split {}",
        text.chars().count(),
        upper.len(),
        hash(&upper),
        lower.len(),
        hash(&lower),
        hash(&upper.to_lowercase()),
        text.split(|c: char| !c.is_lowercase()).filter(|w| !w.is_empty()).count(),
        (from..to).filter_map(char::from_u32).collect::<String>().split_whitespace().count()
    )
}

pub fn run(x: i32) -> String {
    let slice = 0x2000u32;
    match x {
        0..=31 => format!("{:?}", scan(x as u32 * slice, (x as u32 + 1) * slice)),
        32 => format!("{:?}", scan(0xe0000, 0xe1000)),
        33 => format!("{:?}", scan(0xf0000, 0xf0800)),
        34 => format!("{:?}", scan(0x10f800, 0x110000)),
        35..=50 => strings((x as u32 - 35) * slice, (x as u32 - 34) * slice),
        100..=171 => format!("{:?}", scan((x as u32 - 100) * 0x400, (x as u32 - 99) * 0x400)),
        51 => {
            let special = "ΌΣΟΣ ΟΔΟΣ ὈΔΥΣΣΕΎΣ Σ ΑΣ. ΑΣ' Σ'Α ΑΣΑ Α\u{301}Σ ΣΣ İI ıi ǅǄǆ ẞß ﬃ ŉ ΐ ᾈ ᾼ Ⅷ ⓐ Ａ 𐐀 𞤀";
            format!("{} | {} | {:?}", special.to_lowercase(), special.to_uppercase(), special.chars().map(|c| (c.to_lowercase().count(), c.to_uppercase().count())).collect::<Vec<_>>())
        }
        _ => String::new(),
    }
}
