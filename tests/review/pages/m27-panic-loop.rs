fn parse(text: &str) -> u32 {
    text.parse().unwrap_or_else(|error| panic!("cannot read {text:?}: {error}"))
}

pub fn run(x: i32) -> usize {
    std::panic::set_hook(Box::new(|_| {}));
    let rounds = [10usize, 5000, 20_000, 200_000][x.rem_euclid(4) as usize];
    let filler = if x < 4 { "9".repeat(10_000) } else { String::from("x") };
    let mut failures = 0;
    for round in 0..rounds {
        let text = format!("{filler}{round}");
        failures += std::panic::catch_unwind(|| parse(&text)).is_err() as usize;
    }
    failures
}
