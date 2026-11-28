trait Shape {
    fn area(&self) -> i32;
    fn name(&self) -> String {
        String::from("shape")
    }
}

struct Square {
    side: i32,
}

struct Rect {
    width: i32,
    height: i32,
}

impl Shape for Square {
    fn area(&self) -> i32 {
        self.side * self.side
    }

    fn name(&self) -> String {
        format!("square {}", self.side)
    }
}

impl Shape for Rect {
    fn area(&self) -> i32 {
        self.width * self.height
    }
}

#[derive(Debug)]
enum Level {
    Low,
    High { score: i32, label: String },
}

fn tenfold(x: i32) -> i32 {
    x * 10
}

pub fn run(x: i32) -> i32 {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square { side: x }), Box::new(Rect { width: 2, height: x })];
    let mut total = 0;
    let mut letters = 0;
    for shape in &shapes {
        total += shape.area();
        letters += shape.name().len() as i32;
    }
    let level = if x > 3 { Level::High { score: x, label: String::from("top") } } else { Level::Low };
    let debug = format!("{level:?}");
    let applied = probe::apply(tenfold, x);
    let mut sum = 0;
    probe::each(&[1, 2, x], &mut |value| sum += value);
    let described = probe::describe(&level);
    total * 1_000_000 + letters * 10_000 + debug.len() as i32 * 100 + applied + sum * 1000 + described.len() as i32
}
