struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}
#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}
enum Never {}

fn patterns((a, b): (i32, i32), [c, d]: [u8; 2], Point { x, y }: Point, _: String, ref r: i32, mut m: i32) -> i32 {
    m += 1;
    a + b + c as i32 + d as i32 + x + y + *r + m
}
fn nested(((a, _), [_, b, ..]): ((u8, u8), [u16; 4]), &(c, ref d): &(i64, String), &mut ref mut e: &mut Vec<i32>) -> String {
    e.push(a as i32);
    format!("{a}{b}{c}{d}{e:?}")
}
fn underscore(_: Noisy, _named: Noisy, (_, kept): (Noisy, Noisy)) -> &'static str {
    println!("in underscore");
    kept.0
}
fn slices(&[first, .., last]: &[i32; 4], [head, tail @ ..]: [u8; 3]) -> i32 {
    first + last + head as i32 + tail.len() as i32
}
fn references<'a>(a: &'a str, b: &'a str, pick: bool) -> &'a str {
    if pick { a } else { b }
}
fn mutable(v: &mut Vec<i32>, n: &mut i32, s: &mut String, t: &mut (u8, [u8; 2]), o: &mut Option<Box<i32>>) {
    v.push(*n);
    *n += 1;
    s.push('!');
    t.1[1] += t.0;
    if let Some(b) = o.as_mut() {
        **b += 1;
    }
}
fn diverges(v: i32) -> ! {
    panic!("diverged with {v}")
}
fn maybe_diverges(v: i32) -> i32 {
    if v > 100 { diverges(v) } else { v }
}
fn never_called(n: Never) -> i32 {
    match n {}
}
fn unit_everywhere(_: (), a: (), _: ((), ()), b: [(); 3]) -> ((), [(); 2]) {
    let () = a;
    let [(), (), ()] = b;
    ((), [(), ()])
}
const fn const_square(v: u32) -> u32 {
    v * v
}
const fn const_fib(n: u32) -> u64 {
    let mut a = 0u64;
    let mut b = 1u64;
    let mut i = 0;
    while i < n {
        let t = a + b;
        a = b;
        b = t;
        i += 1;
    }
    a
}
const SQUARED: u32 = const_square(12);
const FIBS: [u64; 6] = [const_fib(1), const_fib(5), const_fib(10), const_fib(20), const_fib(40), const_fib(80)];
static TABLE: [u32; 5] = {
    let mut t = [0; 5];
    let mut i = 0;
    while i < 5 {
        t[i] = const_square(i as u32 + 1);
        i += 1;
    }
    t
};
fn const_generic<const N: usize>(a: [u8; N]) -> [u16; N] {
    let mut out = [0u16; N];
    for i in 0..N {
        out[i] = a[i] as u16 * const_square(N as u32) as u16;
    }
    out
}
fn default_generic<T: Default + std::fmt::Debug, const N: usize>() -> String {
    format!("{:?}", std::array::from_fn::<T, N, _>(|_| T::default()))
}
fn impl_arg(v: impl Into<i64> + Copy, w: impl AsRef<str>, f: impl FnOnce(i64) -> i64) -> String {
    format!("{}{}", f(v.into()), w.as_ref())
}
fn dyn_arg(a: &dyn std::fmt::Display, b: &mut dyn std::fmt::Write, c: Box<dyn std::fmt::Debug>) -> std::fmt::Result {
    write!(b, "{a}/{c:?}")
}
fn returns_tuple(v: i32) -> (i32, (), String, [u8; 2], Option<&'static str>) {
    (v, (), v.to_string(), [v as u8, 1], if v > 0 { Some("pos") } else { None })
}
fn returns_big(v: u64) -> [u64; 200] {
    let mut out = [v; 200];
    out[199] = 1;
    out
}
fn returns_nested(depth: u32) -> Vec<Vec<String>> {
    (0..depth).map(|i| (0..i).map(|j| format!("{i}{j}")).collect()).collect()
}
fn returns_closure_pair(n: i32) -> (impl Fn(i32) -> i32, impl FnMut() -> i32) {
    let mut count = n;
    (move |v| v + n, move || {
        count += 1;
        count
    })
}
fn returns_ref_to_arg<'a>(list: &'a mut Vec<Point>, at: usize) -> &'a mut Point {
    &mut list[at]
}
fn returns_static() -> &'static [Point] {
    &[Point { x: 1, y: 2 }, Point { x: 3, y: 4 }]
}

pub fn run(x: i32) -> String {
    let s = x % 100;
    let mut out = Vec::new();
    out.push(patterns((s, 2), [3, 4], Point { x: 5, y: 6 }, "ignored".to_string(), 7, 8).to_string());
    let mut e = vec![0];
    out.push(nested(((1, 2), [3, 4, 5, 6]), &(s as i64, "d".to_string()), &mut e));
    out.push(format!("{e:?}"));
    println!("before underscore");
    out.push(underscore(Noisy("unnamed"), Noisy("named"), (Noisy("tuple ignored"), Noisy("tuple kept"))).to_string());
    println!("after underscore");
    out.push(slices(&[s, 2, 3, 4], [5, 6, 7]).to_string());
    let owned = String::from("owned");
    out.push(references(&owned, "static", s % 2 == 0).to_string());
    let (mut v, mut n, mut text, mut t, mut o) = (vec![1], s, String::from("t"), (2u8, [3u8, 4]), Some(Box::new(5)));
    mutable(&mut v, &mut n, &mut text, &mut t, &mut o);
    mutable(&mut v, &mut n, &mut text, &mut t, &mut o);
    out.push(format!("{v:?}{n}{text}{t:?}{o:?}"));
    out.push(maybe_diverges(s).to_string());
    let caught = std::panic::catch_unwind(|| maybe_diverges(500));
    out.push(caught.is_err().to_string());
    let diverge: fn(i32) -> ! = diverges;
    let caught = std::panic::catch_unwind(|| -> i32 { diverge(7) });
    out.push(caught.is_err().to_string());
    let never: fn(Never) -> i32 = never_called;
    out.push(std::mem::size_of_val(&never).to_string());
    out.push(format!("{:?}", unit_everywhere((), (), ((), ()), [(); 3])));
    out.push(format!("{SQUARED} {FIBS:?} {TABLE:?} {}", const_square(s as u32 % 50)));
    out.push(format!("{:?} {:?} {:?}", const_generic([1, 2, 3]), const_generic::<0>([]), const_generic([s as u8; 5])));
    out.push(default_generic::<u8, 3>());
    out.push(default_generic::<String, 2>());
    out.push(default_generic::<(), 4>());
    out.push(impl_arg(s, "str", |v| v * 2));
    out.push(impl_arg(7u8, String::from("string"), i64::wrapping_neg));
    let mut written = String::new();
    dyn_arg(&s, &mut written, Box::new(Some(s))).unwrap();
    dyn_arg(&"text", &mut written, Box::new(())).unwrap();
    out.push(written);
    out.push(format!("{:?}", returns_tuple(s)));
    let big = returns_big(s as u64);
    out.push(format!("{} {}", big.iter().sum::<u64>(), big[199]));
    out.push(format!("{:?}", returns_nested(4)));
    let (add, mut count) = returns_closure_pair(s);
    out.push(format!("{} {} {}", add(1), count(), count()));
    let mut points = vec![Point { x: 1, y: 1 }, Point { x: 2, y: 2 }];
    returns_ref_to_arg(&mut points, 1).x += s;
    *returns_ref_to_arg(&mut points, 0) = Point { x: 9, y: 9 };
    out.push(format!("{points:?} {:?}", returns_static()));
    out.push(format!("{}", const { const_square(7) + 1 }));
    out.push(format!("{:?}", [const { const_fib(12) }; 2]));
    out.join(" ")
}
