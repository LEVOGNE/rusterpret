#[no_mangle]
pub extern "C" fn getpid() -> i32 {
    4242
}

pub fn id() -> u32 {
    std::process::id()
}
