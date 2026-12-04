fn main() {
    if let Some(path) = std::env::var_os("RUSTERPRET_TEST_MARK") {
        let _ = std::fs::write(path, "the build script of rusterpret-test-scribe ran");
    }
}
