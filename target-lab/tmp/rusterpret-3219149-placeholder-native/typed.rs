pub fn run(x: i32) -> i32 {
    let v: Option<i32> = Some(x);
    v.map(|a| a + 1).unwrap_or("no")
}
