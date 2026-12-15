#![feature(rustc_attrs)]

use std::alloc::GlobalAlloc;

#[rustc_std_internal_symbol]
pub unsafe fn __rust_dealloc(pointer: *mut u8, size: usize, align: usize) {
    unsafe {
        std::alloc::System.dealloc(pointer, std::alloc::Layout::from_size_align_unchecked(size, align))
    }
}

pub fn run() -> i32 {
    let made = vec![1u8; 10];
    made.len() as i32 + mylib::value()
}
