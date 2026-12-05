use mylib::T;

pub fn run() -> String {
    let array: [T; 3] = [T::new(1), T::new(2), T::new(3)];
    let slice: &[T] = &array;
    let mut sorted = slice.to_vec();
    sorted.sort_by(|a, b| b.partial_cmp(a).unwrap());
    let shown: Vec<String> = sorted.iter().map(|t| t.to_string()).collect();
    format!(
        "{} {} {} {}",
        shown.join(","),
        std::mem::size_of::<T>(),
        std::mem::size_of::<[T; 3]>(),
        std::mem::align_of::<T>()
    )
}
