pub fn run() -> String {
    std::fs::write("made.txt", "made by a page").unwrap();
    std::fs::remove_file("old.txt").unwrap();
    String::from("done")
}
