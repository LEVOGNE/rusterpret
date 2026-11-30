use std::cmp::{Ordering, Reverse};

struct Check {
    sum: u64,
    cases: u32,
    wrong: Vec<String>,
}
impl Check {
    fn note(&mut self, value: u64) {
        self.sum = (self.sum ^ value).wrapping_mul(0x100000001b3);
        self.cases += 1;
    }
    fn ensure(&mut self, what: &str, length: usize, pattern: usize, ok: bool) {
        if !ok && self.wrong.len() < 6 {
            self.wrong.push(format!("{what} length {length} pattern {pattern}"));
        }
        self.cases += 1;
    }
    fn list<T: Into<u64> + Copy>(&mut self, items: &[T]) {
        for item in items {
            self.sum = (self.sum ^ (*item).into()).wrapping_mul(0x100000001b3);
        }
    }
}
struct Data;
impl Data {
    fn make(length: usize, pattern: usize, seed: u32) -> Vec<u32> {
        let mut state = seed.wrapping_mul(2654435761).wrapping_add(length as u32);
        let mut random = move || {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            state >> 8
        };
        (0..length)
            .map(|i| match pattern {
                0 => random(),
                1 => i as u32,
                2 => (length - i) as u32,
                3 => random() % 4,
                4 => (i % 17) as u32 * 1000 + (i / 17) as u32,
                5 => if i < length / 2 { i as u32 * 2 } else { (length - i) as u32 * 2 + 1 },
                6 => 7,
                7 => if i % 10 == 9 { random() } else { i as u32 },
                8 => (i as u32).wrapping_mul(2654435761) >> 20,
                _ => if i % 2 == 0 { i as u32 } else { u32::MAX - i as u32 },
            })
            .collect()
    }
    const BIG: [usize; 17] = [100, 127, 128, 129, 200, 255, 256, 257, 300, 500, 511, 512, 513, 777, 1000, 1024, 1500];
    fn sorted(items: &[u32]) -> bool {
        items.windows(2).all(|w| w[0] <= w[1])
    }
    fn permutation(a: &[u32], b: &[u32]) -> bool {
        a.len() == b.len() && a.iter().fold(0u64, |s, v| s.wrapping_add((*v as u64).wrapping_mul(0x9e3779b97f4a7c15) ^ *v as u64)) == b.iter().fold(0u64, |s, v| s.wrapping_add((*v as u64).wrapping_mul(0x9e3779b97f4a7c15) ^ *v as u64))
    }
}

fn integers(check: &mut Check, lengths: &[usize], pattern: usize) {
    for length in lengths.iter().copied() {
        {
            let original = Data::make(length, pattern, 11);
            let mut stable = original.clone();
            stable.sort();
            check.ensure("sort", length, pattern, Data::sorted(&stable) && Data::permutation(&stable, &original));
            check.list(&stable);
            let mut unstable = original.clone();
            unstable.sort_unstable();
            check.ensure("sort_unstable", length, pattern, unstable == stable);
            let mut by = original.clone();
            by.sort_by(|a, b| b.cmp(a));
            check.ensure("sort_by", length, pattern, by.iter().rev().eq(stable.iter()));
            let mut unstable_by = original.clone();
            unstable_by.sort_unstable_by(|a, b| (a % 100).cmp(&(b % 100)).then(a.cmp(b)));
            check.ensure("sort_unstable_by", length, pattern, unstable_by.windows(2).all(|w| (w[0] % 100, w[0]) <= (w[1] % 100, w[1])));
            check.list(&unstable_by);
            let mut by_key = original.clone();
            by_key.sort_by_key(|v| Reverse(*v / 3));
            check.ensure("sort_by_key", length, pattern, by_key.windows(2).all(|w| w[0] / 3 >= w[1] / 3));
            check.list(&by_key);
            let mut cached = original.clone();
            cached.sort_by_cached_key(|v| v.to_string());
            check.ensure("sort_by_cached_key", length, pattern, cached.windows(2).all(|w| w[0].to_string() <= w[1].to_string()));
            check.list(&cached);
            let mut unstable_key = original.clone();
            unstable_key.sort_unstable_by_key(|v| (*v as i64 - 1_000_000).abs());
            check.ensure("sort_unstable_by_key", length, pattern, unstable_key.windows(2).all(|w| (w[0] as i64 - 1_000_000).abs() <= (w[1] as i64 - 1_000_000).abs()));
            check.ensure("is_sorted", length, pattern, stable.is_sorted() && by.is_sorted_by(|a, b| a >= b) && by_key.is_sorted_by_key(|v| Reverse(*v / 3)) && (original.is_sorted() == Data::sorted(&original)));
            let pairs: Vec<(u32, usize)> = original.iter().map(|v| v % 8).zip(0..).collect();
            let mut stable_pairs = pairs.clone();
            stable_pairs.sort_by_key(|p| p.0);
            check.ensure("stability", length, pattern, stable_pairs.windows(2).all(|w| w[0].0 < w[1].0 || (w[0].0 == w[1].0 && w[0].1 < w[1].1)));
            let mut cached_pairs = pairs.clone();
            cached_pairs.sort_by_cached_key(|p| p.0);
            check.ensure("cached stability", length, pattern, cached_pairs == stable_pairs);
            if length > 0 {
                for index in [0, length / 3, length / 2, length - 1] {
                    let mut selected = original.clone();
                    let (low, middle, high) = selected.select_nth_unstable(index);
                    let middle = *middle;
                    check.ensure("select_nth_unstable", length, pattern, middle == stable[index] && low.iter().all(|v| *v <= middle) && high.iter().all(|v| *v >= middle));
                    let mut selected = original.clone();
                    let (_, middle, _) = selected.select_nth_unstable_by(index, |a, b| b.cmp(a));
                    check.ensure("select_nth_unstable_by", length, pattern, *middle == stable[length - 1 - index]);
                    let mut selected = original.clone();
                    let (_, middle, _) = selected.select_nth_unstable_by_key(index, |v| v / 2);
                    check.ensure("select_nth_unstable_by_key", length, pattern, *middle / 2 == stable[index] / 2);
                }
                let target = stable[length / 2];
                let found = stable.binary_search(&target);
                check.ensure("binary_search", length, pattern, found.is_ok_and(|i| stable[i] == target));
                let missing = stable.binary_search(&(target.wrapping_add(1)));
                check.ensure("binary_search missing", length, pattern, match missing {
                    Ok(i) => stable[i] == target.wrapping_add(1),
                    Err(i) => (i == 0 || stable[i - 1] <= target.wrapping_add(1)) && (i == length || stable[i] > target.wrapping_add(1)),
                });
                let point = stable.partition_point(|v| *v < target);
                check.ensure("partition_point", length, pattern, stable[..point].iter().all(|v| *v < target) && stable[point] == target);
                check.note(point as u64);
                let by_search = by.binary_search_by(|probe| target.cmp(probe));
                check.ensure("binary_search_by", length, pattern, by_search.is_ok_and(|i| by[i] == target));
                let key_search = stable.binary_search_by_key(&(target / 2), |v| v / 2);
                check.ensure("binary_search_by_key", length, pattern, key_search.is_ok_and(|i| stable[i] / 2 == target / 2));
                check.note(key_search.unwrap_or(0) as u64);
            }
            let mut deduped = stable.clone();
            deduped.dedup();
            check.ensure("dedup", length, pattern, deduped.windows(2).all(|w| w[0] < w[1]));
            check.note(deduped.len() as u64);
            let mut by_bucket = stable.clone();
            by_bucket.dedup_by_key(|v| *v / 1000);
            check.note(by_bucket.len() as u64);
            check.note(original.iter().copied().max().unwrap_or(0) as u64);
            check.note(original.iter().copied().min_by_key(|v| v % 1000).unwrap_or(0) as u64);
            check.note(original.iter().copied().max_by(|a, b| (a % 7).cmp(&(b % 7))).unwrap_or(0) as u64);
        }
    }
}
fn others(check: &mut Check, lengths: &[usize], pattern: usize) {
    for length in lengths.iter().copied() {
        {
            let numbers = Data::make(length, pattern, 23);
            let mut words: Vec<String> = numbers.iter().map(|v| format!("{}{}", ["ä", "Z", "a", "é", "日", "z", "A", ""][(*v % 8) as usize], v % 1000)).collect();
            let original = words.clone();
            words.sort();
            check.ensure("strings", length, pattern, words.windows(2).all(|w| w[0] <= w[1]));
            for word in words.iter().step_by(length / 20 + 1) {
                check.list(word.as_bytes());
            }
            let mut ignore_case = original.clone();
            ignore_case.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()).then_with(|| a.cmp(b)));
            check.ensure("strings ignoring case", length, pattern, ignore_case.windows(2).all(|w| w[0].to_lowercase() <= w[1].to_lowercase()));
            let mut by_length = original.clone();
            by_length.sort_by_key(|w| (w.chars().count(), w.clone()));
            check.note(by_length.first().map_or(0, |w| w.len() as u64));
            let mut references: Vec<&str> = original.iter().map(String::as_str).collect();
            references.sort_unstable();
            check.ensure("references", length, pattern, references.iter().zip(&words).all(|(a, b)| a == b));
            check.ensure("string search", length, pattern, original.first().is_none_or(|w| words.binary_search(w).is_ok()));
            let mut floats: Vec<f64> = numbers.iter().map(|v| (*v as f64 - 5e6) / 7.0).collect();
            floats.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
            check.ensure("floats", length, pattern, floats.windows(2).all(|w| w[0] <= w[1]));
            check.note(floats.iter().step_by(length / 10 + 1).map(|f| f.to_bits()).fold(0, u64::wrapping_add));
            floats.sort_unstable_by(|a, b| b.total_cmp(a));
            check.ensure("floats total_cmp", length, pattern, floats.windows(2).all(|w| w[0] >= w[1]));
            let mut records: Vec<(u8, i64, String)> = numbers.iter().map(|v| ((*v % 5) as u8, -(*v as i64 % 97), format!("r{}", v % 13))).collect();
            records.sort();
            check.ensure("tuples", length, pattern, records.windows(2).all(|w| w[0] <= w[1]));
            records.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
            check.note(records.first().map_or(0, |r| r.1 as u64));
            let mut big: Vec<[u64; 6]> = numbers.iter().map(|v| [*v as u64 % 50, 1, 2, 3, 4, *v as u64]).collect();
            big.sort_by_key(|b| b[0]);
            check.ensure("large elements", length, pattern, big.windows(2).all(|w| w[0][0] <= w[1][0]) && big.iter().map(|b| b[5]).sum::<u64>() == numbers.iter().map(|v| *v as u64).sum::<u64>());
            let mut boxes: Vec<Box<u32>> = numbers.iter().map(|v| Box::new(*v)).collect();
            boxes.sort_unstable_by(|a, b| b.cmp(a));
            check.ensure("boxes", length, pattern, boxes.windows(2).all(|w| w[0] >= w[1]));
            let mut bytes: Vec<u8> = numbers.iter().map(|v| *v as u8).collect();
            bytes.sort_unstable();
            check.list(&bytes);
            let mut options: Vec<Option<i16>> = numbers.iter().map(|v| if v % 4 == 0 { None } else { Some(*v as i16) }).collect();
            options.sort();
            check.ensure("options", length, pattern, options.windows(2).all(|w| w[0] <= w[1]));
            let mut reversed = numbers.clone();
            reversed.sort_by_key(|v| Reverse(*v));
            reversed.reverse();
            let mut expected = numbers.clone();
            expected.sort();
            check.ensure("reverse of reverse order", length, pattern, reversed == expected);
        }
    }
}

pub fn run(x: i32) -> String {
    let mut check = Check { sum: 0xcbf29ce484222325, cases: 0, wrong: Vec::new() };
    let unit = x.rem_euclid(1000) as usize;
    let (lengths, pattern): (Vec<usize>, usize) = if unit < 10 { ((0..=66).collect(), unit) } else { (vec![Data::BIG[(unit - 10) / 10 % 17]], unit % 10) };
    if x < 1000 { integers(&mut check, &lengths, pattern) } else { others(&mut check, &lengths, [0, 3, 4, 8][pattern % 4]) }
    format!("{} cases, checksum {:016x}, wrong: {:?}", check.cases, check.sum, check.wrong)
}
