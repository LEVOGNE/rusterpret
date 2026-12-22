use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, DefaultHasher};

type Fixed = BuildHasherDefault<DefaultHasher>;

fn walked(count: u64, removed: u64, grown: u64) -> u64 {
    let mut map: HashMap<u64, u64, Fixed> = HashMap::default();
    for i in 0..count {
        map.insert(i.wrapping_mul(0x9E37_79B9_7F4A_7C15), i);
    }
    for i in 0..removed {
        map.remove(&(i * 3).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    }
    for i in 0..grown {
        map.insert((count + i).wrapping_mul(0x9E37_79B9_7F4A_7C15), count + i);
    }
    map.values().fold(0u64, |sum, value| sum.wrapping_mul(31).wrapping_add(*value))
}

pub fn run(x: u64) -> String {
    let mut out = Vec::new();
    for count in [3u64, 8, 9, 12, 14, 15, 16, 28, 29, 100, 500, 5000] {
        out.push(format!("{count}:{:x}", walked(count, 0, 0)));
        out.push(format!("{count}r:{:x}", walked(count, count / 4, count / 8)));
    }
    let mut sets = Vec::new();
    for count in 0u8..20 {
        let set: HashSet<u8, Fixed> = (0..count).collect();
        sets.push(set.capacity());
    }
    let reserved: HashMap<u8, u8, Fixed> = HashMap::with_capacity_and_hasher(x as usize, Fixed::default());
    format!("{} {sets:?} {}", out.join(" "), reserved.capacity())
}
