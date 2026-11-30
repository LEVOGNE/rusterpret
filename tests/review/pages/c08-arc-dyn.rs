use std::sync::Arc;

pub fn run(x: i32) -> String {
    let arc: Arc<dyn Fn(&str) -> String + Send + Sync> = Arc::new(move |s| format!("{s}{x}"));
    let text: Arc<str> = Arc::from("abc");
    let slice: Arc<[i32]> = Arc::from(vec![x, 2, 3]);
    let array: Arc<[i32]> = Arc::new([x, 5]);
    format!("{} {} {} {}", arc("shout"), text, slice.len(), array[1])
}
