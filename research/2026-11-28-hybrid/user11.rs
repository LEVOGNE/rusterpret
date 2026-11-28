pub fn run(x: i32) -> i32 {
    let values = vec![10, 20, 30];
    match x {
        1 => values[x as usize + 5],
        2 => None::<i32>.unwrap(),
        3 => "abc".parse::<i32>().unwrap(),
        4 => x.checked_div(0).expect("teilen durch null"),
        5 => x * i32::MAX,
        6 => panic!("eigener Fehler bei x = {x}"),
        _ => values[0],
    }
}
