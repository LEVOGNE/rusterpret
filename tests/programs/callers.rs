use std::cmp::Reverse;
use std::collections::VecDeque;
use std::num::Wrapping;
use std::ops::{ControlFlow, Index};
use std::panic::{self, AssertUnwindSafe, Location};
use std::sync::atomic::{AtomicI32, AtomicU8, AtomicU64, Ordering};

struct Thing;

impl Thing {
    #[track_caller]
    fn line(&self) -> u32 {
        Location::caller().line()
    }

    #[track_caller]
    fn column(&self) -> u32 {
        Location::caller().column()
    }

    fn same(&self) -> &Self {
        self
    }

    #[track_caller]
    fn free(offset: u32) -> u32 {
        Location::caller().line() + offset
    }
}

trait Tracked {
    #[track_caller]
    fn tracked(&self) -> u32;

    #[track_caller]
    fn given(&self) -> u32 {
        Location::caller().column()
    }
}

impl Tracked for Thing {
    #[track_caller]
    fn tracked(&self) -> u32 {
        Location::caller().line()
    }
}

struct Plain;

impl Tracked for Plain {
    fn tracked(&self) -> u32 {
        Location::caller().line()
    }
}

struct Places;

impl Places {
    fn seen() -> String {
        let thing = Thing;
        let dynamic: &dyn Tracked = &thing;
        let plain: Box<dyn Tracked> = Box::new(Plain);
        let pointer: fn(u32) -> u32 = Thing::free;
        #[rustfmt::skip]
        let chained = thing
            .same()
            .same()
            .line();
        let list = vec![1u32, 2, 3];
        let indexed: &dyn Index<usize, Output = u32> = &list;
        let caught = panic::catch_unwind(AssertUnwindSafe(|| indexed[7]));
        [
            thing.line(),
            thing.column(),
            chained,
            thing.same().column(),
            Thing::line(&thing),
            Thing::free(1),
            pointer(2),
            dynamic.tracked(),
            dynamic.given(),
            plain.tracked(),
            plain.given(),
            indexed[1],
            u32::from(caught.is_err()),
        ]
        .map(|value| value.to_string())
        .join(".")
    }

    fn made(x: i32) -> String {
        let numbers = [x, x.wrapping_add(1), 3];
        let some: Vec<Option<i32>> = numbers.iter().copied().map(Some).collect();
        let fine: Result<Vec<i32>, String> = numbers.iter().copied().map(Ok).collect();
        let checked: Result<Vec<i32>, String> = numbers
            .iter()
            .map(|number| match number % 5 {
                0 => Err(format!("{number} is a multiple of five")),
                _ => Ok(*number),
            })
            .collect();
        let all: Option<Vec<i32>> = numbers.iter().map(|number| number.checked_mul(3)).collect();
        let wrapped: Vec<Wrapping<i32>> = numbers.iter().copied().map(Wrapping).collect();
        let mut reversed: Vec<Reverse<i32>> = numbers.iter().copied().map(Reverse).collect();
        reversed.sort();
        let flow: Vec<ControlFlow<i32, ()>> =
            numbers.iter().copied().map(ControlFlow::Break).collect();
        let total: Wrapping<i32> = wrapped.iter().copied().sum();
        format!(
            "{some:?} {fine:?} {checked:?} {all:?} {total} {reversed:?} {}",
            flow.len()
        )
    }

    fn walked(x: i32) -> String {
        let step = (x.unsigned_abs() % 7) as usize;
        let cycled: Vec<i32> = [1, 2, 3]
            .iter()
            .copied()
            .cycle()
            .skip(step)
            .take(4)
            .collect();
        let chained = [1, 2].iter().chain([3, 4, 5].iter()).nth(step);
        let deque: VecDeque<i32> = (0..6).collect();
        let back: Vec<i32> = deque.iter().rev().skip(1 + step % 3).copied().collect();
        format!("{cycled:?} {chained:?} {back:?}")
    }

    fn counted(x: i32) -> String {
        let (signed, small, wide) = (AtomicI32::new(x), AtomicU8::new(x as u8), AtomicU64::new(7));
        let before = [
            i64::from(signed.fetch_max(10, Ordering::SeqCst)),
            i64::from(signed.fetch_min(-10, Ordering::SeqCst)),
            i64::from(small.fetch_max(100, Ordering::SeqCst)),
            i64::from(small.fetch_min(50, Ordering::SeqCst)),
            i64::from(small.fetch_nand(0x0F, Ordering::SeqCst)),
            wide.fetch_nand(5, Ordering::SeqCst) as i64,
        ];
        std::hint::spin_loop();
        std::thread::yield_now();
        format!(
            "{before:?} {} {} {}",
            signed.load(Ordering::SeqCst),
            small.load(Ordering::SeqCst),
            wide.load(Ordering::SeqCst)
        )
    }
}

#[track_caller]
pub fn run(x: i32) -> String {
    [
        Places::seen(),
        Places::made(x),
        Places::walked(x),
        Places::counted(x),
        Location::caller().line().to_string(),
    ]
    .join(" ")
}
