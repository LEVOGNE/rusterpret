use std::io::Write;

pub fn run(x: i32) -> i32 {
    std::io::stdout().write_all(&vec![b'z'; 1_048_577]).unwrap();
    x
}
