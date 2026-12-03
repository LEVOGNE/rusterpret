extern "C" fn boundary(mode: i32) -> i32 {
    if mode == 2 {
        panic!("leaving C");
    }
    17
}

pub fn run(x: i32) -> String {
    let pointer: extern "C" fn(i32) -> i32 = std::hint::black_box(boundary);
    match std::panic::catch_unwind(|| pointer(x)) {
        Ok(n) => format!("ok={n}"),
        Err(_) => String::from("caught-outside-C"),
    }
}
