fn main() {
    let x: i32 = std::env::args().nth(1).unwrap().parse().unwrap();
    print!("{}", page::run(x));
}
