use std::panic::{self, AssertUnwindSafe};
use std::rc::Rc;

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {} (panicking: {})", self.0, std::thread::panicking());
    }
}
fn make(name: &'static str) -> Noisy {
    println!("make {name}");
    Noisy(name)
}
fn boom(v: i32) -> i32 {
    let _g = make("in boom");
    if v >= 0 {
        panic::panic_any(v);
    }
    v
}
fn through_plain(v: i32) -> i32 {
    let _g = make("plain");
    boom(v) + 1
}
fn through_pointer(f: fn(i32) -> i32, v: i32) -> i32 {
    let _g = make("pointer");
    f(v) + 1
}
fn through_generic<F: Fn(i32) -> i32>(f: F, v: i32) -> i32 {
    let _g = make("generic");
    f(v) + 1
}
fn through_dyn(f: &dyn Fn(i32) -> i32, v: i32) -> i32 {
    let _g = make("dyn");
    f(v) + 1
}
fn through_mut(f: &mut dyn FnMut(i32) -> i32, v: i32) -> i32 {
    let _g = make("dyn mut");
    f(v) + 1
}
fn through_once(f: Box<dyn FnOnce(i32) -> i32>, v: i32) -> i32 {
    let _g = make("box once");
    f(v) + 1
}
fn through_args(a: Noisy, v: i32, b: Noisy) -> i32 {
    println!("args {} {}", a.0, b.0);
    boom(v)
}
trait Risky {
    fn risk(&self, v: i32) -> i32;
    fn risk_box(self: Box<Self>, v: i32) -> i32;
}
struct Holder(Noisy);
impl Risky for Holder {
    fn risk(&self, v: i32) -> i32 {
        let _g = make("trait method");
        boom(v)
    }
    fn risk_box(self: Box<Self>, v: i32) -> i32 {
        let _g = make("boxed trait method");
        boom(v)
    }
}
struct PanicsInDrop(&'static str, Noisy);
impl Drop for PanicsInDrop {
    fn drop(&mut self) {
        println!("drop that panics {}", self.0);
        if !std::thread::panicking() {
            panic!("from drop of {}", self.0);
        }
    }
}

fn caught<F: FnOnce() -> i32>(name: &str, f: F) -> String {
    println!("== {name}");
    let result = panic::catch_unwind(AssertUnwindSafe(f));
    println!("== end {name}");
    match result {
        Ok(v) => format!("{name}=ok{v}"),
        Err(payload) => {
            if let Some(v) = payload.downcast_ref::<i32>() {
                format!("{name}=i32:{v}")
            } else if let Some(v) = payload.downcast_ref::<&str>() {
                format!("{name}=str:{v}")
            } else if let Some(v) = payload.downcast_ref::<String>() {
                format!("{name}=string:{v}")
            } else {
                format!("{name}=other")
            }
        }
    }
}

pub fn run(x: i32) -> String {
    let v = x % 100;
    let mut out = Vec::new();
    out.push(caught("plain", || through_plain(v)));
    out.push(caught("pointer", || through_pointer(boom, v)));
    out.push(caught("pointer closure", || through_pointer(|w| boom(w) + 1, v)));
    out.push(caught("generic item", || through_generic(boom, v)));
    out.push(caught("generic closure", || {
        let captured = make("captured by ref");
        through_generic(
            |w| {
                let _ = &captured;
                boom(w)
            },
            v,
        )
    }));
    out.push(caught("generic move", || {
        let captured = make("captured by move");
        through_generic(
            move |w| {
                let _ = &captured;
                boom(w)
            },
            v,
        )
    }));
    out.push(caught("dyn", || through_dyn(&boom, v)));
    out.push(caught("dyn closure", || {
        let captured = make("dyn captured");
        through_dyn(&move |w| boom(w) + captured.0.len() as i32, v)
    }));
    out.push(caught("dyn mut", || {
        let mut calls = 0;
        through_mut(
            &mut |w| {
                calls += 1;
                boom(w)
            },
            v,
        )
    }));
    out.push(caught("box once", || {
        let captured = make("once captured");
        through_once(
            Box::new(move |w| {
                let _moved = captured;
                boom(w)
            }),
            v,
        )
    }));
    out.push(caught("args", || through_args(make("first"), v, make("third"))));
    out.push(caught("argument panics", || through_args(make("first"), boom(v), make("never made"))));
    out.push(caught("trait object", || {
        let holder: Box<dyn Risky> = Box::new(Holder(make("held")));
        holder.risk(v)
    }));
    out.push(caught("boxed self", || {
        let holder: Box<dyn Risky> = Box::new(Holder(make("held")));
        holder.risk_box(v)
    }));
    out.push(caught("rc", || {
        let shared = Rc::new(make("shared"));
        let other = Rc::clone(&shared);
        let n = through_generic(move |w| boom(w) + other.0.len() as i32, v);
        n + shared.0.len() as i32
    }));
    out.push(caught("iterator", || {
        let _g = make("around iterator");
        [make("i0"), make("i1"), make("i2")]
            .into_iter()
            .enumerate()
            .map(|(i, n)| if i == 1 { boom(v) } else { n.0.len() as i32 })
            .sum()
    }));
    out.push(caught("collect", || {
        let list: Vec<Noisy> = ["c0", "c1", "c2"]
            .into_iter()
            .map(|name| {
                if name == "c2" {
                    boom(v);
                }
                make(name)
            })
            .collect();
        list.len() as i32
    }));
    out.push(caught("array", || {
        let list = [make("a0"), make("a1"), Noisy(if boom(v) < 0 { "a2" } else { "never" })];
        list.len() as i32
    }));
    out.push(caught("sort", || {
        let mut list = vec![3, 1, 2, 5, 4];
        let _g = make("around sort");
        list.sort_by(|a, b| {
            if *a == 5 || *b == 5 {
                boom(v);
            }
            a.cmp(b)
        });
        list[0]
    }));
    out.push(caught("nested", || {
        let _outer = make("outer");
        let inner = panic::catch_unwind(|| {
            let _inner = make("inner");
            boom(1)
        });
        println!("inner caught {}", inner.is_err());
        boom(v)
    }));
    out.push(caught("resume", || {
        let _outer = make("outer");
        let inner = panic::catch_unwind(|| boom(7));
        match inner {
            Ok(n) => n,
            Err(payload) => {
                let _g = make("before resume");
                panic::resume_unwind(payload)
            }
        }
    }));
    out.push(caught("drop panics", || {
        let _a = make("a");
        let _b = PanicsInDrop("b", make("field of b"));
        let _c = make("c");
        v
    }));
    out.push(caught("drop panics in argument", || {
        fn swallow(_: PanicsInDrop, n: Noisy) -> i32 {
            println!("swallow {}", n.0);
            1
        }
        swallow(PanicsInDrop("argument", make("its field")), make("second argument"))
    }));
    out.push(caught("message", || {
        let _g = make("guard");
        if v >= 0 {
            panic!("formatted {} and {:?}", v, "text");
        }
        v
    }));
    out.push(caught("static message", || {
        let _g = make("guard");
        if v >= 0 {
            panic!("static text");
        }
        v
    }));
    out.join(" ")
}
