pub fn run() -> String {
    format!("{} {} {} {}", cfg!(debug_assertions), a::checked(), c::checked(), c::added(i32::MAX))
}
