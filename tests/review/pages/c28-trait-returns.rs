use std::cell::RefCell;
use std::collections::BTreeMap;
use std::future::Future;
use std::pin::pin;
use std::rc::{Rc, Weak};
use std::task::{Context, Poll, Waker};

trait Factory {
    fn make(&self, add: i32) -> impl Fn(i32) -> i32;
    fn items(&self) -> impl Iterator<Item = i32> + '_;
    fn describe(&self) -> impl std::fmt::Display {
        "default description"
    }
}
struct Adder(i32);
struct Scaler(Vec<i32>);
impl Factory for Adder {
    fn make(&self, add: i32) -> impl Fn(i32) -> i32 {
        let base = self.0;
        move |v| v + base + add
    }
    fn items(&self) -> impl Iterator<Item = i32> + '_ {
        (0..self.0).map(|v| v * 2)
    }
}
impl Factory for Scaler {
    fn make(&self, add: i32) -> impl Fn(i32) -> i32 {
        let factor: i32 = self.0.iter().sum();
        move |v| v * factor + add
    }
    fn items(&self) -> impl Iterator<Item = i32> + '_ {
        self.0.iter().rev().copied()
    }
    fn describe(&self) -> impl std::fmt::Display {
        self.0.len()
    }
}
fn use_factory<F: Factory>(f: &F, v: i32) -> String {
    let made = f.make(1);
    format!("{} {} {:?} {}", made(v), f.make(2)(v), f.items().collect::<Vec<_>>(), f.describe())
}

trait Service {
    async fn call(&self, v: i32) -> i32;
    async fn twice(&self, v: i32) -> i32 {
        let first = self.call(v).await;
        self.call(first).await
    }
}
struct Plus(i32);
impl Service for Plus {
    async fn call(&self, v: i32) -> i32 {
        Yield(false).await;
        v + self.0
    }
}
struct Yield(bool);
impl Future for Yield {
    type Output = ();
    fn poll(mut self: std::pin::Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            Poll::Ready(())
        } else {
            self.0 = true;
            Poll::Pending
        }
    }
}
fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}
async fn generic_service<S: Service>(service: &S, v: i32) -> i32 {
    service.twice(v).await + service.call(1).await
}

type Late = Rc<RefCell<Option<Box<dyn Fn(u64) -> u64>>>>;
fn late_bound_factorial() -> Late {
    let slot: Late = Rc::new(RefCell::new(None));
    let weak: Weak<RefCell<Option<Box<dyn Fn(u64) -> u64>>>> = Rc::downgrade(&slot);
    *slot.borrow_mut() = Some(Box::new(move |n| {
        if n <= 1 {
            1
        } else {
            let strong = weak.upgrade().unwrap();
            let guard = strong.borrow();
            n * guard.as_ref().unwrap()(n - 1)
        }
    }));
    slot
}

struct Registry<'a> {
    handlers: BTreeMap<&'static str, Box<dyn FnMut(&mut Vec<String>, i32) -> Result<i32, String> + 'a>>,
}
impl<'a> Registry<'a> {
    fn on(&mut self, name: &'static str, handler: impl FnMut(&mut Vec<String>, i32) -> Result<i32, String> + 'a) -> &mut Self {
        self.handlers.insert(name, Box::new(handler));
        self
    }
    fn fire(&mut self, log: &mut Vec<String>, v: i32) -> Result<i32, String> {
        let mut total = 0;
        for (name, handler) in self.handlers.iter_mut() {
            log.push(format!("fire {name}"));
            total += handler(log, v)?;
        }
        Ok(total)
    }
}

struct Outer<T>(T);
impl<T: Clone + std::fmt::Debug + 'static> Outer<T> {
    fn layered<U: std::fmt::Debug + 'static>(&self, extra: U) -> impl Fn(usize) -> Box<dyn Fn() -> String> {
        let value = self.0.clone();
        let extra = Rc::new(extra);
        move |times| {
            let value = value.clone();
            let extra = Rc::clone(&extra);
            Box::new(move || {
                let inner = |n: usize| (0..n).map(|i| format!("{i}{value:?}{extra:?}")).collect::<Vec<_>>();
                inner(times).join("/")
            })
        }
    }
}

pub fn run(x: i32) -> String {
    let s = x % 50;
    let mut out = Vec::new();
    out.push(use_factory(&Adder(s.rem_euclid(5)), s));
    out.push(use_factory(&Scaler(vec![s, 2, 3]), s));
    out.push(block_on(Plus(s).call(1)).to_string());
    out.push(block_on(Plus(s).twice(1)).to_string());
    out.push(block_on(generic_service(&Plus(3), s)).to_string());
    let factorial = late_bound_factorial();
    let result = factorial.borrow().as_ref().unwrap()(s.rem_euclid(15) as u64 + 1);
    out.push(result.to_string());
    let mut calls = 0;
    let mut log = Vec::new();
    {
        let mut registry = Registry { handlers: BTreeMap::new() };
        registry
            .on("b-double", |log, v| {
                log.push("double".into());
                Ok(v * 2)
            })
            .on("a-count", |_, v| {
                calls += 1;
                Ok(v + calls)
            })
            .on("c-fail-on-odd", |log, v| if v % 2 == 0 { Ok(0) } else { Err(format!("odd {v} after {}", log.len())) });
        out.push(format!("{:?}", registry.fire(&mut log, s)));
        out.push(format!("{:?}", registry.fire(&mut log, s + 1)));
    }
    out.push(format!("{calls} {}", log.join(",")));
    out.push(Outer(s).layered("e")(2)());
    out.push(Outer(vec![(s, 'c')]).layered(Some(1.5))(3)());
    out.push(Outer(()).layered(())(1)());
    out.push(<Vec<i32>>::default().len().to_string() + &String::default() + &<(u8, char)>::default().0.to_string());
    out.join(" ")
}
