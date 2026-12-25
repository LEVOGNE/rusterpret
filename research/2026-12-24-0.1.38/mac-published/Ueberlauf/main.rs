include!("index.rs"); fn main(){print!("{}", run(std::env::args().nth(1).unwrap().parse().unwrap()));}
