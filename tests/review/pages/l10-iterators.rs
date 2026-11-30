use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write;

struct Probe {
    out: String,
}
impl Probe {
    fn positions(n: usize) -> [usize; 12] {
        [0, 1, 2, 3, 5, n / 2, n.saturating_sub(2), n.saturating_sub(1), n, n + 1, n + 7, 2 * n + 3]
    }
    fn forward<I: Iterator<Item = i64>>(&mut self, name: &str, make: impl Fn() -> I) -> Vec<i64> {
        let all: Vec<i64> = make().collect();
        let n = all.len();
        let mut wrong: Vec<String> = Vec::new();
        let mut fail = |what: &str, k: usize| {
            if wrong.len() < 4 {
                wrong.push(format!("{what}@{k}"));
            }
        };
        if make().count() != n {
            fail("count", 0);
        }
        if make().last() != all.last().copied() {
            fail("last", 0);
        }
        let (low, high) = make().size_hint();
        if low > n || high.is_some_and(|h| h < n) {
            fail("size_hint", 0);
        }
        if make().fold(0i64, |h, v| h.wrapping_mul(31).wrapping_add(v)) != all.iter().fold(0i64, |h, v| h.wrapping_mul(31).wrapping_add(*v)) {
            fail("fold", 0);
        }
        if make().map(|v| v as i128).sum::<i128>() != all.iter().map(|v| *v as i128).sum::<i128>() {
            fail("sum", 0);
        }
        if make().max() != all.iter().copied().max() || make().min() != all.iter().copied().min() {
            fail("min max", 0);
        }
        if make().try_fold(0i64, |a, v| if a > 50 { None } else { Some(a + (v & 1)) }) != all.iter().try_fold(0i64, |a, v| if a > 50 { None } else { Some(a + (*v & 1)) }) {
            fail("try_fold", 0);
        }
        if make().enumerate().map(|(i, v)| i as i64 ^ v).last() != all.iter().enumerate().map(|(i, v)| i as i64 ^ *v).last() {
            fail("enumerate", 0);
        }
        if !make().zip(make().skip(1)).map(|(a, b)| a - b).eq(all.iter().zip(all.iter().skip(1)).map(|(a, b)| a - b)) {
            fail("zip", 0);
        }
        if !make().filter(|v| v % 3 == 0).eq(all.iter().copied().filter(|v| v % 3 == 0)) || make().filter(|v| v % 3 == 0).count() != all.iter().filter(|v| *v % 3 == 0).count() {
            fail("filter", 0);
        }
        if !make().flat_map(|v| [v, -v]).eq(all.iter().flat_map(|v| [*v, -*v])) {
            fail("flat_map", 0);
        }
        if !make().scan(1i64, |s, v| { *s = s.wrapping_mul(3).wrapping_add(v); Some(*s) }).eq(all.iter().scan(1i64, |s, v| { *s = s.wrapping_mul(3).wrapping_add(*v); Some(*s) })) {
            fail("scan", 0);
        }
        if !make().take_while(|v| v % 11 != 10).eq(all.iter().copied().take_while(|v| v % 11 != 10)) || !make().skip_while(|v| v % 11 != 10).eq(all.iter().copied().skip_while(|v| v % 11 != 10)) || !make().map_while(|v| (v % 13 != 12).then_some(v * 2)).eq(all.iter().map_while(|v| (*v % 13 != 12).then_some(*v * 2))) {
            fail("while", 0);
        }
        let mut peekable = make().peekable();
        let mut seen = Vec::new();
        while let Some(&peeked) = peekable.peek() {
            if let Some(even) = peekable.next_if(|v| v % 2 == 0) {
                seen.push(even);
            } else {
                seen.push(peekable.next().map_or(0, |v| v + peeked));
            }
        }
        if seen.len() != n {
            fail("peekable", 0);
        }
        for k in Self::positions(n) {
            if make().nth(k) != all.get(k).copied() {
                fail("nth", k);
            }
            let mut twice = make();
            if (twice.nth(k), twice.nth(k), twice.next()) != (all.get(k).copied(), all.get(2 * k + 1).copied(), all.get(2 * k + 2).copied()) {
                fail("nth twice", k);
            }
            if !make().skip(k).eq(all.iter().skip(k).copied()) || make().skip(k).count() != n.saturating_sub(k) || make().skip(k).last() != all.iter().skip(k).last().copied() {
                fail("skip", k);
            }
            if make().skip(k).nth(k) != all.get(2 * k).copied() || make().skip(k).skip(1).next() != all.get(k + 1).copied() {
                fail("skip nth", k);
            }
            if !make().take(k).eq(all.iter().take(k).copied()) || make().take(k).count() != n.min(k) || make().take(k).last() != all.iter().take(k).last().copied() || make().take(k).nth(k / 2) != all.iter().take(k).nth(k / 2).copied() {
                fail("take", k);
            }
            if make().skip(k / 2).take(k).skip(1).fold(0, |a, v| a ^ v) != all.iter().skip(k / 2).take(k).skip(1).fold(0, |a, v| a ^ *v) {
                fail("skip take", k);
            }
            if !make().step_by(k + 1).eq(all.iter().step_by(k + 1).copied()) || make().step_by(k + 1).count() != all.iter().step_by(k + 1).count() || make().step_by(k + 1).nth(2) != all.iter().step_by(k + 1).nth(2).copied() || make().step_by(k + 1).last() != all.iter().step_by(k + 1).last().copied() {
                fail("step_by", k);
            }
            if make().chain(make()).nth(n + k) != all.get(k).copied() || make().chain(make()).skip(k).count() != (2 * n).saturating_sub(k) || make().chain(make()).last() != all.last().copied() {
                fail("chain", k);
            }
            if n > 0 && !make().collect::<Vec<_>>().into_iter().cycle().skip(k).take(5).eq(all.iter().cycle().skip(k).take(5).copied()) {
                fail("cycle", k);
            }
            if make().position(|v| Some(v) == all.get(k).copied()) != all.iter().position(|v| Some(*v) == all.get(k).copied()) || make().find(|v| *v > k as i64) != all.iter().copied().find(|v| *v > k as i64) || make().any(|v| v == k as i64) != all.contains(&(k as i64)) {
                fail("search", k);
            }
            let mut by_ref = make();
            let head: Vec<i64> = by_ref.by_ref().take(k).collect();
            if head.len() != n.min(k) || by_ref.next() != all.get(k).copied() {
                fail("by_ref", k);
            }
            let mut fused = make().fuse();
            let _ = fused.nth(k);
            if fused.next() != all.get(k + 1).copied() {
                fail("fuse", k);
            }
        }
        let _ = writeln!(self.out, "{name}: {n} items, {:016x}, wrong {wrong:?}", all.iter().fold(0xcbf29ce484222325u64, |h, v| (h ^ *v as u64).wrapping_mul(0x100000001b3)));
        all
    }
    fn backward<I: DoubleEndedIterator<Item = i64>>(&mut self, name: &str, make: impl Fn() -> I) {
        let all = self.forward(name, &make);
        let n = all.len();
        let mut wrong: Vec<String> = Vec::new();
        let mut fail = |what: &str, k: usize| {
            if wrong.len() < 4 {
                wrong.push(format!("{what}@{k}"));
            }
        };
        if !make().rev().eq(all.iter().rev().copied()) || make().rev().count() != n || make().rev().last() != all.first().copied() {
            fail("rev", 0);
        }
        if make().rfold(0i64, |h, v| h.wrapping_mul(31).wrapping_add(v)) != all.iter().rfold(0i64, |h, v| h.wrapping_mul(31).wrapping_add(*v)) {
            fail("rfold", 0);
        }
        if make().rfind(|v| v % 5 == 1) != all.iter().copied().rfind(|v| v % 5 == 1) {
            fail("rfind", 0);
        }
        let mut both = make();
        let mut mixed = Vec::new();
        loop {
            match (both.next(), both.next_back()) {
                (None, None) => break,
                (front, back) => mixed.extend(front.into_iter().chain(back)),
            }
        }
        if mixed.len() != n || mixed.iter().sum::<i64>() != all.iter().sum::<i64>() {
            fail("both ends", 0);
        }
        for k in Self::positions(n) {
            if make().nth_back(k) != all.iter().nth_back(k).copied() {
                fail("nth_back", k);
            }
            if make().rev().nth(k) != all.iter().rev().nth(k).copied() || !make().rev().skip(k).eq(all.iter().rev().skip(k).copied()) || !make().rev().step_by(k + 1).eq(all.iter().rev().step_by(k + 1).copied()) {
                fail("rev skip", k);
            }
            let mut ends = make();
            if (ends.nth(k), ends.nth_back(k), ends.next(), ends.next_back()) != { let mut model = all.iter().copied(); (model.nth(k), model.nth_back(k), model.next(), model.next_back()) } {
                fail("nth both", k);
            }
            if !make().chain(make()).rev().skip(k).take(3).eq(all.iter().chain(all.iter()).rev().skip(k).take(3).copied()) || make().chain(make()).nth_back(n + k) != all.iter().nth_back(k).copied() {
                fail("chain rev", k);
            }
        }
        if !wrong.is_empty() {
            let _ = writeln!(self.out, "{name} backward: wrong {wrong:?}");
        }
    }
    fn exact<I: DoubleEndedIterator<Item = i64> + ExactSizeIterator>(&mut self, name: &str, make: impl Fn() -> I) {
        self.backward(name, &make);
        let all: Vec<i64> = make().collect();
        let n = all.len();
        let mut wrong: Vec<String> = Vec::new();
        if make().len() != n || make().rposition(|v| v % 4 == 0) != all.iter().rposition(|v| *v % 4 == 0) {
            wrong.push("len".to_string());
        }
        for k in Self::positions(n) {
            let mut it = make();
            let _ = it.nth(k);
            if it.len() != n.saturating_sub(k + 1) {
                wrong.push(format!("len after nth@{k}"));
            }
            if !make().enumerate().rev().skip(k).map(|(i, v)| i as i64 * 7 + v).eq(all.iter().enumerate().rev().skip(k).map(|(i, v)| i as i64 * 7 + *v)) {
                wrong.push(format!("enumerate rev@{k}"));
            }
            if !make().zip(make().rev()).rev().skip(k).map(|(a, b)| a * 3 + b).eq(all.iter().zip(all.iter().rev()).rev().skip(k).map(|(a, b)| *a * 3 + *b)) {
                wrong.push(format!("zip rev@{k}"));
            }
            if !make().rev().take(k).rev().eq(all.iter().rev().take(k).rev().copied()) {
                wrong.push(format!("rev take rev@{k}"));
            }
            if !make().skip(k).rev().eq(all.iter().skip(k).rev().copied()) || !make().take(k).rev().eq(all.iter().take(k).rev().copied()) || !make().step_by(k + 1).rev().eq(all.iter().step_by(k + 1).rev().copied()) || make().skip(k).nth_back(1) != all.iter().skip(k).nth_back(1).copied() {
                wrong.push(format!("adapters rev@{k}"));
            }
        }
        if !wrong.is_empty() {
            wrong.truncate(4);
            let _ = writeln!(self.out, "{name} exact: wrong {wrong:?}");
        }
    }
}

pub fn run(x: i32) -> String {
    let n = [0usize, 1, 2, 7, 16, 33, 100, 150][x.rem_euclid(8) as usize];
    let group = x.div_euclid(8);
    let data: Vec<i64> = (0..n as i64).map(|i| (i * 7919) % 211 - 50).collect();
    let mut deque: VecDeque<i64> = VecDeque::with_capacity(n + 5);
    for (i, v) in data.iter().enumerate() {
        if i % 3 == 0 { deque.push_front(*v) } else { deque.push_back(*v) }
    }
    let wrapped: VecDeque<i64> = { let mut d: VecDeque<i64> = (0..n as i64 + 3).collect(); d.rotate_left(n / 2); for _ in 0..3 { d.pop_front(); } d.push_front(-1); d };
    let map: BTreeMap<i64, i64> = data.iter().enumerate().map(|(i, v)| (i as i64 * 3, *v)).collect();
    let set: BTreeSet<i64> = data.iter().copied().collect();
    let text: String = data.iter().map(|v| ["a", "é", "日本", " ", "😀", "\n", "b c"][v.rem_euclid(7) as usize]).collect();
    let nested: Vec<Vec<i64>> = data.chunks(5).enumerate().map(|(i, c)| if i % 3 == 1 { Vec::new() } else { c.to_vec() }).collect();
    let m = n as i64;
    let mut p = Probe { out: String::new() };
    match group {
        0 => {
            p.backward("range", || 0..m);
            p.exact("range i32", || (0..n as i32).map(i64::from));
            p.exact("range usize", || (3..n + 3).map(|v| v as i64));
            p.exact("range inclusive u8", || (0..=(n as u8)).map(i64::from));
            p.backward("range inclusive", || -3..=m);
            p.backward("range rev", || (5..m + 5).rev());
            p.exact("slice copied", || data.iter().copied());
            p.exact("slice cloned", || data.iter().cloned());
            p.exact("vec into_iter", || data.clone().into_iter());
            p.exact("array into_iter", || [m, 1, 2, 3, 4, 5, 6, 7, 8].into_iter());
            p.exact("map", || data.iter().map(|v| v * 2 + 1));
            p.exact("enumerate", || data.iter().enumerate().map(|(i, v)| i as i64 * 100 + v));
            p.exact("zip", || data.iter().zip(0..n as i32).map(|(a, b)| a + b as i64 * 1000));
        }
        1 => {
            p.exact("deque iter", || deque.iter().copied());
            p.exact("deque into_iter", || deque.clone().into_iter());
            p.exact("wrapped deque", || wrapped.iter().copied());
            p.exact("wrapped deque range", || wrapped.range(wrapped.len() / 4..wrapped.len() * 3 / 4).copied());
            p.exact("btree values", || map.values().copied());
            p.exact("btree keys", || map.keys().copied());
            p.exact("btree into_values", || map.clone().into_values());
            p.exact("btree set", || set.iter().copied());
            p.backward("btree range", || map.range(m / 2..m * 2).map(|(k, v)| k + v));
            p.backward("btree set range", || set.range(-10..40).copied());
        }
        2 => {
            p.exact("chunks", || data.chunks(3).map(|c| c.iter().sum::<i64>()));
            p.exact("chunks_exact", || data.chunks_exact(4).map(|c| c[0] - c[3]));
            p.exact("rchunks", || data.rchunks(5).map(|c| c.len() as i64 * 1000 + c[0]));
            p.exact("windows", || data.windows(2).map(|w| w[1] - w[0]));
            p.backward("split", || data.split(|v| v % 5 == 0).map(|s| s.len() as i64));
            p.backward("split_inclusive", || data.split_inclusive(|v| v % 4 == 0).map(|s| s.iter().sum::<i64>()));
            p.backward("rsplit", || data.rsplit(|v| *v < 0).map(|s| s.len() as i64));
            p.forward("splitn", || data.splitn(4, |v| v % 3 == 0).map(|s| s.len() as i64));
            p.backward("chunk_by", || data.chunk_by(|a, b| a <= b).map(|c| c.len() as i64));
            p.exact("skip", || data.iter().copied().skip(3));
            p.exact("take", || data.iter().copied().take(n / 2 + 1));
            p.exact("step_by", || data.iter().copied().step_by(3));
        }
        3 => {
            p.backward("chars", || text.chars().map(|c| c as i64));
            p.exact("bytes", || text.bytes().map(i64::from));
            p.backward("char_indices", || text.char_indices().map(|(i, c)| i as i64 * 5 + c.len_utf8() as i64));
            p.backward("split char", || text.split(' ').map(|s| s.len() as i64));
            p.forward("split str", || text.split("b c").map(|s| s.chars().count() as i64));
            p.backward("lines", || text.lines().map(|s| s.len() as i64));
            p.backward("split_whitespace", || text.split_whitespace().map(|s| s.len() as i64));
            p.forward("matches", || text.match_indices("日").map(|(i, _)| i as i64));
            p.forward("split_terminator", || text.split_terminator('\n').map(|s| s.len() as i64));
            p.forward("encode_utf16", || text.encode_utf16().map(i64::from));
            p.forward("rsplit str", || text.rsplit("é").map(|s| s.len() as i64));
            p.forward("splitn str", || text.splitn(5, 'a').map(|s| s.len() as i64));
        }
        4 => {
            p.backward("chain", || data.iter().copied().chain(-5..m / 2));
            p.backward("chain of three", || (0..m / 3).chain(data.iter().copied()).chain(std::iter::once(-99)));
            p.backward("chain with empty", || std::iter::empty().chain(data.iter().copied()).chain(std::iter::empty()));
            p.backward("chain of deques", || deque.iter().copied().chain(wrapped.iter().copied()));
            p.backward("flatten", || nested.iter().flatten().copied());
            p.backward("flat_map", || data.iter().flat_map(|v| (0..(v.rem_euclid(4))).map(move |k| v * 10 + k)));
            p.backward("flatten options", || data.iter().map(|v| (v % 3 != 0).then_some(*v)).flatten());
            p.backward("filter", || data.iter().copied().filter(|v| v % 2 == 0));
            p.backward("filter_map", || data.iter().filter_map(|v| v.checked_rem(v % 4)));
            p.backward("rev chain rev", || data.iter().rev().copied().chain(data.iter().copied()).rev());
            p.forward("skip_while", || data.iter().copied().skip_while(|v| *v < 100));
            p.forward("take_while", || data.iter().copied().take_while(|v| *v != 77));
            p.forward("map_while", || data.iter().map_while(|v| (*v != 77).then_some(v * 3)));
            p.forward("scan", || data.iter().scan(0i64, |s, v| { *s += v; Some(*s) }));
            p.backward("inspect", || data.iter().copied().inspect(|_| ()));
            p.backward("fuse", || data.iter().copied().fuse());
        }
        _ => {
            p.forward("cycle take", || data.iter().copied().cycle().take(if n == 0 { 0 } else { n * 2 + 3 }));
            p.exact("repeat take", || std::iter::repeat(m).take(n));
            p.exact("repeat_n", || std::iter::repeat_n(m + 1, n));
            p.forward("repeat_with", || { let mut k = 0; std::iter::repeat_with(move || { k += 3; k }).take(n) });
            p.forward("successors", || std::iter::successors(Some(1i64), |v| (*v < m * 50).then_some(v * 3 + 1)));
            p.forward("from_fn", || { let mut k = m; std::iter::from_fn(move || { k -= 1; (k >= 0).then_some(k * k) }) });
            p.backward("once", || std::iter::once(m));
            p.backward("option", || data.first().copied().into_iter());
            p.backward("empty", || std::iter::empty::<i64>());
            p.forward("char range", || ('a'..='z').take(n).map(|c| c as i64));
            p.forward("peekable", || data.iter().copied().peekable());
            p.exact("skip take step", || data.iter().copied().skip(1).take(n).step_by(2));
            p.exact("zip of chunks", || data.chunks(2).zip(data.rchunks(2)).map(|(a, b)| a[0] * b[0]));
            p.backward("zip of chains rev", || data.iter().copied().rev().zip(data.iter().copied()).map(|(a, b)| a - b));
            p.forward("unzip sum", || { let (a, b): (Vec<i64>, Vec<i64>) = data.iter().map(|v| (*v, -*v)).unzip(); a.into_iter().chain(b) });
            p.exact("sorted dedup", || { let mut v = data.clone(); v.sort_unstable(); v.dedup(); v.into_iter() });
        }
    }
    p.out
}
