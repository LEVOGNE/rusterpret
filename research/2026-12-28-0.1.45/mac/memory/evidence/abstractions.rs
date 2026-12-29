use std::fmt::Display;
use std::ops::{Add, Mul};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Vector {
    x: i32,
    y: i32,
}

impl Add for Vector {
    type Output = Vector;

    fn add(self, other: Vector) -> Vector {
        Vector {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Mul<i32> for Vector {
    type Output = Vector;

    fn mul(self, factor: i32) -> Vector {
        Vector {
            x: self.x * factor,
            y: self.y * factor,
        }
    }
}

trait Animal {
    const LEGS: u32;

    fn name(&self) -> String;

    fn speak(&self) -> String {
        format!("{} with {} legs", self.name(), Self::LEGS)
    }
}

struct Dog;
struct Bird(u8);

impl Animal for Dog {
    const LEGS: u32 = 4;

    fn name(&self) -> String {
        String::from("dog")
    }
}

impl Animal for Bird {
    const LEGS: u32 = 2;

    fn name(&self) -> String {
        format!("bird{}", self.0)
    }

    fn speak(&self) -> String {
        String::from("tweet")
    }
}

trait Rule {
    fn apply(&self, value: i64) -> i64;
}

struct Plus(i64);
struct Times(i64);

impl Rule for Plus {
    fn apply(&self, value: i64) -> i64 {
        value + self.0
    }
}

impl Rule for Times {
    fn apply(&self, value: i64) -> i64 {
        value * self.0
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
            Some(self.0)
        }
    }
}

struct Stack<T> {
    items: Vec<T>,
}

impl<T: Clone + Display> Stack<T> {
    fn new() -> Stack<T> {
        Stack { items: Vec::new() }
    }

    fn push(&mut self, item: T) -> &mut Stack<T> {
        self.items.push(item);
        self
    }

    fn show(&self) -> String {
        self.items
            .iter()
            .map(|item| item.to_string())
            .collect::<Vec<String>>()
            .join("|")
    }
}

fn describe<A: Animal>(animal: &A) -> String {
    animal.speak()
}

fn twice<F: Fn(i64) -> i64>(function: F, value: i64) -> i64 {
    function(function(value))
}

fn make(step: i64) -> impl FnMut() -> i64 {
    let mut state = 0;
    move || {
        state += step;
        state
    }
}

fn pick(negative: bool) -> fn(i64) -> i64 {
    fn down(value: i64) -> i64 {
        value - 1
    }
    fn up(value: i64) -> i64 {
        value + 1
    }
    if negative { down } else { up }
}

fn largest<T: PartialOrd + Copy>(values: &[T]) -> T {
    let mut best = values[0];
    for value in values {
        if *value > best {
            best = *value;
        }
    }
    best
}

pub fn run(x: i32) -> String {
    let small = i64::from(x % 1000);
    let vector = (Vector { x: x % 100, y: 3 } + Vector { x: 1, y: -1 }) * 2;
    let rules: Vec<Box<dyn Rule>> = vec![
        Box::new(Plus(3)),
        Box::new(Times(small)),
        Box::new(Plus(-1)),
    ];
    let applied = rules.iter().fold(2, |value, rule| rule.apply(value));
    let offset = small * 2;
    let shifted = twice(|value| value + offset, 5);
    let mut counter = make(small);
    let counted = (counter(), counter(), counter());
    let stepped = pick(x < 0)(small);
    let mut calls = Vec::new();
    let mut record = |text: &str| calls.push(text.len());
    record("one");
    record("three");
    let boxed: Box<dyn Fn(i64) -> String> = Box::new(move |value| format!("<{}>", value + small));
    let mut stack = Stack::new();
    stack.push(small).push(7).push(applied % 97);
    let texts = {
        let mut stack = Stack::new();
        stack.push("a").push("b");
        stack.show()
    };
    let down: Vec<u32> = Countdown(x.unsigned_abs() % 6).collect();
    let summed: u32 = Countdown(5).zip(Countdown(9)).map(|(a, b)| a * b).sum();
    format!(
        "{vector:?} {applied} {shifted} {counted:?} {stepped} {calls:?} {} {} {texts} {down:?} {summed} {} {} {} {:.1} {}",
        boxed(1),
        stack.show(),
        describe(&Dog),
        describe(&Bird(x as u8)),
        largest(&[x, 3, -x / 2]),
        largest(&[1.5, f64::from(x), -2.25]),
        largest(&['q', 'b'])
    )
}
