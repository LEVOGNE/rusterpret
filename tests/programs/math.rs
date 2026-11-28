fn unary(v: f64) -> [f64; 24] {
    [
        v.sqrt(),
        v.floor(),
        v.ceil(),
        v.trunc(),
        v.round(),
        v.abs(),
        v.exp(),
        v.exp2(),
        v.ln(),
        v.log10(),
        v.log2(),
        v.sin(),
        v.cos(),
        v.tan(),
        v.asin(),
        v.acos(),
        v.atan(),
        v.sinh(),
        v.cosh(),
        v.tanh(),
        v.cbrt(),
        v.round_ties_even(),
        v.exp_m1(),
        v.ln_1p(),
    ]
}

fn binary(a: f64, b: f64) -> [f64; 4] {
    [a.powf(b), a.atan2(b), a.hypot(b), a % b]
}

fn single(v: f32) -> [f32; 24] {
    [
        v.sqrt(),
        v.floor(),
        v.ceil(),
        v.trunc(),
        v.round(),
        v.abs(),
        v.exp(),
        v.exp2(),
        v.ln(),
        v.log10(),
        v.log2(),
        v.sin(),
        v.cos(),
        v.tan(),
        v.asin(),
        v.acos(),
        v.atan(),
        v.sinh(),
        v.cosh(),
        v.tanh(),
        v.cbrt(),
        v.round_ties_even(),
        v.exp_m1(),
        v.ln_1p(),
    ]
}

fn pair(a: f32, b: f32) -> [f32; 4] {
    [a.powf(b), a.atan2(b), a.hypot(b), a % b]
}

fn more(a: f64, b: f64, n: i32) -> [f64; 20] {
    [
        a.max(b),
        a.min(b),
        a.copysign(b),
        a.signum(),
        a.mul_add(b, 0.5),
        a.powi(n),
        a.acosh(),
        a.asinh(),
        a.atanh(),
        a.fract(),
        a.clamp(-1.0, 1.0),
        a.rem_euclid(3.0),
        a.div_euclid(3.0),
        a.to_degrees(),
        a.to_radians(),
        a.recip(),
        a.sin_cos().1,
        a.log(b),
        #[allow(deprecated)]
        a.abs_sub(b),
        f64::from(u8::from(
            a.is_nan() || a.is_infinite() || a.is_sign_negative(),
        )),
    ]
}

fn fewer(a: f32, b: f32, n: i32) -> [f32; 20] {
    [
        a.max(b),
        a.min(b),
        a.copysign(b),
        a.signum(),
        a.mul_add(b, 0.5),
        a.powi(n),
        a.acosh(),
        a.asinh(),
        a.atanh(),
        a.fract(),
        a.clamp(-1.0, 1.0),
        a.rem_euclid(3.0),
        a.div_euclid(3.0),
        a.to_degrees(),
        a.to_radians(),
        a.recip(),
        a.sin_cos().1,
        a.log(b),
        #[allow(deprecated)]
        a.abs_sub(b),
        f32::from(u8::from(
            a.is_nan() || a.is_infinite() || a.is_sign_negative(),
        )),
    ]
}

macro_rules! basics {
    ($name:ident, $ty:ty) => {
        fn $name(a: $ty, b: $ty) -> String {
            let text = format!("{:.3} {:e} {:?} {}", a, b, a * 1.0e10, b / 1.0e-10);
            let parsed = [
                text.split(' ').next().unwrap_or("").parse::<$ty>(),
                "nan".parse(),
                "-inf".parse(),
                "1e400".parse(),
                "x".parse(),
            ];
            format!(
                "{:x} {:x} {:x} {:x} {:x} {} {} {} {} {:?} {:?} {text} {parsed:?} {:?} {:?} {:?} ",
                (a + b).to_bits(),
                (a - b).to_bits(),
                (a * b).to_bits(),
                (a / b).to_bits(),
                (-a).to_bits(),
                a < b,
                a <= b,
                a == b,
                a != a,
                a.partial_cmp(&b),
                a.total_cmp(&b),
                a.classify(),
                (a as i64, a as u8, a as i128, a as u128),
                <$ty>::EPSILON + <$ty>::MAX / <$ty>::MIN_POSITIVE
            )
        }
    };
}

basics!(basics_f64, f64);
basics!(basics_f32, f32);

pub fn run(x: i32) -> String {
    let wide = f64::from(x) / 7.0;
    let unit = f64::from(x % 101) / 100.0;
    let narrow = wide as f32;
    let small = unit as f32;
    let mut text = String::new();
    let doubles = unary(wide)
        .into_iter()
        .chain(unary(unit))
        .chain(binary(wide, unit))
        .chain(binary(unit, wide))
        .chain(more(wide, unit, x % 9))
        .chain(more(unit, wide, x % 5));
    for value in doubles {
        text.push_str(&format!("{:016x} ", value.to_bits()));
    }
    let singles = single(narrow)
        .into_iter()
        .chain(single(small))
        .chain(pair(narrow, small))
        .chain(pair(small, narrow))
        .chain(fewer(narrow, small, x % 9))
        .chain(fewer(small, narrow, x % 5));
    for value in singles {
        text.push_str(&format!("{:08x} ", value.to_bits()));
    }
    text.push_str(&basics_f64(wide, unit));
    text.push_str(&basics_f64(unit, wide));
    text.push_str(&basics_f32(narrow, small));
    text.push_str(&basics_f32(small, narrow));
    text
}
