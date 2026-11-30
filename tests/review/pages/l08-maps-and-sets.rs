use std::cmp::Reverse;
use std::collections::btree_map::Entry as TreeEntry;
use std::collections::hash_map::Entry as HashEntry;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet};
use std::fmt::Write;
use std::ops::Bound;

fn show<T: std::fmt::Debug>(out: &mut String, label: &str, value: T) {
    let _ = writeln!(out, "{label}: {value:?}");
}
struct Random(u32);
impl Random {
    fn next(&mut self, below: usize) -> usize {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as usize % below.max(1)
    }
}
fn digest<'a, K: std::fmt::Debug + 'a, V: std::fmt::Debug + 'a>(pairs: impl Iterator<Item = (&'a K, &'a V)>) -> u64 {
    pairs.fold(0xcbf29ce484222325u64, |h, pair| format!("{pair:?}").bytes().fold(h, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)))
}

fn tree(operations: usize, seed: u32) -> String {
    let mut random = Random(seed);
    let mut out = String::new();
    let mut map: BTreeMap<i32, String> = BTreeMap::new();
    let mut model: Vec<(i32, String)> = Vec::new();
    let mut agree = true;
    for step in 0..operations {
        let key = random.next(operations / 2) as i32 - 50;
        let position = model.binary_search_by_key(&key, |(k, _)| *k);
        match random.next(10) {
            0..=4 => {
                let value = format!("v{step}");
                let old = map.insert(key, value.clone());
                match position {
                    Ok(at) => agree &= old == Some(std::mem::replace(&mut model[at].1, value)),
                    Err(at) => {
                        agree &= old.is_none();
                        model.insert(at, (key, value));
                    }
                }
            }
            5 | 6 => agree &= map.remove(&key) == position.ok().map(|at| model.remove(at).1),
            7 => agree &= map.get(&key) == position.ok().map(|at| &model[at].1) && map.contains_key(&key) == position.is_ok(),
            8 => {
                let below = map.range(..key).next_back().map(|(k, _)| *k);
                let above = map.range((Bound::Excluded(key), Bound::Unbounded)).next().map(|(k, _)| *k);
                let at = position.unwrap_or_else(|at| at);
                agree &= below == at.checked_sub(1).map(|i| model[i].0) && above == model.get(position.map_or(at, |i| i + 1)).map(|(k, _)| *k);
            }
            _ => match map.entry(key) {
                TreeEntry::Occupied(mut entry) => {
                    entry.get_mut().push('!');
                    if let Ok(at) = position {
                        model[at].1.push('!');
                    }
                }
                TreeEntry::Vacant(entry) => {
                    entry.insert("new".to_string());
                    if let Err(at) = position {
                        model.insert(at, (key, "new".to_string()));
                    }
                }
            },
        }
    }
    show(&mut out, "tree", (agree, map.len(), model.len(), map.iter().map(|(k, v)| (*k, v.clone())).eq(model.iter().cloned()), digest(map.iter())));
    show(&mut out, "ends", (map.first_key_value(), map.last_key_value(), map.keys().rev().nth(3), map.values().map(String::len).max(), map.iter().nth(map.len() / 2)));
    show(&mut out, "range", (map.range(0..40).count(), map.range(..=0).count(), map.range(100..).map(|(k, _)| *k as i64).sum::<i64>(), map.range(10..20).rev().next(), map.range(-1000..-900).next()));
    let mut work = map.clone();
    let split = work.split_off(&(operations as i32 / 8));
    let popped = (work.pop_first().map(|(k, _)| k), work.pop_last().map(|(k, _)| k));
    work.retain(|k, v| k % 3 != 0 && !v.ends_with('!'));
    for value in work.values_mut() {
        value.make_ascii_uppercase();
    }
    if let Some(mut first) = work.first_entry() {
        first.get_mut().push_str("-first");
    }
    for (_, value) in work.range_mut(5..15) {
        value.insert(0, '>');
    }
    work.entry(-999).or_insert_with(|| "inserted".to_string()).push('?');
    work.entry(-999).and_modify(|v| v.push('#')).or_default();
    *work.entry(-998).or_default() += "default";
    show(&mut out, "tree edits", (split.len(), popped, work.len(), digest(work.iter())));
    let mut merged = split.clone();
    merged.append(&mut work);
    merged.extend(map.iter().filter(|(k, _)| *k % 7 == 0).map(|(k, v)| (*k, v.repeat(2))));
    show(&mut out, "tree merge", (work.is_empty(), merged.len(), digest(merged.iter()), merged.into_iter().rev().take(2).collect::<Vec<_>>()));
    let words: BTreeMap<String, Vec<usize>> = model.iter().enumerate().fold(BTreeMap::new(), |mut m, (i, (_, v))| {
        m.entry(v.trim_end_matches('!').to_string()).or_default().push(i);
        m
    });
    show(&mut out, "string keys", (words.len(), words.range("v1".to_string().."v2".to_string()).count(), words.get("new").map(Vec::len), words.keys().next_back(), words.first_key_value().map(|(k, v)| (k.clone(), v.len()))));
    let set: BTreeSet<i32> = map.keys().copied().collect();
    let other: BTreeSet<i32> = (0..operations as i32 / 4).filter(|k| k % 3 == 0).collect();
    show(&mut out, "set", (set.len(), set.intersection(&other).count(), set.union(&other).count(), set.difference(&other).count(), set.symmetric_difference(&other).count(), set.is_subset(&other), set.is_disjoint(&other), (&set & &other).len(), (&set | &other).len(), (&set - &other).len(), (&set ^ &other).len()));
    let mut edit = set.clone();
    let high = edit.split_off(&30);
    edit.retain(|k| k % 2 == 0);
    show(&mut out, "set edits", (high.len(), edit.len(), edit.first().copied(), edit.last().copied(), edit.range(-10..10).copied().collect::<Vec<_>>()));
    show(&mut out, "set edits 2", (edit.pop_first(), edit.pop_last(), edit.insert(4), edit.insert(4), edit.remove(&4), edit.contains(&4), edit.iter().rev().take(3).copied().collect::<Vec<_>>(), high.is_superset(&BTreeSet::from([high.first().copied().unwrap_or(0)]))));
    out
}
fn hashed(operations: usize, seed: u32) -> String {
    let mut random = Random(seed);
    let mut out = String::new();
    let mut map: HashMap<String, i64> = HashMap::new();
    let mut model: BTreeMap<String, i64> = BTreeMap::new();
    let mut agree = true;
    for step in 0..operations as i64 {
        let key = format!("key-{}", random.next(operations / 3));
        match random.next(10) {
            0..=3 => agree &= map.insert(key.clone(), step) == model.insert(key, step),
            4 => agree &= map.remove(&key) == model.remove(&key),
            5 => agree &= map.get(&key) == model.get(&key) && map.contains_key(key.as_str()) == model.contains_key(&key),
            6 => {
                *map.entry(key.clone()).or_insert(0) += 1;
                *model.entry(key).or_insert(0) += 1;
            }
            7 => {
                map.entry(key.clone()).and_modify(|v| *v *= 2).or_insert_with(|| step * 3);
                model.entry(key).and_modify(|v| *v *= 2).or_insert_with(|| step * 3);
            }
            8 => {
                if let Some(value) = map.get_mut(&key) {
                    *value -= 1;
                }
                if let Some(value) = model.get_mut(&key) {
                    *value -= 1;
                }
            }
            _ => match map.entry(key.clone()) {
                HashEntry::Occupied(entry) => agree &= Some(entry.remove()) == model.remove(&key),
                HashEntry::Vacant(entry) => {
                    entry.insert(-step);
                    model.insert(key, -step);
                }
            },
        }
    }
    let mut pairs: Vec<(&String, &i64)> = map.iter().collect();
    pairs.sort();
    show(&mut out, "hash", (agree, map.len(), model.len(), pairs.iter().copied().eq(model.iter()), digest(pairs.into_iter())));
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort_unstable();
    let total: i64 = map.values().sum();
    show(&mut out, "views", (keys.first(), keys.last(), total, map.values().copied().max(), map.iter().filter(|(k, v)| k.len() > 6 && **v > 0).count(), map.get_key_value("key-1")));
    let mut work = map.clone();
    work.retain(|k, v| !k.ends_with('7') && *v % 2 == 0);
    work.values_mut().for_each(|v| *v /= 2);
    let removed = work.remove_entry("key-2");
    let mut drained: Vec<(String, i64)> = work.drain().collect();
    drained.sort();
    work.extend(drained.iter().take(10).cloned());
    work.reserve(1000);
    work.shrink_to_fit();
    show(&mut out, "hash edits", (removed, drained.len(), drained.first(), work.len(), work == drained.iter().take(10).cloned().collect::<HashMap<_, _>>()));
    let tuple_keys: HashMap<(u8, char, bool), Vec<u32>> = (0..operations as u32).fold(HashMap::new(), |mut m, i| {
        m.entry(((i % 5) as u8, char::from(b'a' + (i % 3) as u8), i % 2 == 0)).or_default().push(i);
        m
    });
    let mut sizes: Vec<((u8, char, bool), usize)> = tuple_keys.iter().map(|(k, v)| (*k, v.len())).collect();
    sizes.sort();
    show(&mut out, "tuple keys", (sizes.len(), sizes.first(), sizes.last(), tuple_keys.get(&(1, 'b', false)).map(|v| v.iter().sum::<u32>())));
    let set: HashSet<i64> = map.values().copied().collect();
    let other: HashSet<i64> = (0..operations as i64).filter(|v| v % 3 == 0).collect();
    let sorted = |items: Vec<&i64>| { let mut items: Vec<i64> = items.into_iter().copied().collect(); items.sort(); (items.len(), items.first().copied(), items.last().copied(), items.iter().sum::<i64>()) };
    show(&mut out, "hash set", (set.len(), sorted(set.intersection(&other).collect()), sorted(set.union(&other).collect()), sorted(set.difference(&other).collect()), sorted(set.symmetric_difference(&other).collect()), set.is_subset(&other), set.contains(&3), (&set & &other).len()));
    let mut edit = set.clone();
    show(&mut out, "hash set edits", (edit.insert(-12345), edit.insert(-12345), edit.replace(-12345), edit.take(&-12345), edit.remove(&-12345), edit.get(&3).copied(), { edit.retain(|v| v % 2 == 0); edit.len() }, edit.iter().all(|v| v % 2 == 0), edit.drain().count(), edit.is_empty()));
    let mut heap: BinaryHeap<(i64, String)> = map.iter().map(|(k, v)| (*v, k.clone())).collect();
    let top: Vec<(i64, String)> = (0..5).filter_map(|_| heap.pop()).collect();
    heap.push((i64::MAX, "max".to_string()));
    let peeked = heap.peek().cloned();
    if let Some(mut top) = heap.peek_mut() {
        top.0 = i64::MIN;
    }
    let after = heap.peek().map(|(v, _)| *v);
    heap.retain(|(v, _)| v % 2 == 0);
    let mut extra = BinaryHeap::from(vec![(1, "one".to_string()), (-1, "minus".to_string())]);
    heap.append(&mut extra);
    let size = heap.len();
    let sorted_heap = heap.clone().into_sorted_vec();
    let mut order = Vec::new();
    while let Some((value, _)) = heap.pop() {
        order.push(value);
    }
    show(&mut out, "heap", (top, peeked, after, size, sorted_heap.len(), sorted_heap.first(), order.windows(2).all(|w| w[0] >= w[1]), order.len()));
    let mut smallest: BinaryHeap<Reverse<u32>> = (0..operations as u32).map(|i| Reverse(i.wrapping_mul(2654435761) % 10007)).collect();
    let low: Vec<u32> = (0..6).filter_map(|_| smallest.pop().map(|Reverse(v)| v)).collect();
    show(&mut out, "min heap", (low, smallest.len(), smallest.into_vec().len(), BinaryHeap::from(vec![3, 1, 2]).into_iter_sorted_like()));
    out
}
trait SortedLike {
    fn into_iter_sorted_like(self) -> Vec<i32>;
}
impl SortedLike for BinaryHeap<i32> {
    fn into_iter_sorted_like(mut self) -> Vec<i32> {
        std::iter::from_fn(|| self.pop()).collect()
    }
}

pub fn run(x: i32) -> String {
    let sizes = [10, 100, 1000, 5000, 20000];
    let size = sizes[(x / 2).rem_euclid(sizes.len() as i32) as usize];
    if x % 2 == 0 { tree(size, x as u32 + 1) } else { hashed(size, x as u32 + 1) }
}
