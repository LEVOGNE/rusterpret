pub fn checked() -> bool {
    !cfg!(debug_assertions)
}
