macro_rules! common {
    ($name:ident, $ty:ty) => {
        fn $name(seed: i64, turn: u32) -> String {
            let a = seed as $ty;
            let b = (seed.wrapping_mul(31).wrapping_add(7) >> 3) as $ty;
            let parts = [
                format!("{:?}", a.count_ones()),
                format!("{:?}", a.count_zeros()),
                format!("{:?}", a.leading_zeros()),
                format!("{:?}", a.trailing_zeros()),
                format!("{:?}", a.leading_ones()),
                format!("{:?}", a.trailing_ones()),
                format!("{:x}", a.swap_bytes()),
                format!("{:x}", a.reverse_bits()),
                format!("{:x}", a.rotate_left(turn)),
                format!("{:x}", a.rotate_right(turn)),
                format!("{:?}", a.wrapping_add(b)),
                format!("{:?}", a.wrapping_sub(b)),
                format!("{:?}", a.wrapping_mul(b)),
                format!("{:?}", a.wrapping_neg()),
                format!("{:?}", a.wrapping_shl(turn)),
                format!("{:?}", a.wrapping_shr(turn)),
                format!("{:?}", a.wrapping_pow(turn % 5)),
                format!("{:?}", a.saturating_add(b)),
                format!("{:?}", a.saturating_sub(b)),
                format!("{:?}", a.saturating_mul(b)),
                format!("{:?}", a.saturating_pow(3)),
                format!("{:?}", a.checked_add(b)),
                format!("{:?}", a.checked_sub(b)),
                format!("{:?}", a.checked_mul(b)),
                format!("{:?}", a.checked_div(b)),
                format!("{:?}", a.checked_rem(b)),
                format!("{:?}", a.checked_neg()),
                format!("{:?}", a.checked_shl(turn)),
                format!("{:?}", a.checked_shr(turn)),
                format!("{:?}", a.checked_pow(2)),
                format!("{:?}", a.overflowing_add(b)),
                format!("{:?}", a.overflowing_sub(b)),
                format!("{:?}", a.overflowing_mul(b)),
                format!("{:?}", a.overflowing_neg()),
                format!("{:?}", a.abs_diff(b)),
                format!("{:?}", a.min(b)),
                format!("{:?}", a.max(b)),
                format!("{:?}", a.to_be_bytes()),
                format!("{:?}", a.to_le_bytes()),
                format!("{:?}", <$ty>::from_be_bytes(a.to_le_bytes())),
                format!("{:?}", a.checked_ilog2()),
                format!("{:?}", a.checked_ilog10()),
                format!("{:?}", a as f64),
                format!("{:?}", a as f32),
                format!("{:?}", (a as f64 * 1.5) as $ty),
                format!("{:?}", (b as f32 / 3.0) as $ty),
                format!("{:?}", a as u8),
                format!("{:?}", a as i16),
                format!("{:?}", a as u64),
                format!("{:?}", a as i128),
                format!("{:o}", a),
                format!("{:b}", b),
                format!("{:?}", a & b),
                format!("{:?}", a | b),
                format!("{:?}", a ^ b),
                format!("{:?}", !a),
                format!("{:?}", a.cmp(&b)),
                format!(
                    "{:?}",
                    <$ty>::from_str_radix(&format!("{:x}", a.wrapping_shr(1) >> 1), 16)
                ),
            ];
            parts.join(" ")
        }
    };
}

macro_rules! signed {
    ($name:ident, $ty:ty) => {
        fn $name(seed: i64) -> String {
            let a = seed as $ty;
            let b = (seed.wrapping_mul(31).wrapping_add(7) >> 3) as $ty;
            let parts = [
                format!("{:?}", a.wrapping_abs()),
                format!("{:?}", a.checked_abs()),
                format!("{:?}", a.unsigned_abs()),
                format!("{:?}", a.signum()),
                format!("{:?}", a.is_negative()),
                format!("{:?}", a.checked_rem_euclid(b)),
                format!("{:?}", a.checked_div_euclid(b)),
                format!("{:?}", a.wrapping_div(b | 1)),
                format!("{:?}", a.wrapping_rem(b | 1)),
                format!("{:?}", a.checked_isqrt()),
                format!("{:?}", a.saturating_neg()),
                format!("{:?}", a >> 3),
            ];
            parts.join(" ")
        }
    };
}

macro_rules! unsigned {
    ($name:ident, $ty:ty) => {
        fn $name(seed: i64) -> String {
            let a = seed as $ty;
            let b = (seed.wrapping_mul(31).wrapping_add(7) >> 3) as $ty;
            let parts = [
                format!("{:?}", a.is_power_of_two()),
                format!("{:?}", a.checked_next_power_of_two()),
                format!("{:?}", a.isqrt()),
                format!("{:?}", a / (b | 1)),
                format!("{:?}", a % (b | 1)),
                format!("{:?}", a.div_ceil(b | 1)),
                format!("{:?}", a.checked_next_multiple_of(b)),
                format!("{:?}", a >> 3),
            ];
            parts.join(" ")
        }
    };
}

common!(common_u8, u8);
common!(common_i8, i8);
common!(common_u16, u16);
common!(common_i16, i16);
common!(common_u32, u32);
common!(common_i32, i32);
common!(common_u64, u64);
common!(common_i64, i64);
common!(common_u128, u128);
common!(common_i128, i128);
common!(common_usize, usize);
common!(common_isize, isize);

signed!(signed_i8, i8);
signed!(signed_i16, i16);
signed!(signed_i32, i32);
signed!(signed_i64, i64);
signed!(signed_i128, i128);
signed!(signed_isize, isize);

unsigned!(unsigned_u8, u8);
unsigned!(unsigned_u16, u16);
unsigned!(unsigned_u32, u32);
unsigned!(unsigned_u64, u64);
unsigned!(unsigned_u128, u128);
unsigned!(unsigned_usize, usize);

fn large(seed: i64) -> String {
    let high = u128::from(seed as u64);
    let low = u128::from((seed.rotate_left(23) ^ 0x5DEE_CE66) as u64);
    let a = (high << 64) | low;
    let b = (low << 37) | (high >> 11) | 1;
    let s = a as i128;
    let t = (b >> 5) as i128 - (1 << 90);
    let parts = [
        format!("{a}"),
        format!("{s}"),
        format!("{:?}", a.wrapping_mul(b)),
        format!("{:?}", a / b),
        format!("{:?}", a % b),
        format!("{:?}", s.wrapping_mul(t)),
        format!("{:?}", s.checked_div(t)),
        format!("{:?}", s.checked_rem(t)),
        format!(
            "{:?}",
            a.leading_zeros() + b.trailing_zeros() + a.count_ones()
        ),
        format!("{:x}", a.rotate_left(77) ^ b.swap_bytes()),
        format!("{:?}", a >> 70),
        format!("{:?}", s >> 70),
        format!("{:?}", a << 70),
        format!("{:?}", a.checked_add(b)),
        format!("{:?}", s.checked_mul(t)),
        format!("{:?}", a.isqrt()),
        format!("{:?}", format!("{a}").parse::<u128>()),
        format!("{:?}", format!("{s}").parse::<i128>()),
        format!("{:?}", a as f64),
        format!("{:?}", s as f32),
        format!("{:?}", (a as f64 / 3.0) as u128),
        format!("{:?}", a.cmp(&b)),
        format!("{:?}", s < t),
    ];
    parts.join(" ")
}

pub fn run(x: i32) -> String {
    let seed = i64::from(x).wrapping_mul(0x9E37_79B9_7F4A_7C15_u64 as i64) ^ i64::from(x);
    let turn = x.unsigned_abs() % 70;
    let parts = [
        common_u8(seed, turn),
        common_i8(seed, turn),
        common_u16(seed, turn),
        common_i16(seed, turn),
        common_u32(seed, turn),
        common_i32(seed, turn),
        common_u64(seed, turn),
        common_i64(seed, turn),
        common_u128(seed, turn),
        common_i128(seed, turn),
        common_usize(seed, turn),
        common_isize(seed, turn),
        signed_i8(seed),
        signed_i16(seed),
        signed_i32(seed),
        signed_i64(seed),
        signed_i128(seed),
        signed_isize(seed),
        unsigned_u8(seed),
        unsigned_u16(seed),
        unsigned_u32(seed),
        unsigned_u64(seed),
        unsigned_u128(seed),
        unsigned_usize(seed),
        large(seed),
    ];
    parts.join("\n")
}
