pub fn place() -> &'static str { file!() }
pub fn third(v: &[i32]) -> i32 { v[2] }
pub fn generic<T: Copy>(v: &[T]) -> T { v[2] }
#[track_caller] pub fn caller() -> &'static str { std::panic::Location::caller().file() }
pub fn inner_caller() -> &'static str { caller() }
#[macro_export] macro_rules! here { () => { file!() } }
#[macro_export] macro_rules! there { () => { $crate::caller() } }
pub fn module() -> &'static str { module_path!() }
pub fn manifest() -> &'static str { env!("CARGO_MANIFEST_DIR") }
pub fn manifest_path() -> &'static str { option_env!("CARGO_MANIFEST_PATH").unwrap_or("-") }
pub fn included() -> &'static str { include_str!("../data.txt") }
pub fn located() -> String { format!("{:?}", std::panic::Location::caller()) }
pub fn typed() -> &'static str { std::any::type_name::<fn()>() }
pub fn envs() -> String {
    format!("HOME={:?} PATH={:?} TMPDIR={:?} CARGO={:?} CARGO_HOME={:?} RUSTC={:?} RUSTC_WRAPPER={:?} CARGO_TARGET_DIR={:?} LD_LIBRARY_PATH={:?} CARGO_MAKEFLAGS={:?} CALLS={:?} COPY={:?} LIBRARY={:?} RUST_TARGET_PATH={:?} PWD={:?}",
        option_env!("HOME"), option_env!("PATH"), option_env!("TMPDIR"), option_env!("CARGO"), option_env!("CARGO_HOME"), option_env!("RUSTC"), option_env!("RUSTC_WRAPPER"), option_env!("CARGO_TARGET_DIR"), option_env!("LD_LIBRARY_PATH"), option_env!("CARGO_MAKEFLAGS"), option_env!("RUSTERPRET_CALLS"), option_env!("RUSTERPRET_CALLS_COPY"), option_env!("RUSTERPRET_CALLS_LIBRARY"), option_env!("RUST_TARGET_PATH"), option_env!("PWD"))
}
pub const WHERE: &std::panic::Location<'static> = std::panic::Location::caller();
pub static NAMES: [&str; 2] = [file!(), env!("CARGO_MANIFEST_DIR")];
pub fn secret() -> String { format!("SECRET_PROBE={:?} GITHUB_TOKEN_set={:?} USER={:?} LANG={:?} RUSTERPRET_TOKEN={:?}", option_env!("SECRET_PROBE"), option_env!("GITHUB_TOKEN").map(|_| true), option_env!("USER"), option_env!("LANG"), option_env!("RUSTERPRET_TOKEN")) }
#[macro_export] macro_rules! ask { ($name:literal) => { option_env!($name) } }
