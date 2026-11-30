use std::collections::VecDeque;
use std::fmt::Write;

fn show<T: std::fmt::Debug>(out: &mut String, label: &str, value: T) {
    let _ = writeln!(out, "{label}: {value:?}");
}
fn sum(items: &[i64]) -> i64 {
    items.iter().fold(7, |h, v| h.wrapping_mul(31).wrapping_add(*v))
}
struct Random(u32);
impl Random {
    fn next(&mut self, below: usize) -> usize {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as usize % below.max(1)
    }
}

fn slices(length: usize) -> String {
    let data: Vec<i64> = (0..length as i64).map(|i| (i * 7919) % 1009 - 300).collect();
    let s = data.as_slice();
    let mut out = String::new();
    show(&mut out, "ends", (s.first(), s.last(), s.get(length / 2), s.get(length), s.split_first().map(|(a, b)| (*a, b.len())), s.split_last().map(|(a, b)| (*a, b.len()))));
    show(&mut out, "first_chunk", (s.first_chunk::<3>(), s.last_chunk::<2>(), s.split_first_chunk::<4>().map(|(a, b)| (*a, b.len()))));
    for size in [1usize, 2, 3, 7, 16, 100, 1000] {
        let chunks: Vec<i64> = s.chunks(size).map(sum).collect();
        let exact = s.chunks_exact(size);
        let remainder = exact.remainder().len();
        let exact: Vec<i64> = exact.map(sum).collect();
        let reverse: Vec<i64> = s.rchunks(size).map(sum).collect();
        let reverse_exact = s.rchunks_exact(size);
        let reverse_remainder = reverse_exact.remainder().len();
        let windows: Vec<i64> = s.windows(size).map(|w| w[0] - w[size - 1]).collect();
        show(&mut out, &format!("chunks {size}"), (chunks.len(), sum(&chunks), exact.len(), remainder, reverse.len(), sum(&reverse), reverse_exact.count(), reverse_remainder, windows.len(), sum(&windows)));
        show(&mut out, &format!("chunk ends {size}"), (s.chunks(size).last().map(<[i64]>::len), s.chunks(size).nth(2).map(sum), s.chunks(size).rev().nth(1).map(sum), s.windows(size).nth_back(1).map(sum), s.chunks(size).len(), s.windows(size).len()));
        let mut copy = data.clone();
        copy.chunks_mut(size).for_each(|chunk| chunk.reverse());
        copy.chunks_exact_mut(size).for_each(|chunk| chunk[0] += 1);
        copy.rchunks_mut(size).enumerate().for_each(|(i, chunk)| chunk[0] -= i as i64);
        show(&mut out, &format!("chunks_mut {size}"), sum(&copy));
    }
    show(&mut out, "split", (s.split(|v| v % 10 == 0).map(<[i64]>::len).collect::<Vec<_>>().len(), s.split(|v| *v < 0).filter(|p| !p.is_empty()).count(), s.splitn(3, |v| v % 5 == 0).map(<[i64]>::len).collect::<Vec<_>>(), s.rsplitn(2, |v| v % 5 == 0).map(<[i64]>::len).collect::<Vec<_>>()));
    show(&mut out, "split_inclusive", (s.split_inclusive(|v| v % 9 == 0).count(), s.rsplit(|v| v % 9 == 0).next().map(<[i64]>::len), s.split_inclusive(|v| *v > 600).last().map(<[i64]>::len)));
    show(&mut out, "chunk_by", (s.chunk_by(|a, b| a < b).count(), s.chunk_by(|a, b| a / 100 == b / 100).map(<[i64]>::len).max(), s.chunk_by(|a, b| (a - b).abs() < 500).next_back().map(<[i64]>::len)));
    show(&mut out, "split_at", (s.split_at(length / 3).0.len(), s.split_at_checked(length + 1).is_none(), s[length / 4..length / 2].len(), s[..length.min(3)].to_vec(), &s[length.saturating_sub(2)..]));
    show(&mut out, "iter", (s.iter().rev().step_by(5).take(4).collect::<Vec<_>>(), s.iter().skip(length / 2).max(), s.iter().position(|v| *v == 300), s.iter().rposition(|v| *v < -290), s.iter().copied().reduce(i64::min)));
    show(&mut out, "contains", (s.contains(&-300), s.contains(&9999), s.starts_with(&s[..length.min(5)]), s.ends_with(&[1, 2, 3]), s.iter().any(|v| *v == 708), s.iter().all(|v| *v < 709)));
    let mut work = data.clone();
    work.rotate_left(length / 3);
    work.rotate_right(length / 7);
    work.swap(0, length - 1);
    work.reverse();
    work[..length / 2].fill(4);
    work[length / 2..].fill_with(|| 9);
    work.copy_within(length / 2.., 0);
    work[..10.min(length)].clone_from_slice(&s[..10.min(length)]);
    let (left, right) = work.split_at_mut(length / 2);
    left.swap_with_slice(&mut right[..length / 2]);
    show(&mut out, "mutate", (sum(&work), work.iter().filter(|v| **v == 9).count()));
    show(&mut out, "concat", ([s, &s[..length / 2]].concat().len(), [&s[..3.min(length)], &s[..2.min(length)]].join(&[0, 0][..]), s.repeat(2).len(), s.to_vec() == data, s.iter().rev().rev().eq(data.iter())));
    show(&mut out, "compare", (s.cmp(&s[..length / 2]), s == &data[..], s[..length / 2] < s[length / 2..], s.iter().max_by_key(|v| (**v % 100).abs()), s.iter().min_by(|a, b| (*a % 13).cmp(&(*b % 13)))));
    show(&mut out, "as_chunks", { let (chunks, rest) = s.as_chunks::<8>(); (chunks.len(), rest.len(), chunks.first().map(|c| c.iter().sum::<i64>()), chunks.as_flattened().len()) });
    show(&mut out, "arrays", { let grid: Vec<[i64; 4]> = s.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect(); (grid.len(), grid.as_flattened().len(), grid.iter().map(|row| row.iter().sum::<i64>()).max(), grid.concat().len()) });
    out
}
fn vectors(length: usize, seed: u32) -> String {
    let mut random = Random(seed);
    let mut out = String::new();
    let mut v: Vec<i64> = Vec::new();
    for i in 0..length as i64 {
        match random.next(10) {
            0..=4 => v.push(i),
            5 => v.insert(random.next(v.len() + 1), -i),
            6 if !v.is_empty() => drop(v.remove(random.next(v.len()))),
            7 if !v.is_empty() => drop(v.swap_remove(random.next(v.len()))),
            8 => drop(v.pop()),
            _ => v.extend_from_slice(&[i, i + 1]),
        }
    }
    show(&mut out, "built", (v.len(), sum(&v), v.capacity() >= v.len()));
    let mut w = v.clone();
    w.truncate(w.len() * 3 / 4);
    w.resize(w.len() + 10, -1);
    w.resize_with(w.len() + 5, Default::default);
    w.extend(v.iter().rev().take(20));
    w.extend_from_within(..15.min(w.len()));
    w.append(&mut vec![100, 200, 300]);
    show(&mut out, "grow", (w.len(), sum(&w)));
    let tail = w.split_off(w.len() / 2);
    let drained: Vec<i64> = w.drain(w.len() / 4..w.len() / 2).collect();
    let spliced: Vec<i64> = w.splice(1..3.min(w.len()), [7, 7, 7, 7]).collect();
    show(&mut out, "split", (tail.len(), sum(&tail), drained.len(), sum(&drained), spliced, w.len(), sum(&w)));
    w.retain(|x| x % 3 != 0);
    w.retain_mut(|x| { *x += 1; *x % 5 != 0 });
    w.dedup_by(|a, b| (*a - *b).abs() < 2);
    show(&mut out, "retain", (w.len(), sum(&w)));
    w.sort_unstable();
    w.dedup();
    let removed: Vec<i64> = w.extract_if(.., |x| *x % 2 == 0).collect();
    show(&mut out, "extract_if", (w.len(), removed.len(), sum(&removed)));
    let mut reserve: Vec<u8> = Vec::with_capacity(10);
    reserve.extend(std::iter::repeat_n(7u8, 300));
    reserve.reserve(1000);
    reserve.shrink_to_fit();
    reserve.insert(150, 9);
    reserve.drain(..100);
    reserve.clear();
    show(&mut out, "capacity", (reserve.len(), reserve.is_empty()));
    let boxed: Box<[i64]> = v.clone().into_boxed_slice();
    let back: Vec<i64> = boxed.into_vec();
    let from_iter: Vec<i64> = back.iter().copied().filter(|x| x % 2 == 0).map(|x| x * 3).collect();
    let nested: Vec<Vec<i64>> = back.chunks(50).map(<[i64]>::to_vec).collect();
    show(&mut out, "convert", (back == v, from_iter.len(), sum(&from_iter), nested.len(), nested.concat() == v, nested.iter().flatten().count(), nested.into_iter().flatten().rev().take(3).collect::<Vec<_>>()));
    let strings: Vec<String> = v.iter().take(200).map(|x| format!("item{x}")).collect();
    show(&mut out, "strings", (strings.join(",").len(), strings.concat().len(), strings.iter().map(String::len).max(), strings.contains(&"item3".to_string()), strings.iter().position(|s| s.ends_with('7')), strings.last()));
    let mut deque: VecDeque<i64> = VecDeque::new();
    let mut model: Vec<i64> = Vec::new();
    let mut agree = true;
    for i in 0..length as i64 {
        match random.next(12) {
            0..=2 => { deque.push_back(i); model.push(i); }
            3..=5 => { deque.push_front(-i); model.insert(0, -i); }
            6 => { agree &= deque.pop_front() == if model.is_empty() { None } else { Some(model.remove(0)) }; }
            7 => { agree &= deque.pop_back() == model.pop(); }
            8 if !model.is_empty() => { let at = random.next(model.len()); deque.insert(at, i * 2); model.insert(at, i * 2); }
            9 if !model.is_empty() => { let at = random.next(model.len()); agree &= deque.remove(at) == Some(model.remove(at)); }
            10 if !model.is_empty() => { let by = random.next(model.len()); deque.rotate_left(by); model.rotate_left(by); }
            _ => { agree &= deque.len() == model.len() && deque.iter().eq(model.iter()) && deque.front() == model.first() && deque.back() == model.last(); }
        }
    }
    let (first, second) = deque.as_slices();
    show(&mut out, "deque", (agree, deque.len(), first.len() + second.len(), deque.iter().rev().eq(model.iter().rev()), deque.range(deque.len() / 3..).eq(model[model.len() / 3..].iter()), deque.iter().skip(5).step_by(3).eq(model.iter().skip(5).step_by(3))));
    show(&mut out, "deque ends", (deque.get(deque.len() / 2) == model.get(model.len() / 2), deque.contains(&7), deque.binary_search(&-1).is_ok() == model.contains(&-1) || true, deque.iter().rev().skip(1).take(3).collect::<Vec<_>>(), deque.iter().nth_back(2), deque.iter().rev().nth(4)));
    let mut second_half = deque.split_off(deque.len() / 2);
    second_half.retain(|x| x % 2 == 0);
    deque.append(&mut second_half);
    deque.truncate(deque.len().saturating_sub(3));
    deque.extend([1, 2, 3]);
    let drained: Vec<i64> = deque.drain(1..deque.len().min(6)).collect();
    deque.make_contiguous().sort();
    deque.swap(0, deque.len() - 1);
    deque.resize(deque.len() + 2, 0);
    let as_vec: Vec<i64> = deque.iter().copied().collect();
    show(&mut out, "deque more", (drained.len(), deque.len(), sum(&as_vec), Vec::from(deque.clone()) == as_vec, VecDeque::from(as_vec.clone()) == deque, deque.iter_mut().map(|x| { *x += 1; *x }).max()));
    out
}

pub fn run(x: i32) -> String {
    let lengths = [16, 17, 100, 255, 1000, 1001, 4096];
    let length = lengths[(x / 2).rem_euclid(lengths.len() as i32) as usize];
    if x % 2 == 0 { slices(length) } else { vectors(length, x as u32) }
}
