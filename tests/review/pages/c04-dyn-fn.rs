use std::rc::Rc;
use std::sync::Arc;

fn plain(a: i32, b: i32) -> i32 {
    a.wrapping_mul(3).wrapping_add(b)
}

fn boxed_fn(n: i32) -> Box<dyn Fn(i32, i32) -> i32> {
    match n.rem_euclid(4) {
        0 => Box::new(plain),
        1 => Box::new(|a, b| a.wrapping_sub(b)),
        2 => Box::new(move |a, b| a.wrapping_add(b).wrapping_add(n)),
        _ => Box::new(plain as fn(i32, i32) -> i32),
    }
}

fn run_ref(f: &dyn Fn(i32, i32) -> i32, a: i32) -> i32 {
    f(a, 2)
}
fn run_mut(f: &mut dyn FnMut(i32) -> i32, a: i32) -> i32 {
    f(a) + f(a)
}
fn run_once(f: Box<dyn FnOnce(String) -> usize>, s: &str) -> usize {
    f(s.to_string())
}
fn run_generic<F: Fn(i32, i32) -> i32 + ?Sized>(f: &F, a: i32) -> i32 {
    f(a, 5)
}
fn run_generic_box<F: FnOnce(i32, i32) -> i32>(f: F, a: i32) -> i32 {
    f(a, 6)
}

pub fn run(x: i32) -> String {
    let mut out = Vec::new();
    let small = x % 1000;
    for n in 0..4 {
        let f = boxed_fn(n);
        out.push(f(small, 1).to_string());
        out.push(run_ref(&*f, small).to_string());
        out.push(run_ref(&f, small).to_string());
        out.push(run_generic(&*f, small).to_string());
        out.push(run_generic(&f, small).to_string());
        out.push(run_generic_box(&f, small).to_string());
        out.push(run_generic_box(f, small).to_string());
    }
    let mut count = 0;
    let mut bump = |v: i32| {
        count += 1;
        v + count
    };
    out.push(run_mut(&mut bump, small).to_string());
    let mut boxed_mut: Box<dyn FnMut(i32) -> i32> = Box::new(bump);
    out.push(boxed_mut(small).to_string());
    out.push(run_mut(&mut *boxed_mut, small).to_string());
    out.push(run_mut(&mut boxed_mut, small).to_string());
    drop(boxed_mut);
    out.push(count.to_string());
    let prefix = String::from("pre");
    out.push(run_once(Box::new(move |s| s.len() + prefix.len()), "abc").to_string());
    out.push(run_once(Box::new(|s| s.len()), "abcd").to_string());
    out.push(run_once(Box::new(String::len as fn(&String) -> usize).pipe(), "abcde").to_string());
    let rc: Rc<dyn Fn(i32) -> i32> = Rc::new(move |v| v + small);
    let rc2 = rc.clone();
    out.push((rc(1) + rc2(2)).to_string());
    let arc: Arc<dyn Fn(&str) -> String + Send + Sync> = Arc::new(|s| s.to_uppercase());
    out.push(arc("shout"));
    let list: Vec<Box<dyn Fn(i32) -> i32>> = vec![
        Box::new(|v| v + 1),
        Box::new(move |v| v * small),
        Box::new(i32::wrapping_neg),
        Box::new(i32::abs as fn(i32) -> i32),
    ];
    out.push(list.iter().fold(3, |a, f| f(a)).to_string());
    let mut muts: Vec<Box<dyn FnMut() -> i32>> = Vec::new();
    for i in 0..3 {
        let mut n = i;
        muts.push(Box::new(move || {
            n += 10;
            n
        }));
    }
    let mut sum = 0;
    for _ in 0..2 {
        for f in muts.iter_mut() {
            sum += f();
        }
    }
    out.push(sum.to_string());
    let onces: Vec<Box<dyn FnOnce() -> String>> = vec![
        Box::new(|| String::from("a")),
        Box::new(move || small.to_string()),
        Box::new(String::new),
    ];
    out.push(onces.into_iter().map(|f| f()).collect::<Vec<_>>().join("|"));
    let nested: Box<dyn Fn(i32) -> Box<dyn Fn(i32) -> i32>> = Box::new(|a| Box::new(move |b| a * b));
    out.push(nested(small)(3).to_string());
    let boxed_box: Box<Box<dyn Fn(i32) -> i32>> = Box::new(Box::new(|v| v + 2));
    out.push(boxed_box(small).to_string());
    let dyn_ref: &dyn Fn(i32) -> i32 = &**boxed_box;
    let dyn_ref_ref: &&dyn Fn(i32) -> i32 = &dyn_ref;
    out.push(dyn_ref_ref(small).to_string());
    let zero_args: Box<dyn Fn() -> i32> = Box::new(|| 42);
    out.push(zero_args().to_string());
    let unit_arg: Box<dyn Fn(()) -> i32> = Box::new(|()| 43);
    out.push(unit_arg(()).to_string());
    let many: Box<dyn Fn(u8, (), i64, (), u16, &str) -> String> =
        Box::new(|a, (), b, (), c, d| format!("{a}{b}{c}{d}"));
    out.push(many(1, (), -2, (), 3, "x"));
    let once_many: Box<dyn FnOnce((), u128, ()) -> u128> = Box::new(|(), v, ()| v + 1);
    out.push(once_many((), 1 << 100, ()).to_string());
    out.join(" ")
}

trait Pipe {
    fn pipe(self) -> Box<dyn FnOnce(String) -> usize>;
}
impl Pipe for Box<fn(&String) -> usize> {
    fn pipe(self) -> Box<dyn FnOnce(String) -> usize> {
        Box::new(move |s| (*self)(&s))
    }
}
