use std::cell::Cell;
use std::mem::{MaybeUninit, offset_of};
use std::rc::Rc;
use std::sync::Arc;

#[repr(align(64))]
struct Aligned(u8);
#[repr(C)]
struct Header {
    tag: u8,
    count: u32,
    value: u64,
}
#[repr(C)]
struct Node {
    weight: u32,
    link: Link,
}
#[repr(C)]
struct Link {
    next: usize,
}
union Bits {
    float: f32,
    int: u32,
    bytes: [u8; 4],
}
static ALIGNED_STATIC: Aligned = Aligned(3);
static NUMBERS: [u64; 4] = [1, 2, 3, 4];

fn context_callback(context: usize, v: i64) {
    unsafe { *(context as *mut i64) += v };
}
fn tagged(pointer: *const u64, tag: usize) -> usize {
    pointer as usize | tag
}
fn untag(word: usize) -> (*const u64, usize) {
    ((word & !7) as *const u64, word & 7)
}

pub fn run(x: i32) -> String {
    let s = x.rem_euclid(100) as u64;
    let mut out = Vec::new();
    let local = s;
    let boxed = Box::new(s);
    let list: Vec<u128> = vec![1, 2, 3];
    let aligned_local = Aligned(1);
    let aligned_box = Box::new(Aligned(2));
    out.push(format!(
        "{} {} {} {} {} {}",
        (&local as *const u64 as usize) % 8,
        (&*boxed as *const u64 as usize) % 8,
        (list.as_ptr() as usize) % 16,
        (&aligned_local as *const Aligned as usize) % 64,
        (&*aligned_box as *const Aligned as usize) % 64,
        (&ALIGNED_STATIC as *const Aligned as usize) % 64
    ));
    let array = [10u64, 20, 30, 40];
    let first = &array[0] as *const u64;
    let third = &array[2] as *const u64;
    out.push(format!(
        "{} {} {} {}",
        unsafe { third.offset_from(first) },
        third as usize - first as usize,
        first < third,
        std::ptr::eq(first, array.as_ptr())
    ));
    let range = array.as_ptr_range();
    out.push(format!("{} {}", unsafe { range.end.offset_from(range.start) }, unsafe { *range.end.sub(1) }));
    let other = Box::new(s);
    out.push(format!("{} {}", std::ptr::eq(&*boxed, &*other), *boxed == *other));
    let moved = boxed;
    out.push((*moved).to_string());
    let mut total = 0i64;
    let context = &mut total as *mut i64 as usize;
    context_callback(context, 5);
    context_callback(context, s as i64);
    out.push(total.to_string());
    let value = Box::new(77u64);
    let word = tagged(&*value, 5);
    let (pointer, tag) = untag(word);
    out.push(format!("{} {}", unsafe { *pointer }, tag));
    let raw = Box::into_raw(Box::new(s + 1));
    let as_number = raw as usize;
    let back = unsafe { Box::from_raw(as_number as *mut u64) };
    out.push(back.to_string());
    let header = Header { tag: 1, count: 2, value: s };
    let base = &header as *const Header as *const u8;
    let count = unsafe { *(base.add(offset_of!(Header, count)) as *const u32) };
    let value_pointer = &header.value as *const u64;
    let container = unsafe { &*((value_pointer as *const u8).sub(offset_of!(Header, value)) as *const Header) };
    out.push(format!("{count} {} {} {}", container.tag, offset_of!(Header, value), std::mem::size_of::<Header>()));
    let mut nodes = [Node { weight: 1, link: Link { next: 0 } }, Node { weight: 2, link: Link { next: 0 } }, Node { weight: 3, link: Link { next: 0 } }];
    let second = &nodes[1].link as *const Link as usize;
    let third_link = &nodes[2].link as *const Link as usize;
    nodes[0].link.next = second;
    nodes[1].link.next = third_link;
    let mut weights = Vec::new();
    let mut current = &nodes[0].link as *const Link;
    loop {
        let node = unsafe { &*((current as *const u8).sub(offset_of!(Node, link)) as *const Node) };
        weights.push(node.weight);
        if node.link.next == 0 {
            break;
        }
        current = node.link.next as *const Link;
    }
    out.push(format!("{weights:?}"));
    let bits = Bits { float: 1.5 };
    out.push(format!("{:#x} {:?}", unsafe { bits.int }, unsafe { bits.bytes }));
    let words = [0x0102_0304u32, 0x0506_0708];
    let (prefix, middle, suffix) = unsafe { words.align_to::<u8>() };
    out.push(format!("{} {} {}", prefix.len(), middle.len(), suffix.len()));
    let bytes: &[u8] = unsafe { std::slice::from_raw_parts(words.as_ptr() as *const u8, 8) };
    let (prefix, middle, suffix) = unsafe { bytes.align_to::<u32>() };
    out.push(format!("{} {:x?} {}", prefix.len(), middle, suffix.len()));
    out.push((NUMBERS.as_ptr() as *const u8).align_offset(8).to_string());
    out.push((unsafe { (NUMBERS.as_ptr() as *const u8).add(3) }).align_offset(4).to_string());
    let mut uninit: MaybeUninit<[u32; 4]> = MaybeUninit::uninit();
    let filled = unsafe {
        let base = uninit.as_mut_ptr() as *mut u32;
        for i in 0..4 {
            base.add(i).write(i as u32 * s as u32);
        }
        uninit.assume_init()
    };
    out.push(format!("{filled:?}"));
    let mut spare: Vec<u16> = Vec::with_capacity(4);
    for (i, slot) in spare.spare_capacity_mut().iter_mut().enumerate() {
        slot.write(i as u16 + 1);
    }
    unsafe { spare.set_len(4) };
    out.push(format!("{spare:?}"));
    let mut overlap = [1u8, 2, 3, 4, 5, 6];
    unsafe { std::ptr::copy(overlap.as_ptr(), overlap.as_mut_ptr().add(2), 4) };
    out.push(format!("{overlap:?}"));
    let rc = Rc::new(Cell::new(s));
    let rc_raw = Rc::into_raw(Rc::clone(&rc));
    unsafe {
        (*rc_raw).set(s + 5);
        Rc::increment_strong_count(rc_raw);
        drop(Rc::from_raw(rc_raw));
        drop(Rc::from_raw(rc_raw));
    }
    out.push(format!("{} {}", rc.get(), Rc::strong_count(&rc)));
    let arc = Arc::new(String::from("arc"));
    let arc_raw = Arc::into_raw(arc);
    let arc = unsafe { Arc::from_raw(arc_raw) };
    out.push(format!("{} {}", arc.len(), std::ptr::eq(Arc::as_ptr(&arc), arc_raw)));
    let wide: *const [u64] = std::ptr::slice_from_raw_parts(array.as_ptr(), 3);
    out.push(format!("{} {:?}", wide.len(), unsafe { &*wide }));
    let far = array.as_ptr().wrapping_add(1000).wrapping_sub(999);
    out.push(unsafe { *far }.to_string());
    let zeroed: [u64; 3] = unsafe { std::mem::zeroed() };
    let unit_a = ();
    let unit_b = ();
    out.push(format!("{zeroed:?} {}", std::mem::size_of_val(&unit_a) + std::mem::size_of_val(&unit_b)));
    let text = String::from("héllo");
    let (pointer, length) = (text.as_ptr(), text.len());
    let rebuilt = unsafe { std::str::from_utf8_unchecked(std::slice::from_raw_parts(pointer, length)) };
    out.push(rebuilt.to_uppercase());
    out.join(" ")
}
