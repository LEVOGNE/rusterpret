use std::collections::{HashMap, HashSet};

pub fn run(x: i32) -> String {
    let wanted = x.unsigned_abs() as usize;
    let set = HashSet::<u8>::with_capacity(wanted);
    let map: HashMap<u64, u64> = HashMap::with_capacity(wanted);
    format!("{} {}", set.capacity(), map.capacity())
}
