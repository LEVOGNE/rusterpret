use deps::serde::{Deserialize, Serialize};
use deps::serde_json;

#[derive(Serialize, Deserialize, Debug)]
#[serde(crate = "deps::serde")]
struct Visitor {
    name: String,
    visits: Vec<i32>,
    admin: bool,
}

pub fn run(x: i32) -> String {
    let visitor = Visitor {
        name: String::from("ada"),
        visits: vec![1, x],
        admin: x > 3,
    };
    let json = serde_json::to_string(&visitor).unwrap();
    let back: Visitor = serde_json::from_str(&json).unwrap();
    let value: serde_json::Value = serde_json::from_str("{\"a\": [1, 2, {\"b\": null}]}").unwrap();
    format!("{json} {back:?} {}", value["a"][2])
}
