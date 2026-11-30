use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

type Fixed = BuildHasherDefault<DefaultHasher>;

#[derive(Default)]
struct Identity(u64);
impl Hasher for Identity {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = self.0 << 8 | *byte as u64;
        }
    }
    fn write_u32(&mut self, value: u32) {
        self.0 = value as u64;
    }
}

pub fn run(x: i32) -> String {
    let count = [5usize, 14, 15, 28, 29, 100, 1000, 5000][x.rem_euclid(8) as usize];
    match x.div_euclid(8) {
        0 => {
            let map: HashMap<u32, u32, Fixed> = (0..count as u32).map(|i| (i.wrapping_mul(2654435761), i)).collect();
            format!("{} {:?}", map.len(), map.values().take(24).collect::<Vec<_>>())
        }
        1 => {
            let set: HashSet<String, Fixed> = (0..count).map(|i| format!("key-{i}")).collect();
            format!("{} {:?}", set.len(), set.iter().take(16).collect::<Vec<_>>())
        }
        2 => {
            let mut map: HashMap<u32, usize, BuildHasherDefault<Identity>> = HashMap::default();
            for i in 0..count {
                map.insert((i as u32 % 7) << 28 | i as u32, i);
            }
            for i in (0..count).step_by(3) {
                map.remove(&((i as u32 % 7) << 28 | i as u32));
            }
            for i in 0..count / 2 {
                map.insert(i as u32 * 16, i);
            }
            format!("{} {:?}", map.len(), map.keys().take(24).collect::<Vec<_>>())
        }
        3 => {
            let mut map: HashMap<&str, i32, Fixed> = HashMap::default();
            for (i, word) in "the quick brown fox jumps over the lazy dog and then the dog chases the quick fox back over the hill".split(' ').cycle().take(count).enumerate() {
                *map.entry(word).or_insert(0) += i as i32;
            }
            format!("{:?}", map)
        }
        _ => {
            let map: HashMap<u64, (), Fixed> = (0..count as u64).map(|i| (i, ())).collect();
            let drained: Vec<u64> = map.into_iter().map(|(k, _)| k).take(24).collect();
            format!("{drained:?}")
        }
    }
}
