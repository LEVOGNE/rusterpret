use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Mark {
    Empty,
    Cross,
    Nought,
}
#[derive(Clone, PartialEq, Eq, Hash)]
struct TicTacToe {
    cells: [Mark; 9],
}
impl TicTacToe {
    const LINES: [[usize; 3]; 8] = [[0, 1, 2], [3, 4, 5], [6, 7, 8], [0, 3, 6], [1, 4, 7], [2, 5, 8], [0, 4, 8], [2, 4, 6]];
    fn winner(&self) -> Option<Mark> {
        Self::LINES.iter().map(|line| line.map(|i| self.cells[i])).find(|line| line[0] != Mark::Empty && line.iter().all(|m| *m == line[0])).map(|line| line[0])
    }
    fn minimax(&self, player: Mark, memo: &mut HashMap<(TicTacToe, Mark), (i32, Option<usize>)>, visited: &mut u32) -> (i32, Option<usize>) {
        if let Some(known) = memo.get(&(self.clone(), player)) {
            return *known;
        }
        *visited += 1;
        let result = match self.winner() {
            Some(Mark::Cross) => (10, None),
            Some(Mark::Nought) => (-10, None),
            _ if self.cells.iter().all(|m| *m != Mark::Empty) => (0, None),
            _ => {
                let other = if player == Mark::Cross { Mark::Nought } else { Mark::Cross };
                let moves = (0..9).filter(|i| self.cells[*i] == Mark::Empty).map(|i| {
                    let mut next = self.clone();
                    next.cells[i] = player;
                    let (score, _) = next.minimax(other, memo, visited);
                    (score - score.signum(), Some(i))
                });
                if player == Mark::Cross { moves.max_by_key(|(score, at)| (*score, std::cmp::Reverse(*at))) } else { moves.min_by_key(|(score, at)| (*score, *at)) }.unwrap_or((0, None))
            }
        };
        memo.insert((self.clone(), player), result);
        result
    }
}
impl fmt::Display for TicTacToe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.cells.chunks(3) {
            writeln!(f, "{}", row.iter().map(|m| match m { Mark::Empty => "·", Mark::Cross => "×", Mark::Nought => "○" }).collect::<Vec<_>>().join(" "))?;
        }
        Ok(())
    }
}
struct Life {
    alive: HashSet<(i32, i32)>,
}
impl Life {
    fn step(&self) -> Life {
        let mut neighbours: HashMap<(i32, i32), u8> = HashMap::new();
        for (x, y) in &self.alive {
            for dx in -1..=1 {
                for dy in -1..=1 {
                    if (dx, dy) != (0, 0) {
                        *neighbours.entry((x + dx, y + dy)).or_insert(0) += 1;
                    }
                }
            }
        }
        Life { alive: neighbours.into_iter().filter(|(cell, n)| *n == 3 || (*n == 2 && self.alive.contains(cell))).map(|(cell, _)| cell).collect() }
    }
    fn render(&self) -> String {
        let cells: BTreeSet<(i32, i32)> = self.alive.iter().map(|(x, y)| (*y, *x)).collect();
        let (Some(top), Some(bottom)) = (cells.first().map(|c| c.0), cells.last().map(|c| c.0)) else { return "(empty)\n".to_string() };
        let left = cells.iter().map(|c| c.1).min().unwrap_or(0);
        let right = cells.iter().map(|c| c.1).max().unwrap_or(0);
        (top..=bottom).map(|y| (left..=right).map(|x| if cells.contains(&(y, x)) { '█' } else { '·' }).collect::<String>() + "\n").collect()
    }
}
struct Sudoku {
    cells: [u8; 81],
    guesses: u32,
}
impl Sudoku {
    fn parse(text: &str) -> Option<Sudoku> {
        let digits: Vec<u8> = text.chars().filter(|c| !c.is_whitespace()).map(|c| c.to_digit(10).map_or(0, |d| d as u8)).collect();
        Some(Sudoku { cells: digits.try_into().ok()?, guesses: 0 })
    }
    fn allowed(&self, at: usize) -> u16 {
        let (row, column) = (at / 9, at % 9);
        let mut used = 0u16;
        for i in 0..9 {
            used |= 1 << self.cells[row * 9 + i] | 1 << self.cells[i * 9 + column] | 1 << self.cells[(row / 3 * 3 + i / 3) * 9 + column / 3 * 3 + i % 3];
        }
        !used & 0x3fe
    }
    fn solve(&mut self) -> bool {
        let best = (0..81).filter(|i| self.cells[*i] == 0).min_by_key(|i| self.allowed(*i).count_ones());
        let Some(at) = best else { return true };
        let allowed = self.allowed(at);
        for digit in (1..=9u8).filter(|d| allowed & 1 << d != 0) {
            self.cells[at] = digit;
            self.guesses += 1;
            if self.solve() {
                return true;
            }
        }
        self.cells[at] = 0;
        false
    }
}
impl fmt::Display for Sudoku {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (r, row) in self.cells.chunks(9).enumerate() {
            if r % 3 == 0 && r > 0 {
                writeln!(f, "------+-------+------")?;
            }
            writeln!(f, "{}", row.chunks(3).map(|b| b.iter().map(|d| if *d == 0 { ".".to_string() } else { d.to_string() }).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" | "))?;
        }
        Ok(())
    }
}
fn queens(n: usize) -> (usize, Option<Vec<usize>>) {
    fn place(row: usize, n: usize, columns: &mut Vec<usize>, count: &mut usize, first: &mut Option<Vec<usize>>) {
        if row == n {
            *count += 1;
            first.get_or_insert_with(|| columns.clone());
            return;
        }
        for column in 0..n {
            if columns.iter().enumerate().all(|(r, c)| *c != column && r.abs_diff(row) != c.abs_diff(column)) {
                columns.push(column);
                place(row + 1, n, columns, count, first);
                columns.pop();
            }
        }
    }
    let (mut count, mut first) = (0, None);
    place(0, n, &mut Vec::new(), &mut count, &mut first);
    (count, first)
}
fn maze(seed: u32, width: usize, height: usize) -> String {
    let mut state = seed.wrapping_mul(2654435761) | 1;
    let mut grid: Vec<Vec<char>> = (0..height).map(|_| (0..width).map(|_| { state = state.wrapping_mul(1664525).wrapping_add(1013904223); if (state >> 16) % 100 < 28 { '#' } else { ' ' } }).collect()).collect();
    grid[0][0] = ' ';
    grid[height - 1][width - 1] = ' ';
    let mut previous: HashMap<(usize, usize), (usize, usize)> = HashMap::new();
    let mut queue = VecDeque::from([(0usize, 0usize)]);
    let mut seen = HashSet::from([(0usize, 0usize)]);
    while let Some((x, y)) = queue.pop_front() {
        if (x, y) == (width - 1, height - 1) {
            break;
        }
        let steps = [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)];
        for (nx, ny) in steps.into_iter().filter(|(nx, ny)| *nx < width && *ny < height) {
            if grid[ny][nx] == ' ' && seen.insert((nx, ny)) {
                previous.insert((nx, ny), (x, y));
                queue.push_back((nx, ny));
            }
        }
    }
    let mut length = 0;
    let mut at = (width - 1, height - 1);
    if previous.contains_key(&at) {
        while at != (0, 0) {
            grid[at.1][at.0] = '•';
            length += 1;
            at = previous[&at];
        }
        grid[0][0] = '•';
    }
    format!("{}\npath length {length}, {} cells reached", grid.iter().map(|row| row.iter().collect::<String>()).collect::<Vec<_>>().join("\n"), seen.len())
}

pub fn run(x: i32) -> String {
    match x.rem_euclid(6) {
        0 => {
            let mut board = TicTacToe { cells: [Mark::Empty; 9] };
            let mut memo = HashMap::new();
            let mut visited = 0;
            let mut player = Mark::Cross;
            let mut log = String::new();
            if let Some(first) = [None, Some(0), Some(4), Some(1), Some(8)][(x / 6).rem_euclid(5) as usize] {
                board.cells[first] = Mark::Nought;
            }
            while board.winner().is_none() {
                let (score, best) = board.minimax(player, &mut memo, &mut visited);
                let Some(at) = best else { break };
                board.cells[at] = player;
                log.push_str(&format!("{player:?} plays {at} (score {score})\n{board}\n"));
                player = if player == Mark::Cross { Mark::Nought } else { Mark::Cross };
            }
            format!("{log}winner: {:?}, {visited} positions searched, {} remembered", board.winner(), memo.len())
        }
        1 => {
            let patterns = [vec![(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)], vec![(0, 0), (1, 0), (2, 0)], vec![(1, 0), (2, 0), (0, 1), (1, 1), (1, 2)], vec![(0, 0), (1, 0), (0, 1), (1, 1)], vec![(0, 0)]];
            let mut life = Life { alive: patterns[(x / 6).rem_euclid(5) as usize].iter().copied().collect() };
            let mut out = String::new();
            for generation in 0..=24 {
                if generation % 6 == 0 {
                    out.push_str(&format!("generation {generation}: {} alive\n{}", life.alive.len(), life.render()));
                }
                life = life.step();
            }
            out
        }
        2 => {
            let puzzles = ["53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79", "....7..2.8.......6.1.2.5...9.54....8.........3....85.1...3.2.8.4.......9.7..6....", "11.......................................................................... .....", "123456789456789123789123456214365897365897214897214365531642978642978531978531642", "short"];
            match Sudoku::parse(puzzles[(x / 6).rem_euclid(5) as usize]) {
                None => "not a sudoku".to_string(),
                Some(mut sudoku) => {
                    let before = sudoku.to_string();
                    let solved = sudoku.solve();
                    format!("{before}\nsolved: {solved} after {} guesses\n{sudoku}", sudoku.guesses)
                }
            }
        }
        3 => (1..=8).map(|n| { let (count, first) = queens(n); format!("{n} queens: {count} solutions, first {first:?}") }).collect::<Vec<_>>().join("\n"),
        4 => maze(x as u32, 30, 12),
        _ => maze(x as u32 + 99, 8 + x.rem_euclid(40) as usize, 5 + x.rem_euclid(13) as usize),
    }
}
