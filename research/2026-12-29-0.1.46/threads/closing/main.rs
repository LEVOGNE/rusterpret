#[path = "../site/held.rs"]
mod held;

fn main() {
    let x: i32 = std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(0);
    let answer = held::run(x);
    println!("\nanswer {answer}");
}
