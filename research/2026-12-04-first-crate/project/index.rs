pub fn run() -> usize {
    strsim::hamming("café", "cafe").unwrap_or(usize::MAX)
}
