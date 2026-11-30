use std::backtrace::Backtrace;

pub fn run(x: i32) -> String {
    if x == 0 { format!("{:?}", Backtrace::force_capture().status()) } else { format!("{:?}", Backtrace::capture().status()) }
}
