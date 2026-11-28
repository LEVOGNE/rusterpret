use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

static COUNTER: AtomicI64 = AtomicI64::new(0);
static TABLE: [u16; 5] = [3, 1, 4, 1, 5];
static NAMES: OnceLock<Vec<String>> = OnceLock::new();

#[repr(C)]
struct Halves {
    low: u16,
    high: i16,
}

union Bits {
    number: f32,
    raw: u32,
}

fn names() -> &'static Vec<String> {
    NAMES.get_or_init(|| {
        vec![
            String::from("zero"),
            String::from("one"),
            String::from("two"),
        ]
    })
}

fn products(x: i32) -> Vec<(i32, i32)> {
    let mut pairs = Vec::new();
    'outer: for a in 1..12 {
        for b in a..12 {
            if a * b == x.rem_euclid(40) {
                pairs.push((a, b));
                continue 'outer;
            }
            if a + b > 20 {
                break 'outer;
            }
        }
    }
    pairs
}

fn pointers(x: i32) -> (i64, i32, u32, i32) {
    let mut values = [x, 2, 3, 4];
    let pointer = values.as_mut_ptr();
    let sum = unsafe {
        *pointer.add(1) = 20;
        pointer.add(3).write(40);
        i64::from(*pointer) + i64::from(*pointer.add(1)) + i64::from(pointer.add(2).read())
    };
    let halves = unsafe { std::mem::transmute::<i32, Halves>(x) };
    let back = i32::from(halves.low) - i32::from(halves.high);
    let bits = Bits { number: x as f32 };
    let raw = unsafe { bits.raw };
    let boxed = Box::into_raw(Box::new(x));
    let restored = unsafe {
        *boxed = (*boxed).wrapping_add(1);
        Box::from_raw(boxed)
    };
    (sum + i64::from(values[3]), back, raw, *restored)
}

pub fn run(x: i32) -> String {
    let before = COUNTER.load(Ordering::SeqCst);
    COUNTER.fetch_add(i64::from(x), Ordering::SeqCst);
    let moved = COUNTER.load(Ordering::SeqCst) - before;
    let mut ages = HashMap::new();
    for (index, name) in ["ada", "bob", "cy", "dee"].iter().enumerate() {
        ages.insert(*name, x.wrapping_mul(index as i32 + 1) % 90);
    }
    *ages.entry("bob").or_insert(0) += 1;
    let mut keys: Vec<&str> = ages.keys().copied().collect();
    keys.sort();
    let seen: HashSet<i32> = (0..20).map(|n| (n * (x % 1000)) % 7).collect();
    let shared = Arc::new(Mutex::new(Vec::new()));
    for step in 0..3 {
        let clone = Arc::clone(&shared);
        let value = step * x;
        clone.lock().unwrap().push(value);
    }
    let total: i64 = shared
        .lock()
        .unwrap()
        .iter()
        .map(|value| i64::from(*value))
        .sum();
    format!(
        "{moved} {:?} {keys:?} {} {} {total} {:?} {:?} {} {} {}",
        ages.get("bob"),
        ages.len(),
        seen.len(),
        pointers(x),
        products(x),
        TABLE[x.rem_euclid(5) as usize],
        names()[x.rem_euclid(3) as usize],
        Arc::strong_count(&shared)
    )
}
