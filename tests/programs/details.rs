use std::collections::VecDeque;
use std::fmt::Display;
use std::num::ParseIntError;

#[derive(Clone, Copy)]
enum Token {
    Number(i64),
    Word(char),
    Pair(i64, i64),
    Nothing,
}

struct Meters(isize);

enum Problem {
    Parse(ParseIntError),
    Negative(i64),
}

impl From<ParseIntError> for Problem {
    fn from(error: ParseIntError) -> Problem {
        Problem::Parse(error)
    }
}

const fn squared(n: isize) -> isize {
    n * n
}

fn classify(token: Token) -> String {
    match token {
        Token::Number(n @ 0..=9) => format!("digit {n}"),
        Token::Number(n @ (-5..=-1 | 10..=99)) => format!("small {n}"),
        Token::Number(n) if n % 2 == 0 => format!("even {n}"),
        Token::Number(n) => format!("odd {n}"),
        Token::Word(letter @ 'a'..='m') => format!("early {letter}"),
        Token::Word(letter) => format!("late {letter}"),
        Token::Pair(a, b) if a == b => String::from("twins"),
        Token::Pair(first, _) => format!("pair from {first}"),
        Token::Nothing => String::from("nothing"),
    }
}

fn consume<F>(action: F) -> usize
where
    F: FnOnce() -> String,
{
    action().len()
}

fn joined<T>(items: &[T]) -> String
where
    T: Display,
{
    let mut text = String::new();
    for (index, item) in items.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        text.push_str(&item.to_string());
    }
    text
}

fn ends(values: &[i64]) -> (i64, i64, usize) {
    match values {
        [] => (0, 0, 0),
        [only] => (*only, *only, 1),
        [first, middle @ .., last] => (*first, *last, middle.len()),
    }
}

fn checked(text: &str) -> Result<i64, Problem> {
    let number: i64 = text.trim().parse()?;
    if number < 0 {
        return Err(Problem::Negative(number));
    }
    Ok(number * 2)
}

fn describe(result: Result<i64, Problem>) -> String {
    match result {
        Ok(number) => format!("ok {number}"),
        Err(Problem::Parse(error)) => format!("parse: {error}"),
        Err(Problem::Negative(number)) => format!("negative: {number}"),
    }
}

fn words(x: i32) -> String {
    let sentence = format!("  the Quick brown fox {x} jumps  ");
    let trimmed = sentence.trim();
    let upper: Vec<String> = trimmed
        .split_whitespace()
        .filter(|word| word.chars().all(char::is_alphabetic))
        .map(|word| {
            let mut letters = word.chars();
            match letters.next() {
                Some(first) => first.to_uppercase().chain(letters).collect(),
                None => String::new(),
            }
        })
        .collect();
    let position = trimmed.find("fox").unwrap_or(0);
    let replaced = trimmed.replace("brown", "red");
    let digits: u32 = trimmed.chars().filter_map(|c| c.to_digit(10)).sum();
    let reversed: String = trimmed.chars().rev().take(5).collect();
    format!(
        "{} {position} {} {digits} {reversed} {}",
        upper.join("-"),
        replaced.len(),
        trimmed.starts_with("the")
    )
}

fn sequences(x: i32) -> String {
    let factor = i64::from(x % 17);
    let base: Vec<i64> = (1..=12).map(|n| n * factor).collect();
    let windows: Vec<i64> = base.windows(3).map(|w| w[0] - w[2]).collect();
    let chunks: Vec<i64> = base.chunks(5).map(|chunk| chunk.iter().sum()).collect();
    let stepped: Vec<i64> = base
        .iter()
        .copied()
        .step_by(4)
        .chain([7, 8])
        .skip(1)
        .collect();
    let mut peekable = base.iter().peekable();
    let mut rising = 0;
    while let Some(value) = peekable.next() {
        if peekable.peek().is_some_and(|next| **next > *value) {
            rising += 1;
        }
    }
    let leading: Vec<&i64> = base.iter().take_while(|value| value.abs() < 60).collect();
    let flat: Vec<i64> = base
        .iter()
        .take(3)
        .flat_map(|value| [*value, -*value])
        .collect();
    let nearest = base.iter().min_by_key(|value| (**value - 20).abs());
    let found = base.iter().position(|value| *value == 5 * factor);
    let mut queue: VecDeque<i64> = base.iter().copied().take(4).collect();
    queue.push_front(-1);
    queue.rotate_left(2);
    let back = queue.pop_back();
    let mut kept = base.clone();
    kept.retain(|value| value % 3 != 0);
    let drained: Vec<i64> = kept.drain(..kept.len().min(2)).collect();
    kept.sort_by(|a, b| b.cmp(a));
    kept.dedup();
    format!(
        "{windows:?} {chunks:?} {stepped:?} {rising} {} {flat:?} {nearest:?} {found:?} {queue:?} {back:?} {drained:?} {kept:?} {:?} {}",
        leading.len(),
        ends(&base),
        base.iter().any(|value| *value < 0) && base.iter().all(|value| *value != 1)
    )
}

fn integers(x: i32) -> String {
    let n = x as isize;
    let meters = Meters(squared(n % 1_000) - 7);
    let scaled = n * 4_611_686_018_427_387;
    let wide = i64::from(x);
    format!(
        "{} {scaled} {:?} {} {} {} {} {} {} {}",
        meters.0,
        x.checked_add(i32::MAX),
        x.wrapping_mul(65_537),
        x.saturating_sub(i32::MAX),
        wide.rem_euclid(7),
        wide.pow(2),
        x.signum(),
        (x as u32).leading_zeros() + x.count_ones(),
        isize::MAX.wrapping_add(n) < 0
    )
}

pub fn run(x: i32) -> String {
    let wide = i64::from(x);
    let tokens = [
        Token::Number(wide % 120),
        Token::Word(char::from(b'a' + (x.unsigned_abs() % 26) as u8)),
        Token::Pair(wide % 3, 1),
        Token::Nothing,
    ];
    let classified: Vec<String> = tokens.iter().map(|token| classify(*token)).collect();
    let owned = format!("moved {x}");
    let consumed = consume(move || owned + "!");
    let optional = Some(wide)
        .filter(|value| value % 2 == 0)
        .map(|value| value / 2)
        .and_then(|value| value.checked_mul(3))
        .zip(Some('z'));
    let fallback = optional.map_or(-1, |(value, _)| value);
    let parsed = [
        checked(" 21 "),
        checked(&x.to_string()),
        checked("x1"),
        checked(""),
    ]
    .map(describe);
    format!(
        "{} | {consumed} {optional:?} {fallback} {} | {} | {} | {} | {} | {}",
        classified.join(";"),
        matches!(tokens[0], Token::Number(n) if n > 50),
        joined(&parsed),
        joined(&[1.5, -2.25]),
        words(x),
        sequences(x),
        integers(x)
    )
}
