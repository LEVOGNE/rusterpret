use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Level {
    Low = 1,
    Middle = 5,
    High = 9,
}

#[derive(Clone, Debug, PartialEq)]
enum Shape {
    Dot,
    Circle(u32),
    Rect { width: u32, height: u32 },
    Named(String, Box<Shape>),
}

impl Shape {
    fn area(&self) -> u64 {
        match self {
            Shape::Dot => 0,
            Shape::Circle(radius) => 3 * u64::from(*radius) * u64::from(*radius),
            Shape::Rect { width, height } => u64::from(*width) * u64::from(*height),
            Shape::Named(_, inner) => inner.area(),
        }
    }
}

impl fmt::Display for Shape {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Shape::Dot => write!(out, "dot"),
            Shape::Circle(radius) => write!(out, "circle({radius})"),
            Shape::Rect { width, height } => write!(out, "rect({width}x{height})"),
            Shape::Named(name, inner) => write!(out, "{name}:{inner}"),
        }
    }
}

struct Noisy {
    name: &'static str,
    log: Rc<RefCell<Vec<String>>>,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        self.log.borrow_mut().push(format!("drop {}", self.name));
    }
}

struct Counter {
    hits: Cell<u32>,
    limit: u32,
}

impl Counter {
    fn hit(&self) -> bool {
        self.hits.set(self.hits.get() + 1);
        self.hits.get() <= self.limit
    }
}

struct Point(i32, i32);

fn level(x: i32) -> Level {
    match x {
        i32::MIN..=-1 => Level::Low,
        0 | 1 | 2 => Level::Middle,
        value if value % 2 == 0 => Level::High,
        _ => Level::Middle,
    }
}

fn swap(point: &mut Point) {
    let Point(first, second) = *point;
    point.0 = second;
    point.1 = first;
}

fn first_big<'a>(shapes: &'a [Shape], least: u64) -> Option<&'a Shape> {
    shapes.iter().find(|shape| shape.area() >= least)
}

fn drops(x: i32) -> Vec<String> {
    let log = Rc::new(RefCell::new(Vec::new()));
    {
        let _first = Noisy {
            name: "first",
            log: Rc::clone(&log),
        };
        let second = Noisy {
            name: "second",
            log: Rc::clone(&log),
        };
        let moved = second;
        if x > 0 {
            drop(moved);
            log.borrow_mut().push(String::from("after explicit drop"));
        }
        let _boxed: Box<Noisy> = Box::new(Noisy {
            name: "boxed",
            log: Rc::clone(&log),
        });
        let _list = vec![
            Noisy {
                name: "list0",
                log: Rc::clone(&log),
            },
            Noisy {
                name: "list1",
                log: Rc::clone(&log),
            },
        ];
        log.borrow_mut().push(String::from("end of scope"));
    }
    let entries = log.borrow().clone();
    entries
}

pub fn run(x: i32) -> String {
    let size = x.unsigned_abs() % 50;
    let shapes = vec![
        Shape::Dot,
        Shape::Circle(size),
        Shape::Rect {
            width: size + 1,
            height: 3,
        },
        Shape::Named(
            String::from("frame"),
            Box::new(Shape::Rect {
                width: 7,
                height: size,
            }),
        ),
    ];
    let total: u64 = shapes.iter().map(Shape::area).sum();
    let found = first_big(&shapes, 60).map_or(String::from("none"), |shape| shape.to_string());
    let mut point = Point(x, 2);
    swap(&mut point);
    let counter = Counter {
        hits: Cell::new(0),
        limit: size % 4,
    };
    let mut allowed = 0;
    while counter.hit() {
        allowed += 1;
    }
    let chosen = level(x);
    let optional: Option<&Shape> = shapes.get(size as usize % 6);
    let nested: Option<Option<Level>> = if x % 3 == 0 { None } else { Some(Some(chosen)) };
    let shared = Rc::new(RefCell::new(shapes.clone()));
    let other = Rc::clone(&shared);
    other.borrow_mut().push(Shape::Circle(1));
    let copies = Rc::strong_count(&shared);
    format!(
        "{total} {found} ({},{}) {allowed} {chosen:?}={} {} {optional:?} {nested:?} {} {copies} {} {:?} {}",
        point.0,
        point.1,
        chosen as i32,
        chosen > Level::Low,
        shared.borrow().len(),
        shapes[3],
        drops(x),
        shapes[1] == Shape::Circle(7)
    )
}
