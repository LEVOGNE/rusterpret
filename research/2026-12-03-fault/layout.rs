#![feature(offset_of_enum)]

use std::mem::{offset_of, size_of};

#[allow(dead_code)]
enum OneField {
    Steps(u64),
    Depth(usize),
    Memory(usize),
    Stack(usize),
    Access(u64),
    Division,
    Panic(String),
    Abort,
    Unsupported(String),
    Internal(&'static str),
    Unwind,
    Exit(i32),
    Outside(String),
    Hidden(String),
    Waited(String),
}

#[allow(dead_code)]
enum TwoFields {
    Steps(u64),
    Depth(usize),
    Memory(usize),
    Stack(usize),
    Access(u64),
    Division,
    Panic(String),
    Abort,
    Unsupported(String),
    Internal(&'static str),
    Unwind,
    Exit(i32),
    Outside(String),
    Hidden(String),
    Waited(String, u64),
}

struct Layout;

impl Layout {
    fn show() {
        println!(
            "Waited(String): size {}, Result<u64, _> {}, Exit.0 at {}, Steps.0 at {}, Panic.0 at {}",
            size_of::<OneField>(),
            size_of::<Result<u64, OneField>>(),
            offset_of!(OneField, Exit.0),
            offset_of!(OneField, Steps.0),
            offset_of!(OneField, Panic.0)
        );
        println!(
            "Waited(String, u64): size {}, Result<u64, _> {}, Exit.0 at {}, Steps.0 at {}, Panic.0 at {}, Waited.0 at {}, Waited.1 at {}",
            size_of::<TwoFields>(),
            size_of::<Result<u64, TwoFields>>(),
            offset_of!(TwoFields, Exit.0),
            offset_of!(TwoFields, Steps.0),
            offset_of!(TwoFields, Panic.0),
            offset_of!(TwoFields, Waited.0),
            offset_of!(TwoFields, Waited.1)
        );
    }
}

fn main() {
    Layout::show();
}
