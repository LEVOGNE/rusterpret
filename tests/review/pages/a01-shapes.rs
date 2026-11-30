use std::fmt::Debug;
use std::marker::PhantomData;
use std::num::NonZeroU32;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
struct Unit;
#[derive(Clone, Debug, PartialEq)]
struct Big {
    a: u64,
    b: [u32; 5],
    c: u8,
}
#[derive(Clone, Debug, PartialEq)]
struct Huge {
    a: [u64; 12],
    b: u8,
}
#[derive(Clone, Debug, PartialEq)]
enum Data {
    Nothing,
    Small(u8),
    Pair(i32, i64),
    Text(String),
    Arr([u16; 5]),
}
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
struct Packed {
    a: u8,
    b: u32,
    c: u16,
}
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(align(32))]
struct Aligned(u8);

trait Carry<T> {
    fn take(self, v: T) -> T;
    fn peek(&self, pad: u8, v: T) -> T;
    fn poke(&mut self, v: T, pad: ()) -> (T, u8);
    fn pair(&self, a: T, b: T) -> (T, T) {
        (b, a)
    }
    fn boxed(self: Box<Self>, v: T) -> Option<T>;
}
struct Recv(u8);
struct ZRecv;
impl<T> Carry<T> for Recv {
    fn take(self, v: T) -> T {
        v
    }
    fn peek(&self, _: u8, v: T) -> T {
        v
    }
    fn poke(&mut self, v: T, _: ()) -> (T, u8) {
        self.0 += 1;
        (v, self.0)
    }
    fn boxed(self: Box<Self>, v: T) -> Option<T> {
        if self.0 > 0 { Some(v) } else { None }
    }
}
impl<T> Carry<T> for ZRecv {
    fn take(self, v: T) -> T {
        v
    }
    fn peek(&self, _: u8, v: T) -> T {
        v
    }
    fn poke(&mut self, v: T, _: ()) -> (T, u8) {
        (v, 0)
    }
    fn pair(&self, a: T, b: T) -> (T, T) {
        (a, b)
    }
    fn boxed(self: Box<Self>, v: T) -> Option<T> {
        Some(v)
    }
}

fn id<T>(v: T) -> T {
    v
}
fn second<T>(_: u8, v: T, _: u64) -> T {
    v
}
fn zst_around<T>(_: (), v: T, _: PhantomData<u8>) -> T {
    v
}
fn pair_up<T: Clone>(v: T) -> (T, u8, T) {
    (v.clone(), 7, v)
}
fn opt<T>(v: T, yes: bool) -> Option<T> {
    if yes { Some(v) } else { None }
}
fn res<T>(v: T, yes: bool) -> Result<T, (u8, T)> {
    if yes { Ok(v) } else { Err((5, v)) }
}
fn boxed<T>(v: T) -> Box<T> {
    Box::new(v)
}
fn arr<T: Clone>(v: T) -> [T; 3] {
    [v.clone(), v.clone(), v]
}
fn by_ref<T>(v: &T) -> &T {
    v
}
fn by_mut<T: Clone>(v: &mut T) -> T {
    v.clone()
}
fn swap<T>(a: T, b: T) -> (T, T) {
    (b, a)
}
fn last_of_five<T>(_: T, _: u8, _: T, _: u128, v: T) -> T {
    v
}
fn call1<T, F: Fn(T) -> T>(f: F, v: T) -> T {
    f(v)
}
fn call1_mut<T, F: FnMut(T) -> T>(mut f: F, v: T) -> T {
    f(v)
}
fn call1_once<T, F: FnOnce(T) -> T>(f: F, v: T) -> T {
    f(v)
}
fn call3<T, F: Fn(u8, T, u64) -> T>(f: F, v: T) -> T {
    f(1, v, 2)
}
fn call_dyn<T>(f: &dyn Fn(T, u8) -> (u8, T), v: T) -> (u8, T) {
    f(v, 9)
}
fn call_dyn_mut<T>(f: &mut dyn FnMut(T) -> T, v: T) -> T {
    f(v)
}
fn call_box_once<T>(f: Box<dyn FnOnce(T, T) -> [T; 2] + '_>, a: T, b: T) -> [T; 2] {
    f(a, b)
}

fn probe<T: Clone + Debug + PartialEq + 'static>(v: T, w: T) -> String {
    let mut out: Vec<String> = Vec::new();
    macro_rules! say {
        ($e:expr) => {
            out.push(format!("{:?}", $e))
        };
    }
    say!(id(v.clone()));
    say!(second(1, v.clone(), 2));
    say!(zst_around((), v.clone(), PhantomData));
    say!(pair_up(v.clone()));
    say!(opt(v.clone(), true));
    say!(opt(v.clone(), false));
    say!(res(v.clone(), true));
    say!(res(v.clone(), false));
    say!(boxed(v.clone()));
    say!(arr(v.clone()));
    say!(by_ref(&v));
    say!(by_mut(&mut v.clone()));
    say!(swap(v.clone(), w.clone()));
    say!(last_of_five(v.clone(), 1, v.clone(), 2, w.clone()));
    out.push("|".into());
    let p1: fn(T) -> T = id;
    let p2: fn(u8, T, u64) -> T = second;
    let p3: fn((), T, PhantomData<u8>) -> T = zst_around;
    let p4: fn(T) -> (T, u8, T) = pair_up;
    let p5: fn(T, bool) -> Option<T> = opt;
    let p6: fn(T, bool) -> Result<T, (u8, T)> = res;
    let p7: fn(T, T) -> (T, T) = swap;
    let p8: fn(T, u8, T, u128, T) -> T = last_of_five;
    let p9: for<'a> fn(&'a T) -> &'a T = by_ref;
    say!(p1(v.clone()));
    say!(p2(1, v.clone(), 2));
    say!(p3((), v.clone(), PhantomData));
    say!(p4(v.clone()));
    say!(p5(v.clone(), true));
    say!(p6(v.clone(), false));
    say!(p7(v.clone(), w.clone()));
    say!(p8(v.clone(), 1, v.clone(), 2, w.clone()));
    say!(p9(&w));
    out.push("|".into());
    let c1: fn(T) -> T = |v| v;
    let c2: fn(u8, T, u64) -> T = |_, v, _| v;
    let c3: fn((), T, PhantomData<u8>) -> T = |(), v, _| v;
    let c4: fn(T, T) -> (T, T) = |a, b| (b, a);
    let c5: fn(T) -> Option<T> = |v| Some(v);
    let c6: fn(T, u8, T, u128, T) -> (u128, T, u8) = |_, a, _, b, v| (b, v, a);
    let c7: fn(T, ()) -> [T; 1] = |v, ()| [v];
    let c8: fn((T, u8), (), (u16, T)) -> (T, T, u32) = |(a, b), (), (c, d)| (d, a, b as u32 + c as u32);
    say!(c1(v.clone()));
    say!(c2(1, v.clone(), 2));
    say!(c3((), v.clone(), PhantomData));
    say!(c4(v.clone(), w.clone()));
    say!(c5(v.clone()));
    say!(c6(v.clone(), 3, v.clone(), 4, w.clone()));
    say!(c7(v.clone(), ()));
    say!(c8((v.clone(), 3), (), (4, w.clone())));
    out.push("|".into());
    let captured = w.clone();
    let k1 = move || captured.clone();
    let k2 = |a: u8, x: T| (a, x);
    let k3 = |x: T, a: u8| (x, a, w.clone());
    let mut seen = Vec::new();
    let mut k4 = |x: T| {
        seen.push(x.clone());
        x
    };
    say!(k1());
    say!(k2(4, v.clone()));
    say!(k3(v.clone(), 5));
    say!(k4(v.clone()));
    say!(k4(w.clone()));
    say!(seen);
    let moved = v.clone();
    let k5 = move |x: T| (moved, x);
    say!(k5(w.clone()));
    out.push("|".into());
    say!(call1(id, v.clone()));
    say!(call1(p1, v.clone()));
    say!(call1(c1, v.clone()));
    say!(call1(|x| x, v.clone()));
    say!(call1(|_| w.clone(), v.clone()));
    say!(call1_mut(id, v.clone()));
    say!(call1_mut(p1, v.clone()));
    say!(call1_mut(|x| x, v.clone()));
    say!(call1_once(id, v.clone()));
    say!(call1_once(c1, v.clone()));
    let owned = w.clone();
    say!(call1_once(move |_| owned, v.clone()));
    say!(call3(second, v.clone()));
    say!(call3(p2, v.clone()));
    say!(call3(c2, v.clone()));
    say!(call3(|_, x, _| x, v.clone()));
    say!(call3(|_, _, _| w.clone(), v.clone()));
    out.push("|".into());
    say!(call_dyn(&|x, a| (a, x), v.clone()));
    say!(call_dyn(&|_, a| (a, w.clone()), v.clone()));
    let mut count = 0u8;
    say!(call_dyn_mut(
        &mut |x| {
            count += 1;
            x
        },
        v.clone()
    ));
    say!(call_dyn_mut(&mut id, v.clone()));
    say!(call_box_once(Box::new(|a, b| [b, a]), v.clone(), w.clone()));
    let keep = v.clone();
    say!(call_box_once(Box::new(move |a, _| [keep, a]), w.clone(), w.clone()));
    let b1: Box<dyn Fn(T) -> T> = Box::new(id);
    let b2: Box<dyn Fn(u8, T, u64) -> T> = Box::new(p2);
    let b3: Box<dyn Fn((), T) -> (T, ())> = Box::new(|(), x| (x, ()));
    let b4: Box<dyn FnOnce(T) -> Box<T>> = Box::new(Box::new);
    say!(b1(v.clone()));
    say!(b2(1, v.clone(), 2));
    say!(b3((), v.clone()));
    say!(b4(v.clone()));
    out.push("|".into());
    say!(Recv(1).take(v.clone()));
    say!(ZRecv.take(v.clone()));
    say!(Recv(1).peek(2, v.clone()));
    say!(ZRecv.peek(2, v.clone()));
    say!(Recv(1).poke(v.clone(), ()));
    say!(ZRecv.poke(v.clone(), ()));
    say!(Recv(1).pair(v.clone(), w.clone()));
    say!(ZRecv.pair(v.clone(), w.clone()));
    let d1: &dyn Carry<T> = &Recv(3);
    let d2: &dyn Carry<T> = &ZRecv;
    say!(d1.peek(1, v.clone()));
    say!(d2.peek(1, v.clone()));
    say!(d1.pair(v.clone(), w.clone()));
    say!(d2.pair(v.clone(), w.clone()));
    let mut m1: Box<dyn Carry<T>> = Box::new(Recv(4));
    let mut m2: Box<dyn Carry<T>> = Box::new(ZRecv);
    say!(m1.poke(v.clone(), ()));
    say!(m2.poke(v.clone(), ()));
    say!(m1.boxed(v.clone()));
    say!(m2.boxed(v.clone()));
    let t1: fn(Recv, T) -> T = Carry::take;
    let t2: fn(&ZRecv, u8, T) -> T = Carry::peek;
    let t3: fn(&Recv, T, T) -> (T, T) = Carry::pair;
    say!(t1(Recv(0), v.clone()));
    say!(t2(&ZRecv, 0, v.clone()));
    say!(t3(&Recv(0), v.clone(), w.clone()));
    out.push("|".into());
    say!(Some(v.clone()).map(id));
    say!(Some(v.clone()).map(p1));
    say!(Some(v.clone()).map(c1));
    say!(Some(v.clone()).map(|x| (x, 1u8)));
    say!(vec![v.clone(), w.clone()].into_iter().map(id).rev().collect::<Vec<_>>());
    say!([v.clone(), w.clone()].map(|x| Some(x)));
    say!(std::mem::replace(&mut v.clone(), w.clone()));
    say!(std::mem::size_of::<T>());
    out.join(" ")
}

static NUMBER: i32 = 77;

pub fn run(x: i32) -> String {
    match x {
        0 => probe((), ()),
        1 => probe(Unit, Unit),
        2 => probe(PhantomData::<String>, PhantomData),
        3 => probe([0u8; 0], []),
        4 => probe::<[String; 0]>([], []),
        5 => probe(200u8, 3),
        6 => probe(-300i16, 4),
        7 => probe(4_000_000_000u32, 5),
        8 => probe(i64::MIN + 5, 6),
        9 => probe(u128::MAX - 9, 1 << 70),
        10 => probe(i128::MIN + 3, -1),
        11 => probe(1.5f32, -0.0),
        12 => probe(-2.25e100f64, f64::INFINITY),
        13 => probe(true, false),
        14 => probe('ß', '\u{1F600}'),
        15 => probe((1u8, 2u16), (3, 4)),
        16 => probe(((), 5u8, ()), ((), 6, ())),
        17 => probe((1u8, (2u16, (3u32, 4u64)), ()), (5, (6, (7, 8)), ())),
        18 => probe([1u8, 2, 3], [4, 5, 6]),
        19 => probe([1u64, 2, 3, 4], [5; 4]),
        20 => probe([7u8; 100], [8; 100]),
        21 => probe(Big { a: 1, b: [2; 5], c: 3 }, Big { a: u64::MAX, b: [9, 8, 7, 6, 5], c: 4 }),
        22 => probe(Huge { a: [3; 12], b: 1 }, Huge { a: [4; 12], b: 2 }),
        23 => probe(Data::Pair(-1, 2), Data::Small(9)),
        24 => probe(Data::Text("text".into()), Data::Nothing),
        25 => probe(Data::Arr([1, 2, 3, 4, 5]), Data::Text(String::new())),
        26 => probe(Some(&NUMBER), None),
        27 => probe(Some(Box::new(5i32)), None),
        28 => probe("wide", ""),
        29 => probe(&[1i32, 2, 3][..], &[]),
        30 => probe(String::from("owned"), String::new()),
        31 => probe(vec![String::from("a"), String::from("b")], Vec::new()),
        32 => probe(Some(7u8), None),
        33 => probe::<Result<u8, String>>(Ok(1), Err("e".into())),
        34 => probe((1.5f32, 2.5f64), (-1.0, -2.0)),
        35 => probe((u64::MAX, 1u64), (2, 3)),
        36 => probe((5u64, 6u8), (7, 8)),
        37 => probe(Some('x'), None),
        38 => probe(NonZeroU32::new(5), None),
        39 => probe::<Box<[i32]>>(Box::new([1, 2, 3]), Box::new([])),
        40 => probe::<Rc<str>>(Rc::from("rc"), Rc::from("")),
        41 => probe(std::cmp::Ordering::Less, std::cmp::Ordering::Greater),
        42 => probe((i128::MAX, 1u8), (-5, 2)),
        43 => probe([(1u8, 2u32); 3], [(3, 4); 3]),
        44 => probe(Some(()), None),
        45 => probe(Some(Some(true)), Some(None)),
        46 => probe((true, 'c'), (false, 'd')),
        47 => probe(Packed { a: 1, b: 2, c: 3 }, Packed { a: 4, b: 5, c: 6 }),
        48 => probe(Aligned(1), Aligned(2)),
        49 => probe((1u8, Aligned(3), 2u8), (4, Aligned(5), 6)),
        50 => probe(&NUMBER, &5),
        51 => probe((1u8, 2u8, 3u8), (4, 5, 6)),
        52 => probe((1u16, 2u8), (3, 4)),
        53 => probe([[1u16; 3]; 3], [[2; 3]; 3]),
        54 => probe((String::from("s"), 1u8, vec![1u64]), (String::new(), 0, vec![])),
        55 => probe(Some((1u64, 2u64, 3u64)), None),
        56 => probe((f64::MIN_POSITIVE, 1u8, 2.5f32), (0.1, 2, 0.2)),
        57 => probe((1u32, 2.5f32), (3, 4.5)),
        58 => probe([1.5f64; 2], [2.5; 2]),
        59 => probe([1.5f32; 3], [2.5; 3]),
        _ => String::new(),
    }
}
