use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

struct Countdown(u32);

impl Future for Countdown {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<&'static str> {
        if self.0 == 0 {
            Poll::Ready("liftoff")
        } else {
            self.0 -= 1;
            context.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

async fn double(x: i32) -> i32 {
    x * 2
}

async fn chain(x: i32) -> String {
    let first = double(x).await;
    let word = Countdown(3).await;
    let values = vec![first, double(first).await];
    let total: i32 = values.iter().sum();
    format!("{word} {total} {values:?}")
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

pub fn run(x: i32) -> String {
    let (text, polls) = block_on(chain(x));
    let (late, _) = block_on(async move { double(x + 1).await + 1 });
    format!("{text} after {polls} polls, {late}")
}
