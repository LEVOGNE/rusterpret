use std::time::Duration;

fn zero(x: i32) -> i32 {
    x - x
}

pub fn run(x: i32) -> i64 {
    let z = zero(x);
    let min = i32::MIN + z;
    let max = i32::MAX - z;
    match x {
        0 => i32::abs(min) as i64,
        1 => i8::abs(-128 + z as i8) as i64,
        2 => u8::next_power_of_two(200 + z as u8) as i64,
        3 => i32::pow(max, 2) as i64,
        4 => u32::ilog2(z as u32) as i64,
        5 => i32::isqrt(-4 + z) as i64,
        6 => (250u8 + z as u8..).take(10).map(|v| v as i64).sum(),
        7 => [max, 1].iter().sum::<i32>() as i64,
        8 => [max, 2].iter().product::<i32>() as i64,
        9 => i32::rem_euclid(min, -1 + z) as i64,
        10 => i32::div_euclid(min, -1 + z) as i64,
        11 => (Duration::MAX + Duration::from_secs(1 + z as u64)).as_secs() as i64,
        12 => (Duration::from_secs(1) - Duration::from_secs(2 + z as u64)).as_secs() as i64,
        13 => Duration::from_secs_f64(-1.0 + z as f64).as_secs() as i64,
        14 => usize::next_multiple_of(usize::MAX - z as usize, 16) as i64,
        15 => u32::div_ceil(7, z as u32) as i64,
        16 => i64::from(i32::neg_checked(min)),
        17 => i32::abs_diff(min, max) as i64,
        18 => (min as i64).abs(),
        19 => i32::signum(min) as i64 * i32::wrapping_abs(min) as i64,
        20 => i32::unsigned_abs(min) as i64,
        21 => i32::strict_add(max, 1 + z) as i64,
        22 => u8::try_from(300 + z).map(i64::from).unwrap_or_else(|e| panic!("conversion failed: {e}")),
        23 => char::from_u32(0xD800 + z as u32).map(|c| c as i64).unwrap_or_else(|| panic!("not a char")),
        24 => (max as usize + 1).pow(3) as i64,
        25 => (1u64 << 63).checked_next_power_of_two().map_or(-1, |v| v as i64),
        26 => i16::MAX.wrapping_add(1) as i64 + i16::MIN.saturating_sub(1) as i64,
        27 => (z as usize).wrapping_sub(1).leading_ones() as i64,
        28 => vec![0u8; 4].iter().map(|b| *b as usize).sum::<usize>().wrapping_sub(1).count_ones() as i64,
        29 => (0..=u8::MAX).rev().step_by(100).map(|v| v as i64).sum(),
        30 => (i32::MAX - 2 + z..=i32::MAX).map(|v| v as i64).sum(),
        31 => (0..usize::MAX).len() as i64,
        32 => (0..=usize::MAX).count() as i64,
        _ => x as i64,
    }
}

trait NegChecked {
    fn neg_checked(v: i32) -> i32;
}
impl NegChecked for i32 {
    fn neg_checked(v: i32) -> i32 {
        -v
    }
}
