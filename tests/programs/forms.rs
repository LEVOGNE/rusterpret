pub mod async_call {
    use std::cell::RefCell;
    use std::panic::catch_unwind;

    thread_local! {
        static TRACE: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    }

    fn record(event: &'static str) {
        TRACE.with(|trace| trace.borrow_mut().push(event));
    }

    struct Guard(&'static str);

    impl Drop for Guard {
        fn drop(&mut self) {
            record(self.0);
        }
    }

    type Answer<T> = Result<T, &'static str>;

    macro_rules! value {
        ($mode:expr, $value:expr) => {{
            match $mode {
                1 => Err("rejected"),
                2 => panic!("call panic"),
                _ => Ok($value),
            }
        }};
    }

    use std::future::{Future, poll_fn};
    use std::task::{Context, Poll, Waker};

    async fn checked(mode: i32, argument: Guard) -> Answer<i32> {
        let _local = Guard("drop-local");
        record("entered");
        let mut first = true;
        poll_fn(|cx| {
            if first {
                first = false;
                record("suspend");
                cx.waker().wake_by_ref();
                Poll::Pending
            } else {
                record("resume");
                Poll::Ready(())
            }
        })
        .await;
        let n = value!(mode, 37)?;
        record("after-?");
        drop(argument);
        Ok(n)
    }

    fn invoke(mode: i32) -> Answer<String> {
        let mut future = Box::pin(checked(mode, Guard("drop-argument")));
        record("created");
        if mode == 4 {
            drop(future);
            return Ok("never-polled".into());
        }
        let mut cx = Context::from_waker(Waker::noop());
        assert_eq!(future.as_mut().poll(&mut cx), Poll::Pending);
        if mode == 3 {
            drop(future);
            return Ok("cancelled".into());
        }
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(answer) => Ok(answer?.to_string()),
            Poll::Pending => panic!("unexpected second suspension"),
        }
    }

    pub fn run(x: i32) -> String {
        TRACE.with(|trace| trace.borrow_mut().clear());
        let outcome = catch_unwind(|| -> Answer<String> {
            let _outer = Guard("drop-outer");
            record("call");
            let answer = invoke(x)?;
            record("returned");
            Ok(answer)
        });
        let text = match outcome {
            Ok(Ok(answer)) => format!("ok={answer}"),
            Ok(Err(reason)) => format!("err={reason}"),
            Err(panic) => format!("panic={}", panic.downcast_ref::<&str>().unwrap_or(&"other")),
        };
        TRACE.with(|trace| format!("{text} | {}", trace.borrow().join(">")))
    }
}

pub mod arc_fn {
    use std::cell::RefCell;
    use std::panic::catch_unwind;

    thread_local! {
        static TRACE: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    }

    fn record(event: &'static str) {
        TRACE.with(|trace| trace.borrow_mut().push(event));
    }

    struct Guard(&'static str);

    impl Drop for Guard {
        fn drop(&mut self) {
            record(self.0);
        }
    }

    type Answer<T> = Result<T, &'static str>;

    macro_rules! value {
        ($mode:expr, $value:expr) => {{
            match $mode {
                1 => Err("rejected"),
                2 => panic!("call panic"),
                _ => Ok($value),
            }
        }};
    }

    use std::sync::Arc;

    fn invoke(mode: i32) -> Answer<String> {
        let captured = Guard("drop-capture");
        let callable: Arc<dyn Fn(i32) -> Answer<i32> + Send + Sync> = Arc::new(move |m| {
            std::hint::black_box(&captured);
            let _local = Guard("drop-closure-local");
            record("closure");
            let n = value!(m, 41)?;
            Ok(n)
        });
        let alias = Arc::clone(&callable);
        let first = callable(0)?;
        drop(callable);
        record("dropped-first-arc");
        let second = alias(mode)?;
        Ok(format!("{first}+{second}"))
    }

    pub fn run(x: i32) -> String {
        TRACE.with(|trace| trace.borrow_mut().clear());
        let outcome = catch_unwind(|| -> Answer<String> {
            let _outer = Guard("drop-outer");
            record("call");
            let answer = invoke(x)?;
            record("returned");
            Ok(answer)
        });
        let text = match outcome {
            Ok(Ok(answer)) => format!("ok={answer}"),
            Ok(Err(reason)) => format!("err={reason}"),
            Err(panic) => format!("panic={}", panic.downcast_ref::<&str>().unwrap_or(&"other")),
        };
        TRACE.with(|trace| format!("{text} | {}", trace.borrow().join(">")))
    }
}

pub mod c_abi {
    use std::cell::RefCell;
    use std::panic::catch_unwind;

    thread_local! {
        static TRACE: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    }

    fn record(event: &'static str) {
        TRACE.with(|trace| trace.borrow_mut().push(event));
    }

    struct Guard(&'static str);

    impl Drop for Guard {
        fn drop(&mut self) {
            record(self.0);
        }
    }

    type Answer<T> = Result<T, &'static str>;

    macro_rules! value {
        ($mode:expr, $value:expr) => {{
            match $mode {
                1 => Err("rejected"),
                2 => panic!("call panic"),
                _ => Ok($value),
            }
        }};
    }

    #[repr(C)]
    struct CAnswer {
        status: i32,
        number: i32,
    }

    extern "C" fn local(mode: i32, number: i32) -> CAnswer {
        let _abi_frame = Guard("drop-C-local");
        record("C");
        let inner = catch_unwind(|| -> Answer<i32> {
            let _inner = Guard("drop-inner");
            let n = value!(mode, number)?;
            Ok(n + 1)
        });
        match inner {
            Ok(Ok(n)) => CAnswer {
                status: 0,
                number: n,
            },
            Ok(Err(_)) => CAnswer {
                status: 1,
                number: 0,
            },
            Err(_) => {
                record("caught-inside-C");
                CAnswer {
                    status: 2,
                    number: 0,
                }
            }
        }
    }

    fn invoke(mode: i32) -> Answer<String> {
        let pointer: extern "C" fn(i32, i32) -> CAnswer = std::hint::black_box(local);
        let reply = pointer(mode, 42);
        let decoded = match reply.status {
            0 => Ok(reply.number),
            1 => Err("rejected"),
            2 => Err("caught-C-panic"),
            _ => Err("bad-status"),
        }?;
        Ok(decoded.to_string())
    }

    pub fn run(x: i32) -> String {
        TRACE.with(|trace| trace.borrow_mut().clear());
        let outcome = catch_unwind(|| -> Answer<String> {
            let _outer = Guard("drop-outer");
            record("call");
            let answer = invoke(x)?;
            record("returned");
            Ok(answer)
        });
        let text = match outcome {
            Ok(Ok(answer)) => format!("ok={answer}"),
            Ok(Err(reason)) => format!("err={reason}"),
            Err(panic) => format!("panic={}", panic.downcast_ref::<&str>().unwrap_or(&"other")),
        };
        TRACE.with(|trace| format!("{text} | {}", trace.borrow().join(">")))
    }
}

pub mod deref_method {
    use std::cell::RefCell;
    use std::panic::catch_unwind;

    thread_local! {
        static TRACE: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    }

    fn record(event: &'static str) {
        TRACE.with(|trace| trace.borrow_mut().push(event));
    }

    struct Guard(&'static str);

    impl Drop for Guard {
        fn drop(&mut self) {
            record(self.0);
        }
    }

    type Answer<T> = Result<T, &'static str>;

    macro_rules! value {
        ($mode:expr, $value:expr) => {{
            match $mode {
                1 => Err("rejected"),
                2 => panic!("call panic"),
                _ => Ok($value),
            }
        }};
    }

    use std::ops::{Deref, DerefMut};

    struct Receiver(i32);

    impl Receiver {
        fn apply(&mut self, mode: i32) -> Answer<i32> {
            let _local = Guard("drop-method-local");
            record("method");
            self.0 += value!(mode, 3)?;
            Ok(self.0)
        }
    }

    struct Handle(Receiver);

    impl Deref for Handle {
        type Target = Receiver;

        fn deref(&self) -> &Receiver {
            record("deref");
            &self.0
        }
    }

    impl DerefMut for Handle {
        fn deref_mut(&mut self) -> &mut Receiver {
            record("deref-mut");
            &mut self.0
        }
    }

    impl Drop for Handle {
        fn drop(&mut self) {
            record("drop-receiver");
        }
    }

    impl Receiver {
        fn read(&self) -> i32 {
            self.0
        }
    }

    fn invoke(mode: i32) -> Answer<String> {
        let mut handle = Handle(Receiver(42));
        let before = handle.read();
        let after = handle.apply(mode)?;
        Ok(format!("{before}->{after}"))
    }

    pub fn run(x: i32) -> String {
        TRACE.with(|trace| trace.borrow_mut().clear());
        let outcome = catch_unwind(|| -> Answer<String> {
            let _outer = Guard("drop-outer");
            record("call");
            let answer = invoke(x)?;
            record("returned");
            Ok(answer)
        });
        let text = match outcome {
            Ok(Ok(answer)) => format!("ok={answer}"),
            Ok(Err(reason)) => format!("err={reason}"),
            Err(panic) => format!("panic={}", panic.downcast_ref::<&str>().unwrap_or(&"other")),
        };
        TRACE.with(|trace| format!("{text} | {}", trace.borrow().join(">")))
    }
}

pub mod default_method {
    use std::cell::RefCell;
    use std::panic::catch_unwind;

    thread_local! {
        static TRACE: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    }

    fn record(event: &'static str) {
        TRACE.with(|trace| trace.borrow_mut().push(event));
    }

    struct Guard(&'static str);

    impl Drop for Guard {
        fn drop(&mut self) {
            record(self.0);
        }
    }

    type Answer<T> = Result<T, &'static str>;

    macro_rules! value {
        ($mode:expr, $value:expr) => {{
            match $mode {
                1 => Err("rejected"),
                2 => panic!("call panic"),
                _ => Ok($value),
            }
        }};
    }

    trait Compute {
        fn base(&self) -> i32;

        fn result(&self, mode: i32) -> Answer<i32> {
            let _local = Guard("drop-default-local");
            record("default");
            let n = value!(mode, self.base())?;
            Ok(n + 4)
        }
    }

    struct Native(i32);

    impl Compute for Native {
        fn base(&self) -> i32 {
            record("implementation");
            self.0
        }
    }

    impl Drop for Native {
        fn drop(&mut self) {
            record("drop-receiver");
        }
    }

    fn invoke(mode: i32) -> Answer<String> {
        let item = Native(43);
        let object: &dyn Compute = std::hint::black_box(&item);
        let n = object.result(mode)?;
        Ok(n.to_string())
    }

    pub fn run(x: i32) -> String {
        TRACE.with(|trace| trace.borrow_mut().clear());
        let outcome = catch_unwind(|| -> Answer<String> {
            let _outer = Guard("drop-outer");
            record("call");
            let answer = invoke(x)?;
            record("returned");
            Ok(answer)
        });
        let text = match outcome {
            Ok(Ok(answer)) => format!("ok={answer}"),
            Ok(Err(reason)) => format!("err={reason}"),
            Err(panic) => format!("panic={}", panic.downcast_ref::<&str>().unwrap_or(&"other")),
        };
        TRACE.with(|trace| format!("{text} | {}", trace.borrow().join(">")))
    }
}

pub mod where_method {
    use std::cell::RefCell;
    use std::panic::catch_unwind;

    thread_local! {
        static TRACE: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    }

    fn record(event: &'static str) {
        TRACE.with(|trace| trace.borrow_mut().push(event));
    }

    struct Guard(&'static str);

    impl Drop for Guard {
        fn drop(&mut self) {
            record(self.0);
        }
    }

    type Answer<T> = Result<T, &'static str>;

    macro_rules! value {
        ($mode:expr, $value:expr) => {{
            match $mode {
                1 => Err("rejected"),
                2 => panic!("call panic"),
                _ => Ok($value),
            }
        }};
    }

    struct Accumulator(i32);

    impl Accumulator {
        fn add<T, U>(&self, item: T, salt: U, mode: i32) -> Answer<i32>
        where
            T: Into<i32>,
            U: Copy + Into<i32>,
        {
            let _local = Guard("drop-generic-local");
            record("generic");
            let extra = value!(mode, salt.into())?;
            Ok(self.0 + item.into() + extra)
        }
    }

    fn invoke(mode: i32) -> Answer<String> {
        let a = Accumulator(2);
        let small = a.add(3u8, -4i16, 0)?;
        let wide = a.add(302i16, 5u8, mode)?;
        Ok(format!("{small},{wide}"))
    }

    pub fn run(x: i32) -> String {
        TRACE.with(|trace| trace.borrow_mut().clear());
        let outcome = catch_unwind(|| -> Answer<String> {
            let _outer = Guard("drop-outer");
            record("call");
            let answer = invoke(x)?;
            record("returned");
            Ok(answer)
        });
        let text = match outcome {
            Ok(Ok(answer)) => format!("ok={answer}"),
            Ok(Err(reason)) => format!("err={reason}"),
            Err(panic) => format!("panic={}", panic.downcast_ref::<&str>().unwrap_or(&"other")),
        };
        TRACE.with(|trace| format!("{text} | {}", trace.borrow().join(">")))
    }
}

pub mod tracked_pointer {
    use std::cell::RefCell;
    use std::panic::catch_unwind;

    thread_local! {
        static TRACE: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    }

    fn record(event: &'static str) {
        TRACE.with(|trace| trace.borrow_mut().push(event));
    }

    struct Guard(&'static str);

    impl Drop for Guard {
        fn drop(&mut self) {
            record(self.0);
        }
    }

    type Answer<T> = Result<T, &'static str>;

    macro_rules! value {
        ($mode:expr, $value:expr) => {{
            match $mode {
                1 => Err("rejected"),
                2 => panic!("call panic"),
                _ => Ok($value),
            }
        }};
    }

    use std::panic::Location;

    const DEFINITION: u32 = line!() + 2;
    #[track_caller]
    fn tracked(mode: i32, expected_direct: u32) -> Answer<i32> {
        let _local = Guard("drop-tracked-local");
        let at = Location::caller();
        if at.file() == file!() && at.line() == DEFINITION {
            record("definition");
        } else if at.file() == file!() && at.line() == expected_direct {
            record("direct-site");
        } else {
            record("other-site");
        }
        let n = value!(mode, 53)?;
        Ok(n)
    }

    fn invoke(mode: i32) -> Answer<String> {
        let direct = tracked(0, line!())?;
        let pointer: fn(i32, u32) -> Answer<i32> = std::hint::black_box(tracked);
        let indirect = pointer(mode, line!())?;
        Ok(format!("{direct},{indirect}"))
    }

    pub fn run(x: i32) -> String {
        TRACE.with(|trace| trace.borrow_mut().clear());
        let outcome = catch_unwind(|| -> Answer<String> {
            let _outer = Guard("drop-outer");
            record("call");
            let answer = invoke(x)?;
            record("returned");
            Ok(answer)
        });
        let text = match outcome {
            Ok(Ok(answer)) => format!("ok={answer}"),
            Ok(Err(reason)) => format!("err={reason}"),
            Err(panic) => format!("panic={}", panic.downcast_ref::<&str>().unwrap_or(&"other")),
        };
        TRACE.with(|trace| format!("{text} | {}", trace.borrow().join(">")))
    }
}

pub mod borrowed_closure {
    use std::cell::RefCell;
    use std::panic::catch_unwind;

    thread_local! {
        static TRACE: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    }

    fn record(event: &'static str) {
        TRACE.with(|trace| trace.borrow_mut().push(event));
    }

    struct Guard(&'static str);

    impl Drop for Guard {
        fn drop(&mut self) {
            record(self.0);
        }
    }

    type Answer<T> = Result<T, &'static str>;

    macro_rules! value {
        ($mode:expr, $value:expr) => {{
            match $mode {
                1 => Err("rejected"),
                2 => panic!("call panic"),
                _ => Ok($value),
            }
        }};
    }

    fn shared(mode: i32) -> Answer<i32> {
        let owned = String::from("rust");
        let closure = |m| -> Answer<i32> {
            let _local = Guard("drop-shared-local");
            record("shared");
            let n = value!(m, owned.len() as i32)?;
            Ok(n)
        };
        let f: &dyn Fn(i32) -> Answer<i32> = &closure;
        let first = f(0)?;
        let second = f(mode)?;
        Ok(first + second + owned.len() as i32)
    }

    fn exclusive(mode: i32) -> Answer<i32> {
        let mut total = 5;
        let mut closure = |m| -> Answer<i32> {
            let _local = Guard("drop-mut-local");
            record("exclusive");
            total += 7;
            let n = value!(m, total)?;
            Ok(n)
        };
        let f: &mut dyn FnMut(i32) -> Answer<i32> = &mut closure;
        let first = f(0)?;
        let second = f(mode)?;
        Ok(first + second + total)
    }

    fn invoke(x: i32) -> Answer<String> {
        let _scope = Guard("drop-owner-scope");
        let n = if x < 3 { shared(x)? } else { exclusive(x - 3)? };
        Ok(n.to_string())
    }

    pub fn run(x: i32) -> String {
        TRACE.with(|trace| trace.borrow_mut().clear());
        let outcome = catch_unwind(|| -> Answer<String> {
            let _outer = Guard("drop-outer");
            record("call");
            let answer = invoke(x)?;
            record("returned");
            Ok(answer)
        });
        let text = match outcome {
            Ok(Ok(answer)) => format!("ok={answer}"),
            Ok(Err(reason)) => format!("err={reason}"),
            Err(panic) => format!("panic={}", panic.downcast_ref::<&str>().unwrap_or(&"other")),
        };
        TRACE.with(|trace| format!("{text} | {}", trace.borrow().join(">")))
    }
}

pub mod large_return {
    use std::cell::RefCell;
    use std::panic::catch_unwind;

    thread_local! {
        static TRACE: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    }

    fn record(event: &'static str) {
        TRACE.with(|trace| trace.borrow_mut().push(event));
    }

    struct Guard(&'static str);

    impl Drop for Guard {
        fn drop(&mut self) {
            record(self.0);
        }
    }

    type Answer<T> = Result<T, &'static str>;

    macro_rules! value {
        ($mode:expr, $value:expr) => {{
            match $mode {
                1 => Err("rejected"),
                2 => panic!("call panic"),
                _ => Ok($value),
            }
        }};
    }

    struct Block([u64; 24]);

    #[inline(never)]
    fn produce(mode: i32) -> Answer<Block> {
        let _local = Guard("drop-producer");
        record("produce");
        let seed = value!(mode, 0x1000_0000_0000_0000u64)?;
        Ok(Block(std::array::from_fn(|i| seed + 17 * i as u64)))
    }

    #[inline(never)]
    fn by_value(block: Block) -> Block {
        record("by-value");
        block
    }

    fn invoke(mode: i32) -> Answer<String> {
        let producer: fn(i32) -> Answer<Block> = std::hint::black_box(produce);
        let block = by_value(producer(mode)?);
        Ok(format!("{}:{:x?}", std::mem::size_of::<Block>(), block.0))
    }

    pub fn run(x: i32) -> String {
        TRACE.with(|trace| trace.borrow_mut().clear());
        let outcome = catch_unwind(|| -> Answer<String> {
            let _outer = Guard("drop-outer");
            record("call");
            let answer = invoke(x)?;
            record("returned");
            Ok(answer)
        });
        let text = match outcome {
            Ok(Ok(answer)) => format!("ok={answer}"),
            Ok(Err(reason)) => format!("err={reason}"),
            Err(panic) => format!("panic={}", panic.downcast_ref::<&str>().unwrap_or(&"other")),
        };
        TRACE.with(|trace| format!("{text} | {}", trace.borrow().join(">")))
    }
}

pub fn run(x: i32) -> String {
    let input = x % 10;
    match x / 10 {
        0 => async_call::run(input),
        1 => arc_fn::run(input),
        2 => c_abi::run(input),
        3 => deref_method::run(input),
        4 => default_method::run(input),
        5 => where_method::run(input),
        6 => tracked_pointer::run(input),
        7 => borrowed_closure::run(input),
        8 => large_return::run(input),
        _ => String::new(),
    }
}

pub fn cases() -> [i32; 32] {
    [
        0, 1, 2, 3, 4, 10, 11, 12, 20, 21, 22, 30, 31, 32, 40, 41, 42, 50, 51, 52, 60, 61, 62, 70,
        71, 72, 73, 74, 75, 80, 81, 82,
    ]
}
