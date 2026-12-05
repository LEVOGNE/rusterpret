pub fn run() -> String {
    let first = mylib::local();
    let second = mylib::LOCAL.with(|cell| cell.get());
    format!("{first} {second}")
}
