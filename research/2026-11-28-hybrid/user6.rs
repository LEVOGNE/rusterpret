pub fn run(x: i32) -> i32 {
    let text = format!("n={x}!");
    let loud = probe::shout(text);
    let words = probe::words("rusterpret web app");
    let mut letters = 0;
    for word in &words {
        letters += word.len();
    }
    let card = probe::Card { title: String::from("Live"), votes: x };
    let item = probe::render(&card);
    let total = probe::total(vec![x, 2, 3]);
    (loud.len() * 1000 + letters * 100 + item.len()) as i32 + total * 10000
}
