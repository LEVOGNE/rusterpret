fn add_one(v: i32) -> i32 {
    v.wrapping_add(1)
}
fn double(v: i32) -> i32 {
    v.wrapping_mul(2)
}
fn negate(v: i32) -> i32 {
    v.wrapping_neg()
}
fn nothing() {}
fn unit_in(_: ()) -> i32 {
    5
}
fn generic<T: std::fmt::Debug>(v: T) -> String {
    format!("{v:?}")
}

struct Holder<F> {
    f: F,
    tag: u8,
}

struct Pointers {
    first: fn(i32) -> i32,
    tag: u8,
    second: fn(i32) -> i32,
}

enum Step {
    Plain(fn(i32) -> i32),
    Twice(fn(i32) -> i32, u8),
    Named { f: fn(i32) -> i32, n: i64 },
    None,
}

static TABLE: [fn(i32) -> i32; 3] = [add_one, double, negate];
static SINGLE: fn(i32) -> i32 = double;
static PAIRS: [(u8, fn(i32) -> i32); 2] = [(1, add_one), (2, negate)];
static OPTIONAL: Option<fn(i32) -> i32> = Some(negate);
const CONST_F: fn(i32) -> i32 = add_one;
const CONST_TABLE: &[fn(i32) -> i32] = &[negate, double];

trait HasFn {
    const F: fn(i32) -> i32;
    fn get() -> fn(i32) -> i32;
}
struct A;
struct B;
impl HasFn for A {
    const F: fn(i32) -> i32 = add_one;
    fn get() -> fn(i32) -> i32 {
        double
    }
}
impl HasFn for B {
    const F: fn(i32) -> i32 = |v| v.wrapping_sub(100);
    fn get() -> fn(i32) -> i32 {
        |v| v.wrapping_add(100)
    }
}

fn pick(which: i32) -> fn(i32) -> i32 {
    match which.rem_euclid(3) {
        0 => add_one,
        1 => double,
        _ => negate,
    }
}
fn pick_item() -> impl Fn(i32) -> i32 {
    double
}
fn pick_pick() -> fn(i32) -> fn(i32) -> i32 {
    pick
}
fn apply<F: Fn(i32) -> i32>(f: F, v: i32) -> i32 {
    f(v)
}
fn apply_mut<F: FnMut(i32) -> i32>(mut f: F, v: i32) -> i32 {
    f(v)
}
fn apply_once<F: FnOnce(i32) -> i32>(f: F, v: i32) -> i32 {
    f(v)
}
fn apply_ref<F: Fn(i32) -> i32 + ?Sized>(f: &F, v: i32) -> i32 {
    f(v)
}
fn apply_ptr(f: fn(i32) -> i32, v: i32) -> i32 {
    f(v)
}
fn through<H: HasFn>(v: i32) -> i32 {
    (H::F)(H::get()(v))
}

pub fn run(x: i32) -> String {
    let mut out = Vec::new();
    let item = add_one;
    let copy = item;
    out.push(item(x).to_string());
    out.push(copy(x).to_string());
    out.push(std::mem::size_of_val(&item).to_string());
    let holder = Holder { f: double, tag: 9 };
    out.push(((holder.f)(x) + holder.tag as i32).to_string());
    let holder_ptr: Holder<fn(i32) -> i32> = Holder { f: double, tag: 9 };
    out.push(((holder_ptr.f)(x) + holder_ptr.tag as i32).to_string());
    let tuple = (add_one, 3u8, double, (), negate);
    out.push((tuple.0(x) + tuple.2(x) + tuple.4(x) + tuple.1 as i32).to_string());
    let arr = [add_one as fn(i32) -> i32, double, negate];
    out.push(arr.iter().map(|f| f(x).to_string()).collect::<Vec<_>>().join(","));
    let same = [double; 4];
    out.push(same.iter().fold(1, |a, f| f(a)).to_string());
    let p = Pointers { first: add_one, tag: 200, second: negate };
    out.push(format!("{}/{}/{}", (p.first)(x), p.tag, (p.second)(x)));
    let steps = [
        Step::Plain(add_one),
        Step::Twice(double, 3),
        Step::Named { f: negate, n: 40 },
        Step::None,
    ];
    let mut v = x;
    for step in &steps {
        v = match step {
            Step::Plain(f) => f(v),
            Step::Twice(f, n) => f(f(v)).wrapping_add(*n as i32),
            Step::Named { f, n } => f(v).wrapping_add(*n as i32),
            Step::None => v,
        };
    }
    out.push(v.to_string());
    out.push(TABLE.iter().fold(x, |a, f| f(a)).to_string());
    out.push(SINGLE(x).to_string());
    out.push(PAIRS.iter().map(|(n, f)| f(x) * *n as i32).sum::<i32>().to_string());
    out.push(OPTIONAL.map(|f| f(x)).unwrap_or(0).to_string());
    out.push(CONST_F(x).to_string());
    out.push(CONST_TABLE.iter().rev().fold(x, |a, f| f(a)).to_string());
    out.push(A::F(x).to_string());
    out.push(<B as HasFn>::F(x).to_string());
    out.push(through::<A>(x).to_string());
    out.push(through::<B>(x).to_string());
    out.push(pick(x)(x).to_string());
    out.push(pick_item()(x).to_string());
    out.push(pick_pick()(x)(x).to_string());
    out.push(apply(add_one, x).to_string());
    out.push(apply(pick(x), x).to_string());
    out.push(apply(&double, x).to_string());
    out.push(apply(&pick(x), x).to_string());
    out.push(apply(&&&negate, x).to_string());
    out.push(apply_mut(add_one, x).to_string());
    out.push(apply_mut(pick(x + 1), x).to_string());
    out.push(apply_mut(&mut double, x).to_string());
    out.push(apply_mut(&mut pick(x + 1), x).to_string());
    out.push(apply_once(negate, x).to_string());
    out.push(apply_once(pick(x + 2), x).to_string());
    out.push(apply_once(&pick(x + 2), x).to_string());
    out.push(apply_once(Box::new(negate), x).to_string());
    out.push(apply_once(Box::new(pick(x)), x).to_string());
    out.push(apply_ref(&add_one, x).to_string());
    out.push(apply_ref::<dyn Fn(i32) -> i32>(&double, x).to_string());
    out.push(apply_ref::<fn(i32) -> i32>(&(negate as fn(i32) -> i32), x).to_string());
    out.push(apply_ptr(add_one, x).to_string());
    out.push(apply_ptr(|v| v ^ 1, x).to_string());
    out.push(apply_ptr(pick(x), x).to_string());
    nothing();
    let n = nothing;
    n();
    let np: fn() = nothing;
    np();
    out.push(unit_in(()).to_string());
    let up: fn(()) -> i32 = unit_in;
    out.push(up(()).to_string());
    out.push(generic(add_one(x)));
    let gp: fn((i32, u8)) -> String = generic;
    out.push(gp((x, 2)));
    let gs: fn(&'static str) -> String = generic::<&str>;
    out.push(gs("text"));
    out.push((add_one as fn(i32) -> i32 == add_one as fn(i32) -> i32).to_string());
    let opt: Option<fn(i32) -> i32> = if x % 2 == 0 { Some(double) } else { None };
    out.push(std::mem::size_of_val(&opt).to_string());
    out.push(opt.map_or(-1, |f| f(x)).to_string());
    out.join(" ")
}
