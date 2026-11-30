use std::ops::{Add, Index, Neg};
use std::panic::Location;

#[derive(Clone, Copy)]
struct Num(u32);
impl Add for Num {
    type Output = u32;
    #[track_caller]
    fn add(self, _: Num) -> u32 {
        let l = Location::caller();
        l.line() * 1000 + l.column()
    }
}
impl Neg for Num {
    type Output = u32;
    #[track_caller]
    fn neg(self) -> u32 {
        let l = Location::caller();
        l.line() * 1000 + l.column()
    }
}
impl Index<usize> for Num {
    type Output = str;
    #[track_caller]
    fn index(&self, _: usize) -> &str {
        let l = Location::caller();
        if l.column() > 20 { "far" } else { "near" }
    }
}
impl Num {
    #[track_caller]
    fn at(self) -> u32 {
        let l = Location::caller();
        l.line() * 1000 + l.column()
    }
    #[track_caller]
    fn with(self, _: u32) -> u32 {
        let l = Location::caller();
        l.line() * 1000 + l.column()
    }
    fn plain(self) -> Num {
        self
    }
}
#[track_caller]
fn free() -> u32 {
    let l = Location::caller();
    l.line() * 1000 + l.column()
}
fn untracked() -> u32 {
    let l = Location::caller();
    l.line() * 1000 + l.column()
}
macro_rules! through_macro {
    () => {
        free()
    };
}
macro_rules! method_macro {
    ($e:expr) => {
        $e.at()
    };
}
macro_rules! position {
    () => {
        line!() * 1000 + column!()
    };
}

pub fn run(x: i32) -> u32 {
    let n = Num(x as u32);
    match x {
        0 => free(),
        1 => untracked(),
        2 => n.at(),
        3 => n.plain().at(),
        4 => Num::at(n),
        5 => n + n,
        6 => -n,
        7 => n[0].len() as u32,
        8 => through_macro!(),
        9 => method_macro!(n),
        10 => method_macro!(n.plain().plain()),
        11 => position!(),
        12 => line!() * 1000 + column!(),
        13 => n.with(free()),
        14 => n.plain().with(n.plain().at()),
        15 => (n).at(),
        16 => { n }.at(),
        17 => [n, n][0].at(),
        18 => Some(n).map(|m| m.at()).unwrap(),
        19 => Some(n).map(Num::at).unwrap(),
        20 => {
            let f = Num::at;
            f(n)
        }
        21 => (&n).plain().at(),
        22 => Box::new(n).at(),
        23 => std::iter::once(n).map(|m| m.plain().at()).sum(),
        24 => {
            let v: Vec<u32> = vec![];
            let l = std::panic::catch_unwind(|| v.iter().copied().next().unwrap());
            l.is_err() as u32
        }
        25 => {
            let l = Location::caller();
            l.line() * 1000 + l.column()
        }
        26 => file!().len() as u32 + module_path!().len() as u32,
        27 => {
            let text = "12a";
            let l = std::panic::catch_unwind(|| text.parse::<u32>().expect("a number"));
            l.is_err() as u32
        }
        _ => 0,
    }
}
