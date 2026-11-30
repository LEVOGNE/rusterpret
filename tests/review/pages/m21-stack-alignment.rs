#[repr(align(32))]
#[derive(Clone, Copy)]
struct A32(u8);
#[repr(align(64))]
#[derive(Clone, Copy)]
struct A64(u8);
#[repr(align(128))]
#[derive(Clone, Copy)]
struct A128(u8);
#[repr(align(4096))]
#[derive(Clone, Copy)]
struct Page(u8);
#[derive(Clone, Copy)]
struct Holder {
    before: u8,
    inner: A64,
}
static STATIC64: A64 = A64(1);
static STATIC_PAGE: Page = Page(1);

fn address<T>(value: &T) -> usize {
    value as *const T as usize
}
fn parameter(value: A64) -> usize {
    address(&value) % 64
}
fn second_parameter(_: u8, value: A128, _: u8) -> usize {
    address(&value) % 128
}
fn returned(v: u8) -> A64 {
    A64(v)
}

pub fn run(x: i32) -> usize {
    let a16 = 0u128;
    let a32 = A32(1);
    let a64 = A64(2);
    let a128 = A128(3);
    let page = Page(4);
    let holder = Holder { before: 1, inner: A64(5) };
    let array = [A64(6); 3];
    let tuple = (1u8, A64(7), 2u8);
    let closure = move || address(&a64) % 64;
    match x {
        0 => address(&a16) % 16,
        1 => address(&a32) % 32,
        2 => address(&a64) % 64,
        3 => address(&a128) % 128,
        4 => address(&page) % 4096,
        5 => address(&holder.inner) % 64,
        6 => address(&array[1]) % 64,
        7 => address(&tuple.1) % 64,
        8 => parameter(a64),
        9 => second_parameter(1, a128, 2),
        10 => closure(),
        11 => address(&returned(8)) % 64,
        12 => address(&*Box::new(A64(9))) % 64,
        13 => address(&*Box::new(Page(9))) % 4096,
        14 => address(&vec![A128(1), A128(2)][1]) % 128,
        15 => address(&STATIC64) % 64,
        16 => address(&STATIC_PAGE) % 4096,
        17 => address(&*std::rc::Rc::new(A64(1))) % 64,
        18 => std::mem::align_of_val(&a64) + std::mem::size_of_val(&holder),
        19 => {
            let mut buffer = [A64(0); 2];
            let pointer = buffer.as_mut_ptr() as usize;
            pointer & 63
        }
        _ => 0,
    }
}
