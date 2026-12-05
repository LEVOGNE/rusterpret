use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicI64, Ordering};

static TOTAL: AtomicI64 = AtomicI64::new(0);
static SEEN: Mutex<Vec<i64>> = Mutex::new(Vec::new());

thread_local! {
    static COUNTS: RefCell<BTreeMap<i64, u32>> = const { RefCell::new(BTreeMap::new()) };
}

pub fn run(a: i64) -> String {
    let total = TOTAL.fetch_add(a, Ordering::Relaxed) + a;
    let mut seen = SEEN.lock().unwrap();
    seen.push(a);
    let largest = seen.iter().copied().max().unwrap_or(0);
    let again = COUNTS.with_borrow_mut(|counts| {
        let count = counts.entry(a).or_insert(0);
        *count += 1;
        *count
    });
    assert!(a != 13, "thirteen is refused after {} calls", seen.len());
    format!("total {total}, calls {}, largest {largest}, seen {again} times", seen.len())
}
