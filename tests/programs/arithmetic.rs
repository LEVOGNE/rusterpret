use std::num::{NonZeroI32, NonZeroU64, Saturating, Wrapping};

macro_rules! edges {
    ($type:ty) => {{
        let all: [$type; 8] = [
            <$type>::MIN,
            <$type>::MIN + 1,
            !0,
            0,
            1,
            100,
            <$type>::MAX - 1,
            <$type>::MAX,
        ];
        all
    }};
}

macro_rules! integers {
    ($($name:ident $type:ty,)*) => {$(
        fn $name(operation: usize, left: usize, right: usize) -> String {
            let shifts: [u32; 8] = [0, 1, 7, 8, 31, 63, 127, 128];
            let (a, b, shift) = (edges!($type)[left], edges!($type)[right], shifts[right]);
            match operation {
                0 => format!("{}", a + b),
                1 => format!("{}", a - b),
                2 => format!("{}", a * b),
                3 => format!("{}", a / b),
                4 => format!("{}", a % b),
                5 => format!("{} {} {} {}", a & b, a | b, a ^ b, !a),
                6 => format!("{}", a << shift),
                7 => format!("{}", a >> shift),
                8 => format!(
                    "{} {} {} {} {} {} {:?} {} {}",
                    a < b,
                    a <= b,
                    a == b,
                    a != b,
                    a >= b,
                    a > b,
                    a.cmp(&b),
                    a.min(b),
                    a.max(b)
                ),
                9 => format!(
                    "{:?} {:?} {:?} {:?} {:?}",
                    a.checked_add(b),
                    a.checked_sub(b),
                    a.checked_mul(b),
                    a.checked_div(b),
                    a.checked_rem(b)
                ),
                10 => format!("{} {} {}", a.wrapping_add(b), a.wrapping_sub(b), a.wrapping_mul(b)),
                11 => format!(
                    "{} {} {}",
                    a.saturating_add(b),
                    a.saturating_sub(b),
                    a.saturating_mul(b)
                ),
                12 => format!(
                    "{:?} {:?} {:?}",
                    a.overflowing_add(b),
                    a.overflowing_sub(b),
                    a.overflowing_mul(b)
                ),
                13 => format!(
                    "{} {} {} {} {} {}",
                    a.count_ones(),
                    a.count_zeros(),
                    a.leading_zeros(),
                    a.trailing_zeros(),
                    a.swap_bytes(),
                    a.reverse_bits()
                ),
                14 => format!("{} {}", a.rotate_left(shift), a.rotate_right(shift)),
                15 => format!(
                    "{:?} {:?} {} {} {:?} {:?}",
                    a.checked_shl(shift),
                    a.checked_shr(shift),
                    a.wrapping_shl(shift),
                    a.wrapping_shr(shift),
                    a.overflowing_shl(shift),
                    a.overflowing_shr(shift)
                ),
                16 => format!("{}", a.pow(right as u32)),
                17 => format!(
                    "{:?} {} {} {:?}",
                    a.checked_pow(shift),
                    a.wrapping_pow(shift),
                    a.saturating_pow(shift),
                    a.overflowing_pow(shift)
                ),
                18 => format!("{}", a.div_euclid(b)),
                19 => format!("{}", a.rem_euclid(b)),
                20 => format!("{:?} {:?}", a.checked_div_euclid(b), a.checked_rem_euclid(b)),
                21 => format!("{}", a.wrapping_div(b)),
                22 => format!("{}", a.wrapping_rem(b)),
                23 => format!(
                    "{:x} {:X} {:o} {:b} {:#x} {:#b} {:+} {:>42}|{:<42}|{:^42}|{:042}",
                    a, a, a, a, a, a, a, a, a, a, a
                ),
                24 => format!(
                    "{:?} {:?} {:?} {:?}",
                    a.to_string().parse::<$type>(),
                    format!("{a}0").parse::<$type>(),
                    "".parse::<$type>(),
                    <$type>::from_str_radix(&format!("{b:x}"), 16)
                ),
                25 => format!("{} {:?} {:?}", a.abs_diff(b), a.checked_ilog2(), a.checked_ilog10()),
                26 => format!("{}", a.ilog10()),
                _ => format!("{:?} {:?} {:?}", a.to_le_bytes(), a.to_be_bytes(), a.to_ne_bytes()),
            }
        }
    )*};
}

macro_rules! signed {
    ($($name:ident $type:ty,)*) => {$(
        fn $name(operation: usize, left: usize) -> String {
            let a = edges!($type)[left];
            match operation {
                0 => format!("{}", -a),
                1 => format!("{}", a.abs()),
                _ => format!(
                    "{} {} {} {:?} {} {:?} {} {} {:?} {:?}",
                    a.signum(),
                    a.is_negative(),
                    a.is_positive(),
                    a.checked_neg(),
                    a.wrapping_neg(),
                    a.checked_abs(),
                    a.wrapping_abs(),
                    a.unsigned_abs(),
                    a.overflowing_neg(),
                    a.overflowing_abs()
                ),
            }
        }
    )*};
}

macro_rules! casts {
    ($($name:ident $type:ty,)*) => {$(
        fn $name(left: usize) -> String {
            let a = edges!($type)[left];
            format!(
                "{} {} {} {} {} {} {} {} {} {} {} {} {:?} {:?} | {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}",
                a as i8,
                a as i16,
                a as i32,
                a as i64,
                a as i128,
                a as isize,
                a as u8,
                a as u16,
                a as u32,
                a as u64,
                a as u128,
                a as usize,
                a as f32,
                a as f64,
                i8::try_from(a).ok(),
                u8::try_from(a).ok(),
                i16::try_from(a).ok(),
                u32::try_from(a).ok(),
                i64::try_from(a).ok(),
                u64::try_from(a).ok(),
                usize::try_from(a).ok(),
                i128::try_from(a).ok()
            )
        }
    )*};
}

macro_rules! floats {
    ($($name:ident $show:ident $type:ty,)*) => {$(
        fn $show(value: $type) -> String {
            if value.is_nan() {
                String::from("NaN")
            } else {
                format!("{value:?}/{:x}", value.to_bits())
            }
        }

        fn $name(operation: usize, left: usize, right: usize) -> String {
            let all: [$type; 12] = [
                <$type>::NAN,
                <$type>::NEG_INFINITY,
                <$type>::MIN,
                -2.5,
                -0.0,
                0.0,
                <$type>::MIN_POSITIVE,
                0.1,
                2.5,
                1.0e10,
                <$type>::MAX,
                <$type>::INFINITY,
            ];
            let (a, b) = (all[left], all[right]);
            match operation {
                0 => format!(
                    "{} {} {} {} {}",
                    $show(a + b),
                    $show(a - b),
                    $show(a * b),
                    $show(a / b),
                    $show(a % b)
                ),
                1 => format!(
                    "{} {} {} {} {} {} {} {} {:?} {:?} {} {}",
                    $show(-a),
                    $show(a.abs()),
                    a < b,
                    a <= b,
                    a == b,
                    a != b,
                    a >= b,
                    a > b,
                    a.partial_cmp(&b),
                    a.total_cmp(&b),
                    $show(a.min(b)),
                    $show(a.max(b))
                ),
                2 => format!(
                    "{} {} {} {} {} {} {} {} {} {}",
                    $show(a.floor()),
                    $show(a.ceil()),
                    $show(a.round()),
                    $show(a.trunc()),
                    $show(a.fract()),
                    $show(a.round_ties_even()),
                    $show(a.sqrt()),
                    $show(a.recip()),
                    $show(a.signum()),
                    $show(a.copysign(b))
                ),
                3 => format!(
                    "{} {} {} {} {} {:?}",
                    a.is_nan(),
                    a.is_infinite(),
                    a.is_finite(),
                    a.is_normal(),
                    a.is_sign_negative(),
                    a.classify()
                ),
                4 => format!(
                    "{} {} {} {} {} {} {} {} {} {} {} {} {:?} {:?}",
                    a as i8,
                    a as i16,
                    a as i32,
                    a as i64,
                    a as i128,
                    a as isize,
                    a as u8,
                    a as u16,
                    a as u32,
                    a as u64,
                    a as u128,
                    a as usize,
                    a as f32,
                    a as f64
                ),
                5 => format!("{} {:?} {:e} {:.3} {:12.2}|{:+}|{:08.1}", a, a, a, a, a, a, a),
                6 => format!(
                    "{:?} {:?} {:?}",
                    format!("{a:?}").parse::<$type>().map($show),
                    "1e999".parse::<$type>().map($show),
                    "x".parse::<$type>().map($show)
                ),
                7 => format!(
                    "{} {} {} {}",
                    $show(a.mul_add(b, a)),
                    $show(a.powi(right as i32 - 3)),
                    $show(a.rem_euclid(b)),
                    $show(a.div_euclid(b))
                ),
                8 => format!(
                    "{} {} {}",
                    $show(a.powf(b)),
                    $show(a.hypot(b)),
                    $show(a.atan2(b))
                ),
                _ => format!(
                    "{} {} {} {} {} {} {} {}",
                    $show(a.sin()),
                    $show(a.cos()),
                    $show(a.exp()),
                    $show(a.ln()),
                    $show(a.log10()),
                    $show(a.log2()),
                    $show(a.cbrt()),
                    $show(a.tanh())
                ),
            }
        }
    )*};
}

integers! {
    all_i8 i8,
    all_i16 i16,
    all_i32 i32,
    all_i64 i64,
    all_i128 i128,
    all_isize isize,
    all_u8 u8,
    all_u16 u16,
    all_u32 u32,
    all_u64 u64,
    all_u128 u128,
    all_usize usize,
}

signed! {
    only_i8 i8,
    only_i16 i16,
    only_i32 i32,
    only_i64 i64,
    only_i128 i128,
    only_isize isize,
}

casts! {
    cast_i8 i8,
    cast_i16 i16,
    cast_i32 i32,
    cast_i64 i64,
    cast_i128 i128,
    cast_isize isize,
    cast_u8 u8,
    cast_u16 u16,
    cast_u32 u32,
    cast_u64 u64,
    cast_u128 u128,
    cast_usize usize,
}

floats! {
    float_f32 show_f32 f32,
    float_f64 show_f64 f64,
}

fn extras(operation: usize, left: usize, right: usize) -> String {
    let letters = ['\0', 'A', 'z', 'ß', '€', '😀', '\u{d7ff}', '\u{10ffff}'];
    let (bytes, words, longs) = (edges!(i8), edges!(i32), edges!(u64));
    let (c, d) = (letters[left], letters[right]);
    let (p, q) = (left % 2 == 1, right % 3 == 0);
    match operation {
        0 => format!(
            "{c} {c:?} {} {} {} {:?} {:?} {} {} {}",
            c as u32,
            c as u8,
            c.len_utf8(),
            c.to_uppercase().collect::<String>(),
            c.to_lowercase().collect::<String>(),
            c.is_alphabetic(),
            c.is_numeric(),
            c.is_whitespace()
        ),
        1 => format!(
            "{:?} {:?} {:?} {:?} {:?} {}",
            char::from_u32(c as u32 + right as u32 * 0x1000),
            char::try_from(0xd7fe_u32 + left as u32),
            char::from_digit(left as u32 + right as u32, 16),
            c.to_digit(16),
            c.cmp(&d),
            c < d
        ),
        2 => format!(
            "{} {} {} {} {} {} {} {} {} {:?} {:?} {}",
            p & q,
            p | q,
            p ^ q,
            !p,
            p && q,
            p || q,
            p as u8,
            p as i64,
            u32::from(q),
            p.then_some(left),
            p.cmp(&q),
            p < q
        ),
        3 => {
            let mut value = words[left];
            value += words[right];
            format!("{value}")
        }
        4 => {
            let mut value = words[left];
            value -= words[right];
            format!("{value}")
        }
        5 => {
            let mut value = words[left];
            value *= words[right];
            format!("{value}")
        }
        6 => {
            let mut value = words[left];
            value /= words[right];
            format!("{value}")
        }
        7 => {
            let mut value = words[left];
            value %= words[right];
            format!("{value}")
        }
        8 => format!("{}", words[left] << bytes[right]),
        9 => format!("{}", words[left] >> longs[right]),
        10 => {
            let mut value = longs[left];
            value <<= words[right];
            format!("{value}")
        }
        11 => format!(
            "{} {} {} {}",
            Wrapping(bytes[left]) + Wrapping(bytes[right]),
            Wrapping(bytes[left]) * Wrapping(bytes[right]),
            Saturating(bytes[left]) - Saturating(bytes[right]),
            -Wrapping(bytes[left])
        ),
        _ => format!(
            "{:?} {:?}",
            NonZeroI32::new(words[left]),
            NonZeroU64::new(longs[right]).map(|value| value.leading_zeros())
        ),
    }
}

pub const INTEGER_OPERATIONS: usize = 28;
pub const EXTRA_OPERATIONS: usize = 13;
pub const SIGNED_OPERATIONS: usize = 3;
pub const FLOAT_OPERATIONS: usize = 10;

pub fn code(section: usize, operation: usize, left: usize, right: usize) -> i32 {
    ((section << 16) | (operation << 8) | (left << 4) | right) as i32
}

pub fn cases() -> Vec<i32> {
    let mut all = Vec::new();
    for section in 0..12 {
        for operation in 0..INTEGER_OPERATIONS {
            for left in 0..8 {
                for right in 0..8 {
                    all.push(code(section, operation, left, right));
                }
            }
        }
    }
    for section in 12..18 {
        for operation in 0..SIGNED_OPERATIONS {
            for left in 0..8 {
                all.push(code(section, operation, left, 0));
            }
        }
    }
    for section in 18..30 {
        for left in 0..8 {
            all.push(code(section, 0, left, 0));
        }
    }
    for section in 30..32 {
        for operation in 0..FLOAT_OPERATIONS {
            for left in 0..12 {
                for right in 0..12 {
                    all.push(code(section, operation, left, right));
                }
            }
        }
    }
    for operation in 0..EXTRA_OPERATIONS {
        for left in 0..8 {
            for right in 0..8 {
                all.push(code(32, operation, left, right));
            }
        }
    }
    all
}

pub fn run(x: i32) -> String {
    let code = x as usize;
    let (section, operation) = (code >> 16, (code >> 8) & 255);
    let (left, right) = ((code >> 4) & 15, code & 15);
    match section {
        0 => all_i8(operation, left, right),
        1 => all_i16(operation, left, right),
        2 => all_i32(operation, left, right),
        3 => all_i64(operation, left, right),
        4 => all_i128(operation, left, right),
        5 => all_isize(operation, left, right),
        6 => all_u8(operation, left, right),
        7 => all_u16(operation, left, right),
        8 => all_u32(operation, left, right),
        9 => all_u64(operation, left, right),
        10 => all_u128(operation, left, right),
        11 => all_usize(operation, left, right),
        12 => only_i8(operation, left),
        13 => only_i16(operation, left),
        14 => only_i32(operation, left),
        15 => only_i64(operation, left),
        16 => only_i128(operation, left),
        17 => only_isize(operation, left),
        18 => cast_i8(left),
        19 => cast_i16(left),
        20 => cast_i32(left),
        21 => cast_i64(left),
        22 => cast_i128(left),
        23 => cast_isize(left),
        24 => cast_u8(left),
        25 => cast_u16(left),
        26 => cast_u32(left),
        27 => cast_u64(left),
        28 => cast_u128(left),
        29 => cast_usize(left),
        30 => float_f32(operation, left, right),
        31 => float_f64(operation, left, right),
        32 => extras(operation, left, right),
        _ => String::from("no case"),
    }
}
