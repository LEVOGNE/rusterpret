#![no_main]
#![feature(rustc_private)]
#![feature(dirfd)]
#![feature(set_permissions_nofollow)]
#![feature(offset_of_enum)]
#![allow(dead_code, unused_attributes)]

#[path = "../../src/main.rs"]
mod program;

libfuzzer_sys::fuzz_target!(|data: &[u8]| program::Fuzz::request(data));
