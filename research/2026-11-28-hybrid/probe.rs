pub struct Card {
    pub title: String,
    pub votes: i32,
}

pub fn shout(text: String) -> String {
    let mut loud = text.to_uppercase();
    loud.push('!');
    loud
}

pub fn total(values: Vec<i32>) -> i32 {
    values.iter().sum()
}

pub fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(String::from).collect()
}

pub fn render(card: &Card) -> String {
    format!("<li>{} ({} votes)</li>", card.title, card.votes)
}

pub fn biggest<T: Ord + Copy>(values: &[T]) -> T {
    let mut best = values[0];
    for value in values {
        if *value > best {
            best = *value;
        }
    }
    best
}

pub fn apply(function: fn(i32) -> i32, x: i32) -> i32 {
    function(x) + 1
}

pub fn describe(value: &dyn std::fmt::Debug) -> String {
    format!("[{value:?}]")
}

pub fn each(values: &[i32], visit: &mut dyn FnMut(i32)) {
    for value in values {
        visit(*value);
    }
}

pub fn boom(x: i32) -> i32 {
    if x > 0 {
        panic!("boom {x}");
    }
    x
}
