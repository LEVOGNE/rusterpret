include!("extra-page.rs");

fn main() {
    let mut args = std::env::args().skip(1);
    let operation = args.next().unwrap();
    let fixture = args.next().unwrap();
    println!("{}", run(&operation, &fixture));
}
