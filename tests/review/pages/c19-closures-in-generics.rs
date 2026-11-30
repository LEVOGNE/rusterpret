use std::fmt::Debug;
use std::marker::PhantomData;

fn table<T: Into<i64> + Copy>() -> [fn(T) -> i64; 3] {
    [|v| v.into(), |v| v.into() * 2, |v| -v.into()]
}
fn pair_table<A: Debug, B: Debug>() -> (fn(A, B) -> String, fn(B, A) -> String, fn((), A, (), B) -> String) {
    (|a, b| format!("{a:?}{b:?}"), |b, a| format!("{b:?}/{a:?}"), |(), a, (), b| format!("{a:?}+{b:?}"))
}
fn sized_pointer<T: Default + Debug>() -> fn(u8) -> String {
    |n| format!("{:?}x{n}x{}", T::default(), std::mem::size_of::<T>())
}
fn zero_arg<T: Default + Debug>() -> fn() -> T {
    || T::default()
}
fn with_phantom<T>(_: PhantomData<T>) -> fn(PhantomData<T>, i32, PhantomData<T>) -> i32 {
    |_, v, _| v + std::mem::size_of::<T>() as i32
}
fn make_adder<T: std::ops::Add<Output = T> + Copy>(base: T) -> impl Fn(T) -> T {
    move |v| v + base
}
fn make_boxed<T: Clone + 'static>(value: T) -> Box<dyn Fn() -> T> {
    Box::new(move || value.clone())
}
fn compose_many<T: 'static>(steps: Vec<Box<dyn Fn(T) -> T>>) -> Box<dyn Fn(T) -> T> {
    Box::new(move |v| steps.iter().fold(v, |acc, step| step(acc)))
}

struct Machine<T> {
    state: T,
    step: fn(&T) -> T,
    render: fn(&T) -> String,
}
impl<T: Clone + Debug> Machine<T> {
    fn new(state: T, step: fn(&T) -> T) -> Self {
        Machine { state, step, render: |s| format!("<{s:?}>") }
    }
    fn run(&mut self, times: usize) -> String {
        (0..times)
            .map(|_| {
                self.state = (self.step)(&self.state);
                (self.render)(&self.state)
            })
            .collect()
    }
    fn mapper(&self) -> fn(T) -> (T, T) {
        |v| (v.clone(), v)
    }
}

trait Shape {
    const SIDES: u32;
    fn describe() -> fn(u32) -> String {
        |n| format!("{}*{n}", Self::SIDES)
    }
    fn area_fn(&self) -> Box<dyn Fn(f64) -> f64 + '_>;
    fn doubled(&self) -> Box<dyn Fn(f64) -> f64 + '_> {
        let inner = self.area_fn();
        Box::new(move |v| inner(v) * 2.0)
    }
}
struct Square;
struct Triangle(f64);
impl Shape for Square {
    const SIDES: u32 = 4;
    fn area_fn(&self) -> Box<dyn Fn(f64) -> f64 + '_> {
        Box::new(|side| side * side)
    }
}
impl Shape for Triangle {
    const SIDES: u32 = 3;
    fn describe() -> fn(u32) -> String {
        |n| format!("tri{n}")
    }
    fn area_fn(&self) -> Box<dyn Fn(f64) -> f64 + '_> {
        Box::new(move |base| base * self.0 / 2.0)
    }
}
fn describe_all<S: Shape>(shape: &S) -> String {
    let f = S::describe();
    let g: fn(u32) -> u32 = |n| n + S::SIDES;
    format!("{} {} {} {}", f(2), g(10), shape.area_fn()(3.0), shape.doubled()(3.0))
}

struct Next(fn(i32) -> (i32, Option<Next>));
fn state_a(v: i32) -> (i32, Option<Next>) {
    (v + 1, Some(Next(state_b)))
}
fn state_b(v: i32) -> (i32, Option<Next>) {
    (v * 3, if v > 20 { None } else { Some(Next(state_c)) })
}
fn state_c(v: i32) -> (i32, Option<Next>) {
    (v - 2, Some(Next(|w| (w + 100, Some(Next(state_b))))))
}

fn higher<F>(f: F) -> String
where
    F: for<'a> Fn(&'a str, &'a str) -> &'a str,
{
    let owned = String::from("owned text");
    f(&owned, "st").to_string()
}
fn returns_higher() -> impl for<'a> Fn(&'a [i32]) -> Option<&'a i32> {
    |slice| slice.iter().max()
}
fn takes_closure_taking_closure(f: impl Fn(&dyn Fn(i32) -> i32) -> i32) -> i32 {
    f(&|v| v * 2) + f(&|v| v + 1)
}
fn nested_generic<T: Copy + Into<i64>, F: Fn(T) -> T>(f: F, v: T) -> impl Fn() -> i64 {
    move || {
        let inner = |w: T| -> i64 { f(w).into() + 1 };
        inner(v) + inner(f(v))
    }
}

pub fn run(x: i32) -> String {
    let s = x % 1000;
    let mut out = Vec::new();
    out.push(table::<i32>().iter().map(|f| f(s).to_string()).collect::<Vec<_>>().join(","));
    out.push(table::<u8>().iter().map(|f| f(s as u8).to_string()).collect::<Vec<_>>().join(","));
    out.push(table::<i64>().iter().map(|f| f(s as i64).to_string()).collect::<Vec<_>>().join(","));
    let (a, b, c) = pair_table::<i32, &str>();
    out.push(format!("{} {} {}", a(s, "t"), b("t", s), c((), s, (), "t")));
    let (a, b, c) = pair_table::<(), [u8; 2]>();
    out.push(format!("{} {} {}", a((), [1, 2]), b([3, 4], ()), c((), (), (), [5, 6])));
    let (a, b, c) = pair_table::<u128, (u8, ())>();
    out.push(format!("{} {} {}", a(1 << 100, (1, ())), b((2, ()), 3), c((), 4, (), (5, ()))));
    out.push(sized_pointer::<u64>()(3));
    out.push(sized_pointer::<String>()(4));
    out.push(sized_pointer::<()>()(5));
    out.push(sized_pointer::<[u16; 3]>()(6));
    out.push(format!("{:?} {:?} {:?}", zero_arg::<i32>()(), zero_arg::<String>()(), zero_arg::<(u8, bool)>()()));
    out.push(with_phantom::<u64>(PhantomData)(PhantomData, s, PhantomData).to_string());
    out.push(with_phantom::<[u8; 3]>(PhantomData)(PhantomData, s, PhantomData).to_string());
    out.push(make_adder(s)(1).to_string());
    out.push(make_adder(1.5f64)(s as f64).to_string());
    out.push(make_adder(1u128 << 70)(s as u128).to_string());
    out.push(format!("{:?} {:?}", make_boxed(vec![s, 1])(), make_boxed("text")()));
    let composed = compose_many::<i64>(vec![Box::new(|v| v + 1), Box::new(move |v| v * s as i64), Box::new(|v| v - 3)]);
    out.push(composed(5).to_string());
    let composed = compose_many::<String>(vec![Box::new(|v| v + "a"), Box::new(|v| v.repeat(2))]);
    out.push(composed("x".to_string()));
    let mut numbers = Machine::new(s, |v| v * 2 + 1);
    out.push(numbers.run(3));
    out.push(format!("{:?}", numbers.mapper()(7)));
    let mut texts = Machine::new(String::from("a"), |v| format!("{v}b"));
    out.push(texts.run(2));
    out.push(format!("{:?}", texts.mapper()("m".to_string())));
    let mut units = Machine::new((), |_| ());
    out.push(units.run(2));
    out.push(describe_all(&Square));
    out.push(describe_all(&Triangle(s as f64)));
    let mut state = Some(Next(state_a));
    let mut value = s % 10;
    let mut trace = Vec::new();
    while let Some(Next(f)) = state {
        let (v, next) = f(value);
        value = v;
        trace.push(v);
        state = if trace.len() > 12 { None } else { next };
    }
    out.push(format!("{trace:?}"));
    out.push(higher(|a, b| if a.len() > b.len() { a } else { b }));
    out.push(higher(|_, b| b));
    out.push(format!("{:?}", returns_higher()(&[s, 3, 5])));
    out.push(takes_closure_taking_closure(|f| f(s) + f(1)).to_string());
    out.push(nested_generic(|v: i32| v + 1, s)().to_string());
    out.push(nested_generic(|v: u8| v / 2, s as u8)().to_string());
    out.join(" ")
}
