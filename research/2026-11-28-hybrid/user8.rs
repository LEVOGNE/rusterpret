use deps::serde::Serialize;
use deps::serde_json;

#[derive(Serialize)]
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
    let mut sum: i32 = 0;
    let mut position: i32 = 1;
    for byte in json.bytes() {
        sum = sum.wrapping_add(i32::from(byte) * position);
        position += 1;
    }
    json.len() as i32 * 100_000 + sum % 100_000
}
