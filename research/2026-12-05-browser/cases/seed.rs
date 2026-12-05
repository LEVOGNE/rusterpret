use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};

pub fn run(count: i64) -> String {
    let state = RandomState::new();
    let mut map = HashMap::with_hasher(state.clone());
    for key in 0..count {
        map.insert(key, key * key);
    }
    let first: Vec<i64> = map.keys().copied().take(5).collect();
    format!("hash {:016x}, first keys {first:?}", state.hash_one(count))
}
