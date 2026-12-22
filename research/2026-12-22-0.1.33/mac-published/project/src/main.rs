pub fn run() -> &'static str { concat!(module_path!(), ":edited") }
fn main() { println!("{}", run()); }
