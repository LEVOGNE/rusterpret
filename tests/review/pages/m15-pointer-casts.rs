use std::mem::transmute;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};

#[repr(transparent)]
#[derive(Clone, Copy)]
struct Meters(u8);

fn read(v: &i32) -> i32 {
    *v + 1
}
fn write(v: &mut i32) {
    *v += 10;
}
fn meters(m: Meters) -> u8 {
    m.0 + 1
}
fn code(c: char) -> u32 {
    c as u32 + 1
}
fn size(v: usize) -> usize {
    v * 2
}
fn maybe(v: Option<&i32>) -> i32 {
    v.map_or(-1, |v| *v * 2)
}
fn boxed(v: Box<i32>) -> i32 {
    *v + 5
}
fn two(a: i32, b: i32) -> i32 {
    a * 10 + b
}
fn nothing() -> i32 {
    77
}

static CALLBACK: AtomicUsize = AtomicUsize::new(0);
static CALLBACK_PTR: AtomicPtr<()> = AtomicPtr::new(std::ptr::null_mut());

extern "C" fn c_compare(a: *const i32, b: *const i32) -> i32 {
    unsafe { (*a).cmp(&*b) as i32 }
}
extern "C" fn c_sort(base: *mut i32, len: usize, compare: extern "C" fn(*const i32, *const i32) -> i32) {
    unsafe {
        for i in 1..len {
            let mut j = i;
            while j > 0 && compare(base.add(j - 1), base.add(j)) > 0 {
                std::ptr::swap(base.add(j - 1), base.add(j));
                j -= 1;
            }
        }
    }
}
extern "C" fn c_apply(f: Option<extern "C" fn(i32) -> i32>, v: i32) -> i32 {
    match f {
        Some(f) => f(v),
        None => -v,
    }
}
extern "C" fn c_double(v: i32) -> i32 {
    v * 2
}
extern "system" fn system_abi(a: u8, b: u64) -> u64 {
    a as u64 + b
}
extern "C-unwind" fn c_unwind(a: i32) -> i32 {
    a + 3
}
extern "Rust" fn rust_abi(a: i32) -> i32 {
    a + 4
}
unsafe extern "C" fn c_callback_with_data(data: *mut std::ffi::c_void, v: i32) {
    unsafe {
        let total = &mut *(data as *mut i64);
        *total += v as i64;
    }
}
fn for_each_c(items: &[i32], callback: unsafe extern "C" fn(*mut std::ffi::c_void, i32), data: *mut std::ffi::c_void) {
    for item in items {
        unsafe { callback(data, *item) };
    }
}
unsafe extern "C" fn trampoline<F: FnMut(i32)>(data: *mut std::ffi::c_void, v: i32) {
    unsafe { (*(data as *mut F))(v) }
}
fn for_each_closure<F: FnMut(i32)>(items: &[i32], mut f: F) {
    for_each_c(items, trampoline::<F>, &mut f as *mut F as *mut std::ffi::c_void);
}

pub fn run(x: i32) -> String {
    let s = x % 1000;
    let mut out = Vec::new();
    unsafe {
        let by_pointer: fn(*const i32) -> i32 = transmute(read as fn(&i32) -> i32);
        out.push(by_pointer(&s).to_string());
        let mut target = s;
        let by_mut_pointer: fn(*mut i32) = transmute(write as fn(&mut i32));
        by_mut_pointer(&mut target);
        let by_non_null: fn(NonNull<i32>) = transmute(write as fn(&mut i32));
        by_non_null(NonNull::from(&mut target));
        out.push(target.to_string());
        let by_u8: fn(u8) -> u8 = transmute(meters as fn(Meters) -> u8);
        out.push(by_u8(41).to_string());
        let by_meters: fn(Meters) -> Meters = transmute(meters as fn(Meters) -> u8);
        out.push(by_meters(Meters(1)).0.to_string());
        let by_u32: fn(u32) -> u32 = transmute(code as fn(char) -> u32);
        out.push(by_u32(65).to_string());
        let by_u64: fn(u64) -> u64 = transmute(size as fn(usize) -> usize);
        out.push(by_u64(21).to_string());
        let by_raw: fn(*const i32) -> i32 = transmute(maybe as fn(Option<&i32>) -> i32);
        out.push(format!("{} {}", by_raw(&s), by_raw(std::ptr::null())));
        let by_box_pointer: fn(NonNull<i32>) -> i32 = transmute(boxed as fn(Box<i32>) -> i32);
        out.push(by_box_pointer(NonNull::new_unchecked(Box::into_raw(Box::new(s)))).to_string());
        let erased: *const () = two as fn(i32, i32) -> i32 as *const ();
        let back: fn(i32, i32) -> i32 = transmute(erased);
        out.push(back(s, 3).to_string());
        CALLBACK.store(nothing as fn() -> i32 as usize, Ordering::SeqCst);
        let stored: fn() -> i32 = transmute(CALLBACK.load(Ordering::SeqCst));
        out.push(stored().to_string());
        CALLBACK_PTR.store(two as fn(i32, i32) -> i32 as *mut (), Ordering::SeqCst);
        let stored: fn(i32, i32) -> i32 = transmute(CALLBACK_PTR.load(Ordering::SeqCst));
        out.push(stored(4, s).to_string());
        let optional: Option<fn() -> i32> = transmute(0usize);
        out.push(optional.is_none().to_string());
        let optional: Option<fn() -> i32> = transmute(nothing as fn() -> i32);
        out.push(optional.map_or(0, |f| f()).to_string());
        let unsafe_version: unsafe fn(&i32) -> i32 = read;
        out.push(unsafe_version(&s).to_string());
    }
    let same = two as fn(i32, i32) -> i32;
    out.push(format!("{} {}", same == two as fn(i32, i32) -> i32, std::ptr::fn_addr_eq(same, nothing as fn() -> i32)));
    out.push((same as usize != 0).to_string());
    let mut list = [s, 5, -3, 9, 0, 2];
    c_sort(list.as_mut_ptr(), list.len(), c_compare);
    out.push(format!("{list:?}"));
    out.push(format!("{} {}", c_apply(Some(c_double), s), c_apply(None, s)));
    let system: extern "system" fn(u8, u64) -> u64 = system_abi;
    let unwind: extern "C-unwind" fn(i32) -> i32 = c_unwind;
    let rust: extern "Rust" fn(i32) -> i32 = rust_abi;
    let plain: fn(i32) -> i32 = rust_abi;
    out.push(format!("{} {} {} {}", system(1, 2), unwind(s), rust(s), plain(s)));
    let mut total = 0i64;
    for_each_c(&[1, 2, s], c_callback_with_data, &mut total as *mut i64 as *mut std::ffi::c_void);
    out.push(total.to_string());
    let mut collected = Vec::new();
    for_each_closure(&[s, 7, 8], |v| collected.push(v * 2));
    out.push(format!("{collected:?}"));
    let mut sum = 0;
    for_each_closure(&[1, 2, 3], |v| sum += v);
    out.push(sum.to_string());
    out.join(" ")
}
