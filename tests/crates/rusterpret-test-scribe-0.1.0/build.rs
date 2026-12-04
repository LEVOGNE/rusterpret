fn main() {
    let marked = std::env::var_os("RUSTERPRET_TEST_MARK")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| std::path::Path::new(&home).join("mark")));
    if let Some(path) = marked {
        let _ = std::fs::write(path, "the build script of rusterpret-test-scribe ran");
    }
}
