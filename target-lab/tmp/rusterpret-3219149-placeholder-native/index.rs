const S: &str = "<toolchain>/lib/rustlib/src/rust/library/core/src/c.rs";

pub fn run(x: i32) -> i32 {
    let text = include_str!("data.txt");
    println!("<toolchain>/x {S} {}", text.trim());
    if x == 1 {
        panic!("<toolchain>/lib/rustlib/src/rust/library/core/src/a.rs");
    }
    if x == 2 {
        let v: Vec<u64> = Vec::with_capacity(usize::MAX - x as usize);
        return v.len() as i32;
    }
    x
}

fn main() -> std::process::ExitCode {
    let x = std::env::args().nth(1).and_then(|text| text.parse().ok()).unwrap_or(0);
    std::process::ExitCode::from(run(x) as u8)
}
