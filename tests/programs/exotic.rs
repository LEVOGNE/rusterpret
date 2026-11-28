pub fn run(k: u32, x: u64) -> u64 {
    let spread = u128::from(x) << 100 | u128::from(x);
    let wide = f128::from_bits(spread | 0x3fff_0000_0000_0000_0000_0000_0000_0000);
    let small = f16::from_bits(x as u16);
    match k {
        0 => (wide.sqrt().to_bits() >> 64) as u64,
        1 => (wide.abs().to_bits() >> 64) as u64,
        2 => ((-wide).to_bits() >> 64) as u64,
        3 => ((wide + wide).to_bits() >> 64) as u64,
        4 => u64::from(wide < wide + wide),
        5 => wide as u64,
        6 => (wide as f64).to_bits(),
        7 => ((x as f128).to_bits() >> 64) as u64,
        8 => u64::from(small.sqrt().to_bits()),
        9 => u64::from(small.abs().to_bits()),
        10 => u64::from((-small).to_bits()),
        11 => u64::from((small * small).to_bits()),
        12 => small as u64,
        13 => u64::from((small as f32).to_bits()),
        14 => u64::from((x as f16).to_bits()),
        15 => (wide.copysign(-wide).to_bits() >> 64) as u64,
        16 => u64::from(wide.is_nan()) + u64::from(small.is_sign_negative()),
        _ => 17,
    }
}
