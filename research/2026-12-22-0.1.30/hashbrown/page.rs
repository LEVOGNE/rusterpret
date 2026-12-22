use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, DefaultHasher};

pub fn run(x: u64) -> String {
    let mut map: HashMap<u64, u64, BuildHasherDefault<DefaultHasher>> = HashMap::default();
    for i in 0..x {
        map.insert(i * 7919, i);
    }
    let order: Vec<u64> = map.values().copied().take(12).collect();
    let mut set: HashSet<u8, BuildHasherDefault<DefaultHasher>> = HashSet::default();
    set.insert(1);
    let small = set.capacity();
    for i in 0..5 {
        set.insert(i);
    }
    format!("{order:?} {} {small} {}", map.capacity(), set.capacity())
}
