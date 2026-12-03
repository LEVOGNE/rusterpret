#[cfg(target_arch = "x86_64")]
fn features() -> [bool; 2] {
    [
        std::arch::is_x86_feature_detected!("sse2"),
        std::arch::is_x86_feature_detected!("sse4.2") || true,
    ]
}

#[cfg(not(target_arch = "x86_64"))]
fn features() -> [bool; 2] {
    [true, true]
}

pub fn run(x: i32) -> String {
    match x {
        0 => format!("{:?}", std::thread::current().id()),
        1 => format!("{:?}", std::thread::current()),
        2 => format!("{}", features()[0]),
        3 => format!("{}", features()[1]),
        4 => {
            unsafe { std::env::set_var("PAGE_SETTING", "on") };
            format!("{:?}", std::env::var("PAGE_SETTING"))
        }
        5 => format!("{:?}", std::thread::current().name().map(str::len)),
        6 => format!("{}", std::thread::current().id() == std::thread::current().id()),
        7 => format!("{:?}", std::any::TypeId::of::<String>() == std::any::TypeId::of::<String>()),
        8 => format!("{:?}", std::any::TypeId::of::<String>()),
        9 => format!("{:?}", std::mem::discriminant(&Some(5))),
        10 => format!("{:?}", std::alloc::Layout::new::<(u8, u64, u16)>()),
        11 => format!("{:?}", std::time::Duration::from_nanos(1_234_567_890)),
        12 => format!("{:?}", std::num::NonZeroUsize::new(std::mem::align_of::<std::sync::Mutex<u8>>())),
        13 => format!("{:?}", (std::mem::size_of::<std::sync::Mutex<u8>>(), std::mem::size_of::<std::sync::RwLock<u8>>(), std::mem::size_of::<std::sync::Once>(), std::mem::size_of::<std::sync::Condvar>(), std::mem::size_of::<std::thread::Thread>(), std::mem::size_of::<std::collections::HashMap<u8, u8>>(), std::mem::size_of::<std::io::Error>(), std::mem::size_of::<std::time::Instant>(), std::mem::size_of::<std::time::SystemTime>(), std::mem::size_of::<std::path::PathBuf>(), std::mem::size_of::<std::fs::File>(), std::mem::size_of::<std::backtrace::Backtrace>())),
        _ => String::new(),
    }
}
