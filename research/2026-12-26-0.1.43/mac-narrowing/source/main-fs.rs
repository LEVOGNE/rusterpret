#[path = "../index.rs"]
mod page;

fn main() {
    let args: Vec<_> = std::env::args().collect();
    print!("{}", page::run(&args[1], &args[2]));
}
