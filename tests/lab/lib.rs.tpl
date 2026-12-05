use std::cell::Cell;
use std::fmt;

pub const STEP: usize = @N@;
pub const TABLE: [u16; 3] = [@K@, 2, 3];
pub static BASE: i32 = @K@;
pub static NAME: &str = "name@K@";
pub static LINKED: &i32 = &BASE;

thread_local! {
    pub static LOCAL: Cell<i32> = Cell::new(@K@);
}

#[derive(Clone, Debug, Default, PartialEq, PartialOrd)]
pub struct T {
    @FIELDS@
}

impl T {
    pub fn new(n: u8) -> T {
        T { @INIT@ }
    }

    pub fn weight(&self) -> i64 {
        self.a as i64 * @K@
    }
}

impl fmt::Display for T {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "T{}x@K@", self.a)
    }
}

impl From<T> for Vec<u8> {
    fn from(t: T) -> Vec<u8> {
        vec![t.a as u8, @K@]
    }
}

pub trait Shape {
    fn area(&self) -> i64;

    fn name(&self) -> String {
        String::from("shape@K@")
    }
}

impl Shape for T {
    fn area(&self) -> i64 {
        self.weight() + 1
    }
}

impl Shape for i32 {
    fn area(&self) -> i64 {
        *self as i64 * @K@
    }

    fn name(&self) -> String {
        String::from("int")
    }
}

pub trait Sided {
    const SIDES: i32;
}

impl Sided for T {
    const SIDES: i32 = @K@ + 10;
}

impl probe_gen::Named for T {
    fn name(&self) -> String {
        format!("n{}k@K@", self.a)
    }
}

pub struct D<'a>(pub &'a Cell<i32>);

impl Drop for D<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() + @K@);
    }
}

pub enum E {
    A(u8),
    B(@BTYPE@),
}

impl E {
    pub fn pick(n: u8) -> E {
        if n % 2 == 1 { E::A(n) } else { E::B(@K@) }
    }

    pub fn score(&self) -> i32 {
        match self {
            E::A(x) => *x as i32,
            E::B(y) => *y as i32 + @K@,
        }
    }
}

pub fn make() -> T {
    T::new(@K@)
}

pub fn double(x: i32) -> i32 {
    x * @K@
}

pub fn closure() -> impl Fn(i32) -> i32 + Clone {
    |x| x + @K@
}

pub fn boxed() -> Box<dyn Fn(i32) -> i32> {
    Box::new(|x| x - @K@)
}

pub fn pointer() -> fn(i32) -> i32 {
    double
}

pub fn generic<F: Fn(i32) -> i32>(f: F) -> i32 {
    f(@K@)
}

pub fn scaled<X: Into<i64>>(x: X) -> i64 {
    x.into() * @K@
}

#[track_caller]
pub fn line() -> u32 {
    std::panic::Location::caller().line() + @K@
}

#[track_caller]
pub fn refuse(flag: bool) -> i32 {
    if flag {
        panic!("refused@K@");
    }
    @K@
}

pub const fn folded(x: i32) -> i32 {
    x * @K@
}

#[inline(always)]
pub fn inlined(x: i32) -> i32 {
    x + @K@
}

pub fn text() -> &'static str {
    "text@K@"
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
        @K@ + 100
    };
}
