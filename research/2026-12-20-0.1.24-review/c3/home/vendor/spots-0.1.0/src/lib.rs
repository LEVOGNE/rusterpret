use std::panic::Location;
pub mod sub;
#[path = "odd/place.rs"] pub mod odd;
include!("gen.rs");
pub fn file() -> &'static str { file!() }
pub const LOC: &Location<'static> = Location::caller();
pub static STAT: &str = concat!(file!(), "|", env!("CARGO_MANIFEST_DIR"));
#[track_caller] pub fn tracked() -> String { format!("{:?}", Location::caller()) }
#[track_caller] pub const fn ctracked() -> &'static Location<'static> { Location::caller() }
pub const CLOC: &Location<'static> = ctracked();
pub fn closure() -> String { (|| format!("{}", Location::caller()))() }
pub fn pointer() -> String { let f: fn() -> String = tracked; f() }
pub trait Tr { #[track_caller] fn at(&self) -> String { format!("{}", Location::caller()) } }
pub struct S; impl Tr for S {}
pub fn dynamic() -> String { let b: Box<dyn Tr> = Box::new(S); b.at() }
pub fn mapped() -> String { Some(()).map(|_| ()).map(drop).map_or(String::new(), |_| Some(1).map(tracked_arg).unwrap()) }
#[track_caller] pub fn tracked_arg(_: i32) -> String { format!("{}", Location::caller()) }
pub fn unwrap(v: Option<i32>) -> i32 { v.unwrap() }
pub fn expect(v: Option<i32>) -> i32 { v.expect("there") }
pub fn index<T: Copy>(v: &[T], i: usize) -> T { v[i] }
pub fn overflow(a: i32) -> i32 { a + i32::MAX }
pub fn divide(a: i32) -> i32 { 1 / (a - a) }
pub fn asserted(a: i32) { assert!(a < 0, "asserted in {}", file!()); }
pub fn unreach() { unreachable!() }
pub fn todo() { todo!() }
pub fn refcell() { let c = std::cell::RefCell::new(1); let _a = c.borrow_mut(); let _b = c.borrow_mut(); }
pub fn debugged(a: i32) -> i32 { dbg!(a) }
pub fn included() -> &'static str { include_str!("../data.txt") }
pub fn envs() -> String { format!("{:?}", [option_env!("OUT_DIR"), option_env!("CARGO"), option_env!("RUSTC"), option_env!("HOME"), option_env!("PATH"), option_env!("TMPDIR"), option_env!("CARGO_HOME"), option_env!("CARGO_MANIFEST_DIR"), option_env!("CARGO_MANIFEST_PATH"), option_env!("PWD"), option_env!("SECRET_PROBE"), option_env!("RUSTERPRET_TOKEN"), option_env!("CARGO_PKG_NAME"), option_env!("RUSTERPRET_CALLS_HOMES"), option_env!("RUSTERPRET_CALLS"), option_env!("RUSTC_WRAPPER"), option_env!("CARGO_TARGET_DIR"), option_env!("USER"), option_env!("CARGO_RUSTC_CURRENT_DIR"), option_env!("CARGO_SBOM_PATH")]) }
#[macro_export] macro_rules! here { () => { (file!(), $crate::tracked(), $crate::file()) } }
pub fn bt() -> String { format!("{:?}", std::backtrace::Backtrace::force_capture()) }
pub fn hexed() -> String { file!().bytes().map(|b| format!("{b:02x}")).collect() }
pub fn reversed() -> String { file!().chars().rev().collect() }
pub fn length() -> usize { file!().len() + env!("CARGO_MANIFEST_DIR").len() * 1000 }
pub fn typed() -> &'static str { std::any::type_name::<sub::Inner>() }
