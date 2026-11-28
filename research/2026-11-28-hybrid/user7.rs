use deps::serde::{Deserialize, Serialize};
use deps::serde_json;

#[derive(Serialize, Deserialize)]
#[serde(crate = "deps::serde")]
struct Visitor {
    name: String,
    visits: Vec<i32>,
    admin: bool,
}

pub fn run(x: i32) -> i32 {
    let visitor = Visitor {
        name: String::from("ada"),
        visits: vec![1, x],
        admin: x > 3,
    };
    let json = serde_json::to_string(&visitor).unwrap();
    let back: Visitor = serde_json::from_str(&json).unwrap();
    json.len() as i32 * 1000 + back.visits[1] * 10 + i32::from(back.admin)
}
