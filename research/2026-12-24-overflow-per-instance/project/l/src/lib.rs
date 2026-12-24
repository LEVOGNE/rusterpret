use std::hint::black_box;
use std::ops::Add;

pub fn plain_add(a: u8, b: u8) -> u8 {
    a + b
}

#[inline]
pub fn inline_add(a: u8, b: u8) -> u8 {
    a + b
}

pub fn generic_trait_add<T: Add<Output = T>>(a: T, b: T) -> T {
    a + b
}

pub fn generic_own<T: Into<u32>>(a: T) -> u8 {
    let x = a.into() as u8;
    x + black_box(200)
}

pub fn sum_inside(v: &[u8]) -> u8 {
    v.iter().sum()
}

pub fn sum_generic<I: Iterator<Item = u8>>(i: I) -> u8 {
    i.sum()
}

pub fn pow_inside(a: u8) -> u8 {
    a.pow(3)
}

pub fn pow_generic<T: Into<u32>>(a: T) -> u8 {
    (a.into() as u8).pow(3)
}

pub fn shared() -> u8 {
    black_box([200u8, 100]).iter().copied().sum()
}

pub fn closure_inside(a: u8) -> u8 {
    let f = |x: u8| x + black_box(200);
    f(a)
}

pub fn neg_inside(a: i8) -> i8 {
    -a
}

pub fn shl_inside(a: u8, by: u32) -> u8 {
    a << by
}
