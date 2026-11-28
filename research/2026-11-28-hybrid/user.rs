use std::collections::HashMap;

use probe::Card;

#[derive(Debug, Clone, PartialEq)]
enum Level {
    Low,
    High(i32),
}

struct Visitor {
    name: String,
    visits: Vec<i32>,
}

impl Visitor {
    fn level(&self) -> Level {
        let sum: i32 = self.visits.iter().sum();
        if sum > 10 { Level::High(sum) } else { Level::Low }
    }
}

pub fn run(x: i32) -> String {
    let mut visitors = vec![
        Visitor { name: String::from("ada"), visits: vec![1, 2, x] },
        Visitor { name: String::from("linus"), visits: vec![3] },
    ];
    visitors.sort_by(|a, b| a.name.cmp(&b.name));
    let mut counts: HashMap<String, usize> = HashMap::new();
    for visitor in &visitors {
        *counts.entry(visitor.name.clone()).or_insert(0) += visitor.visits.len();
    }
    let loud = probe::shout(String::from("hello"));
    let total = probe::total(vec![x, 2, 3]);
    let parts = probe::words("rusterpret web app");
    let card = Card { title: String::from("Rusterpret"), votes: x };
    let item = probe::render(&card);
    let best = probe::biggest(&[x, 7, 3]);
    let levels: Vec<String> = visitors.iter().map(|v| format!("{:?}", v.level())).collect();
    let found = counts.get("ada").copied().unwrap_or_default();
    let maybe: Option<&Visitor> = visitors.iter().find(|v| v.name.starts_with('l'));
    format!(
        "{loud} {total} {} {item} {best} {} {found} {}",
        parts.join("-"),
        levels.join(","),
        maybe.map_or("none", |v| v.name.as_str())
    )
}
