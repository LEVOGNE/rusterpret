use std::sync::atomic::{AtomicI32, Ordering};
static HIT: AtomicI32 = AtomicI32::new(0);
extern "C" fn early() { HIT.fetch_add(1, Ordering::SeqCst); }
#[used]
#[unsafe(link_section = ".ctors")]
static EARLY: extern "C" fn() = early;
fn main() { println!("{}", HIT.load(Ordering::SeqCst)); }
