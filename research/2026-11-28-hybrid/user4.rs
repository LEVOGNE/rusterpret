use std::cell::RefCell;
use std::collections::{BTreeMap, HashSet, VecDeque};
use std::fmt;
use std::rc::Rc;
use std::time::Instant;

use deps::regex::Regex;

trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String {
        String::from("shape")
    }
}

struct Circle(f64);
struct Square {
    side: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.14159 * self.0 * self.0
    }
    fn name(&self) -> String {
        format!("circle r={:.1}", self.0)
    }
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Token {
    Word(String),
    Number(i64),
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Word(word) => write!(f, "{word:>8}"),
            Token::Number(number) => write!(f, "{number:08}"),
        }
    }
}

#[derive(Debug)]
enum Problem {
    Empty,
    Parse(std::num::ParseIntError),
}

impl From<std::num::ParseIntError> for Problem {
    fn from(error: std::num::ParseIntError) -> Problem {
        Problem::Parse(error)
    }
}

fn parse_all(text: &str) -> Result<Vec<i64>, Problem> {
    if text.trim().is_empty() {
        return Err(Problem::Empty);
    }
    let mut numbers = Vec::new();
    for part in text.split(',') {
        numbers.push(part.trim().parse::<i64>()?);
    }
    Ok(numbers)
}

struct Counter {
    hits: Rc<RefCell<u32>>,
}

impl Counter {
    fn hit(&self) {
        *self.hits.borrow_mut() += 1;
    }
}

pub fn run(x: i32) -> String {
    let started = Instant::now();
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle(f64::from(x))), Box::new(Square { side: 2.5 })];
    let areas: Vec<String> = shapes
        .iter()
        .map(|shape| format!("{}={:.2}", shape.name(), shape.area()))
        .collect();
    let mut tokens: Vec<Token> = "rust 42 live 7 web 1999"
        .split_whitespace()
        .map(|part| part.parse().map(Token::Number).unwrap_or_else(|_| Token::Word(part.to_string())))
        .collect();
    tokens.sort();
    tokens.dedup();
    let unique: HashSet<Token> = tokens.iter().cloned().collect();
    let mut index: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for word in ["grün", "rot", "blau", "weiß", "schwarz"] {
        index.entry(word.chars().count()).or_default().push(word.to_uppercase());
    }
    let mut queue: VecDeque<i32> = (0..x).collect();
    queue.rotate_left(1);
    let reversed: String = "Grüße 🦀".chars().rev().collect();
    let hits = Rc::new(RefCell::new(0));
    let counter = Counter { hits: Rc::clone(&hits) };
    for _ in 0..3 {
        counter.hit();
    }
    let numbers = parse_all("1, 2, 30").map(|all| all.iter().sum::<i64>());
    let broken = parse_all("1, zwei");
    let pattern = Regex::new(r"(\d{4})-(\d{2})-(\d{2})").unwrap();
    let dates: Vec<String> = pattern
        .captures_iter("am 2026-11-28 und 2027-01-05")
        .map(|found| format!("{}.{}.{}", &found[3], &found[2], &found[1]))
        .collect();
    let file = std::fs::read_to_string("/etc/hosts").map(|text| text.lines().count()).unwrap_or(0);
    let worker = std::thread::spawn(move || (1..=10).product::<u64>());
    let factorial = worker.join().unwrap_or(0);
    format!(
        "{} | {} | {} | {:?} | {:?} | {reversed} | {} | {numbers:?} | {broken:?} | {} | {file} | {factorial} | {:?}",
        areas.join(", "),
        tokens.iter().map(|token| token.to_string()).collect::<Vec<_>>().join(""),
        unique.len(),
        index,
        queue.front(),
        hits.borrow(),
        dates.join(" "),
        started.elapsed() > std::time::Duration::from_secs(60)
    )
}
