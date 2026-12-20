fn main() {
    let x = std::env::args().nth(1).and_then(|text| text.parse().ok()).unwrap_or(0);
    println!("{}", paths_page::run(x));
}
