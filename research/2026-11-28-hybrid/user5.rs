pub fn run(x: i32) -> i32 {
    let mut values = Vec::new();
    let mut index = 0;
    while index < x {
        values.push(index * 2);
        index += 1;
    }
    let mut total = 0;
    for value in &values {
        total += *value;
    }
    let text = String::from("hallo");
    total + values.len() as i32 + text.len() as i32
}
