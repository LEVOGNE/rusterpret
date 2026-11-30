use std::any::Any;
use std::cell::RefCell;
use std::fmt::{Debug, Display};
use std::pin::Pin;
use std::ptr::NonNull;
use std::rc::{Rc, Weak};
use std::sync::Arc;

trait A {
    fn a(&self) -> String;
    fn a_mut(&mut self) -> i32;
}
trait Z {
    fn z(&self) -> String;
}
trait Y {
    fn y(&self) -> String;
    fn y2(&self) -> String {
        format!("y2[{}]", self.y())
    }
}
trait X<T> {
    fn x(&self, v: T) -> String;
}
trait B: A + Z {
    fn b(&self) -> String;
}
trait C: Y + B + X<u8> + X<&'static str> {
    fn c(&self) -> String;
}
trait D: Debug + C + Display + Any + Iterator<Item = i32> {
    fn d(&self) -> String;
    fn d_box(self: Box<Self>) -> String;
}
trait Callable: Fn(i32) -> i32 {
    fn label(&self) -> &'static str {
        "callable"
    }
}
impl<F: Fn(i32) -> i32> Callable for F {}
trait CallableMut: FnMut() -> i32 {}
impl<F: FnMut() -> i32> CallableMut for F {}
trait CallableOnce: FnOnce(String) -> usize {}
impl<F: FnOnce(String) -> usize> CallableOnce for F {}

#[derive(Debug)]
struct Impl1 {
    n: i32,
}
#[derive(Debug)]
struct Impl2 {
    pad: [u64; 4],
    n: i32,
    text: String,
}
macro_rules! implement {
    ($t:ident, $tag:literal) => {
        impl A for $t {
            fn a(&self) -> String {
                format!("{}a{}", $tag, self.n)
            }
            fn a_mut(&mut self) -> i32 {
                self.n += 1;
                self.n
            }
        }
        impl Z for $t {
            fn z(&self) -> String {
                format!("{}z{}", $tag, self.n)
            }
        }
        impl Y for $t {
            fn y(&self) -> String {
                format!("{}y{}", $tag, self.n)
            }
        }
        impl X<u8> for $t {
            fn x(&self, v: u8) -> String {
                format!("{}xu8:{}", $tag, v as i32 + self.n)
            }
        }
        impl X<&'static str> for $t {
            fn x(&self, v: &'static str) -> String {
                format!("{}xstr:{}{}", $tag, v, self.n)
            }
        }
        impl B for $t {
            fn b(&self) -> String {
                format!("{}b{}", $tag, self.n)
            }
        }
        impl C for $t {
            fn c(&self) -> String {
                format!("{}c{}", $tag, self.n)
            }
        }
        impl D for $t {
            fn d(&self) -> String {
                format!("{}d{}", $tag, self.n)
            }
            fn d_box(self: Box<Self>) -> String {
                format!("{}dbox{}", $tag, self.n)
            }
        }
        impl Display for $t {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}display{}", $tag, self.n)
            }
        }
        impl Iterator for $t {
            type Item = i32;
            fn next(&mut self) -> Option<i32> {
                if self.n > 3 {
                    None
                } else {
                    self.n += 1;
                    Some(self.n * 10)
                }
            }
        }
    };
}
implement!(Impl1, "1");
implement!(Impl2, "2");

fn make(which: usize, n: i32) -> Box<dyn D> {
    if which == 0 { Box::new(Impl1 { n }) } else { Box::new(Impl2 { pad: [9; 4], n, text: "two".into() }) }
}

pub fn run(x: i32) -> String {
    let n = x.rem_euclid(3);
    let mut out = Vec::new();
    for which in 0..2 {
        let d = make(which, n);
        let d_ref: &dyn D = &*d;
        let c_ref: &dyn C = d_ref;
        let b_ref: &dyn B = d_ref;
        let b_via_c: &dyn B = c_ref;
        let a_ref: &dyn A = d_ref;
        let a_via_b: &dyn A = b_ref;
        let a_via_c: &dyn A = c_ref;
        let z_ref: &dyn Z = d_ref;
        let z_via_b: &dyn Z = b_via_c;
        let y_ref: &dyn Y = d_ref;
        let y_via_c: &dyn Y = c_ref;
        let xu: &dyn X<u8> = d_ref;
        let xs: &dyn X<&'static str> = c_ref;
        let display: &dyn Display = d_ref;
        let debug: &dyn Debug = d_ref;
        let any: &dyn Any = d_ref;
        out.push(format!("{} {} {} {}", d_ref.d(), c_ref.c(), b_ref.b(), b_via_c.b()));
        out.push(format!("{} {} {}", a_ref.a(), a_via_b.a(), a_via_c.a()));
        out.push(format!("{} {} {} {} {}", z_ref.z(), z_via_b.z(), y_ref.y(), y_via_c.y2(), d_ref.y2()));
        out.push(format!("{} {} {} {}", xu.x(5), xs.x("s"), X::<u8>::x(d_ref, 1), X::<&str>::x(c_ref, "t")));
        out.push(format!("{display} {debug:?} {} {}", any.is::<Impl1>(), any.is::<Impl2>()));
        out.push(format!("{} {} {}", d_ref.a(), d_ref.z(), c_ref.z()));
        let mut d = d;
        {
            let iter: &mut dyn Iterator<Item = i32> = &mut *d;
            out.push(format!("{:?}", iter.take(2).collect::<Vec<_>>()));
        }
        {
            let a_mut: &mut dyn A = &mut *d;
            out.push(a_mut.a_mut().to_string());
            let c_mut: &mut dyn C = &mut *d;
            let b_mut: &mut dyn B = c_mut;
            let a_mut: &mut dyn A = b_mut;
            out.push(a_mut.a_mut().to_string());
        }
        out.push(format!("{:?}", d.by_ref().collect::<Vec<_>>()));
        out.push(d.d_box());
        let boxed_c: Box<dyn C> = make(which, n);
        let boxed_b: Box<dyn B> = boxed_c;
        let boxed_z: Box<dyn Z> = boxed_b;
        out.push(boxed_z.z());
        let boxed_iter: Box<dyn Iterator<Item = i32>> = make(which, n);
        out.push(boxed_iter.sum::<i32>().to_string());
        let boxed_x: Box<dyn X<&'static str>> = make(which, n);
        out.push(boxed_x.x("boxed"));
        let boxed_any: Box<dyn Any> = make(which, n);
        out.push(format!("{:?}", boxed_any.downcast::<Impl2>().map(|i| i.text.clone()).ok()));
        let rc: Rc<dyn D> = Rc::from(make(which, n));
        let weak_d: Weak<dyn D> = Rc::downgrade(&rc);
        let weak_y: Weak<dyn Y> = weak_d.clone();
        let weak_a: Weak<dyn A> = weak_d.clone();
        out.push(format!("{} {}", weak_y.upgrade().map_or("gone".to_string(), |y| y.y()), weak_a.upgrade().map_or("gone".to_string(), |a| a.a())));
        let rc_z: Rc<dyn Z> = rc.clone();
        let rc_any: Rc<dyn Any> = rc.clone();
        out.push(format!("{} {} {}", rc_z.z(), rc_any.is::<Impl1>(), Rc::strong_count(&rc)));
        drop((rc, rc_z, rc_any));
        out.push(format!("{}", weak_y.upgrade().is_none()));
        let arc: Arc<dyn D> = Arc::from(make(which, n));
        let arc_y: Arc<dyn Y> = arc.clone();
        let arc_xu: Arc<dyn X<u8>> = arc;
        out.push(format!("{} {}", arc_y.y2(), arc_xu.x(9)));
        let cell: Rc<RefCell<dyn D>> = if which == 0 {
            Rc::new(RefCell::new(Impl1 { n }))
        } else {
            Rc::new(RefCell::new(Impl2 { pad: [1; 4], n, text: "cell".into() }))
        };
        let cell_a: Rc<RefCell<dyn A>> = cell.clone();
        let cell_y: Rc<RefCell<dyn Y>> = cell.clone();
        let bumped = cell_a.borrow_mut().a_mut();
        let y_text = cell_y.borrow().y();
        out.push(format!("{bumped} {y_text} {}", cell.borrow().d()));
        let mut pinned: Pin<Box<dyn D>> = Box::into_pin(make(which, n));
        let pinned_a: Pin<&mut dyn A> = pinned.as_mut();
        out.push(unsafe { pinned_a.get_unchecked_mut() }.a_mut().to_string());
        let pinned_c: Pin<Box<dyn C>> = pinned;
        out.push(pinned_c.c());
        let mut owned = make(which, n);
        let non_null: NonNull<dyn D> = NonNull::from(&mut *owned);
        let non_null_y: NonNull<dyn Y> = non_null;
        let non_null_a: NonNull<dyn A> = non_null;
        let raw_z: *const dyn Z = non_null.as_ptr();
        unsafe {
            out.push(format!("{} {} {}", non_null_y.as_ref().y(), (*non_null_a.as_ptr()).a_mut(), (*raw_z).z()));
        }
        let sendable: Box<dyn D + Send> = if which == 0 { Box::new(Impl1 { n }) } else { Box::new(Impl2 { pad: [0; 4], n, text: String::new() }) };
        let plain: Box<dyn D> = sendable;
        let plain_b: Box<dyn B> = plain;
        out.push(plain_b.b());
    }
    let offset = n;
    let closure = move |v: i32| v * 2 + offset;
    let callable: &dyn Callable = &closure;
    let as_fn: &dyn Fn(i32) -> i32 = callable;
    out.push(format!("{} {} {}", callable(1), as_fn(2), callable.label()));
    let boxed_callable: Box<dyn Callable> = Box::new(|v| v - 1);
    out.push(boxed_callable(10).to_string());
    let boxed_fn: Box<dyn Fn(i32) -> i32> = boxed_callable;
    out.push(boxed_fn(20).to_string());
    let item_callable: &dyn Callable = &i32::abs;
    out.push(item_callable(-7).to_string());
    let pointer: fn(i32) -> i32 = |v| v + 100;
    let pointer_callable: &dyn Callable = &pointer;
    let pointer_fn: &dyn Fn(i32) -> i32 = pointer_callable;
    out.push(format!("{} {}", pointer_callable(1), pointer_fn(2)));
    let mut count = 0;
    let mut counter = || {
        count += 1;
        count
    };
    {
        let callable_mut: &mut dyn CallableMut = &mut counter;
        callable_mut();
        let as_fn_mut: &mut dyn FnMut() -> i32 = callable_mut;
        as_fn_mut();
    }
    out.push(count.to_string());
    let prefix = String::from("pre");
    let callable_once: Box<dyn CallableOnce> = Box::new(move |s| s.len() + prefix.len());
    out.push(callable_once("four".to_string()).to_string());
    let prefix = String::from("p");
    let callable_once: Box<dyn CallableOnce> = Box::new(move |s| s.len() * prefix.len());
    let as_fn_once: Box<dyn FnOnce(String) -> usize> = callable_once;
    out.push(as_fn_once("seven".to_string()).to_string());
    out.join(" ")
}
