use mylib::T;

pub fn run() -> String {
    let nested: Option<Vec<(u8, T)>> = Some(vec![(1, T::new(2)), (3, T::new(4))]);
    let sum: i64 = nested
        .clone()
        .map(|list| list.iter().map(|(n, t)| *n as i64 + t.weight()).sum())
        .unwrap_or(0);
    format!("{sum} {nested:?} {}", std::mem::size_of::<Option<Vec<(u8, T)>>>())
}
