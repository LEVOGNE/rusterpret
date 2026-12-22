fn main() {
    println!("{}", f8site::run(std::env::args().nth(1).unwrap().parse().unwrap()));
}
