fn mix(x: i32) -> i64 {
    let wide = i64::from(x) * 3_000_000_019 % 1_000_003;
    let small = (x as i8) as i64;
    let byte = (x as u8) as i64;
    let word = (x as u16 >> 3) as i64;
    wide + small * 7 - byte + word
}

fn bits(x: i32) -> u32 {
    let value = x as u32;
    (value << 5 | value >> 27) ^ !value & 0x0f0f_0f0f | (value.count_ones() << 8)
}

fn big(x: i32) -> String {
    let value = (x as i128) * 170_141_183_460_469_231_731_687 - 5;
    let unsigned = (x as u32 as u128 + 1) << 70;
    format!("{value} {unsigned} {}", unsigned.leading_zeros())
}

fn float(x: i32) -> String {
    let value = f64::from(x) / 7.0;
    let single = x as f32 * 0.5;
    format!(
        "{value:.4} {single} {} {} {} {}",
        value.floor(),
        (value * value).sqrt(),
        value as i32,
        (f64::from(x) * 1e12) as i32
    )
}

fn letters(x: i32) -> String {
    let code = 65 + x.rem_euclid(26) as u32;
    let letter = char::from_u32(code).unwrap_or('?');
    format!("{letter}{}{}", letter.to_ascii_lowercase(), letter as u32)
}

fn safe(x: i32) -> String {
    format!(
        "{:?} {:?} {} {} {} {:?}",
        x.checked_mul(65_536),
        x.checked_div(x - 3),
        x.wrapping_mul(1_000_003),
        x.saturating_add(i32::MAX - 5),
        x.wrapping_abs(),
        x.overflowing_sub(i32::MIN + 9)
    )
}

pub fn run(x: i32) -> String {
    let quotient = 1_000 / x;
    let remainder = -1_000 % x;
    let negated = -x;
    let logic = !(x > 3) || x % 2 == 0 && x != 10;
    let usize_math = (x as usize % 13 + 5) * 4 / 3;
    let ordering = x.cmp(&7);
    format!(
        "{quotient} {remainder} {negated} {logic} {usize_math} {ordering:?} {} {} {} {} {} {} {:#x} {:08b} {:>6}|{:<6}|{:^6}|{:+}",
        mix(x),
        bits(x),
        big(x),
        float(x),
        letters(x),
        safe(x),
        x,
        x as u8,
        x % 1000,
        x % 1000,
        x % 1000,
        x % 1000
    )
}
