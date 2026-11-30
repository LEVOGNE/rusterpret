struct Payload;
impl Drop for Payload {
    fn drop(&mut self) {
        println!("the payload is dropped");
    }
}

pub fn run(x: i32) -> i32 {
    if x >= 0 {
        std::panic::panic_any(Payload);
    }
    x
}
