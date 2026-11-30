use std::fmt::{Debug, Display};
use std::rc::Rc;

trait Animal {
    fn name(&self) -> String;
    fn legs(&self, extra: u8) -> u32;
    fn rename(&mut self, to: &str);
    fn eat(self: Box<Self>) -> String;
    fn default_one(&self) -> String {
        format!("default {}", self.name())
    }
}
struct Dog {
    name: String,
}
struct Bird;
impl Animal for Dog {
    fn name(&self) -> String {
        self.name.clone()
    }
    fn legs(&self, extra: u8) -> u32 {
        4 + extra as u32
    }
    fn rename(&mut self, to: &str) {
        self.name = to.to_string();
    }
    fn eat(self: Box<Self>) -> String {
        format!("ate {}", self.name)
    }
}
impl Animal for Bird {
    fn name(&self) -> String {
        "bird".to_string()
    }
    fn legs(&self, extra: u8) -> u32 {
        2 + extra as u32
    }
    fn rename(&mut self, _: &str) {}
    fn eat(self: Box<Self>) -> String {
        "ate bird".to_string()
    }
    fn default_one(&self) -> String {
        "own".to_string()
    }
}

impl<F: Fn(i32) -> i32> Animal for F {
    fn name(&self) -> String {
        format!("closure{}", self(1))
    }
    fn legs(&self, extra: u8) -> u32 {
        self(extra as i32) as u32
    }
    fn rename(&mut self, _: &str) {}
    fn eat(self: Box<Self>) -> String {
        format!("ate closure{}", self(2))
    }
}

fn plus_ten(v: i32) -> i32 {
    v + 10
}

fn call_fn<F: Fn(i32) -> i32>(f: &F, v: i32) -> i32 {
    f(v)
}
fn call_fn_mut<F: FnMut(i32) -> i32>(f: &mut F, v: i32) -> i32 {
    f(v)
}
fn call_fn_once<F: FnOnce(i32) -> i32>(f: F, v: i32) -> i32 {
    f(v)
}
fn explicit<F: Fn(i32, u8) -> i64>(f: F) -> i64 {
    let mut by_mut = &f;
    f(3, 4) + call_two_mut(&mut by_mut) + call_two_once(&f)
}
fn call_two_mut<F: FnMut(i32, u8) -> i64>(f: &mut F) -> i64 {
    f(5, 6)
}
fn call_two_once<F: FnOnce(i32, u8) -> i64>(f: F) -> i64 {
    f(7, 8)
}
fn explicit_unit<F: Fn() -> i64>(f: F) -> i64 {
    call_unit_once(&f) + call_unit_once(f)
}
fn call_unit_once<F: FnOnce() -> i64>(f: F) -> i64 {
    f()
}

pub fn run(x: i32) -> String {
    let s = x % 1000;
    let mut out = Vec::new();
    let name: fn(&(dyn Animal + 'static)) -> String = <dyn Animal>::name;
    let legs: fn(&(dyn Animal + 'static), u8) -> u32 = <dyn Animal as Animal>::legs;
    let rename: fn(&mut (dyn Animal + 'static), &str) = <dyn Animal>::rename;
    let eat: fn(Box<dyn Animal>) -> String = <dyn Animal>::eat;
    let default_one: fn(&(dyn Animal + 'static)) -> String = <dyn Animal>::default_one;
    let mut dog = Dog { name: "rex".into() };
    out.push(name(&dog));
    out.push(name(&Bird));
    out.push(legs(&dog, 1).to_string());
    out.push(legs(&Bird, 2).to_string());
    rename(&mut dog, "max");
    out.push(name(&dog));
    out.push(default_one(&dog));
    out.push(default_one(&Bird));
    out.push(eat(Box::new(dog)));
    out.push(eat(Box::new(Bird)));
    out.push(name(&plus_ten));
    out.push(name(&(plus_ten as fn(i32) -> i32)));
    out.push(name(&move |v: i32| v + s));
    out.push(legs(&|v: i32| v * 3, 5).to_string());
    out.push(eat(Box::new(move |v: i32| v - s)));
    out.push(eat(Box::new(plus_ten)));
    let animals: Vec<Box<dyn Animal>> = vec![
        Box::new(Bird),
        Box::new(plus_ten),
        Box::new(plus_ten as fn(i32) -> i32),
        Box::new(move |v: i32| v + s),
        Box::new(Dog { name: "d".into() }),
    ];
    out.push(animals.iter().map(|a| name(&**a)).collect::<Vec<_>>().join(","));
    out.push(animals.iter().map(|a| a.legs(1).to_string()).collect::<Vec<_>>().join(","));
    out.push(animals.into_iter().map(eat).collect::<Vec<_>>().join(","));
    let static_name: fn(&Dog) -> String = <Dog as Animal>::name;
    let static_default: fn(&Bird) -> String = Animal::default_one;
    out.push(static_name(&Dog { name: "s".into() }));
    out.push(static_default(&Bird));
    let pointer: fn(i32) -> i32 = plus_ten;
    let mut pointer_mut = pointer;
    out.push(call_fn(&pointer, s).to_string());
    out.push(call_fn(&&pointer, s).to_string());
    out.push(call_fn_mut(&mut pointer_mut, s).to_string());
    out.push(call_fn_mut(&mut &pointer, s).to_string());
    out.push(call_fn_mut(&mut &mut pointer_mut, s).to_string());
    out.push(call_fn_once(pointer, s).to_string());
    out.push(call_fn_once(&pointer, s).to_string());
    out.push(call_fn_once(&mut pointer_mut, s).to_string());
    out.push(call_fn_once(Box::new(pointer), s).to_string());
    out.push(call_fn_once(Rc::new(pointer).as_ref(), s).to_string());
    out.push(explicit(|a, b| a as i64 * 10 + b as i64).to_string());
    out.push(explicit(move |a, b| a as i64 * b as i64 + s as i64).to_string());
    fn two(a: i32, b: u8) -> i64 {
        a as i64 - b as i64
    }
    out.push(explicit(two).to_string());
    out.push(explicit(two as fn(i32, u8) -> i64).to_string());
    out.push(explicit_unit(|| 5).to_string());
    out.push(explicit_unit(move || s as i64).to_string());
    let disp: fn(&i32) -> String = ToString::to_string;
    let dbg: fn(&dyn Debug) -> String = |d| format!("{d:?}");
    let dsp: fn(&dyn Display) -> String = |d| format!("{d:>5}");
    out.push(disp(&s));
    out.push(dbg(&(s, "x")));
    out.push(dsp(&s));
    out.push(dsp(&"ab"));
    let to_string: fn(&(dyn Display + 'static)) -> String = <dyn Display as ToString>::to_string;
    out.push(to_string(&1.5f64));
    let len: fn(&[u8]) -> usize = <[u8]>::len;
    let first: for<'a> fn(&'a [u8]) -> Option<&'a u8> = <[u8]>::first;
    let chars: fn(&str) -> usize = |t| t.chars().count();
    out.push(format!("{}{:?}{}", len(b"abc"), first(b"xyz"), chars("häh")));
    let unsafe_fn: unsafe fn(*const i32) -> i32 = |p| unsafe { *p + 1 };
    out.push(unsafe { unsafe_fn(&s) }.to_string());
    unsafe fn really_unsafe(a: u8, b: *const i32) -> i32 {
        unsafe { *b + a as i32 }
    }
    let ru: unsafe fn(u8, *const i32) -> i32 = really_unsafe;
    out.push(unsafe { ru(2, &s) }.to_string());
    extern "C" fn c_abi(a: i32, b: u8, c: f64) -> f64 {
        a as f64 + b as f64 + c
    }
    let cf: extern "C" fn(i32, u8, f64) -> f64 = c_abi;
    out.push(format!("{} {}", c_abi(s, 1, 0.5), cf(s, 2, 0.25)));
    extern "C" fn c_struct(p: (i32, i32)) -> i32 {
        p.0 - p.1
    }
    out.push(c_struct((s, 1)).to_string());
    out.join(" ")
}
