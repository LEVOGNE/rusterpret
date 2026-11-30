pub fn run(x: i32) -> i32 {
    let mut list = vec![1, 2, 3];
    match x {
        0 => list.iter().step_by(x as usize).count() as i32,
        1 => char::from_digit(1, 39 + x as u32).map_or(0, |c| c as i32),
        2 => list.iter().map(|v| v + i32::MAX - 3).sum(),
        _ => list.swap_remove(x as usize),
    }
}
