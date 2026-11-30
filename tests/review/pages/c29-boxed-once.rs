use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

#[derive(Clone, Debug)]
struct Big {
    a: [u64; 12],
    name: String,
}
struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn call_generic<T, F: FnOnce() -> T>(f: F) -> T {
    f()
}
fn call_generic_arg<A, T, F: FnOnce(A) -> T>(f: F, a: A) -> T {
    f(a)
}
fn call_twice_mut<F: FnMut() -> i32>(mut f: F) -> i32 {
    f() + f()
}
fn call_ref<F: Fn(i32) -> i32>(f: F) -> i32 {
    f(1) + f(2)
}
type Task = Box<dyn FnOnce(&mut Queue) -> i32>;
struct Queue {
    tasks: VecDeque<Task>,
    log: Vec<String>,
}
impl Queue {
    fn run(&mut self) -> i32 {
        let mut total = 0;
        while let Some(task) = self.tasks.pop_front() {
            total += task(self);
        }
        total
    }
}

pub fn run(x: i32) -> String {
    let s = x % 100;
    let mut out = Vec::new();
    let big = Big { a: [s as u64; 12], name: "big".into() };
    let zero: Box<dyn FnOnce() -> i32> = Box::new(|| 5);
    let small: Box<dyn FnOnce() -> i32> = Box::new(move || s + 1);
    let captured_big = big.clone();
    let large: Box<dyn FnOnce() -> Big> = Box::new(move || captured_big);
    out.push(format!("{} {} {}", call_generic(zero), call_generic(small), call_generic(large).a[11]));
    let nested: Box<Box<dyn FnOnce() -> i32>> = Box::new(Box::new(move || s * 2));
    out.push(call_generic(nested).to_string());
    let triple: Box<dyn FnOnce() -> Box<dyn FnOnce() -> Box<dyn FnOnce() -> i32>>> = Box::new(move || Box::new(move || Box::new(move || s + 3)));
    out.push(triple()()().to_string());
    let with_big_arg: Box<dyn FnOnce(Big) -> usize> = Box::new(|b| b.name.len() + b.a.len());
    out.push(call_generic_arg(with_big_arg, big.clone()).to_string());
    let with_many: Box<dyn FnOnce((), u8, Big, &str, [u16; 3], u128) -> String> = Box::new(|(), a, b, c, d, e| format!("{a}{}{c}{d:?}{e}", b.name));
    out.push(with_many((), 1, big.clone(), "c", [4, 5, 6], 7));
    let returns_tuple: Box<dyn FnOnce(i32) -> (Big, (), String, Option<Box<i32>>)> = {
        let b = big.clone();
        Box::new(move |v| (b, (), v.to_string(), Some(Box::new(v))))
    };
    let (b, (), text, option) = call_generic_arg(returns_tuple, s);
    out.push(format!("{} {text} {option:?}", b.a[0]));
    let mut counter = 0;
    let boxed_mut: Box<dyn FnMut() -> i32> = Box::new(|| {
        counter += 1;
        counter
    });
    out.push(call_twice_mut(boxed_mut).to_string());
    let mut state = 10;
    let mut boxed_mut: Box<dyn FnMut() -> i32> = Box::new(move || {
        state += 1;
        state
    });
    out.push(format!("{} {}", call_twice_mut(&mut boxed_mut), call_generic(boxed_mut)));
    let boxed_fn: Box<dyn Fn(i32) -> i32> = Box::new(move |v| v * s);
    out.push(format!("{} {} {}", call_ref(&boxed_fn), call_ref(&*boxed_fn), call_generic_arg(boxed_fn, 3)));
    let rc_fn: Rc<dyn Fn(i32) -> i32> = Rc::new(move |v| v - s);
    let rc_copy = Rc::clone(&rc_fn);
    out.push(format!("{} {}", call_ref(&*rc_fn), call_generic_arg(move |v| rc_copy(v), 9)));
    let mut queue = Queue { tasks: VecDeque::new(), log: Vec::new() };
    queue.tasks.push_back(Box::new(move |q| {
        q.log.push("first".into());
        q.tasks.push_back(Box::new(move |q| {
            q.log.push("spawned by first".into());
            s
        }));
        1
    }));
    queue.tasks.push_back(Box::new(|q| {
        q.log.push("second".into());
        q.tasks.push_front(Box::new(|q| {
            q.log.push("jumps the queue".into());
            100
        }));
        10
    }));
    out.push(format!("{} {}", queue.run(), queue.log.join(">")));
    let shared: Rc<RefCell<Vec<Box<dyn FnOnce() -> String>>>> = Rc::new(RefCell::new(Vec::new()));
    for name in ["a", "b", "c"] {
        let again = Rc::clone(&shared);
        shared.borrow_mut().push(Box::new(move || format!("{name}{}", Rc::strong_count(&again))));
    }
    let taken: Vec<_> = shared.borrow_mut().drain(..).collect();
    out.push(taken.into_iter().map(|f| f()).collect::<Vec<_>>().join(","));
    println!("-- dropping uncalled");
    {
        let kept = Noisy("captured, never called");
        let other = Noisy("captured, called");
        let uncalled: Box<dyn FnOnce() -> usize> = Box::new(move || kept.0.len());
        let called: Box<dyn FnOnce() -> usize> = Box::new(move || other.0.len());
        println!("called gives {}", called());
        println!("after the call");
        let option: Option<Box<dyn FnOnce() -> usize>> = Some(uncalled);
        println!("option is some: {}", option.is_some());
    }
    println!("-- unwinding");
    let caught = std::panic::catch_unwind(|| {
        let guard = Noisy("guard inside panicking once");
        let fails: Box<dyn FnOnce(Noisy) -> i32> = Box::new(move |argument| {
            let _moved = guard;
            if argument.0.len() > 3 {
                panic!("inside a boxed once");
            }
            1
        });
        fails(Noisy("argument of panicking once"))
    });
    out.push(caught.is_err().to_string());
    let lazy: Vec<(i32, Box<dyn FnOnce() -> i32>)> = (0..4).map(|i| (i, Box::new(move || i * s) as Box<dyn FnOnce() -> i32>)).collect();
    out.push(lazy.into_iter().filter(|(i, _)| i % 2 == 1).map(|(_, f)| f()).sum::<i32>().to_string());
    out.join(" ")
}
