use std::marker::PhantomData;

#[derive(Clone, Copy, Debug)]
struct Unit;
#[derive(Clone, Debug)]
struct Big {
    a: u64,
    b: [u32; 5],
}

fn eight(a: u8, b: i16, c: u32, d: i64, e: u128, f: f32, g: f64, h: bool) -> String {
    format!("{a} {b} {c} {d} {e} {f} {g} {h}")
}
fn twelve(
    a: u8,
    b: (),
    c: i128,
    d: f32,
    e: &str,
    f: [u8; 3],
    g: Unit,
    h: Option<&i32>,
    i: Big,
    j: bool,
    k: char,
    l: f64,
) -> String {
    format!("{a} {b:?} {c} {d} {e} {f:?} {g:?} {h:?} {i:?} {j} {k} {l}")
}
fn twelve_same(a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64, h: i64, i: i64, j: i64, k: i64, l: i64) -> i64 {
    a - b * 2 + c * 3 - d * 4 + e * 5 - f * 6 + g * 7 - h * 8 + i * 9 - j * 10 + k * 11 - l * 12
}
fn zsts_between(a: (), b: u8, c: Unit, d: PhantomData<u64>, e: u16, f: [u8; 0], g: (), h: u32, i: ((), ()), j: u64) -> u64 {
    b as u64 * 1_000_000 + e as u64 * 10_000 + h as u64 * 100 + j
}
fn floats(a: f32, b: f64, c: f32, d: f64, e: f32, f: f64, g: f32, h: f64, i: f32, j: f64) -> f64 {
    a as f64 + b * 2.0 + c as f64 * 3.0 + d * 4.0 + e as f64 * 5.0 + f * 6.0 + g as f64 * 7.0 + h * 8.0 + i as f64 * 9.0 + j * 10.0
}
fn wides(a: &str, b: &[i32], c: &str, d: &dyn Fn(i32) -> i32, e: &[u8], f: Box<dyn Fn() -> u8>, g: &str, h: &mut dyn FnMut() -> i32) -> String {
    format!("{a}{}{c}{}{}{}{g}{}", b.len(), d(1), e.len(), f(), h())
}
fn big_values(a: Big, b: [u64; 9], c: Big, d: (u128, u128), e: [u8; 70], f: String, g: Vec<u16>, h: Big) -> u64 {
    a.a + b.iter().sum::<u64>() + c.b[4] as u64 + d.0 as u64 + d.1 as u64 + e[69] as u64 + f.len() as u64 + g.len() as u64 + h.b[0] as u64
}
fn returns_many(a: u8, b: u16, c: u32, d: u64, e: u128, f: i8, g: i16, h: i32) -> (i32, i16, i8, u128, u64, u32, u16, u8) {
    (h, g, f, e, d, c, b, a)
}

struct Recv {
    base: i64,
}
impl Recv {
    fn method(&self, a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64, h: i64, i: i64, j: i64, k: i64) -> i64 {
        twelve_same(self.base, a, b, c, d, e, f, g, h, i, j, k)
    }
}
trait Wide {
    fn wide(&self, a: u8, b: (), c: i128, d: f32, e: &str, f: [u8; 3], g: Unit, h: Option<&i32>, i: Big, j: bool, k: char) -> String;
}
impl Wide for Recv {
    fn wide(&self, a: u8, b: (), c: i128, d: f32, e: &str, f: [u8; 3], g: Unit, h: Option<&i32>, i: Big, j: bool, k: char) -> String {
        twelve(a, b, c, d, e, f, g, h, i, j, k, self.base as f64)
    }
}

fn call8<F: Fn(u8, i16, u32, i64, u128, f32, f64, bool) -> String>(f: F, x: i32) -> String {
    f(x as u8, x as i16, x as u32, x as i64, x as u128, x as f32, x as f64, x % 2 == 0)
}
fn call12<F: FnOnce(i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64) -> i64>(f: F, x: i64) -> i64 {
    f(x, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12)
}

pub fn run(x: i32) -> String {
    let w = (x % 1000) as i64;
    let n = 5;
    let big = Big { a: w as u64 % 97, b: [1, 2, 3, 4, 5] };
    let mut out = Vec::new();
    out.push(eight(1, -2, 3, -4, 5, 1.5, -2.5, true));
    out.push(twelve(1, (), -2, 0.5, "s", [1, 2, 3], Unit, Some(&n), big.clone(), true, 'k', 1.25));
    out.push(twelve_same(w, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12).to_string());
    out.push(zsts_between((), 1, Unit, PhantomData, 2, [], (), 3, ((), ()), 4).to_string());
    out.push(floats(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, w as f64).to_string());
    let mut counter = 0;
    out.push(wides("a", &[1, 2], "c", &|v| v + x % 5, b"xyz", Box::new(|| 7), "g", &mut || {
        counter += 1;
        counter
    }));
    out.push(big_values(big.clone(), [w as u64 % 5; 9], big.clone(), (1, 2), [3; 70], "four".into(), vec![1, 2], big.clone()).to_string());
    out.push(format!("{:?}", returns_many(1, 2, 3, 4, 5, -6, -7, x)));
    out.push("|".into());
    let p8: fn(u8, i16, u32, i64, u128, f32, f64, bool) -> String = eight;
    let p12: fn(u8, (), i128, f32, &str, [u8; 3], Unit, Option<&i32>, Big, bool, char, f64) -> String = twelve;
    let p12s: fn(i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64) -> i64 = twelve_same;
    let pz: fn((), u8, Unit, PhantomData<u64>, u16, [u8; 0], (), u32, ((), ()), u64) -> u64 = zsts_between;
    let pf: fn(f32, f64, f32, f64, f32, f64, f32, f64, f32, f64) -> f64 = floats;
    let pb: fn(Big, [u64; 9], Big, (u128, u128), [u8; 70], String, Vec<u16>, Big) -> u64 = big_values;
    let pr: fn(u8, u16, u32, u64, u128, i8, i16, i32) -> (i32, i16, i8, u128, u64, u32, u16, u8) = returns_many;
    out.push(p8(1, -2, 3, -4, 5, 1.5, -2.5, true));
    out.push(p12(1, (), -2, 0.5, "s", [1, 2, 3], Unit, Some(&n), big.clone(), true, 'k', 1.25));
    out.push(p12s(w, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12).to_string());
    out.push(pz((), 1, Unit, PhantomData, 2, [], (), 3, ((), ()), 4).to_string());
    out.push(pf(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, w as f64).to_string());
    out.push(pb(big.clone(), [w as u64 % 5; 9], big.clone(), (1, 2), [3; 70], "four".into(), vec![1, 2], big.clone()).to_string());
    out.push(format!("{:?}", pr(1, 2, 3, 4, 5, -6, -7, x)));
    out.push("|".into());
    let c8: fn(u8, i16, u32, i64, u128, f32, f64, bool) -> String =
        |a, b, c, d, e, f, g, h| format!("{h} {g} {f} {e} {d} {c} {b} {a}");
    let c12: fn(u8, (), i128, f32, &str, [u8; 3], Unit, Option<&i32>, Big, bool, char, f64) -> String =
        |a, b, c, d, e, f, g, h, i, j, k, l| format!("{l} {k} {j} {i:?} {h:?} {g:?} {f:?} {e} {d} {c} {b:?} {a}");
    let c12s: fn(i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64) -> i64 =
        |a, b, c, d, e, f, g, h, i, j, k, l| twelve_same(l, k, j, i, h, g, f, e, d, c, b, a);
    let cz: fn((), u8, Unit, PhantomData<u64>, u16, [u8; 0], (), u32, ((), ()), u64) -> u64 =
        |(), b, _, _, e, _, (), h, _, j| j as u64 * 1_000_000 + h as u64 * 10_000 + e as u64 * 100 + b as u64;
    let cf: fn(f32, f64, f32, f64, f32, f64, f32, f64, f32, f64) -> f64 =
        |a, b, c, d, e, f, g, h, i, j| floats(i, j, g, h, e, f, c, d, a, b);
    out.push(c8(1, -2, 3, -4, 5, 1.5, -2.5, true));
    out.push(c12(1, (), -2, 0.5, "s", [1, 2, 3], Unit, Some(&n), big.clone(), true, 'k', 1.25));
    out.push(c12s(w, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12).to_string());
    out.push(cz((), 1, Unit, PhantomData, 2, [], (), 3, ((), ()), 4).to_string());
    out.push(cf(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, w as f64).to_string());
    out.push("|".into());
    let k12 = |a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64, h: i64, i: i64, j: i64, k: i64, l: i64| {
        twelve_same(a, b, c, d, e, f, g, h, i, j, k, l) + w
    };
    out.push(k12(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12).to_string());
    out.push(call12(k12, w).to_string());
    out.push(call12(twelve_same, w).to_string());
    out.push(call12(p12s, w).to_string());
    out.push(call12(c12s, w).to_string());
    out.push(call8(eight, x));
    out.push(call8(p8, x));
    out.push(call8(c8, x));
    out.push(call8(|a, b, c, d, e, f, g, h| format!("{a}{b}{c}{d}{e}{f}{g}{h}{w}"), x));
    let b12: Box<dyn Fn(i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64) -> i64> = Box::new(k12);
    out.push(b12(w, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2).to_string());
    let d12: &dyn Fn(u8, (), i128, f32, &str, [u8; 3], Unit, Option<&i32>, Big, bool, char, f64) -> String = &twelve;
    out.push(d12(9, (), 8, 7.5, "six", [5, 4, 3], Unit, None, big.clone(), false, 'z', -0.5));
    let o12: Box<dyn FnOnce(u8, (), i128, f32, &str, [u8; 3], Unit, Option<&i32>, Big, bool, char, f64) -> String> =
        Box::new(move |a, b, c, d, e, f, g, h, i, j, k, l| twelve(a, b, c, d, e, f, g, h, i, j, k, l + w as f64));
    out.push(o12(9, (), 8, 7.5, "six", [5, 4, 3], Unit, Some(&n), big.clone(), false, 'z', -0.5));
    let recv = Recv { base: w };
    out.push(recv.method(2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12).to_string());
    out.push(recv.wide(1, (), -2, 0.5, "s", [1, 2, 3], Unit, Some(&n), big.clone(), true, 'k'));
    let dynamic: &dyn Wide = &recv;
    out.push(dynamic.wide(2, (), -3, 1.5, "t", [3, 2, 1], Unit, None, big.clone(), false, 'j'));
    let pm: fn(&Recv, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64) -> i64 = Recv::method;
    out.push(pm(&recv, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12).to_string());
    out.join(" ")
}
