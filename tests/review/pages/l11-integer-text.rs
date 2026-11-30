use std::fmt::{Binary, Debug, Display, LowerExp, LowerHex, Octal, UpperExp, UpperHex, Write};
use std::str::FromStr;

trait Number: Copy + Display + Debug + LowerHex + UpperHex + Octal + Binary + LowerExp + UpperExp + FromStr + PartialEq {
    const NAME: &'static str;
    fn samples() -> Vec<Self>;
    fn radix(text: &str, radix: u32) -> Option<Self>;
}
macro_rules! number {
    ($($t:ty),*) => {$(
        impl Number for $t {
            const NAME: &'static str = stringify!($t);
            fn samples() -> Vec<$t> {
                let mut list = vec![0 as $t, 1, 7, 9, 10, 99, 100, 127, <$t>::MAX, <$t>::MIN, <$t>::MAX / 2, <$t>::MAX / 3, <$t>::MAX / 10, <$t>::MIN / 7];
                let mut state = 0x9e3779b97f4a7c15u128;
                for bits in 1..(<$t>::BITS) {
                    state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                    list.push(((state >> 7) as $t) >> (<$t>::BITS - 1 - bits) as u32);
                }
                list
            }
            fn radix(text: &str, radix: u32) -> Option<$t> {
                <$t>::from_str_radix(text, radix).ok()
            }
        }
    )*};
}
number!(u8, i8, u16, i16, u32, i32, u64, i64, u128, i128, usize, isize);

fn hash(sum: &mut u64, text: &str) {
    for byte in text.bytes() {
        *sum = (*sum ^ byte as u64).wrapping_mul(0x100000001b3);
    }
    *sum = (*sum ^ 0xff).wrapping_mul(0x100000001b3);
}
fn formats<T: Number>(out: &mut String) {
    let mut sum = 0xcbf29ce484222325u64;
    let mut wrong = Vec::new();
    let samples = T::samples();
    for value in &samples {
        let v = *value;
        let texts = [
            format!("{v}"), format!("{v:?}"), format!("{v:5}"), format!("{v:<7}|"), format!("{v:^9}|"), format!("{v:>45}"), format!("{v:05}"), format!("{v:+}"), format!("{v:+08}"), format!("{v:*^13}"), format!("{v:é>6}"),
            format!("{v:x}"), format!("{v:X}"), format!("{v:#x}"), format!("{v:#X}"), format!("{v:#010x}"), format!("{v:#b}"), format!("{v:b}"), format!("{v:040b}"), format!("{v:o}"), format!("{v:#o}"), format!("{v:#12o}|"), format!("{v:<#12x}|"),
            format!("{v:e}"), format!("{v:E}"), format!("{v:.3e}"), format!("{v:12.2e}"), format!("{v:+.0e}"), format!("{v:#?}"), format!("{v:x?}"), format!("{v:#X?}"), format!("{v:08.3}"), format!("{:1$}", v, 3), format!("{:>1$}", v, 0), format!("{:<+w$}|", v, w = 44),
            v.to_string(),
        ];
        for text in &texts {
            hash(&mut sum, text);
        }
        if texts[0].parse::<T>().ok() != Some(v) || T::radix(&texts[11], 16).is_some_and(|back| back != v) || texts[35] != texts[0] {
            wrong.push(texts[0].clone());
        }
        for radix in [2, 3, 7, 8, 10, 16, 32, 36] {
            let digits = to_radix(&texts[0], radix);
            if let Some(digits) = digits {
                if T::radix(&digits, radix) != Some(v) && wrong.len() < 5 {
                    wrong.push(format!("{digits} in radix {radix}"));
                }
                hash(&mut sum, &digits);
            }
        }
    }
    let _ = writeln!(out, "{}: {} samples, {:016x}, wrong {:?}, first {:?}", T::NAME, samples.len(), sum, wrong, samples.iter().take(3).map(|v| format!("{v:>+8}|{v:#06x}|{v:e}")).collect::<Vec<_>>());
}
fn to_radix(decimal: &str, radix: u32) -> Option<String> {
    let (negative, digits) = decimal.strip_prefix('-').map_or((false, decimal), |d| (true, d));
    let mut value = digits.parse::<u128>().ok()?;
    if negative && value > i128::MAX as u128 {
        return None;
    }
    let mut out = Vec::new();
    loop {
        out.push(char::from_digit((value % radix as u128) as u32, radix)?);
        value /= radix as u128;
        if value == 0 {
            break;
        }
    }
    if negative {
        out.push('-');
    }
    Some(out.into_iter().rev().collect())
}
fn parses<T: Number>(out: &mut String) {
    let texts = [
        "0", "-0", "+0", "00", "007", "+7", "-7", "127", "128", "-128", "-129", "255", "256", "32767", "32768", "-32768", "65535", "65536", "2147483647", "2147483648", "-2147483648", "-2147483649", "4294967295", "4294967296",
        "9223372036854775807", "9223372036854775808", "-9223372036854775808", "-9223372036854775809", "18446744073709551615", "18446744073709551616", "170141183460469231731687303715884105727", "170141183460469231731687303715884105728",
        "-170141183460469231731687303715884105728", "-170141183460469231731687303715884105729", "340282366920938463463374607431768211455", "340282366920938463463374607431768211456", "99999999999999999999999999999999999999999",
        "", " ", "-", "+", "--1", "+-1", "1 ", " 1", "1_000", "1,000", "1.0", "1e3", "0x10", "0b1", "ff", "١٢", "１２", "12a", "a12", "\u{2212}5", "000000000000000000000000000000000000000000001", "-000000000000000000000000000000000000000000001",
    ];
    let results: Vec<String> = texts.iter().map(|t| match t.parse::<T>() {
        Ok(v) => v.to_string(),
        Err(_) => "E".to_string(),
    }).collect();
    let radixes: Vec<String> = [("ff", 16), ("FF", 16), ("-80", 16), ("zz", 36), ("-zz", 36), ("11111111", 2), ("777", 8), ("12", 2), ("", 10), ("+1010", 2), ("g", 16), ("7fffffffffffffffffffffffffffffff", 16), ("ffffffffffffffffffffffffffffffff", 16), ("100000000000000000000000000000000", 16)]
        .iter()
        .map(|(t, r)| T::radix(t, *r).map_or("E".to_string(), |v| v.to_string()))
        .collect();
    let _ = writeln!(out, "{}: {}\n  radix: {}", T::NAME, results.join(" "), radixes.join(" "));
}
fn errors(out: &mut String) {
    for text in ["", "x", "999999999999", "-", "-999999999999", "+", "0"] {
        let _ = writeln!(out, "{text:?}: {:?} | {:?} | {:?} | {:?} | {:?}", text.parse::<i32>().map_err(|e| e.to_string()), text.parse::<u8>().map_err(|e| e.kind().clone()), text.parse::<std::num::NonZeroU32>().map_err(|e| e.to_string()), text.parse::<bool>().map_err(|e| e.to_string()), text.parse::<char>().map_err(|e| e.to_string()));
    }
    let _ = writeln!(out, "{:?}", ["true", "false", "True", " true", "1"].map(|t| t.parse::<bool>().ok()));
    let _ = writeln!(out, "{:?}", ["a", "é", "日", "😀", "ab", "", "e\u{301}"].map(|t| t.parse::<char>().ok()));
    let _ = writeln!(out, "{:?}", [u8::try_from(300i32).map_err(|e| e.to_string()), u8::try_from(-1i64).map_err(|e| e.to_string()), u8::try_from(255u128).map_err(|e| e.to_string())]);
    let _ = writeln!(out, "{:?}", (i8::try_from(128u8).is_err(), u32::try_from(-1i8).is_err(), i64::try_from(u64::MAX).is_err(), usize::try_from(-1isize).is_err(), char::try_from(0xd800u32).map_err(|e| e.to_string()), char::try_from(65u8), u8::try_from('é').map_err(|e| e.to_string()), u8::try_from('A')));
}

pub fn run(x: i32) -> String {
    let mut out = String::new();
    match x {
        0 => { formats::<u8>(&mut out); formats::<i8>(&mut out); formats::<u16>(&mut out); formats::<i16>(&mut out); }
        1 => { formats::<u32>(&mut out); formats::<i32>(&mut out); }
        2 => { formats::<u64>(&mut out); formats::<i64>(&mut out); }
        3 => { formats::<usize>(&mut out); formats::<isize>(&mut out); }
        4 => formats::<u128>(&mut out),
        5 => formats::<i128>(&mut out),
        6 => { parses::<u8>(&mut out); parses::<i8>(&mut out); parses::<u16>(&mut out); parses::<i16>(&mut out); parses::<u32>(&mut out); parses::<i32>(&mut out); }
        7 => { parses::<u64>(&mut out); parses::<i64>(&mut out); parses::<usize>(&mut out); parses::<isize>(&mut out); parses::<u128>(&mut out); parses::<i128>(&mut out); }
        _ => errors(&mut out),
    }
    out
}
