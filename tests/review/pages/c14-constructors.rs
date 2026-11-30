use std::marker::PhantomData;

#[derive(Debug, Clone, PartialEq)]
struct One(i32);
#[derive(Debug, Clone, PartialEq)]
struct Two(u8, i64);
#[derive(Debug, Clone, PartialEq)]
struct WithUnit((), i32, ());
#[derive(Debug, Clone, PartialEq)]
struct Phantom<T>(PhantomData<T>, u16);
#[derive(Debug, Clone, PartialEq)]
struct Empty();
#[derive(Debug, Clone, PartialEq)]
struct Big(u128, [u8; 20], String);
#[derive(Debug, Clone, PartialEq)]
struct Wide<'a>(&'a str, &'a [i32]);
#[derive(Debug, Clone, PartialEq)]
struct Generic<T, U>(T, U);
#[derive(Debug)]
struct Dropper(&'static str);

#[derive(Debug, Clone, PartialEq)]
enum Shape {
    Dot,
    Circle(i32),
    Rect(i32, i64),
    Label(String),
    Mixed((), u8, (), u64),
    Nested(Box<Shape>),
    Pair(Option<i32>, Result<u8, ()>),
}

fn build1<T, R>(f: impl Fn(T) -> R, v: T) -> R {
    f(v)
}
fn build2<A, B, R>(f: impl FnOnce(A, B) -> R, a: A, b: B) -> R {
    f(a, b)
}
fn build3<A, B, C, R>(f: fn(A, B, C) -> R, a: A, b: B, c: C) -> R {
    f(a, b, c)
}
fn build4<A, B, C, D, R>(f: &dyn Fn(A, B, C, D) -> R, a: A, b: B, c: C, d: D) -> R {
    f(a, b, c, d)
}

pub fn run(x: i32) -> String {
    let s = x % 1000;
    let mut out = Vec::new();
    out.push(format!("{:?}", build1(One, s)));
    out.push(format!("{:?}", build2(Two, 7, s as i64)));
    out.push(format!("{:?}", build3(WithUnit, (), s, ())));
    out.push(format!("{:?}", build2(Phantom::<String>, PhantomData, 9)));
    out.push(format!("{:?}", build3(Big, 1u128 << 90, [s as u8; 20], "big".to_string())));
    out.push(format!("{:?}", build2(Wide, "wide", &[s, 2][..])));
    out.push(format!("{:?}", build2(Generic, s, "g")));
    out.push(format!("{:?}", build2(Generic::<(), ()>, (), ())));
    out.push(format!("{:?}", build1(Shape::Circle, s)));
    out.push(format!("{:?}", build2(Shape::Rect, s, -5)));
    out.push(format!("{:?}", build1(Shape::Label, "label".to_string())));
    out.push(format!("{:?}", build4(&Shape::Mixed, (), 3, (), s as u64)));
    out.push(format!("{:?}", build1(Shape::Nested, Box::new(Shape::Dot))));
    out.push(format!("{:?}", build2(Shape::Pair, Some(s), Err(()))));
    out.push(format!("{:?}", build1(Box::new, s)));
    let p1: fn(i32) -> One = One;
    let p2: fn(u8, i64) -> Two = Two;
    let p3: fn((), i32, ()) -> WithUnit = WithUnit;
    let p4: fn() -> Empty = Empty;
    let p5: fn(i32) -> Shape = Shape::Circle;
    let p6: fn((), u8, (), u64) -> Shape = Shape::Mixed;
    let p8: fn(Box<Shape>) -> Shape = Shape::Nested;
    let p9: fn(&'static str) -> Dropper = Dropper;
    out.push(format!("{:?}{:?}{:?}{:?}", p1(s), p2(1, 2), p3((), s, ()), p4()));
    out.push(format!("{:?}{:?}", p5(s), p6((), 1, (), 2)));
    out.push(format!("{:?}", p8(Box::new(p8(Box::new(p5(s)))))));
    out.push(format!("{:?}", p9("d").0));
    let ctors: [fn(i32) -> Shape; 3] = [Shape::Circle, |v| Shape::Rect(v, 0), |_| Shape::Dot];
    out.push(format!("{:?}", ctors.iter().map(|c| c(s)).collect::<Vec<_>>()));
    out.push(format!("{:?}", (0..3).map(One).collect::<Vec<_>>()));
    out.push(format!("{:?}", (0..3).map(Shape::Circle).map(Box::new).map(Shape::Nested).collect::<Vec<_>>()));
    out.push(format!("{:?}", (0..3u8).zip(10i64..).map(|(a, b)| Two(a, b)).collect::<Vec<_>>()));
    out.push(format!("{:?}", ["a", "b"].iter().copied().map(String::from).map(Shape::Label).collect::<Vec<_>>()));
    out.push(format!("{:?}", Some((s, "t")).map(|(a, b)| Generic(a, b))));
    out.push(format!("{:?}", std::iter::repeat_with(Empty).take(2).collect::<Vec<_>>()));
    out.push(format!("{:?}", std::iter::repeat_with(String::new).take(2).collect::<Vec<_>>()));
    out.push(format!("{:?}", std::iter::repeat_with(Vec::<u8>::new).take(2).collect::<Vec<_>>()));
    out.push(format!("{:?}", std::iter::repeat_with(Default::default).take(2).collect::<Vec<(u8, bool)>>()));
    out.push(format!("{:?}", std::mem::size_of_val(&One)));
    let tuple_ctor = (One, Two, Shape::Rect);
    out.push(format!("{:?}{:?}{:?}", tuple_ctor.0(1), tuple_ctor.1(2, 3), tuple_ctor.2(4, 5)));
    let boxed: Vec<Box<dyn Fn(i32) -> Shape>> = vec![Box::new(Shape::Circle), Box::new(|v| Shape::Rect(v, 1))];
    out.push(format!("{:?}", boxed.iter().map(|b| b(s)).collect::<Vec<_>>()));
    out.join(" ")
}
