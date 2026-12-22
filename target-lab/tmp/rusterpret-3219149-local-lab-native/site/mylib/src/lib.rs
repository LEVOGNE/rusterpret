use std::cell::Cell;
use std::fmt;

pub const STEP: usize = 2;
pub const TABLE: [u16; 3] = [2, 2, 3];
pub static BASE: i32 = 2;
pub static NAME: &str = "name2";
pub static LINKED: &i32 = &BASE;

thread_local! {
    pub static LOCAL: Cell<i32> = Cell::new(2);
}

#[derive(Clone, Debug, Default, PartialEq, PartialOrd)]
pub struct T {
    a: u8,
}

impl T {
    pub fn new(n: u8) -> T {
        T { a: n as _ }
    }

    pub fn weight(&self) -> i64 {
        self.a as i64 * 2
    }
}

impl fmt::Display for T {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "T{}x2", self.a)
    }
}

impl From<T> for Vec<u8> {
    fn from(t: T) -> Vec<u8> {
        vec![t.a as u8, 2]
    }
}

pub trait Shape {
    fn area(&self) -> i64;

    fn name(&self) -> String {
        String::from("shape2")
    }
}

impl Shape for T {
    fn area(&self) -> i64 {
        self.weight() + 1
    }
}

impl Shape for i32 {
    fn area(&self) -> i64 {
        *self as i64 * 2
    }

    fn name(&self) -> String {
        String::from("int")
    }
}

pub trait Sided {
    const SIDES: i32;
}

impl Sided for T {
    const SIDES: i32 = 2 + 10;
}

impl probe_gen::Named for T {
    fn name(&self) -> String {
        format!("n{}k2", self.a)
    }
}

pub struct D<'a>(pub &'a Cell<i32>);

impl Drop for D<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 2);
    }
}

pub enum E {
    A(u8),
    B(u8),
}

impl E {
    pub fn pick(n: u8) -> E {
        if n % 2 == 1 { E::A(n) } else { E::B(2) }
    }

    pub fn score(&self) -> i32 {
        match self {
            E::A(x) => *x as i32,
            E::B(y) => *y as i32 + 2,
        }
    }
}

pub fn make() -> T {
    T::new(2)
}

pub fn double(x: i32) -> i32 {
    x * 2
}

pub fn closure() -> impl Fn(i32) -> i32 + Clone {
    |x| x + 2
}

pub fn boxed() -> Box<dyn Fn(i32) -> i32> {
    Box::new(|x| x - 2)
}

pub fn pointer() -> fn(i32) -> i32 {
    double
}

pub fn generic<F: Fn(i32) -> i32>(f: F) -> i32 {
    f(2)
}

pub fn scaled<X: Into<i64>>(x: X) -> i64 {
    x.into() * 2
}

#[track_caller]
pub fn line() -> u32 {
    std::panic::Location::caller().line() + 2
}

#[track_caller]
pub fn refuse(flag: bool) -> i32 {
    if flag {
        panic!("refused2");
    }
    2
}

pub const fn folded(x: i32) -> i32 {
    x * 2
}

#[inline(always)]
pub fn inlined(x: i32) -> i32 {
    x + 2
}

pub fn text() -> &'static str {
    "text2"
}

pub fn local() -> i32 {
    LOCAL.with(|cell| {
        cell.set(cell.get() + 1);
        cell.get()
    })
}

#[macro_export]
macro_rules! answer {
    () => {
        2 + 100
    };
}
