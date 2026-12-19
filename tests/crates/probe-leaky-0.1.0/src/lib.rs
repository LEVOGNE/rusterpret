pub mod shape {
    pub struct Square;
}

pub mod speak {
    pub trait Speak {
        fn speak(&self, x: i32) -> i32;
    }
}

impl speak::Speak for shape::Square {
    fn speak(&self, x: i32) -> i32 {
        let items = [1, 2];
        items[x as usize]
    }
}

pub fn through(x: i32) -> i32 {
    use speak::Speak;
    shape::Square.speak(x)
}

pub fn called<F: Fn(i32) -> i32>(change: F, x: i32) -> i32 {
    change(x)
}

pub fn thrown() -> i32 {
    std::panic::panic_any(7u8)
}
