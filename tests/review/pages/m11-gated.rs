use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::iter::{FromIterator, Peekable};

struct Fib {
    a: u64,
    b: u64,
}
impl Iterator for Fib {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        let out = self.a;
        self.a = self.b;
        self.b += out;
        Some(out)
    }
}
struct Countdown(u32);
impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            None
        } else {
            self.0 -= 1;
            Some(self.0 + 1)
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.0 as usize, Some(self.0 as usize))
    }
}
impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.0 == 0 {
            None
        } else {
            self.0 -= 1;
            Some(1)
        }
    }
}
impl ExactSizeIterator for Countdown {}

struct Grid {
    cells: Vec<Vec<i32>>,
}
impl<'a> IntoIterator for &'a Grid {
    type Item = &'a i32;
    type IntoIter = Box<dyn Iterator<Item = &'a i32> + 'a>;
    fn into_iter(self) -> Self::IntoIter {
        Box::new(self.cells.iter().flat_map(|row| row.iter()))
    }
}
impl IntoIterator for Grid {
    type Item = i32;
    type IntoIter = std::iter::Flatten<std::vec::IntoIter<Vec<i32>>>;
    fn into_iter(self) -> Self::IntoIter {
        self.cells.into_iter().flatten()
    }
}
struct Bag(Vec<i32>);
impl FromIterator<i32> for Bag {
    fn from_iter<I: IntoIterator<Item = i32>>(iter: I) -> Self {
        let mut items: Vec<i32> = iter.into_iter().collect();
        items.sort();
        Bag(items)
    }
}
impl Extend<i32> for Bag {
    fn extend<I: IntoIterator<Item = i32>>(&mut self, iter: I) {
        for item in iter {
            self.0.push(item * 100);
        }
    }
}

fn evens(limit: u32) -> impl Iterator<Item = u32> {
    (0..limit).filter(|v| v % 2 == 0)
}
fn boxed(kind: i32) -> Box<dyn Iterator<Item = i64>> {
    match kind.rem_euclid(4) {
        0 => Box::new((1..5).map(i64::from)),
        1 => Box::new(Fib { a: 0, b: 1 }.take(6).map(|v| v as i64)),
        2 => Box::new(std::iter::empty()),
        _ => Box::new(vec![9i64, 8, 7].into_iter().rev().chain(std::iter::once(-1))),
    }
}
fn sum_dyn(iter: &mut dyn Iterator<Item = i64>) -> i64 {
    let mut total = 0;
    while let Some(v) = iter.next() {
        total += v;
    }
    total
}
fn first_two<I: Iterator>(mut iter: I) -> (Option<I::Item>, Option<I::Item>) {
    (iter.next(), iter.next())
}
fn tokens<I: Iterator<Item = char>>(chars: &mut Peekable<I>) -> Vec<String> {
    let mut out = Vec::new();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() {
            let mut number = String::new();
            while let Some(d) = chars.next_if(|d| d.is_ascii_digit()) {
                number.push(d);
            }
            out.push(number);
        } else {
            out.push(c.to_string());
            chars.next();
        }
    }
    out
}
fn adapt<'a>(source: &'a [i32], f: &'a dyn Fn(i32) -> i32) -> impl Iterator<Item = i32> + 'a {
    source.iter().map(move |v| f(*v))
}

pub fn run(x: i32) -> String {
    let s = 7;
    let mut out = Vec::new();
    if x == 0 { out.push(format!("{:?}", Fib { a: 0, b: 1 }.take(10).collect::<Vec<_>>())); }
    if x == 1 { out.push(format!("{:?}", Fib { a: 0, b: 1 }.skip(5).step_by(3).take(4).collect::<Vec<_>>())); }
    if x == 2 { out.push(format!("{:?}", Fib { a: 1, b: 2 }.take_while(|v| *v < 100).filter(|v| v % 2 == 0).sum::<u64>())); }
    if x == 3 { out.push(format!("{:?}", Fib { a: 0, b: 1 }.zip(Countdown(4)).map(|(a, b)| a * b as u64).collect::<Vec<_>>())); }
    if x == 4 { out.push(format!("{:?}", Fib { a: 0, b: 1 }.nth(20))); }
    if x == 5 { out.push(format!("{:?}", Fib { a: 0, b: 1 }.position(|v| v > 50))); }
    if x == 6 { out.push(format!("{:?}", Fib { a: 0, b: 1 }.by_ref().take(3).last())); }
    if x == 7 { out.push(format!("{:?}", Countdown(5).collect::<Vec<_>>())); }
    if x == 8 { out.push(format!("{:?}", Countdown(5).rev().collect::<Vec<_>>())); }
    if x == 9 { out.push(format!("{:?}", Countdown(5).len())); }
    if x == 10 { out.push(format!("{:?}", Countdown(5).enumerate().rev().map(|(i, v)| i as u32 * 10 + v).collect::<Vec<_>>())); }
    if x == 11 { out.push(format!("{:?}", Countdown(4).count())); }
    if x == 12 { out.push(format!("{:?}", Countdown(4).max())); }
    if x == 13 { out.push(format!("{:?}", Countdown(4).fold(String::new(), |acc, v| acc + &v.to_string()))); }
    if x == 14 { out.push(format!("{:?}", Countdown(6).rposition(|v| v == 1))); }
    let mut count = Countdown(6);
    let firsts: Vec<_> = count.by_ref().take(2).collect();
    if x == 15 { out.push(format!("{firsts:?} {:?} {:?}", count.next(), count.next_back())); }
    let grid = Grid { cells: vec![vec![s, 2], vec![], vec![3, 4, 5]] };
    let mut total = 0;
    for cell in &grid {
        total += cell;
    }
    if x == 16 { out.push(total.to_string()); }
    if x == 17 { out.push(format!("{:?}", (&grid).into_iter().rev_sorted())); }
    let mut owned = Vec::new();
    for cell in grid {
        owned.push(cell * 2);
    }
    if x == 18 { out.push(format!("{owned:?}")); }
    let mut bag: Bag = [3, 1, 2].into_iter().collect();
    bag.extend([s, 5]);
    bag.extend(Some(7));
    if x == 19 { out.push(format!("{:?}", bag.0)); }
    if x == 20 { out.push(format!("{:?}", Bag::from_iter(Countdown(3).map(|v| v as i32)).0)); }
    if x == 21 { out.push(format!("{:?}", evens(10).collect::<Vec<_>>())); }
    if x == 22 { out.push(format!("{:?}", evens(10).map(|v| v * v).collect::<Vec<_>>())); }
    for kind in 0..4 {
        let mut iter = boxed(kind + s);
        let first = iter.next();
        out.push(format!("{first:?}/{}/{:?}", sum_dyn(&mut *iter), iter.next()));
        out.push(format!("{:?}", boxed(kind).map(|v| v * 2).filter(|v| v % 3 != 0).collect::<Vec<_>>()));
        out.push(format!("{:?}", first_two(boxed(kind))));
        out.push(format!("{:?}", boxed(kind).size_hint()));
    }
    if x == 23 { out.push(format!("{:?}", first_two(evens(3)))); }
    if x == 24 { out.push(format!("{:?}", first_two("ab".chars()))); }
    if x == 25 { out.push(format!("{:?}", first_two(std::iter::empty::<()>()))); }
    if x == 26 { out.push(format!("{:?}", tokens(&mut "12+345*(6)".chars().peekable()))); }
    let add = move |v: i32| v + s;
    if x == 27 { out.push(format!("{:?}", adapt(&[1, 2, 3], &add).collect::<Vec<_>>())); }
    if x == 28 { out.push(format!("{:?}", adapt(&[1, 2, 3], &i32::wrapping_neg).sum::<i32>())); }
    let set: BTreeSet<i32> = [5, 1, s, 3, 1].into_iter().collect();
    if x == 29 { out.push(format!("{:?}", set)); }
    let map: BTreeMap<char, Vec<usize>> = "hello".char_indices().fold(BTreeMap::new(), |mut m, (i, c)| {
        m.entry(c).or_insert_with(Vec::new).push(i);
        m
    });
    if x == 30 { out.push(format!("{:?}", map)); }
    let deque: VecDeque<i32> = (0..5).map(|v| v * s).collect();
    if x == 31 { out.push(format!("{:?}", deque.iter().rev().skip(1).collect::<Vec<_>>())); }
    let (small, large): (Vec<i32>, Vec<i32>) = (0..10).partition(|v| *v < s % 10);
    if x == 32 { out.push(format!("{small:?}{large:?}")); }
    let (letters, numbers): (String, Vec<u32>) = [('a', 1), ('b', 2)].into_iter().unzip();
    if x == 33 { out.push(format!("{letters}{numbers:?}")); }
    let text: String = vec!["a", "b", "c"].into_iter().rev().collect();
    if x == 34 { out.push(text); }
    let joined: String = ["x", "y"].iter().flat_map(|t| t.chars().chain(std::iter::once('-'))).collect();
    if x == 35 { out.push(joined); }
    let mut sorted = vec!["pear", "fig", "apple", "kiwi"];
    sorted.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| b.cmp(a)));
    if x == 36 { out.push(format!("{sorted:?}")); }
    if x == 37 { out.push(format!("{:?}", sorted.iter().map(|w| w.len()).rev().min_by_key(|l| (*l as i32 - 4).abs()))); }
    if x == 38 { out.push(format!("{:?}", (1..=4).flat_map(|i| (1..=i).map(move |j| i * j)).collect::<Vec<_>>())); }
    if x == 39 { out.push(format!("{:?}", (1..=3).map(|i| (0..i).map(|j| j + s).sum::<i32>()).collect::<Vec<_>>())); }
    if x == 40 { out.push(format!("{:?}", [[1, 2], [3, 4]].iter().flatten().copied().rev().collect::<Vec<_>>())); }
    if x == 41 { out.push(format!("{:?}", [1, 5, 2, 8, 3].iter().is_sorted())); }
    if x == 42 { out.push(format!("{:?}", "a,b;c".split(|c| c == ',' || c == ';').map(str::to_uppercase).collect::<Vec<_>>())); }
    if x == 43 { out.push(format!("{:?}", "one two  three".split_whitespace().map(str::len).collect::<Vec<_>>())); }
    if x == 44 { out.push(format!("{:?}", "line1\nline2\r\nline3".lines().rev().collect::<Vec<_>>())); }
    if x == 45 { out.push(format!("{:?}", "héllo".bytes().filter(u8::is_ascii).count())); }
    if x == 46 { out.push(format!("{:?}", "héllo".char_indices().filter(|(_, c)| !c.is_ascii()).collect::<Vec<_>>())); }
    out.join(" ")
}

trait RevSorted {
    fn rev_sorted(self) -> Vec<i32>;
}
impl<'a, I: Iterator<Item = &'a i32>> RevSorted for I {
    fn rev_sorted(self) -> Vec<i32> {
        let mut items: Vec<i32> = self.copied().collect();
        items.sort_by(|a, b| b.cmp(a));
        items
    }
}
