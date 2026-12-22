pub fn run() -> String {
    format!("{} {}", a::value(), cfg!(fast))
}
