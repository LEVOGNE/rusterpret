pub fn run() -> String {
    format!(
        "{} {} {} {} {}",
        mylib::BASE,
        mylib::NAME,
        mylib::LINKED,
        mylib::text(),
        mylib::answer!()
    )
}
