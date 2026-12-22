pub fn run() -> String {
    format!("{} {} {}", a::twice(), b::once(), c::COUNT.load(std::sync::atomic::Ordering::Relaxed))
}
