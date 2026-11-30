use std::cell::RefCell;
use std::future::Future;
use std::pin::{Pin, pin};
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct YieldOnce(bool);
impl Future for YieldOnce {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            Poll::Ready(())
        } else {
            self.0 = true;
            Poll::Pending
        }
    }
}
struct Countdown(u32);
impl Future for Countdown {
    type Output = &'static str;
    fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<&'static str> {
        if self.0 == 0 {
            Poll::Ready("liftoff")
        } else {
            self.0 -= 1;
            Poll::Pending
        }
    }
}

fn block_on<F: Future>(future: F) -> (F::Output, u32) {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    let mut polls = 0;
    loop {
        polls += 1;
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return (value, polls);
        }
    }
}
fn block_on_dyn(mut future: Pin<Box<dyn Future<Output = i32>>>) -> (i32, u32) {
    let mut context = Context::from_waker(Waker::noop());
    let mut polls = 0;
    loop {
        polls += 1;
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return (value, polls);
        }
    }
}

async fn add(a: i32, b: i32) -> i32 {
    a + b
}
async fn slow_add(a: i32, b: i32) -> i32 {
    YieldOnce(false).await;
    let partial = add(a, 1).await;
    YieldOnce(false).await;
    partial + b - 1
}
async fn with_guard(v: i32) -> i32 {
    let _before = Noisy("before await");
    YieldOnce(false).await;
    let _after = Noisy("after await");
    v * 2
}
async fn many_args(a: u8, _: (), b: i64, c: &str, d: [u8; 3], e: Noisy) -> String {
    YieldOnce(false).await;
    format!("{a}{b}{c}{d:?}{}", e.0)
}
async fn recursive(n: u32) -> u32 {
    if n == 0 { 0 } else { n + Box::pin(recursive(n - 1)).await }
}
async fn early(v: i32) -> Result<i32, String> {
    let _guard = Noisy("early guard");
    if v % 2 == 0 {
        return Err("even".to_string());
    }
    YieldOnce(false).await;
    let n = fallible(v).await?;
    Ok(n + 1)
}
async fn fallible(v: i32) -> Result<i32, String> {
    if v % 3 == 0 { Err(format!("three {v}")) } else { Ok(v) }
}
fn returns_future(v: i32) -> impl Future<Output = i32> {
    async move { v + 5 }
}
fn boxed_future(v: i32) -> Pin<Box<dyn Future<Output = i32>>> {
    if v % 2 == 0 { Box::pin(async move { v }) } else { Box::pin(slow_add(v, v)) }
}
trait Service {
    fn call(&self, v: i32) -> Pin<Box<dyn Future<Output = i32> + '_>>;
}
struct Doubler(i32);
impl Service for Doubler {
    fn call(&self, v: i32) -> Pin<Box<dyn Future<Output = i32> + '_>> {
        Box::pin(async move {
            YieldOnce(false).await;
            v * self.0
        })
    }
}
async fn join2<A: Future, B: Future>(a: A, b: B) -> (A::Output, B::Output) {
    let mut a = pin!(a);
    let mut b = pin!(b);
    let mut ra = None;
    let mut rb = None;
    std::future::poll_fn(move |cx| {
        if ra.is_none() {
            if let Poll::Ready(v) = a.as_mut().poll(cx) {
                ra = Some(v);
            }
        }
        if rb.is_none() {
            if let Poll::Ready(v) = b.as_mut().poll(cx) {
                rb = Some(v);
            }
        }
        if ra.is_some() && rb.is_some() { Poll::Ready((ra.take().unwrap(), rb.take().unwrap())) } else { Poll::Pending }
    })
    .await
}

pub fn run(x: i32) -> String {
    let s = x % 100;
    let mut out = Vec::new();
    out.push(format!("{:?}", block_on(add(s, 2))));
    out.push(format!("{:?}", block_on(slow_add(s, 2))));
    out.push(format!("{:?}", block_on(with_guard(s))));
    out.push(format!("{:?}", block_on(many_args(1, (), -2, "c", [3, 4, 5], Noisy("argument")))));
    out.push(format!("{:?}", block_on(recursive(5))));
    out.push(format!("{:?}", block_on(early(s))));
    out.push(format!("{:?}", block_on(early(s + 1))));
    out.push(format!("{:?}", block_on(returns_future(s))));
    out.push(format!("{:?}", block_on_dyn(boxed_future(s))));
    out.push(format!("{:?}", block_on_dyn(boxed_future(s + 1))));
    out.push(format!("{:?}", block_on(Doubler(3).call(s))));
    let service: Box<dyn Service> = Box::new(Doubler(4));
    out.push(format!("{:?}", block_on(service.call(s))));
    out.push(format!("{:?}", block_on(Countdown(3))));
    out.push(format!("{:?}", block_on(async { Countdown(2).await.len() + Countdown(1).await.len() })));
    out.push(format!("{:?}", block_on(join2(slow_add(1, 2), Countdown(4)))));
    out.push(format!("{:?}", block_on(join2(add(1, 2), async { "ready" }))));
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_a = Rc::clone(&log);
    let log_b = Rc::clone(&log);
    let interleaved = join2(
        async move {
            for i in 0..3 {
                log_a.borrow_mut().push(format!("a{i}"));
                YieldOnce(false).await;
            }
        },
        async move {
            for i in 0..2 {
                log_b.borrow_mut().push(format!("b{i}"));
                YieldOnce(false).await;
                YieldOnce(false).await;
            }
        },
    );
    out.push(format!("{:?}", block_on(interleaved).1));
    out.push(log.borrow().join(""));
    let captured = String::from("captured");
    let async_block = async {
        YieldOnce(false).await;
        captured.len()
    };
    out.push(format!("{:?}", block_on(async_block)));
    println!("dropping an unfinished future");
    {
        let mut future = Box::pin(with_guard(1));
        let mut context = Context::from_waker(Waker::noop());
        let first = future.as_mut().poll(&mut context);
        println!("first poll pending: {}", first.is_pending());
    }
    println!("dropping a future that never ran");
    drop(many_args(1, (), 2, "x", [0; 3], Noisy("never polled")));
    out.push(format!("{}", std::mem::size_of_val(&add(1, 2)) > 0));
    out.join(" ")
}
