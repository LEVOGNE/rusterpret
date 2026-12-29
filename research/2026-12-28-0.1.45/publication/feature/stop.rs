use std::fmt;
struct Endless;
impl fmt::Display for Endless {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        loop {
            if f.width().is_some() {
                return Ok(());
            }
        }
    }
}
pub fn run() -> i32 {
    print!("kept before the stop ");
    print!("{}", Endless);
    0
}
