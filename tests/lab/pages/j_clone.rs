use mylib::T;

pub fn run() -> String {
    let pair = (T::new(1), T::new(2));
    let copy = pair.clone();
    let array = [T::new(3), T::new(4)];
    let again = array.clone();
    let nested = vec![Some(T::new(5))];
    let twice = nested.clone();
    let bytes: Vec<u8> = T::new(6).into();
    let default: T = Default::default();
    let best = [T::new(2), T::new(8)]
        .into_iter()
        .fold(T::new(0), |a, b| if a > b { a } else { b });
    format!(
        "{}{} {}{} {twice:?} {bytes:?} {default} {best} {}",
        copy.0,
        copy.1,
        again[0],
        again[1],
        None::<T>.unwrap_or_default()
    )
}
