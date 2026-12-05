pub struct Counter {
    pub start: i32,
}

impl Counter {
    pub fn next(&self) -> i32 {
        self.start + 1
    }
}

pub fn value() -> i32 {
    Counter { start: 0 }.next()
}
