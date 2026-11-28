use std::collections::BTreeMap;

#[derive(Debug)]
enum Problem {
    Empty,
    Number(std::num::ParseIntError),
    Negative(i64),
}

impl From<std::num::ParseIntError> for Problem {
    fn from(error: std::num::ParseIntError) -> Problem {
        Problem::Number(error)
    }
}

fn total(text: &str) -> Result<i64, Problem> {
    if text.trim().is_empty() {
        return Err(Problem::Empty);
    }
    let mut sum = 0;
    for part in text.split(',') {
        let number: i64 = part.trim().parse()?;
        if number < 0 {
            return Err(Problem::Negative(number));
        }
        sum += number;
    }
    Ok(sum)
}

fn outcome(result: Result<i64, Problem>) -> String {
    match result {
        Ok(sum) => format!("sum {sum}"),
        Err(Problem::Empty) => String::from("nothing to add"),
        Err(Problem::Number(error)) => format!("not a number: {error}"),
        Err(Problem::Negative(number)) => format!("negative: {number}"),
    }
}

fn primes(limit: usize) -> Vec<usize> {
    let mut sieve = vec![true; limit + 1];
    let mut found = Vec::new();
    for number in 2..=limit {
        if sieve[number] {
            found.push(number);
            let mut multiple = number * number;
            while multiple <= limit {
                sieve[multiple] = false;
                multiple += number;
            }
        }
    }
    found
}

fn words(text: &str) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for word in text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
    {
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    counts
}

pub fn run(x: i32) -> String {
    let size = (x.unsigned_abs() % 40) as usize;
    let mut numbers: Vec<i64> = (0..size as i64)
        .map(|n| (n * 37 + i64::from(x)) % 23 - 11)
        .collect();
    let grid = [[1, 2, 3], [4, 5, 6]];
    let column: i32 = grid.iter().map(|row| row[size % 3]).sum();
    numbers.sort();
    numbers.dedup();
    let position = numbers.binary_search(&3);
    let evens: Vec<i64> = numbers
        .iter()
        .copied()
        .filter(|n| n % 2 == 0)
        .rev()
        .take(4)
        .collect();
    let pairs: Vec<(usize, i64)> = numbers
        .iter()
        .copied()
        .enumerate()
        .skip(1)
        .step_by(3)
        .collect();
    let windows: Vec<i64> = numbers.windows(2).map(|pair| pair[1] - pair[0]).collect();
    let chunks: Vec<i64> = numbers.chunks(3).map(|chunk| chunk.iter().sum()).collect();
    let folded = numbers.iter().fold(String::new(), |mut text, n| {
        if !text.is_empty() {
            text.push('+');
        }
        text.push_str(&n.to_string());
        text
    });
    let text = "The quick brown fox; the lazy dog. The END";
    let counted = words(text);
    let longest = text
        .split_whitespace()
        .max_by_key(|word| word.len())
        .unwrap_or("");
    let replaced = text.replace("the", "a").to_uppercase();
    let found = text.find("fox").map(|at| &text[at..at + 3]);
    let letters: String = text
        .chars()
        .rev()
        .filter(|c| c.is_ascii_uppercase())
        .collect();
    let bytes = text.as_bytes()[size % text.len()];
    let slice = &numbers[numbers.len().min(2)..];
    let last = numbers.last().copied().unwrap_or_default();
    let picked = numbers[size / 2 * 3 % 9];
    format!(
        "{column} {position:?} {evens:?} {pairs:?} {windows:?} {chunks:?} {folded} {counted:?} {longest} {replaced} {found:?} {letters} {bytes} {slice:?} {last} {picked} {:?} {} {} {} {} {:?} {}",
        primes(size + 10),
        outcome(total("4, 8,15")),
        outcome(total(" ")),
        outcome(total("4,x")),
        outcome(total("4,-2")),
        total("9"),
        numbers.iter().any(|n| *n > 9) && numbers.iter().all(|n| *n > -12)
    )
}
