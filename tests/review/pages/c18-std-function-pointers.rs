use std::collections::BTreeMap;

fn apply1<A, R>(f: fn(A) -> R, a: A) -> R {
    f(a)
}
fn apply2<A, B, R>(f: fn(A, B) -> R, a: A, b: B) -> R {
    f(a, b)
}
fn generic1<A, R, F: Fn(A) -> R>(f: F, a: A) -> R {
    f(a)
}
fn generic2<A, B, R, F: Fn(A, B) -> R>(f: F, a: A, b: B) -> R {
    f(a, b)
}

pub fn run(x: i32) -> String {
    let s = x % 1000;
    let mut out: Vec<String> = Vec::new();
    out.push(apply1(i32::abs, s).to_string());
    out.push(apply1(i32::count_ones, s).to_string());
    out.push(apply1(i32::leading_zeros, s).to_string());
    out.push(apply1(i32::trailing_zeros, s | 8).to_string());
    out.push(apply1(i32::swap_bytes, s).to_string());
    out.push(apply1(i32::reverse_bits, s).to_string());
    out.push(apply1(i32::signum, s).to_string());
    out.push(apply1(i32::is_negative, s).to_string());
    out.push(apply1(u32::is_power_of_two, s as u32).to_string());
    out.push(apply1(u32::next_power_of_two, s.unsigned_abs()).to_string());
    out.push(apply2(i32::wrapping_add, s, i32::MAX).to_string());
    out.push(apply2(i32::wrapping_mul, s, 1 << 20).to_string());
    out.push(apply2(i32::saturating_sub, i32::MIN + 5, s.abs()).to_string());
    out.push(format!("{:?}", apply2(i32::checked_div, s, s - 1)));
    out.push(format!("{:?}", apply2(i32::overflowing_add, i32::MAX, s)));
    out.push(apply2(i32::rotate_left, s, 5).to_string());
    out.push(apply2(i32::pow, s % 10, 3).to_string());
    out.push(apply2(i32::rem_euclid, s, 7).to_string());
    out.push(apply2(i32::max, s, 5).to_string());
    out.push(apply2(u64::abs_diff, 3, s.unsigned_abs() as u64).to_string());
    out.push(apply1(f64::sqrt, s.abs() as f64).to_string());
    out.push(apply1(f64::floor, s as f64 / 3.0).to_string());
    out.push(apply1(f64::abs, s as f64 - 0.5).to_string());
    out.push(apply1(f64::trunc, s as f64 / 7.0).to_string());
    out.push(apply1(f64::round, s as f64 / 7.0).to_string());
    out.push(apply1(f64::to_bits, s as f64).to_string());
    out.push(apply1(f32::from_bits, 0x4048_f5c3).to_string());
    out.push(apply2(f64::powi, 1.5, s % 5).to_string());
    out.push(apply2(f64::max, s as f64, 2.5).to_string());
    out.push(apply2(f64::copysign, 3.0, s as f64 - 0.5).to_string());
    let mul_add: fn(f64, f64, f64) -> f64 = f64::mul_add;
    out.push(mul_add(2.0, 3.0, s as f64).to_string());
    out.push(apply1(f64::is_nan, f64::NAN).to_string());
    out.push(apply1(char::is_alphabetic, 'ß').to_string());
    out.push(apply1(char::to_ascii_uppercase as fn(&char) -> char, &'q').to_string());
    out.push(format!("{:?}", apply2(char::to_digit, 'f', 16)));
    out.push(format!("{:?}", apply1(char::from_u32, 0x263A)));
    out.push(apply1(char::len_utf8, '日').to_string());
    out.push(apply1(u8::is_ascii_digit as fn(&u8) -> bool, &b'7').to_string());
    out.push(apply1(str::len, "häh").to_string());
    out.push(apply1(str::trim, "  t  ").to_string());
    out.push(apply1(str::to_uppercase, "up"));
    out.push(apply1(str::is_empty, "").to_string());
    out.push(apply1::<&str, String>(String::from, "from"));
    out.push(apply1(String::len, &"four".to_string()).to_string());
    out.push(apply1(String::into_bytes, "ab".to_string()).len().to_string());
    out.push(apply1(<[i32]>::len, &[1, 2, 3][..]).to_string());
    out.push(format!("{:?}", apply1(<[i32]>::first, &[s, 2][..])));
    out.push(apply1(<[i32]>::is_empty, &[][..]).to_string());
    out.push(format!("{:?}", apply1(<[i32]>::to_vec, &[s, 2][..])));
    out.push(apply1(Vec::<i32>::len, &vec![s]).to_string());
    out.push(format!("{:?}", apply1(Vec::<u8>::with_capacity, 4).len()));
    out.push(format!("{:?}", apply1(Box::<i32>::new, s)));
    out.push(format!("{:?}", apply1(Option::<i32>::is_some, &Some(s))));
    out.push(format!("{:?}", apply1(Option::<i32>::unwrap_or_default, None)));
    out.push(format!("{:?}", apply2(Option::<i32>::unwrap_or, None, s)));
    out.push(format!("{:?}", apply1(Result::<i32, ()>::ok, Ok(s))));
    out.push(apply1(i64::from as fn(i32) -> i64, s).to_string());
    out.push(apply1(<i32 as Into<f64>>::into, s).to_string());
    out.push(format!("{:?}", apply1(u8::try_from as fn(i32) -> Result<u8, std::num::TryFromIntError>, s).ok()));
    out.push(format!("{:?}", apply1(str::parse::<i32>, "42").ok()));
    out.push(format!("{:?}", apply1(<i32 as std::str::FromStr>::from_str, "-42").ok()));
    out.push(apply1(std::convert::identity, s).to_string());
    let default: fn() -> i32 = Default::default;
    out.push(default().to_string());
    out.push(apply1(<i32 as ToString>::to_string, &s));
    out.push(apply1(<i32 as Clone>::clone, &s).to_string());
    out.push(format!("{:?}", apply2(<i32 as Ord>::cmp, &s, &5)));
    out.push(format!("{:?}", apply2(<i32 as PartialEq>::eq, &s, &s)));
    out.push(format!("{:?}", apply2(<f64 as PartialOrd>::partial_cmp, &1.0, &f64::NAN)));
    out.push(apply2(<i32 as std::ops::Add>::add, s, 1).to_string());
    out.push(apply2(<i32 as std::ops::Shl<u32>>::shl, s, 2).to_string());
    out.push(apply1(<i32 as std::ops::Neg>::neg, s).to_string());
    out.push(apply1(<bool as std::ops::Not>::not, s > 0).to_string());
    out.push(apply2(<&str as PartialEq>::eq, &"a", &"a").to_string());
    out.push(apply1(std::mem::size_of_val::<[u16]>, &[1u16, 2, 3][..]).to_string());
    out.push(apply1(std::mem::align_of_val::<u64>, &1).to_string());
    out.push(apply1(std::mem::take::<Vec<i32>>, &mut vec![s]).len().to_string());
    out.push(apply2(std::mem::replace::<i32>, &mut 5, s).to_string());
    out.push(apply1(std::mem::drop::<String>, "d".to_string()).to_string_unit());
    out.push(apply1(std::mem::discriminant::<Option<i32>>, &Some(s)).eq(&std::mem::discriminant(&Some(1))).to_string());
    out.push(apply1(std::any::type_name_of_val::<i32>, &s).to_string());
    out.push(apply1(std::hint::black_box::<i32>, s).to_string());
    out.push(apply2(std::cmp::max::<i32>, s, 3).to_string());
    let read: unsafe fn(*const i32) -> i32 = std::ptr::read::<i32>;
    out.push(unsafe { read(&s) }.to_string());
    out.push(generic1(i32::abs, s).to_string());
    out.push(generic1(i32::count_ones, s).to_string());
    out.push(generic2(i32::wrapping_add, s, i32::MAX).to_string());
    out.push(generic2(i32::pow, s % 10, 3).to_string());
    out.push(generic1(f64::sqrt, s.abs() as f64).to_string());
    out.push(generic1(f64::floor, s as f64 / 3.0).to_string());
    out.push(generic2(f64::powi, 1.5, s % 5).to_string());
    out.push(generic1(char::is_alphabetic, 'ß').to_string());
    out.push(generic1(str::len, "häh").to_string());
    out.push(generic1(<[i32]>::len, &[1, 2, 3][..]).to_string());
    out.push(generic1(std::mem::size_of_val::<[u16]>, &[1u16, 2, 3][..]).to_string());
    out.push(generic1(std::convert::identity, s).to_string());
    out.push(generic2(<i32 as std::ops::Add>::add, s, 1).to_string());
    out.push(generic2(std::cmp::max::<i32>, s, 3).to_string());
    out.push(generic1(Box::<i32>::new, s).to_string());
    let size: fn() -> usize = std::mem::size_of::<u64>;
    out.push(size().to_string());
    let table: BTreeMap<&str, fn(f64) -> f64> =
        BTreeMap::from([("sqrt", f64::sqrt as fn(f64) -> f64), ("abs", f64::abs as fn(f64) -> f64), ("neg", (|v| -v) as fn(f64) -> f64), ("ceil", f64::ceil as fn(f64) -> f64)]);
    out.push(table.iter().map(|(name, f)| format!("{name}{}", f(s as f64 / 4.0 + 1000.0))).collect::<Vec<_>>().join(","));
    let ints: [fn(u32) -> u32; 5] = [u32::count_ones, u32::count_zeros, u32::leading_zeros, u32::trailing_zeros, u32::swap_bytes];
    out.push(ints.iter().map(|f| f(s as u32).to_string()).collect::<Vec<_>>().join(","));
    out.join(" ")
}

trait UnitString {
    fn to_string_unit(&self) -> String;
}
impl<T> UnitString for T {
    fn to_string_unit(&self) -> String {
        "unit".to_string()
    }
}
