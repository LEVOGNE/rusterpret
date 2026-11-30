use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
use std::task::{Context, Poll, Wake, Waker};

struct Signal(AtomicUsize);
impl Wake for Signal {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

struct TwoPolls(Option<Waker>);
impl Future for TwoPolls {
    type Output = i32;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<i32> {
        if self.0.is_some() {
            Poll::Ready(42)
        } else {
            self.0 = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

pub fn run() -> String {
    let signal = Arc::new(Signal(AtomicUsize::new(0)));
    let waker = Waker::from(signal.clone());
    let mut cx = Context::from_waker(&waker);
    let mut task = pin!(TwoPolls(None));
    let first = task.as_mut().poll(&mut cx);
    let before = signal.0.load(Ordering::SeqCst);
    if first.is_ready() || before != 0 {
        return format!("first={first:?} before={before}");
    }
    task.0.as_ref().unwrap().wake_by_ref();
    let after = signal.0.load(Ordering::SeqCst);
    if after != 1 {
        return format!("first={first:?} before={before} after={after}");
    }
    let second = task.as_mut().poll(&mut cx);
    format!("first={first:?} before={before} after={after} second={second:?}")
}
