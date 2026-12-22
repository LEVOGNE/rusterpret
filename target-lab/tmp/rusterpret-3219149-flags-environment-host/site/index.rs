pub fn run() -> i32 {
    (if cfg!(fast) { 100 } else { 0 }) + mylib::value()
}
