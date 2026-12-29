#[path = "../site/leaving.rs"]
mod leaving;

fn main() {
    let x: i32 = std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(0);
    let answer = leaving::run(x);
    eprintln!("answer {answer}");
}
