use std::marker::PhantomData;

fn inc(v: i32) -> i32 {
    v + 1
}
fn dec(v: i32) -> i32 {
    v - 1
}

fn first<F: Fn(i32) -> i32>(f: F, a: i32, b: u8) -> i32 {
    f(a) + b as i32
}
fn middle<F: Fn(i32) -> i32>(a: i32, f: F, b: u8) -> i32 {
    f(a) * 10 + b as i32
}
fn last<F: Fn(i32) -> i32>(a: i32, b: u8, f: F) -> i32 {
    f(a) * 100 + b as i32
}
fn two<F: Fn(i32) -> i32, G: Fn(i32) -> i32>(f: F, a: i32, g: G) -> i32 {
    g(f(a)) + f(g(a)) * 1000
}
fn three<F: Fn(i32) -> i32, G: FnMut(i32) -> i32, H: FnOnce(i32) -> i32>(f: F, mut g: G, h: H, a: i32) -> i32 {
    h(g(f(a)))
}
fn with_unit<F: Fn() -> i32>(_: (), f: F, _: PhantomData<F>) -> i32 {
    f()
}
fn returns_item() -> impl Fn(i32) -> i32 + Copy {
    inc
}
fn returns_closure() -> impl Fn(i32) -> i32 + Copy {
    |v| v * 2
}
fn tuple_of<F: Fn(i32) -> i32, G: Fn(i32) -> i32>(fs: (F, u8, G), a: i32) -> i32 {
    fs.0(a) + fs.2(a) + fs.1 as i32
}
fn array_of<F: Fn(i32) -> i32>(fs: [F; 3], a: i32) -> i32 {
    fs.iter().fold(a, |v, f| f(v))
}
fn option_of<F: Fn(i32) -> i32>(f: Option<F>, a: i32) -> i32 {
    match f {
        Some(f) => f(a),
        None => -a,
    }
}
fn reference_to<F: Fn(i32) -> i32>(f: &F, a: i32) -> i32 {
    f(a)
}
fn pass_through<F>(f: F) -> F {
    f
}
struct Holder<F, G> {
    before: u8,
    f: F,
    middle: u16,
    g: G,
    after: u32,
}
impl<F: Fn(i32) -> i32, G: Fn(i32, i32) -> i32> Holder<F, G> {
    fn go(&self, a: i32) -> i32 {
        (self.g)((self.f)(a), self.before as i32 + self.middle as i32 + self.after as i32)
    }
    fn into_parts(self) -> (F, G) {
        (self.f, self.g)
    }
}
enum Either<F, G> {
    Left(F),
    Right(G, u8),
}
impl<F: Fn(i32) -> i32, G: Fn(i32) -> i32> Either<F, G> {
    fn go(&self, a: i32) -> i32 {
        match self {
            Either::Left(f) => f(a),
            Either::Right(g, n) => g(a) + *n as i32,
        }
    }
}

pub fn run(x: i32) -> String {
    let s = x % 1000;
    let mut out = Vec::new();
    let zero = |v: i32| v + 2;
    let cap = move |v: i32| v + s;
    let p: fn(i32) -> i32 = dec;
    for (name, r) in [
        ("first", [first(inc, s, 1), first(zero, s, 1), first(cap, s, 1), first(p, s, 1)]),
        ("middle", [middle(s, inc, 1), middle(s, zero, 1), middle(s, cap, 1), middle(s, p, 1)]),
        ("last", [last(s, 1, inc), last(s, 1, zero), last(s, 1, cap), last(s, 1, p)]),
        ("two", [two(inc, s, zero), two(zero, s, cap), two(cap, s, p), two(p, s, inc)]),
        ("three", [three(inc, zero, cap, s), three(zero, cap, p, s), three(cap, p, inc, s), three(p, inc, zero, s)]),
    ] {
        out.push(format!("{name}{r:?}"));
    }
    out.push(with_unit((), || 5, PhantomData).to_string());
    out.push(with_unit((), move || s, PhantomData).to_string());
    out.push(returns_item()(s).to_string());
    out.push(returns_closure()(s).to_string());
    out.push(first(returns_item(), s, 2).to_string());
    out.push(two(returns_item(), s, returns_closure()).to_string());
    out.push(tuple_of((inc, 3, zero), s).to_string());
    out.push(tuple_of((cap, 3, dec), s).to_string());
    out.push(tuple_of((p, 3, cap), s).to_string());
    out.push(array_of([inc, inc, inc], s).to_string());
    out.push(array_of([zero; 3], s).to_string());
    out.push(array_of([cap; 3], s).to_string());
    out.push(array_of([p, inc, dec], s).to_string());
    out.push(option_of(Some(inc), s).to_string());
    out.push(option_of(Some(zero), s).to_string());
    out.push(option_of(Some(cap), s).to_string());
    out.push(option_of(None::<fn(i32) -> i32>, s).to_string());
    out.push(option_of(if s % 2 == 0 { Some(zero) } else { None }, s).to_string());
    out.push(reference_to(&inc, s).to_string());
    out.push(reference_to(&zero, s).to_string());
    out.push(reference_to(&&cap, s).to_string());
    out.push(pass_through(inc)(s).to_string());
    out.push(pass_through(zero)(s).to_string());
    out.push(pass_through(pass_through(cap))(s).to_string());
    out.push(pass_through(pass_through)(dec)(s).to_string());
    let h1 = Holder { before: 1, f: inc, middle: 2, g: |a: i32, b: i32| a * b, after: 3 };
    let h2 = Holder { before: 1, f: cap, middle: 2, g: i32::wrapping_sub, after: 3 };
    let h3 = Holder { before: 1, f: p, middle: 2, g: move |a: i32, b: i32| a + b + s, after: 3 };
    out.push(format!("{} {} {}", h1.go(s), h2.go(s), h3.go(s)));
    out.push(format!("{} {} {}", std::mem::size_of_val(&h1), std::mem::size_of_val(&h2), std::mem::size_of_val(&h3)));
    let (f, g) = h1.into_parts();
    out.push(g(f(s), 2).to_string());
    let (f, g) = h3.into_parts();
    out.push(g(f(s), 2).to_string());
    let e1: Either<_, fn(i32) -> i32> = Either::Left(inc);
    let e2: Either<fn(i32) -> i32, _> = Either::Right(zero, 4);
    let e3 = if s % 2 == 0 { Either::Left(cap) } else { Either::Right(zero, 9) };
    out.push(format!("{} {} {}", e1.go(s), e2.go(s), e3.go(s)));
    let boxed_item: Box<dyn Fn(i32) -> i32> = Box::new(inc);
    let boxed_zero: Box<dyn Fn(i32) -> i32> = Box::new(zero);
    out.push(format!("{} {}", boxed_item(s), boxed_zero(s)));
    out.push(format!("{} {}", std::mem::size_of_val(&*boxed_item), std::mem::size_of_val(&*boxed_zero)));
    let vec_of_zst = vec![zero; 5];
    out.push(vec_of_zst.iter().map(|f| f(s)).sum::<i32>().to_string());
    let vec_of_items: Vec<_> = (0..4).map(|_| inc).collect();
    out.push(vec_of_items.iter().fold(s, |v, f| f(v)).to_string());
    out.join(" ")
}
