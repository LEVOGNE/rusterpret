fn call<F: Fn(i32) -> i32>(f: F, v: i32) -> i32 {
    f(v)
}
fn call_mut<F: FnMut(i32) -> i32>(mut f: F, v: i32) -> i32 {
    f(v) + f(v)
}
fn call_once<F: FnOnce(i32) -> String>(f: F, v: i32) -> String {
    f(v)
}
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |v| v.wrapping_add(n)
}
fn make_counter() -> impl FnMut() -> u32 {
    let mut count = 0;
    move || {
        count += 1;
        count
    }
}
fn make_once(text: String) -> impl FnOnce(&str) -> String {
    move |suffix| text + suffix
}
fn make_nested(a: i32) -> impl Fn(i32) -> Box<dyn Fn(i32) -> i32> {
    move |b| Box::new(move |c| a * 100 + b * 10 + c)
}
fn curry(a: i32) -> impl Fn(i32) -> Box<dyn Fn(i32) -> Box<dyn Fn(i32) -> i32>> {
    move |b| Box::new(move |c| Box::new(move |d| ((a * 10 + b) * 10 + c) * 10 + d))
}
fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C {
    move |v| g(f(v))
}
fn twice<F: Fn(i32) -> i32>(f: F) -> impl Fn(i32) -> i32 {
    move |v| f(f(v))
}

pub fn run(x: i32) -> String {
    let mut out = Vec::new();
    let small = x % 1000;
    let base = 7;
    let text = String::from("captured");
    let by_ref = |v: i32| v + base + text.len() as i32;
    out.push(by_ref(small).to_string());
    out.push(call(by_ref, small).to_string());
    out.push(call(&by_ref, small).to_string());
    let mut total = 0;
    let mut by_mut = |v: i32| {
        total += v;
        total
    };
    out.push(by_mut(small).to_string());
    out.push(call_mut(&mut by_mut, small).to_string());
    out.push(call_mut(by_mut, small).to_string());
    out.push(total.to_string());
    let by_move = move |v: i32| format!("{text}{v}");
    out.push(call_once(by_move, small));
    let nothing = |v: i32| v * 2;
    out.push(call(nothing, small).to_string());
    out.push(call_mut(nothing, small).to_string());
    out.push(call_once(|v| nothing(v).to_string(), small));
    out.push(std::mem::size_of_val(&nothing).to_string());
    let add = make_adder(5);
    out.push(add(small).to_string());
    out.push(call(&add, small).to_string());
    out.push(call_mut(&add, small).to_string());
    let mut counter = make_counter();
    counter();
    counter();
    out.push(counter().to_string());
    let mut other = make_counter();
    out.push((other() + counter()).to_string());
    out.push(make_once(String::from("left"))("right"));
    out.push(make_nested(1)(2)(3).to_string());
    out.push(curry(1)(2)(3)(4).to_string());
    let nested = |a: i32| move |b: i32| move |c: i32| a - b - c;
    out.push(nested(small)(2)(3).to_string());
    let both = compose(|v: i32| v as i64 * 3, |w: i64| format!("<{w}>"));
    out.push(both(small));
    let three = compose(compose(|v: i32| v + 1, |v: i32| v * 2), |v: i32| v - 3);
    out.push(three(small).to_string());
    out.push(twice(twice(|v| v + 3))(small).to_string());
    out.push(twice(make_adder(4))(small).to_string());
    let mut log = Vec::new();
    {
        let mut record = |name: &str, v: i32| {
            log.push(format!("{name}:{v}"));
            log.len()
        };
        record("a", small);
        let mut inner = |v: i32| record("inner", v);
        inner(1);
        inner(2);
    }
    out.push(log.join(","));
    let data = vec![small, 2, 3];
    let sum = || data.iter().sum::<i32>();
    let longest = || data.len();
    out.push((sum() + longest() as i32).to_string());
    let moved = move || data.into_iter().map(|v| v * 2).collect::<Vec<_>>();
    out.push(format!("{:?}", moved()));
    let mut state = (1u8, String::from("s"), 2.5f64);
    let mut touch = || {
        state.0 += 1;
        state.1.push('!');
        state.2 *= 2.0;
    };
    touch();
    touch();
    out.push(format!("{state:?}"));
    let pair = (small, String::from("p"));
    let only_first = || pair.0 + 1;
    out.push(only_first().to_string());
    let take_second = move || pair.1;
    out.push(take_second());
    let rec_data = [3, 4, 5];
    let dynamic: &dyn Fn(usize) -> i32 = &|i| rec_data[i % 3];
    out.push((dynamic(0) + dynamic(4) + dynamic(8)).to_string());
    let immediately = (|a: i32, b: i32| a - b)(small, 1);
    out.push(immediately.to_string());
    let unit = || ();
    let () = unit();
    let returns_tuple = |a: u8| (a, (), a as u64 * 3, "t");
    out.push(format!("{:?}", returns_tuple(4)));
    out.join(" ")
}
