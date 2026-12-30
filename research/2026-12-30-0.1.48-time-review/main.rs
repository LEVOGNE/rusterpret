#[path = "site/index.rs"]
mod page;
fn main() {
    let n: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
    std::panic::set_hook(Box::new(|_| {}));
    match std::panic::catch_unwind(|| page::run(n)) {
        Ok(text) => print!("{text}"),
        Err(_) => print!("PANIC"),
    }
}
