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
fn apply<F: Fn() -> String>(f: F) -> String {
    f()
}
fn apply_ptr(f: fn() -> String) -> String {
    f()
}

pub fn run(x: i32) -> String {
    match x {
        0 => here(),
        1 => outer(),
        2 => plain(),
        3 => with_args(x, (), "s"),
        4 => Thing.method(3),
        5 => Thing::assoc().to_string(),
        6 => {
            let pointer: fn() -> String = here;
            pointer()
        }
        7 => apply_ptr(here),
        8 => apply_ptr(outer),
        9 => apply(here),
        10 => apply(outer),
        11 => apply(|| here()),
        12 => apply(|| outer()),
        13 => {
            let with: fn(i32, (), &str) -> String = with_args;
            with(1, (), "p")
        }
        14 => {
            let method: fn(&Thing, u8) -> String = Thing::method;
            method(&Thing, 4)
        }
        15 => {
            let boxed_fn: Box<dyn Fn() -> String> = Box::new(here);
            boxed_fn()
        }
        16 => (0..2).map(|_| here()).collect::<Vec<_>>().join(","),
        17 => Some(1).map(|_| outer()).unwrap(),
        18 => {
            let location = Location::caller();
            format!("{}:{}:{}", location.file(), location.line(), location.column())
        }
        19 => {
            let caught = std::panic::catch_unwind(|| {
                let empty: Option<i32> = None;
                empty.unwrap()
            });
            caught.is_err().to_string()
        }
        20 => {
            let v = vec![1];
            let caught = std::panic::catch_unwind(move || v[x as usize]);
            caught.is_err().to_string()
        }
        21 => {
            let caught = std::panic::catch_unwind(|| {
                let r: Result<i32, String> = Err("bad".into());
                r.expect("expected")
            });
            caught.is_err().to_string()
        }
        _ => String::new(),
    }
}
