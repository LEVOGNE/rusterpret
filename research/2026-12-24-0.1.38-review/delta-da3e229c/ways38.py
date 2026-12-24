import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from miss38 import Small
M = '''use std::hint::black_box;
use std::sync::atomic::{AtomicU8, Ordering};

pub static LAST: AtomicU8 = AtomicU8::new(0);

pub fn imp<T: Into<u8> + Copy>(t: T) -> impl Fn(u8) -> u8 {
    move |x| x + t.into()
}

pub struct Loud<T: Into<u8> + Copy>(pub T);

impl<T: Into<u8> + Copy> Drop for Loud<T> {
    fn drop(&mut self) {
        LAST.store(self.0.into() + black_box(200), Ordering::Relaxed);
    }
}

pub fn dropper<T: Into<u8> + Copy>(t: T) -> u8 {
    {
        let _loud = Loud(t);
    }
    LAST.load(Ordering::Relaxed)
}

pub fn eat<T: Copy>(t: T, boxed: Box<dyn std::any::Any>) -> T {
    drop(boxed);
    t
}

pub fn mapped<T: Into<u8> + Copy>(v: &[T]) -> u8 {
    v.iter().map(|x| (*x).into() + black_box(200)).fold(0u8, |s, x| s.wrapping_add(x))
}

pub fn caught<T: Into<u8> + Copy + std::panic::UnwindSafe>(t: T) -> i32 {
    std::panic::catch_unwind(move || t.into() + black_box(200)).map_or(-1, |v| v as i32)
}

pub struct Held<T>(pub T);

impl<T: Into<u8> + Copy> Held<T> {
    pub const ADD: fn(T) -> u8 = |t| t.into() + black_box(200);
}

pub fn konst<T: Into<u8> + Copy>(t: T) -> u8 {
    (Held::<T>::ADD)(t)
}

#[track_caller]
pub fn tracked<T: Into<u8> + Copy>(t: T) -> u8 {
    t.into() + black_box(200)
}

pub fn through_tracked<T: Into<u8> + Copy>(t: T) -> u8 {
    tracked(t)
}

pub fn sorted<T: Into<u8> + Copy>(v: &mut [T]) -> u8 {
    v.sort_by_key(|x| (*x).into() + black_box(200));
    v[0].into()
}

pub fn once<T: Into<u8> + Copy>(t: T) -> u8 {
    static CELL: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    let _ = CELL.get();
    let lock = std::sync::OnceLock::new();
    *lock.get_or_init(|| t.into() + black_box(200))
}

pub fn spawned<T: Into<u8> + Copy + Send + 'static>(t: T) -> i32 {
    std::thread::spawn(move || t.into() + black_box(200)).join().map_or(-1, |v| v as i32)
}

pub fn formatted<T: std::fmt::Display>(t: T) -> usize {
    format!("{t}").len()
}
'''
USER = '''use std::hint::black_box;

pub fn use_it() -> u8 {
    let f = m::imp(1u8);
    let boxed: Box<dyn Fn(u8) -> u8> = Box::new(f);
    let _ = m::eat(1u8, Box::new(m::Loud(1u8)));
    let _ = (m::caught(1u8), m::konst(1u8), m::through_tracked(1u8), m::tracked(1u8), m::sorted(&mut [1u8, 2]), m::once(1u8), m::formatted(1u8), m::spawned(1u8));
    boxed(black_box(2)) + m::dropper(1u8).wrapping_sub(201) + m::mapped(&[1u8]).wrapping_sub(201)
}
'''
CALLS = [
    "{ let f: Box<dyn Fn(u8) -> u8> = Box::new(m::imp(100u8)); f(black_box(200)) }",
    "m::imp(100u8)(black_box(200))",
    "m::dropper(100u8)",
    "{ let t = m::eat(7u8, Box::new(m::Loud(100u8))); t }",
    "m::mapped(&[100u8])",
    "m::caught(100u8)",
    "m::konst(100u8)",
    "m::tracked(100u8)",
    "m::through_tracked(100u8)",
    "m::sorted(&mut [100u8, 101])",
    "m::once(100u8)",
    "m::spawned(100u8)",
    "m::formatted(black_box(7u8))",
]
s = Small(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4])
off = lambda *names: "".join(f"\n[profile.dev.package.{name}]\noverflow-checks = false\n" for name in names)
libraries, edges = {"m": M, "a": USER, "b": USER}, {"a": ["m"], "b": ["m"]}
only = sys.argv[5:]
slot = 0
for call in CALLS:
    for label, profile in (("uniform", ""), ("a off", off("a")), ("b off", off("b"))):
        slot += 1
        if only and label not in only:
            continue
        s.compare(f"`{call}`: {label}", s.work / f"w{slot}", libraries, [call, "a::use_it()", "b::use_it()"], profile, edges)
