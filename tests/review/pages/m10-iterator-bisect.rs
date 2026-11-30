use std::collections::VecDeque;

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
impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.0 as usize
    }
}
fn boxed(kind: i32) -> Box<dyn Iterator<Item = i64>> {
    match kind.rem_euclid(4) {
        0 => Box::new((1..5).map(i64::from)),
        1 => Box::new(std::iter::repeat(3i64).take(6)),
        2 => Box::new(std::iter::empty()),
        _ => Box::new(vec![9i64, 8, 7].into_iter().rev().chain(std::iter::once(-1))),
    }
}

pub fn run(x: i32) -> i64 {
    match x {
        0 => boxed(0).sum(),
        1 => boxed(1).sum(),
        2 => boxed(2).sum(),
        3 => boxed(3).sum(),
        4 => boxed(3).map(|v| v * 2).filter(|v| v % 3 != 0).sum(),
        5 => boxed(3).size_hint().0 as i64,
        6 => Countdown(6).rposition(|v| v == 1).unwrap_or(0) as i64,
        7 => {
            let mut count = Countdown(6);
            let firsts: Vec<_> = count.by_ref().take(2).collect();
            firsts.len() as i64 + count.next_back().unwrap_or(0) as i64
        }
        8 => "12+345".chars().peekable().next_if(|d| d.is_ascii_digit()).map_or(0, |c| c as i64),
        9 => {
            let deque: VecDeque<i32> = (0..5).collect();
            deque.iter().rev().skip(1).sum::<i32>() as i64
        }
        10 => (1..=4).flat_map(|i| (1..=i).map(move |j| i * j)).sum::<i64>(),
        11 => [[1, 2], [3, 4]].iter().flatten().copied().rev().sum::<i64>(),
        12 => [1, 5, 2, 8, 3].iter().is_sorted() as i64,
        13 => "a,b;c".split(|c| c == ',' || c == ';').count() as i64,
        14 => "one two  three".split_whitespace().map(str::len).sum::<usize>() as i64,
        15 => "line1\nline2\r\nline3".lines().rev().count() as i64,
        16 => "héllo".char_indices().filter(|(_, c)| !c.is_ascii()).count() as i64,
        17 => Countdown(5).enumerate().map(|(i, v)| i as u32 * 10 + v).sum::<u32>() as i64,
        18 => Countdown(4).zip(1..).map(|(a, b): (u32, u32)| a * b).sum::<u32>() as i64,
        19 => [('a', 1), ('b', 2)].into_iter().unzip::<char, i64, String, Vec<i64>>().1.len() as i64,
        20 => (0..10).partition::<Vec<i32>, _>(|v| *v < 4).0.len() as i64,
        21 => vec!["a", "b", "c"].into_iter().rev().collect::<String>().len() as i64,
        22 => ["x", "y"].iter().flat_map(|t| t.chars().chain(std::iter::once('-'))).count() as i64,
        23 => Countdown(5).rev().sum::<u32>() as i64,
        24 => Countdown(4).max().unwrap_or(0) as i64,
        25 => (0..7).step_by(3).skip(1).sum::<i64>(),
        26 => Countdown(9).skip(5).step_by(3).take(4).sum::<u32>() as i64,
        27 => Countdown(9).take(3).last().unwrap_or(0) as i64,
        _ => 0,
    }
}
