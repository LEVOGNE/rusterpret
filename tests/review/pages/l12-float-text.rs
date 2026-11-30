use std::fmt::Write;

fn hash(sum: &mut u64, text: &str) {
    for byte in text.bytes() {
        *sum = (*sum ^ byte as u64).wrapping_mul(0x100000001b3);
    }
    *sum = (*sum ^ 0xff).wrapping_mul(0x100000001b3);
}
struct Random(u64);
impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 ^ (self.0 >> 29)
    }
}
fn doubles(seed: u64, count: usize, kind: u32) -> Vec<f64> {
    let mut random = Random(seed);
    (0..count)
        .map(|i| match kind {
            0 => f64::from_bits(random.next()),
            1 => (random.next() % 2_000_000) as f64 / 100.0 - 10_000.0,
            2 => (random.next() % 1000) as f64 * 10f64.powi((i % 40) as i32 - 20),
            3 => (random.next() % 100_000) as f64 / 8.0 + 0.5,
            4 => 1.0 / (random.next() % 997 + 1) as f64,
            _ => f64::from_bits(0x3ff0_0000_0000_0000 + random.next() % 0x40_0000_0000_0000),
        })
        .filter(|v| v.is_finite())
        .collect()
}
fn format_all(v: f64, sum: &mut u64, wrong: &mut Vec<String>) {
    let shortest = format!("{v}");
    hash(sum, &shortest);
    if shortest.parse::<f64>().map(f64::to_bits) != Ok(v.to_bits()) && wrong.len() < 5 {
        wrong.push(format!("round trip {shortest}"));
    }
    let debug = format!("{v:?}");
    hash(sum, &debug);
    if debug.parse::<f64>().map(f64::to_bits) != Ok(v.to_bits()) && wrong.len() < 5 {
        wrong.push(format!("debug round trip {debug}"));
    }
    let scientific = format!("{v:e}");
    hash(sum, &scientific);
    if scientific.parse::<f64>().map(f64::to_bits) != Ok(v.to_bits()) && wrong.len() < 5 {
        wrong.push(format!("exp round trip {scientific}"));
    }
    for precision in [0usize, 1, 2, 3, 6, 10, 15, 17, 20, 30] {
        hash(sum, &format!("{v:.precision$}"));
        hash(sum, &format!("{v:.precision$e}"));
    }
    for text in [format!("{v:10}"), format!("{v:<12.3}|"), format!("{v:^14.1}|"), format!("{v:>+12.2}"), format!("{v:012.4}"), format!("{v:+}"), format!("{v:E}"), format!("{v:+.3E}"), format!("{v:#?}"), format!("{v:_>20.5e}"), format!("{v:08.0}"), format!("{:.*}", 4, v), format!("{:w$.p$}", v, w = 9, p = 2), v.to_string()] {
        hash(sum, &text);
    }
    let single = v as f32;
    let text = format!("{single} {single:?} {single:e} {single:.3} {single:10.2e}");
    hash(sum, &text);
    if single.is_finite() && format!("{single}").parse::<f32>().map(f32::to_bits) != Ok(single.to_bits()) && wrong.len() < 5 {
        wrong.push(format!("f32 round trip {single}"));
    }
}
fn formatting(kind: u32, seed: u64) -> String {
    let values = doubles(seed, if kind == 0 { 3 } else { 30 }, kind);
    let mut sum = 0xcbf29ce484222325u64;
    let mut wrong = Vec::new();
    for v in &values {
        format_all(*v, &mut sum, &mut wrong);
        format_all(-*v, &mut sum, &mut wrong);
    }
    format!("{} values, {:016x}, wrong {:?}, sample {:?}", values.len(), sum, wrong, values.iter().take(3).map(|v| format!("{v}|{v:e}|{v:.3}|{:?}", *v as f32)).collect::<Vec<_>>())
}
fn special() -> String {
    let values = [0.0, -0.0, 1.0, -1.0, 0.1, 0.2, 0.30000000000000004, 0.5, 1.5, 2.5, 3.5, -0.5, 0.125, 0.375, 1e15, 1e16, 1e17, 123456789012345680.0, 1e21, 1e22, 1e-5, 1e-7, 1.5e-7, 5e-324, 2.2250738585072014e-308, 2.225073858507201e-308, f64::MAX, f64::MIN, f64::EPSILON, f64::MIN_POSITIVE, f64::INFINITY, f64::NEG_INFINITY, f64::NAN, 9007199254740992.0, 9007199254740993.0, 0.1 + 0.7, 1.0 / 3.0, 2.0 / 3.0, 100.0, 1e2, 1.0e100, 4.35, 4.345, 1.005, 2.675, 1.45, 0.045, 999.9995, 0.9999999999999999, 99.99999999999999, 1e-320, 8.41e21, 4.9406564584124654e-324, 1.7976931348623157e308];
    let mut out = String::new();
    for v in values {
        let s = v as f32;
        let _ = writeln!(out, "{v} | {v:?} | {v:e} | {v:.0} | {v:.1} | {v:.2} | {v:.3} | {v:10.4e} | {v:+} | {v:08.2} | {s} | {s:?} | {s:e} | {s:.2} | {0:.1$} | {2} {3} {4} {5}", v, 5, v.round(), v.trunc(), v.floor(), v.ceil());
    }
    for v in [1.0f32, 0.1, 16777216.0, 16777217.0, 3.4028235e38, 1.1754944e-38, 1e-45, f32::EPSILON, 0.3, 1.0 / 3.0, 7.0e-10, 123456.79, f32::NAN, f32::INFINITY] {
        let _ = writeln!(out, "{v} | {v:?} | {v:e} | {v:.5} | {} | {:?}", v as f64, v as f64);
    }
    out
}
fn parsing() -> String {
    let texts = [
        "0", "-0", "+0", "0.0", ".5", "5.", "-.5", "+5.", "1e10", "1E10", "1e+10", "1e-10", "1.e5", ".e5", "e5", "1e", "1e+", "inf", "-inf", "+inf", "infinity", "Infinity", "INF", "nan", "NaN", "-nan", "NAN", "in", "infinit",
        "1_000.0", "1,5", " 1.5", "1.5 ", "0x1p3", "1.5f", "1..5", "--1", "", ".", "+", "-", "1e400", "-1e400", "1e-400", "1e-323", "1e-324", "4.9e-324", "2.4e-324", "2.5e-324", "1.7976931348623157e308", "1.7976931348623158e308", "1.7976931348623159e308",
        "0.1", "0.2", "0.30000000000000004", "0.1000000000000000055511151231257827021181583404541015625", "0.3000000000000000166533453693773481063544750213623046875", "9007199254740993", "9007199254740992.5", "9007199254740993.0000000000000000000001",
        "123456789012345678901234567890", "0.000000000000000000000000000000000000000000001", "100000000000000000000000000000000000000000000000000", "3.141592653589793238462643383279502884197169399375105820974944592307816406286",
        "2.2250738585072011e-308", "2.2250738585072012e-308", "2.2250738585072014e-308", "8.98846567431158e307", "1e22", "1e23", "5e-324", "17976931348623157e292", "0.00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001e101",
        "1e0000000000000000000000000000000000001", "1e-0", "00000000000000000000000000000000000000000000000000000001.5", "1.50000000000000000000000000000000000000000000000000000", "٣.١٤", "１.５", "1e١", "6.0221409e+23", "-1.6e-19", "299792458", "3e8",
    ];
    let mut out = String::new();
    for text in texts {
        let double = text.parse::<f64>();
        let single = text.parse::<f32>();
        let _ = writeln!(out, "{text:?}: {} {} | {} {}", double.as_ref().map_or("E".to_string(), |v| format!("{v:?}")), double.as_ref().map_or("-".to_string(), |v| format!("{:016x}", v.to_bits())), single.as_ref().map_or("E".to_string(), |v| format!("{v:?}")), single.as_ref().map_or("-".to_string(), |v| format!("{:08x}", v.to_bits())));
    }
    let _ = writeln!(out, "{:?}", ["", "x", "1e", "."].map(|t| t.parse::<f64>().map_err(|e| e.to_string())));
    out
}
fn digits(seed: u64) -> String {
    let mut random = Random(seed);
    let mut sum = 0xcbf29ce484222325u64;
    let mut sample = Vec::new();
    for i in 0..300 {
        let whole: String = (0..1 + random.next() % 25).map(|_| char::from(b'0' + (random.next() % 10) as u8)).collect();
        let fraction: String = (0..random.next() % 30).map(|_| char::from(b'0' + (random.next() % 10) as u8)).collect();
        let exponent = random.next() % 700;
        let text = match i % 4 {
            0 => format!("{whole}.{fraction}"),
            1 => format!("{whole}.{fraction}e{}", exponent as i64 - 350),
            2 => format!("-0.{fraction}{whole}E-{}", exponent % 330),
            _ => format!("{whole}{fraction}e{}", exponent % 300),
        };
        let double = text.parse::<f64>().map_or(1, f64::to_bits);
        let single = text.parse::<f32>().map_or(1, f32::to_bits);
        sum = (sum ^ double).wrapping_mul(0x100000001b3);
        sum = (sum ^ single as u64).wrapping_mul(0x100000001b3);
        if i < 4 {
            sample.push(format!("{text}={:x}/{:x}", double, single));
        }
    }
    format!("{sum:016x} {sample:?}")
}

pub fn run(x: i32) -> String {
    match x {
        0..=179 => formatting(x as u32 % 6, x as u64 / 6 + 1),
        200 => special(),
        201 => parsing(),
        _ => digits(x as u64),
    }
}
