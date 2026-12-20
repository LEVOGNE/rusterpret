pub fn place() -> &'static str {
    file!()
}

pub fn third(items: &[i32]) -> i32 {
    items[2]
}

pub fn generic<T: Copy>(items: &[T]) -> T {
    items[2]
}

#[track_caller]
pub fn caller() -> &'static str {
    std::panic::Location::caller().file()
}

pub fn inner() -> &'static str {
    caller()
}

pub fn located() -> String {
    format!("{:?}", std::panic::Location::caller())
}

#[macro_export]
macro_rules! here {
    () => {
        file!()
    };
}

#[macro_export]
macro_rules! there {
    () => {
        $crate::caller()
    };
}

#[macro_export]
macro_rules! ask {
    ($name:literal) => {
        option_env!($name)
    };
}

pub fn manifest() -> &'static str {
    env!("CARGO_MANIFEST_DIR")
}

pub fn manifest_file() -> &'static str {
    env!("CARGO_MANIFEST_PATH")
}

pub fn package() -> &'static str {
    concat!(
        env!("CARGO_PKG_NAME"),
        " ",
        env!("CARGO_PKG_VERSION"),
        " ",
        env!("CARGO_CRATE_NAME")
    )
}

pub const WHERE: &std::panic::Location<'static> = std::panic::Location::caller();

pub static NAMES: [&str; 2] = [file!(), env!("CARGO_MANIFEST_DIR")];

pub fn asked() -> String {
    let asked = [
        (
            "RUSTERPRET_TEST_SECRET",
            option_env!("RUSTERPRET_TEST_SECRET"),
        ),
        ("RUSTERPRET_TOKEN", option_env!("RUSTERPRET_TOKEN")),
        ("HOME", option_env!("HOME")),
        ("PATH", option_env!("PATH")),
        ("TMPDIR", option_env!("TMPDIR")),
        ("PWD", option_env!("PWD")),
        ("CARGO", option_env!("CARGO")),
        ("CARGO_HOME", option_env!("CARGO_HOME")),
        ("CARGO_TARGET_DIR", option_env!("CARGO_TARGET_DIR")),
        ("CARGO_MAKEFLAGS", option_env!("CARGO_MAKEFLAGS")),
        ("LD_LIBRARY_PATH", option_env!("LD_LIBRARY_PATH")),
        (
            "DYLD_FALLBACK_LIBRARY_PATH",
            option_env!("DYLD_FALLBACK_LIBRARY_PATH"),
        ),
        ("RUSTC", option_env!("RUSTC")),
        ("RUSTC_WRAPPER", option_env!("RUSTC_WRAPPER")),
        ("RUST_TARGET_PATH", option_env!("RUST_TARGET_PATH")),
        ("RUSTERPRET_CALLS", option_env!("RUSTERPRET_CALLS")),
        (
            "RUSTERPRET_CALLS_COPY",
            option_env!("RUSTERPRET_CALLS_COPY"),
        ),
        (
            "RUSTERPRET_CALLS_LIBRARY",
            option_env!("RUSTERPRET_CALLS_LIBRARY"),
        ),
        (
            "RUSTERPRET_CALLS_BARE",
            option_env!("RUSTERPRET_CALLS_BARE"),
        ),
    ];
    asked
        .iter()
        .map(|(name, value)| format!("{name}={value:?}"))
        .collect::<Vec<String>>()
        .join(" ")
}

pub static LARGE: [u8; 2 * 1024 * 1024] = [7; 2 * 1024 * 1024];

pub fn large(index: usize) -> u8 {
    LARGE[index]
}
