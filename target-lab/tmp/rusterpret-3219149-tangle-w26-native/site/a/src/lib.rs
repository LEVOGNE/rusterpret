pub fn value() -> i32 {
    if cfg!(fast) { 200 } else { 2 }
}
