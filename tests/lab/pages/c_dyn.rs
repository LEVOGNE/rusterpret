use mylib::{Shape, T};

pub fn run() -> String {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(T::new(5)), Box::new(7i32)];
    let shown: Vec<String> = shapes
        .iter()
        .map(|shape| format!("{}:{}", shape.name(), shape.area()))
        .collect();
    let any: Box<dyn std::fmt::Display> = Box::new(T::new(6));
    let debug: &dyn std::fmt::Debug = &T::new(7);
    format!("{} {any} {debug:?} {}", shown.join(","), 5i32.area())
}
