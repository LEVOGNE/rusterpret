pub fn run(x: i32) -> i32 {
    let mut list = vec![1, 2, 3];
    list.swap_remove(x.unsigned_abs() as usize + 3)
}
