#[cfg(target_arch = "x86_64")]
fn detected_at_run_time() -> bool {
    std::arch::is_x86_feature_detected!("sse3")
}

#[cfg(target_arch = "aarch64")]
fn detected_at_run_time() -> bool {
    std::arch::is_aarch64_feature_detected!("pmull")
}

#[cfg(target_arch = "x86_64")]
fn detected_when_compiled() -> bool {
    std::arch::is_x86_feature_detected!("sse2")
}

#[cfg(target_arch = "aarch64")]
fn detected_when_compiled() -> bool {
    std::arch::is_aarch64_feature_detected!("neon")
}

#[allow(deprecated, invalid_value)]
pub fn run(x: i32) -> String {
    match x {
        0 => format!("{}", detected_at_run_time()),
        1 => format!("{}", detected_when_compiled()),
        2 => {
            let value: u8 = unsafe { std::mem::uninitialized() };
            format!("{value}")
        }
        3 => {
            let value: [u16; 4] = unsafe { std::mem::uninitialized() };
            format!("{value:?}")
        }
        4 => {
            let value: std::mem::MaybeUninit<u32> = unsafe { std::mem::uninitialized() };
            format!("{}", std::mem::size_of_val(&value))
        }
        _ => format!("{}", cfg!(miri)),
    }
}
