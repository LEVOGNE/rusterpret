use mylib::T;

pub fn run() -> String {
    let made: fn() -> T = mylib::make;
    let list: Vec<fn() -> T> = vec![made, mylib::make];
    let t = T::new(9);
    let raw: *const T = &t;
    let read = unsafe { (*raw).weight() };
    let moved: Option<Box<T>> = Some(Box::new(T::new(3)));
    format!(
        "{} {read} {}",
        list.iter().map(|f| f().to_string()).collect::<String>(),
        moved.map(|b| b.weight()).unwrap_or(0)
    )
}
