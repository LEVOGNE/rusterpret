#[derive(Debug)]
enum Level {
    Low,
    High(i32),
}

fn tenfold(x: i32) -> i32 {
    x * 10
}

pub fn run(x: i32) -> String {
    let applied = probe::apply(tenfold, x);
    let level = if x > 3 { Level::High(x) } else { Level::Low };
    let text = probe::describe(&level);
    let mut sum = 0;
    probe::each(&[1, 2, x], &mut |value| sum += value);
    let safe = probe::boom(0);
    format!("{applied} {text} {sum} {safe}")
}
