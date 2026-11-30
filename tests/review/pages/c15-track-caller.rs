use std::panic::Location;

#[track_caller]
fn here() -> String {
    let l = Location::caller();
    format!("{}:{}", l.line(), l.column())
}

#[track_caller]
fn outer() -> String {
    here()
}

fn plain() -> String {
    here()
}

#[track_caller]
fn with_args(a: i32, _: (), b: &str) -> String {
    format!("{a}{b}@{}", Location::caller().line())
}

struct Thing;
impl Thing {
    #[track_caller]
    fn method(&self, n: u8) -> String {
        format!("m{n}@{}", Location::caller().line())
    }
    #[track_caller]
    fn assoc() -> u32 {
        Location::caller().line()
    }
}

trait Tracked {
    #[track_caller]
    fn tracked(&self) -> u32;
    #[track_caller]
    fn defaulted(&self) -> u32 {
        Location::caller().line()
    }
}
impl Tracked for Thing {
    #[track_caller]
    fn tracked(&self) -> u32 {
        Location::caller().line()
    }
}
impl Tracked for i32 {
    fn tracked(&self) -> u32 {
        Location::caller().line() + *self as u32
    }
}

fn generic<T: Tracked>(t: &T) -> (u32, u32) {
    (t.tracked(), t.defaulted())
}
fn apply<F: Fn() -> String>(f: F) -> String {
    f()
}
fn apply_ptr(f: fn() -> String) -> String {
    f()
}

pub fn run(x: i32) -> String {
    let mut out = Vec::new();
    out.push(here());
    out.push(outer());
    out.push(plain());
    out.push(with_args(x, (), "s"));
    out.push(Thing.method(3));
    out.push(Thing::assoc().to_string());
    out.push(Thing.tracked().to_string());
    out.push(Thing.defaulted().to_string());
    out.push(5i32.tracked().to_string());
    out.push(format!("{:?}", generic(&Thing)));
    out.push(format!("{:?}", generic(&7)));
    let dynamic: &dyn Tracked = &Thing;
    out.push(dynamic.tracked().to_string());
    out.push(dynamic.defaulted().to_string());
    let boxed: Box<dyn Tracked> = Box::new(9);
    out.push(boxed.tracked().to_string());
    let pointer: fn() -> String = here;
    out.push(pointer());
    out.push(apply_ptr(here));
    out.push(apply_ptr(outer));
    out.push(apply(here));
    out.push(apply(outer));
    out.push(apply(|| here()));
    out.push(apply(|| outer()));
    let with: fn(i32, (), &str) -> String = with_args;
    out.push(with(1, (), "p"));
    let method: fn(&Thing, u8) -> String = Thing::method;
    out.push(method(&Thing, 4));
    let boxed_fn: Box<dyn Fn() -> String> = Box::new(here);
    out.push(boxed_fn());
    out.push((0..2).map(|_| here()).collect::<Vec<_>>().join(","));
    out.push(Some(1).map(|_| outer()).unwrap());
    let location = Location::caller();
    out.push(format!("{}:{}:{}", location.file(), location.line(), location.column()));
    let v: Vec<i32> = vec![1];
    let caught = std::panic::catch_unwind(|| {
        let empty: Option<i32> = None;
        empty.unwrap()
    });
    out.push(caught.is_err().to_string());
    let caught = std::panic::catch_unwind(move || v[x.unsigned_abs() as usize + 3]);
    out.push(caught.is_err().to_string());
    let caught = std::panic::catch_unwind(|| {
        let r: Result<i32, String> = Err("bad".into());
        r.expect("expected")
    });
    out.push(caught.is_err().to_string());
    out.join(" ")
}
