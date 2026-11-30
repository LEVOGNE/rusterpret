use std::collections::VecDeque;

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

pub fn run(x: i32) -> u64 {
    let list = vec![1u64, 2, 3, 4, 5, 6, 7];
    match x {
        0 => Fib { a: 0, b: 1 }.take(10).sum(),
        1 => Fib { a: 0, b: 1 }.skip(5).next().unwrap_or(0),
        2 => Fib { a: 0, b: 1 }.step_by(3).take(4).sum(),
        3 => Fib { a: 0, b: 1 }.nth(20).unwrap_or(0),
        4 => Fib { a: 0, b: 1 }.by_ref().take(3).last().unwrap_or(0),
        5 => (0..10u64).skip(3).nth(2).unwrap_or(0),
        6 => list.iter().skip(2).rev().sum(),
        7 => list.iter().cycle().skip(9).next().copied().unwrap_or(0),
        8 => "chars".chars().skip(1).count() as u64,
        9 => (0..10u64).rev().nth(3).unwrap_or(0),
        10 => list.iter().take(5).skip(2).sum(),
        11 => list.iter().chain(list.iter()).nth(9).copied().unwrap_or(0),
        12 => list.iter().enumerate().rev().map(|(i, v)| i as u64 * v).sum(),
        13 => {
            let deque: VecDeque<u64> = list.iter().copied().collect();
            deque.iter().rev().skip(1).sum()
        }
        14 => list.iter().rev().skip(2).step_by(3).sum(),
        15 => list.iter().skip(2).step_by(2).sum(),
        16 => list.iter().nth(3).copied().unwrap_or(0),
        17 => list.iter().nth_back(1).copied().unwrap_or(0),
        18 => list.into_iter().skip(4).sum(),
        19 => list.chunks(2).skip(1).map(|c| c[0]).sum(),
        20 => list.iter().take(5).nth(2).copied().unwrap_or(0),
        21 => Fib { a: 0, b: 1 }.take(9).skip(4).sum(),
        22 => Fib { a: 0, b: 1 }.take(9).nth(4).unwrap_or(0),
        23 => Fib { a: 0, b: 1 }.skip(2).nth(4).unwrap_or(0),
        _ => 0,
    }
}
