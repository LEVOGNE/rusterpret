fn f64s(v: f64) -> Vec<f64> {
    vec![
        v.sqrt(),
        v.sin(),
        v.cos(),
        v.tan(),
        v.exp(),
        v.ln(),
        v.log10(),
        v.log2(),
        v.powf(1.7),
        v.powi(5),
        v.atan2(3.0),
        v.cbrt(),
        v.hypot(4.0),
        v.tanh(),
        v.sinh(),
        v.asin().min(9.0),
        v.atan(),
        v.exp_m1(),
        v.ln_1p(),
        v.mul_add(2.5, -1.25),
        v.rem_euclid(0.7),
        v.to_degrees(),
        v.round(),
        v.fract(),
        v.recip(),
        v.exp2(),
        v % 1.3,
        v.div_euclid(0.3),
        v.signum(),
        v.clamp(0.5, 2.5),
    ]
}
fn f32s(v: f32) -> Vec<f32> {
    vec![v.sqrt(), v.sin(), v.cos(), v.exp(), v.ln(), v.powf(1.7), v.powi(3), v.atan2(3.0), v.cbrt(), v.tanh(), v.mul_add(2.5, -1.25), v.round(), v.to_radians(), v.hypot(1.0), v.log10()]
}
fn bits64(values: &[f64]) -> String {
    values.iter().map(|v| format!("{:016x}", v.to_bits())).collect::<Vec<_>>().join(",")
}
fn bits32(values: &[f32]) -> String {
    values.iter().map(|v| format!("{:08x}", v.to_bits())).collect::<Vec<_>>().join(",")
}
fn wide(a: i128, b: i128) -> Vec<i128> {
    vec![
        a.wrapping_mul(b),
        a.wrapping_add(b),
        a / b.max(1),
        a % b.max(1),
        a.rem_euclid(b.max(1)),
        a << 70,
        a >> 3,
        (a as u128 >> 100) as i128,
        a.pow(3),
        a.abs(),
        -a,
        !a,
        a ^ b,
        a.leading_zeros() as i128,
        a.count_ones() as i128,
        a.rotate_left(100),
        a.swap_bytes(),
        i128::MAX / a.max(1),
        i128::MIN.wrapping_div(a.max(2)),
        a.checked_mul(i128::MAX).unwrap_or(-1),
        a.saturating_mul(i128::MAX),
        a.overflowing_mul(i128::MAX).0,
    ]
}
fn casts(v: f64) -> String {
    format!(
        "{} {} {} {} {} {} {} {} {} {}",
        v as i8,
        v as u8,
        v as i32,
        v as u64,
        v as i128,
        v as u128,
        v as f32,
        (v * 1e30) as i64,
        (-v * 1e40) as i128,
        f64::NAN as i32
    )
}
fn int_to_float(v: i64) -> String {
    format!(
        "{} {} {} {} {} {}",
        v as f32,
        v as f64,
        (v as i128 * 1_000_000_000_000_000_007) as f64,
        u64::MAX as f32,
        u128::MAX as f32,
        (v as u8) as f32
    )
}
fn narrow(a: i8, b: u8, c: i16, d: u16) -> (i8, u8, i16, u16, i32) {
    (a.wrapping_mul(3), b.wrapping_add(250), c.wrapping_shl(9), d.rotate_right(3), a as i32 + b as i32 + c as i32 + d as i32)
}

pub fn run(x: i32) -> String {
    let v = (x.rem_euclid(50) as f64 + 1.0) / 7.0;
    let mut out = Vec::new();
    out.push(bits64(&f64s(v)));
    out.push(bits64(&f64s(v * 3.3)));
    out.push(bits32(&f32s(v as f32)));
    out.push(bits32(&f32s(v as f32 * 9.1)));
    let a = x as i128 * 1_000_000_000_000_000_000_007 + 13;
    let b = (x as i128).abs() * 99_999_999_999 + 7;
    out.push(format!("{:?}", wide(a, b)));
    out.push(format!("{:?}", wide(b, a.abs() + 1)));
    out.push(casts(v * 100.0));
    out.push(casts(-v * 1000.0));
    out.push(int_to_float(x as i64 * 123_456_789_012));
    let f: fn(i8, u8, i16, u16) -> (i8, u8, i16, u16, i32) = narrow;
    out.push(format!("{:?} {:?}", narrow(x as i8, x as u8, x as i16, x as u16), f(-128, 255, -32768, 65535)));
    let c: fn(i8, u8, i16, u16) -> (i8, u8, i16, u16, i32) = |a, b, c, d| (a, b, c, d, a as i32 * b as i32 + c as i32 * d as i32);
    out.push(format!("{:?} {:?}", c(x as i8, x as u8, x as i16, x as u16), c(-1, 255, -1, 65535)));
    out.push(format!("{} {} {} {}", f64::NAN.max(1.0), (0.0f64).min(-0.0).is_sign_negative(), f64::NAN == f64::NAN, (f64::INFINITY - f64::INFINITY).is_nan()));
    out.push(format!("{:?} {:?}", (0.1f32 + 0.2f32) as f64, 1e308f64 * 10.0));
    out.push(format!("{} {}", u128::MAX.to_string().len(), i128::MIN));
    out.push(format!("{:?}", "3.14 -2e3 inf nan 1e-320 0x10".split(' ').map(|t| t.parse::<f64>().map(f64::to_bits).ok()).collect::<Vec<_>>()));
    out.push(format!("{:?}", ["340282366920938463463374607431768211455", "-170141183460469231731687303715884105728", "1e3"].map(|t| t.parse::<i128>().is_ok())));
    out.join(" ")
}
