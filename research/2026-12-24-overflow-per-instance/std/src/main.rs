use std::hint::black_box;
use std::panic::catch_unwind;

fn told(name: &str, run: impl FnOnce() + std::panic::UnwindSafe) {
    if catch_unwind(run).is_ok() {
        println!("WRAPS {name}");
    } else {
        println!("panics {name}");
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    told("u8 iter().sum", || {
        black_box(black_box([u8::MAX, 1]).iter().sum::<u8>());
    });
    told("u8 iter().copied().sum", || {
        black_box(black_box([u8::MAX, 1]).iter().copied().sum::<u8>());
    });
    told("u8 iter().cloned().sum", || {
        black_box(black_box([u8::MAX, 1]).iter().cloned().sum::<u8>());
    });
    told("u8 array into_iter().sum", || {
        black_box(black_box([u8::MAX, 1]).into_iter().sum::<u8>());
    });
    told("u8 vec into_iter().sum", || {
        black_box(black_box(vec![u8::MAX, 1]).into_iter().sum::<u8>());
    });
    told("u8 iter().product", || {
        black_box(black_box([u8::MAX, 2]).iter().product::<u8>());
    });
    told("u8 iter().copied().product", || {
        black_box(black_box([u8::MAX, 2]).iter().copied().product::<u8>());
    });
    told("u8 range inclusive sum", || {
        black_box((black_box(u8::MAX - 1)..=u8::MAX).sum::<u8>());
    });
    told("u8 rev sum", || {
        black_box(black_box([u8::MAX, 1]).iter().rev().sum::<u8>());
    });
    told("u8 option sum", || {
        black_box(black_box([Some(u8::MAX), Some(1)]).into_iter().sum::<Option<u8>>());
    });
    told("u16 iter().sum", || {
        black_box(black_box([u16::MAX, 1]).iter().sum::<u16>());
    });
    told("u16 iter().copied().sum", || {
        black_box(black_box([u16::MAX, 1]).iter().copied().sum::<u16>());
    });
    told("u16 iter().cloned().sum", || {
        black_box(black_box([u16::MAX, 1]).iter().cloned().sum::<u16>());
    });
    told("u16 array into_iter().sum", || {
        black_box(black_box([u16::MAX, 1]).into_iter().sum::<u16>());
    });
    told("u16 vec into_iter().sum", || {
        black_box(black_box(vec![u16::MAX, 1]).into_iter().sum::<u16>());
    });
    told("u16 iter().product", || {
        black_box(black_box([u16::MAX, 2]).iter().product::<u16>());
    });
    told("u16 iter().copied().product", || {
        black_box(black_box([u16::MAX, 2]).iter().copied().product::<u16>());
    });
    told("u16 range inclusive sum", || {
        black_box((black_box(u16::MAX - 1)..=u16::MAX).sum::<u16>());
    });
    told("u16 rev sum", || {
        black_box(black_box([u16::MAX, 1]).iter().rev().sum::<u16>());
    });
    told("u16 option sum", || {
        black_box(black_box([Some(u16::MAX), Some(1)]).into_iter().sum::<Option<u16>>());
    });
    told("u32 iter().sum", || {
        black_box(black_box([u32::MAX, 1]).iter().sum::<u32>());
    });
    told("u32 iter().copied().sum", || {
        black_box(black_box([u32::MAX, 1]).iter().copied().sum::<u32>());
    });
    told("u32 iter().cloned().sum", || {
        black_box(black_box([u32::MAX, 1]).iter().cloned().sum::<u32>());
    });
    told("u32 array into_iter().sum", || {
        black_box(black_box([u32::MAX, 1]).into_iter().sum::<u32>());
    });
    told("u32 vec into_iter().sum", || {
        black_box(black_box(vec![u32::MAX, 1]).into_iter().sum::<u32>());
    });
    told("u32 iter().product", || {
        black_box(black_box([u32::MAX, 2]).iter().product::<u32>());
    });
    told("u32 iter().copied().product", || {
        black_box(black_box([u32::MAX, 2]).iter().copied().product::<u32>());
    });
    told("u32 range inclusive sum", || {
        black_box((black_box(u32::MAX - 1)..=u32::MAX).sum::<u32>());
    });
    told("u32 rev sum", || {
        black_box(black_box([u32::MAX, 1]).iter().rev().sum::<u32>());
    });
    told("u32 option sum", || {
        black_box(black_box([Some(u32::MAX), Some(1)]).into_iter().sum::<Option<u32>>());
    });
    told("u64 iter().sum", || {
        black_box(black_box([u64::MAX, 1]).iter().sum::<u64>());
    });
    told("u64 iter().copied().sum", || {
        black_box(black_box([u64::MAX, 1]).iter().copied().sum::<u64>());
    });
    told("u64 iter().cloned().sum", || {
        black_box(black_box([u64::MAX, 1]).iter().cloned().sum::<u64>());
    });
    told("u64 array into_iter().sum", || {
        black_box(black_box([u64::MAX, 1]).into_iter().sum::<u64>());
    });
    told("u64 vec into_iter().sum", || {
        black_box(black_box(vec![u64::MAX, 1]).into_iter().sum::<u64>());
    });
    told("u64 iter().product", || {
        black_box(black_box([u64::MAX, 2]).iter().product::<u64>());
    });
    told("u64 iter().copied().product", || {
        black_box(black_box([u64::MAX, 2]).iter().copied().product::<u64>());
    });
    told("u64 range inclusive sum", || {
        black_box((black_box(u64::MAX - 1)..=u64::MAX).sum::<u64>());
    });
    told("u64 rev sum", || {
        black_box(black_box([u64::MAX, 1]).iter().rev().sum::<u64>());
    });
    told("u64 option sum", || {
        black_box(black_box([Some(u64::MAX), Some(1)]).into_iter().sum::<Option<u64>>());
    });
    told("u128 iter().sum", || {
        black_box(black_box([u128::MAX, 1]).iter().sum::<u128>());
    });
    told("u128 iter().copied().sum", || {
        black_box(black_box([u128::MAX, 1]).iter().copied().sum::<u128>());
    });
    told("u128 iter().cloned().sum", || {
        black_box(black_box([u128::MAX, 1]).iter().cloned().sum::<u128>());
    });
    told("u128 array into_iter().sum", || {
        black_box(black_box([u128::MAX, 1]).into_iter().sum::<u128>());
    });
    told("u128 vec into_iter().sum", || {
        black_box(black_box(vec![u128::MAX, 1]).into_iter().sum::<u128>());
    });
    told("u128 iter().product", || {
        black_box(black_box([u128::MAX, 2]).iter().product::<u128>());
    });
    told("u128 iter().copied().product", || {
        black_box(black_box([u128::MAX, 2]).iter().copied().product::<u128>());
    });
    told("u128 range inclusive sum", || {
        black_box((black_box(u128::MAX - 1)..=u128::MAX).sum::<u128>());
    });
    told("u128 rev sum", || {
        black_box(black_box([u128::MAX, 1]).iter().rev().sum::<u128>());
    });
    told("u128 option sum", || {
        black_box(black_box([Some(u128::MAX), Some(1)]).into_iter().sum::<Option<u128>>());
    });
    told("usize iter().sum", || {
        black_box(black_box([usize::MAX, 1]).iter().sum::<usize>());
    });
    told("usize iter().copied().sum", || {
        black_box(black_box([usize::MAX, 1]).iter().copied().sum::<usize>());
    });
    told("usize iter().cloned().sum", || {
        black_box(black_box([usize::MAX, 1]).iter().cloned().sum::<usize>());
    });
    told("usize array into_iter().sum", || {
        black_box(black_box([usize::MAX, 1]).into_iter().sum::<usize>());
    });
    told("usize vec into_iter().sum", || {
        black_box(black_box(vec![usize::MAX, 1]).into_iter().sum::<usize>());
    });
    told("usize iter().product", || {
        black_box(black_box([usize::MAX, 2]).iter().product::<usize>());
    });
    told("usize iter().copied().product", || {
        black_box(black_box([usize::MAX, 2]).iter().copied().product::<usize>());
    });
    told("usize range inclusive sum", || {
        black_box((black_box(usize::MAX - 1)..=usize::MAX).sum::<usize>());
    });
    told("usize rev sum", || {
        black_box(black_box([usize::MAX, 1]).iter().rev().sum::<usize>());
    });
    told("usize option sum", || {
        black_box(black_box([Some(usize::MAX), Some(1)]).into_iter().sum::<Option<usize>>());
    });
    told("i8 iter().sum", || {
        black_box(black_box([i8::MAX, 1]).iter().sum::<i8>());
    });
    told("i8 iter().copied().sum", || {
        black_box(black_box([i8::MAX, 1]).iter().copied().sum::<i8>());
    });
    told("i8 iter().cloned().sum", || {
        black_box(black_box([i8::MAX, 1]).iter().cloned().sum::<i8>());
    });
    told("i8 array into_iter().sum", || {
        black_box(black_box([i8::MAX, 1]).into_iter().sum::<i8>());
    });
    told("i8 vec into_iter().sum", || {
        black_box(black_box(vec![i8::MAX, 1]).into_iter().sum::<i8>());
    });
    told("i8 iter().product", || {
        black_box(black_box([i8::MAX, 2]).iter().product::<i8>());
    });
    told("i8 iter().copied().product", || {
        black_box(black_box([i8::MAX, 2]).iter().copied().product::<i8>());
    });
    told("i8 range inclusive sum", || {
        black_box((black_box(i8::MAX - 1)..=i8::MAX).sum::<i8>());
    });
    told("i8 rev sum", || {
        black_box(black_box([i8::MAX, 1]).iter().rev().sum::<i8>());
    });
    told("i8 option sum", || {
        black_box(black_box([Some(i8::MAX), Some(1)]).into_iter().sum::<Option<i8>>());
    });
    told("i16 iter().sum", || {
        black_box(black_box([i16::MAX, 1]).iter().sum::<i16>());
    });
    told("i16 iter().copied().sum", || {
        black_box(black_box([i16::MAX, 1]).iter().copied().sum::<i16>());
    });
    told("i16 iter().cloned().sum", || {
        black_box(black_box([i16::MAX, 1]).iter().cloned().sum::<i16>());
    });
    told("i16 array into_iter().sum", || {
        black_box(black_box([i16::MAX, 1]).into_iter().sum::<i16>());
    });
    told("i16 vec into_iter().sum", || {
        black_box(black_box(vec![i16::MAX, 1]).into_iter().sum::<i16>());
    });
    told("i16 iter().product", || {
        black_box(black_box([i16::MAX, 2]).iter().product::<i16>());
    });
    told("i16 iter().copied().product", || {
        black_box(black_box([i16::MAX, 2]).iter().copied().product::<i16>());
    });
    told("i16 range inclusive sum", || {
        black_box((black_box(i16::MAX - 1)..=i16::MAX).sum::<i16>());
    });
    told("i16 rev sum", || {
        black_box(black_box([i16::MAX, 1]).iter().rev().sum::<i16>());
    });
    told("i16 option sum", || {
        black_box(black_box([Some(i16::MAX), Some(1)]).into_iter().sum::<Option<i16>>());
    });
    told("i32 iter().sum", || {
        black_box(black_box([i32::MAX, 1]).iter().sum::<i32>());
    });
    told("i32 iter().copied().sum", || {
        black_box(black_box([i32::MAX, 1]).iter().copied().sum::<i32>());
    });
    told("i32 iter().cloned().sum", || {
        black_box(black_box([i32::MAX, 1]).iter().cloned().sum::<i32>());
    });
    told("i32 array into_iter().sum", || {
        black_box(black_box([i32::MAX, 1]).into_iter().sum::<i32>());
    });
    told("i32 vec into_iter().sum", || {
        black_box(black_box(vec![i32::MAX, 1]).into_iter().sum::<i32>());
    });
    told("i32 iter().product", || {
        black_box(black_box([i32::MAX, 2]).iter().product::<i32>());
    });
    told("i32 iter().copied().product", || {
        black_box(black_box([i32::MAX, 2]).iter().copied().product::<i32>());
    });
    told("i32 range inclusive sum", || {
        black_box((black_box(i32::MAX - 1)..=i32::MAX).sum::<i32>());
    });
    told("i32 rev sum", || {
        black_box(black_box([i32::MAX, 1]).iter().rev().sum::<i32>());
    });
    told("i32 option sum", || {
        black_box(black_box([Some(i32::MAX), Some(1)]).into_iter().sum::<Option<i32>>());
    });
    told("i64 iter().sum", || {
        black_box(black_box([i64::MAX, 1]).iter().sum::<i64>());
    });
    told("i64 iter().copied().sum", || {
        black_box(black_box([i64::MAX, 1]).iter().copied().sum::<i64>());
    });
    told("i64 iter().cloned().sum", || {
        black_box(black_box([i64::MAX, 1]).iter().cloned().sum::<i64>());
    });
    told("i64 array into_iter().sum", || {
        black_box(black_box([i64::MAX, 1]).into_iter().sum::<i64>());
    });
    told("i64 vec into_iter().sum", || {
        black_box(black_box(vec![i64::MAX, 1]).into_iter().sum::<i64>());
    });
    told("i64 iter().product", || {
        black_box(black_box([i64::MAX, 2]).iter().product::<i64>());
    });
    told("i64 iter().copied().product", || {
        black_box(black_box([i64::MAX, 2]).iter().copied().product::<i64>());
    });
    told("i64 range inclusive sum", || {
        black_box((black_box(i64::MAX - 1)..=i64::MAX).sum::<i64>());
    });
    told("i64 rev sum", || {
        black_box(black_box([i64::MAX, 1]).iter().rev().sum::<i64>());
    });
    told("i64 option sum", || {
        black_box(black_box([Some(i64::MAX), Some(1)]).into_iter().sum::<Option<i64>>());
    });
    told("i128 iter().sum", || {
        black_box(black_box([i128::MAX, 1]).iter().sum::<i128>());
    });
    told("i128 iter().copied().sum", || {
        black_box(black_box([i128::MAX, 1]).iter().copied().sum::<i128>());
    });
    told("i128 iter().cloned().sum", || {
        black_box(black_box([i128::MAX, 1]).iter().cloned().sum::<i128>());
    });
    told("i128 array into_iter().sum", || {
        black_box(black_box([i128::MAX, 1]).into_iter().sum::<i128>());
    });
    told("i128 vec into_iter().sum", || {
        black_box(black_box(vec![i128::MAX, 1]).into_iter().sum::<i128>());
    });
    told("i128 iter().product", || {
        black_box(black_box([i128::MAX, 2]).iter().product::<i128>());
    });
    told("i128 iter().copied().product", || {
        black_box(black_box([i128::MAX, 2]).iter().copied().product::<i128>());
    });
    told("i128 range inclusive sum", || {
        black_box((black_box(i128::MAX - 1)..=i128::MAX).sum::<i128>());
    });
    told("i128 rev sum", || {
        black_box(black_box([i128::MAX, 1]).iter().rev().sum::<i128>());
    });
    told("i128 option sum", || {
        black_box(black_box([Some(i128::MAX), Some(1)]).into_iter().sum::<Option<i128>>());
    });
    told("isize iter().sum", || {
        black_box(black_box([isize::MAX, 1]).iter().sum::<isize>());
    });
    told("isize iter().copied().sum", || {
        black_box(black_box([isize::MAX, 1]).iter().copied().sum::<isize>());
    });
    told("isize iter().cloned().sum", || {
        black_box(black_box([isize::MAX, 1]).iter().cloned().sum::<isize>());
    });
    told("isize array into_iter().sum", || {
        black_box(black_box([isize::MAX, 1]).into_iter().sum::<isize>());
    });
    told("isize vec into_iter().sum", || {
        black_box(black_box(vec![isize::MAX, 1]).into_iter().sum::<isize>());
    });
    told("isize iter().product", || {
        black_box(black_box([isize::MAX, 2]).iter().product::<isize>());
    });
    told("isize iter().copied().product", || {
        black_box(black_box([isize::MAX, 2]).iter().copied().product::<isize>());
    });
    told("isize range inclusive sum", || {
        black_box((black_box(isize::MAX - 1)..=isize::MAX).sum::<isize>());
    });
    told("isize rev sum", || {
        black_box(black_box([isize::MAX, 1]).iter().rev().sum::<isize>());
    });
    told("isize option sum", || {
        black_box(black_box([Some(isize::MAX), Some(1)]).into_iter().sum::<Option<isize>>());
    });
}
