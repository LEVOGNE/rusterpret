pub fn value() -> i32 {
    if cfg!(fast) { 10 } else { 1 }
}
