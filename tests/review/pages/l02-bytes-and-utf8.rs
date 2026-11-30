struct Check {
    sum: u64,
    cases: u32,
    wrong: Vec<String>,
}
impl Check {
    fn new() -> Check {
        Check { sum: 0xcbf29ce484222325, cases: 0, wrong: Vec::new() }
    }
    fn note(&mut self, value: u64) {
        self.sum = (self.sum ^ value).wrapping_mul(0x100000001b3);
        self.cases += 1;
    }
    fn same<T: PartialEq + std::fmt::Debug>(&mut self, what: &str, got: T, want: T, encoded: u64) {
        if got != want && self.wrong.len() < 5 {
            self.wrong.push(format!("{what}: got {got:?}, want {want:?}"));
        }
        self.note(encoded);
    }
    fn text(&mut self, text: &str) {
        for byte in text.bytes() {
            self.sum = (self.sum ^ byte as u64).wrapping_mul(0x100000001b3);
        }
        self.cases += 1;
    }
    fn report(self) -> String {
        format!("{} cases, checksum {:016x}, wrong: {:?}", self.cases, self.sum, self.wrong)
    }
}
fn bytes(seed: u32, length: usize) -> Vec<u8> {
    let mut state = seed.wrapping_mul(2654435761).wrapping_add(99);
    (0..length)
        .map(|_| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let table = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 .,;:!?-_()[]{}@#";
            table[(state >> 16) as usize % table.len()]
        })
        .collect()
}
fn ascii(check: &mut Check, part: usize) {
    for length in (0..=330usize).filter(|l| l % 6 == part) {
        let data = bytes(length as u32, length);
        let text = std::str::from_utf8(&data).unwrap_or("");
        check.same("is_ascii", data.is_ascii(), true, 1);
        check.same("str is_ascii", text.is_ascii(), true, 2);
        let upper = data.to_ascii_uppercase();
        let naive: Vec<u8> = data.iter().map(|b| if b.is_ascii_lowercase() { b - 32 } else { *b }).collect();
        check.same("to_ascii_uppercase", upper == naive, true, upper.iter().map(|b| *b as u64).sum());
        let lower = text.to_ascii_lowercase();
        check.same("eq_ignore_ascii_case", text.eq_ignore_ascii_case(&lower), true, 3);
        check.same("eq_ignore_ascii_case bytes", data.eq_ignore_ascii_case(&upper), true, 4);
        check.same("to_uppercase", text.to_uppercase().into_bytes() == naive, true, 5);
        check.same("to_lowercase", text.to_lowercase() == lower, true, 6);
        let mut in_place = data.clone();
        in_place.make_ascii_lowercase();
        check.same("make_ascii_lowercase", in_place == lower.as_bytes(), true, 7);
        check.same("trim_ascii", data.trim_ascii().len() <= length, true, data.trim_ascii().len() as u64);
        check.note(text.chars().count() as u64);
        check.note(text.split_ascii_whitespace().count() as u64);
        check.note(text.bytes().filter(u8::is_ascii_punctuation).count() as u64);
        check.note(data.iter().filter(|b| b.is_ascii_alphanumeric()).count() as u64);
        check.note(data.escape_ascii().count() as u64);
        for at in (0..length).filter(|at| at % 5 == length % 5 || *at + 1 == length || *at < 2) {
            let mut changed = data.clone();
            changed[at] = 0x80 | changed[at];
            check.same("is_ascii with one high byte", changed.is_ascii(), false, at as u64);
            check.same("first non ascii", changed.iter().position(|b| !b.is_ascii()), Some(at), 8);
            let error = std::str::from_utf8(&changed).err().map(|e| (e.valid_up_to(), e.error_len()));
            check.same("from_utf8 valid_up_to", error.map(|e| e.0), Some(at), error.map_or(0, |e| e.1.map_or(9, |l| l as u64)));
            check.same("eq", changed == data, false, 9);
            check.same("cmp", changed.cmp(&data), std::cmp::Ordering::Greater, 10);
            check.same("ne ignore case", changed.eq_ignore_ascii_case(&data), false, 11);
            let target = data[at];
            check.same("position", data.iter().position(|b| *b == target), data.iter().enumerate().find(|(_, b)| **b == target).map(|(i, _)| i), 12);
            check.same("contains", data.contains(&target), true, 13);
            check.same("contains absent", data.contains(&0xfe), false, 14);
            check.same("rposition", changed.iter().rposition(|b| *b >= 0x80), Some(at), 15);
            check.same("starts_with", changed.starts_with(&data[..at]), true, 16);
            check.same("ends_with", changed.ends_with(&data[at + 1..]), true, 17);
        }
    }
}
fn utf8(check: &mut Check, part: usize) {
    let pieces = ["a", "é", "日", "😀", "ß", "z", " ", "ñ", "中文", "\u{7ff}", "\u{800}", "\u{ffff}", "\u{10000}", "\u{10ffff}"];
    let invalid: [&[u8]; 12] = [&[0xff], &[0x80], &[0xc3], &[0xe6, 0x97], &[0xf0, 0x9f, 0x98], &[0xc0, 0x80], &[0xe0, 0x80, 0x80], &[0xed, 0xa0, 0x80], &[0xf4, 0x90, 0x80, 0x80], &[0xf8, 0x88, 0x80, 0x80, 0x80], &[0xc3, 0x28], &[0xe6, 0x97, 0x41]];
    for length in (0..=150usize).filter(|l| l % 6 == part) {
        let mut text = String::new();
        let mut state = length as u32 * 31 + 7;
        while text.chars().count() < length {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            text.push_str(pieces[(state >> 16) as usize % pieces.len()]);
        }
        let count = text.chars().count();
        check.same("chars count", count >= length, true, count as u64);
        check.same("char_indices", text.char_indices().map(|(i, c)| i + c.len_utf8()).last().unwrap_or(0), text.len(), text.len() as u64);
        check.same("rev", text.chars().rev().collect::<String>().chars().rev().collect::<String>() == text, true, 1);
        check.same("from_utf8", std::str::from_utf8(text.as_bytes()).is_ok(), true, 2);
        check.same("utf16", String::from_utf16(&text.encode_utf16().collect::<Vec<u16>>()).ok(), Some(text.clone()), text.encode_utf16().count() as u64);
        check.same("boundaries", (0..=text.len()).filter(|i| text.is_char_boundary(*i)).count(), count + 1, 3);
        check.note(text.chars().map(|c| c as u64).sum());
        check.note(text.char_indices().nth(count / 2).map_or(0, |(i, _)| i as u64));
        check.note(text.char_indices().nth_back(count / 3).map_or(0, |(i, _)| i as u64));
        check.note(text.chars().filter(|c| c.is_alphabetic()).count() as u64);
        for (which, bad) in invalid.iter().enumerate() {
            let at = text.char_indices().map(|(i, _)| i).nth((length + which) % (count + 1)).unwrap_or(text.len());
            let mut broken = text.as_bytes()[..at].to_vec();
            broken.extend_from_slice(bad);
            broken.extend_from_slice(&text.as_bytes()[at..]);
            match std::str::from_utf8(&broken) {
                Ok(_) => check.wrong.push(format!("accepted invalid sequence {which} at {at}")),
                Err(error) => {
                    check.same("valid_up_to", error.valid_up_to(), at, error.error_len().map_or(77, |l| l as u64));
                }
            }
            let lossy = String::from_utf8_lossy(&broken);
            check.same("lossy prefix", lossy.starts_with(&text[..at]), true, lossy.chars().filter(|c| *c == '\u{fffd}').count() as u64);
            check.text(&lossy);
            let chunks: Vec<(usize, usize)> = broken.utf8_chunks().map(|c| (c.valid().len(), c.invalid().len())).collect();
            check.note(chunks.iter().map(|(v, i)| (*v * 7 + *i) as u64).sum());
            check.same("from_utf8 owned", String::from_utf8(broken.clone()).map_err(|e| e.utf8_error().valid_up_to()), Err(at), 5);
        }
        let units: Vec<u16> = text.encode_utf16().collect();
        for at in (0..units.len()).step_by(7) {
            let mut broken = units.clone();
            broken.insert(at, if at % 2 == 0 { 0xd800 } else { 0xdc00 });
            let decoded: String = char::decode_utf16(broken.iter().copied()).map(|r| r.unwrap_or('\u{fffd}')).collect();
            check.text(&decoded);
            check.same("from_utf16_lossy", String::from_utf16_lossy(&broken), decoded, at as u64);
            check.note(String::from_utf16(&broken).is_err() as u64);
        }
    }
}
fn slices(check: &mut Check, part: usize) {
    for length in (0..=300usize).filter(|l| l % 6 == part) {
        let words16: Vec<u16> = (0..length).map(|i| (i * 7 % 251) as u16 + 1).collect();
        let words32: Vec<u32> = words16.iter().map(|w| *w as u32 * 65_537).collect();
        let words64: Vec<i64> = words16.iter().map(|w| -(*w as i64) * 4_294_967_297).collect();
        let signed: Vec<i8> = words16.iter().map(|w| (*w % 120) as i8 - 60).collect();
        let flags: Vec<bool> = words16.iter().map(|w| w % 3 == 0).collect();
        let floats: Vec<f64> = words16.iter().map(|w| *w as f64 / 8.0).collect();
        for at in (0..length).filter(|at| at % 9 == length % 9 || *at + 1 == length) {
            check.same("contains u16", words16.contains(&words16[at]), true, 1);
            check.same("contains u32", words32.contains(&words32[at]), true, 2);
            check.same("contains i64", words64.contains(&words64[at]), true, 3);
            check.same("contains i8", signed.contains(&signed[at]), true, 4);
            check.same("contains f64", floats.contains(&floats[at]), true, 5);
            check.same("position", words32.iter().position(|w| *w == words32[at]).is_some_and(|p| p <= at), true, 6);
            let mut other = words32.clone();
            other[at] ^= 1;
            check.same("eq u32", other == words32, false, 7);
            check.same("starts_with", other.starts_with(&words32[..at]), true, 8);
            check.same("ends_with", other.ends_with(&words32[at + 1..]), true, 9);
            check.same("cmp prefix", words64[..at].cmp(&words64[..]), std::cmp::Ordering::Less, 10);
        }
        check.same("absent u16", words16.contains(&0), false, 11);
        check.same("absent u32", words32.contains(&7), false, 12);
        check.same("absent i64", words64.contains(&1), false, 13);
        check.same("absent i8", signed.contains(&100), false, 14);
        check.same("absent f64", floats.contains(&f64::NAN), false, 15);
        check.same("contains bool", flags.contains(&true), length > 2, 16);
        check.note(words16.iter().map(|w| *w as u64).sum());
        check.note(words32.iter().copied().max().unwrap_or(0) as u64);
        check.note(words64.iter().copied().min().unwrap_or(0) as u64);
        check.note(signed.iter().map(|s| *s as i64).sum::<i64>() as u64);
        check.note(floats.iter().sum::<f64>().to_bits());
        check.note(flags.iter().filter(|f| **f).count() as u64);
        let mut filled = vec![0u32; length];
        filled.fill(length as u32);
        filled[length / 3..].copy_from_slice(&words32[length / 3..]);
        filled.reverse();
        check.same("reverse", filled.first().copied(), words32.last().copied(), filled.iter().map(|v| *v as u64).sum());
        let concatenated = [&words16[..length / 2], &words16[length / 2..]].concat();
        check.same("concat", concatenated == words16, true, 17);
        check.same("repeat", words16.repeat(3).len(), length * 3, 18);
        let joined = [&signed[..], &signed[..]].join(&0);
        check.same("join", joined.len(), length * 2 + 1, 19);
    }
}

pub fn run(x: i32) -> String {
    let mut check = Check::new();
    let part = (x / 3).rem_euclid(6) as usize;
    match x.rem_euclid(3) {
        0 => ascii(&mut check, part),
        1 => utf8(&mut check, part),
        _ => slices(&mut check, part),
    }
    check.report()
}
